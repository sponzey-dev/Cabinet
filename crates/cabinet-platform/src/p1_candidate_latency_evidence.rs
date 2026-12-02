use cabinet_core::performance::KnowledgeCorpusFingerprint;

use crate::p1_candidate_runner::P1CandidateEngine;

/// Safe release-only aggregate from one complete candidate latency probe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct P1CandidateLatencyAggregate {
    engine: P1CandidateEngine,
    corpus_fingerprint: KnowledgeCorpusFingerprint,
    boundary: P1CandidateLatencyBoundary,
    scenario_count: usize,
    max_search_p95_ms: u64,
    max_commit_to_search_p95_ms: u64,
}

impl P1CandidateLatencyAggregate {
    pub fn parse(text: &str) -> Result<Self, P1CandidateLatencyAggregateError> {
        let mut engine = None;
        let mut fingerprint = None;
        let mut boundary = None;
        let mut scenario_count = None;
        let mut search = None;
        let mut mutation = None;
        for line in text.lines() {
            let (key, value) = line
                .split_once('=')
                .ok_or(P1CandidateLatencyAggregateError::Malformed)?;
            let duplicate = match key {
                "engine" => engine.replace(parse_engine(value)?).is_some(),
                "corpus_fingerprint" => fingerprint
                    .replace(
                        KnowledgeCorpusFingerprint::new(value)
                            .map_err(|_| P1CandidateLatencyAggregateError::Malformed)?,
                    )
                    .is_some(),
                "boundary" => boundary.replace(parse_boundary(value)?).is_some(),
                "scenario_count" => scenario_count.replace(parse_nonzero(value)?).is_some(),
                "max_search_p95_ms" => search
                    .replace(
                        value
                            .parse::<u64>()
                            .map_err(|_| P1CandidateLatencyAggregateError::Malformed)?,
                    )
                    .is_some(),
                "max_commit_to_search_p95_ms" => mutation
                    .replace(
                        value
                            .parse::<u64>()
                            .map_err(|_| P1CandidateLatencyAggregateError::Malformed)?,
                    )
                    .is_some(),
                _ => return Err(P1CandidateLatencyAggregateError::Malformed),
            };
            if duplicate {
                return Err(P1CandidateLatencyAggregateError::Malformed);
            }
        }
        let aggregate = Self {
            engine: engine.ok_or(P1CandidateLatencyAggregateError::Malformed)?,
            corpus_fingerprint: fingerprint.ok_or(P1CandidateLatencyAggregateError::Malformed)?,
            boundary: boundary.ok_or(P1CandidateLatencyAggregateError::Malformed)?,
            scenario_count: scenario_count.ok_or(P1CandidateLatencyAggregateError::Malformed)?,
            max_search_p95_ms: search.ok_or(P1CandidateLatencyAggregateError::Malformed)?,
            max_commit_to_search_p95_ms: mutation
                .ok_or(P1CandidateLatencyAggregateError::Malformed)?,
        };
        if aggregate.scenario_count != 12 {
            return Err(P1CandidateLatencyAggregateError::Incomplete);
        }
        Ok(aggregate)
    }
    pub const fn scenario_count(&self) -> usize {
        self.scenario_count
    }
    pub const fn boundary(&self) -> P1CandidateLatencyBoundary {
        self.boundary
    }

    /// Aggregate preflight only; scorecard acceptance still requires per-scenario evidence.
    pub const fn meets_slo(&self) -> bool {
        let search_limit = match self.boundary {
            P1CandidateLatencyBoundary::LocalUi => 150,
            P1CandidateLatencyBoundary::SharedOffline => 300,
        };
        self.max_search_p95_ms <= search_limit && self.max_commit_to_search_p95_ms <= 1_000
    }
}

fn parse_engine(value: &str) -> Result<P1CandidateEngine, P1CandidateLatencyAggregateError> {
    match value {
        "fts5" => Ok(P1CandidateEngine::Fts5),
        "tantivy" => Ok(P1CandidateEngine::Tantivy),
        _ => Err(P1CandidateLatencyAggregateError::Malformed),
    }
}
fn parse_boundary(
    value: &str,
) -> Result<P1CandidateLatencyBoundary, P1CandidateLatencyAggregateError> {
    match value {
        "local_ui" => Ok(P1CandidateLatencyBoundary::LocalUi),
        "shared_offline" => Ok(P1CandidateLatencyBoundary::SharedOffline),
        _ => Err(P1CandidateLatencyAggregateError::Malformed),
    }
}
fn parse_nonzero(value: &str) -> Result<usize, P1CandidateLatencyAggregateError> {
    value
        .parse()
        .ok()
        .filter(|value| *value > 0)
        .ok_or(P1CandidateLatencyAggregateError::Malformed)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P1CandidateLatencyBoundary {
    LocalUi,
    SharedOffline,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P1CandidateLatencyAggregateError {
    Malformed,
    Incomplete,
}
