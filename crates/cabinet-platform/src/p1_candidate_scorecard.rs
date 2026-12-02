use cabinet_core::performance::{
    KnowledgeCorpusFingerprint, KnowledgeEvidenceOrigin, KnowledgeSearchEvidenceSet,
};

use crate::p1_candidate_runner::P1CandidateEngine;

/// Non-latency conditions that must all hold before a candidate can be compared or selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P1CandidateHardGates {
    gold_outcomes_verified: bool,
    permission_verified: bool,
    mutation_verified: bool,
    corruption_recovery_verified: bool,
    concurrent_lifecycle_verified: bool,
    package_footprint_verified: bool,
    peak_memory_verified: bool,
    license_and_rust_compatibility_verified: bool,
}

impl P1CandidateHardGates {
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        gold_outcomes_verified: bool,
        permission_verified: bool,
        mutation_verified: bool,
        corruption_recovery_verified: bool,
        concurrent_lifecycle_verified: bool,
        package_footprint_verified: bool,
        peak_memory_verified: bool,
        license_and_rust_compatibility_verified: bool,
    ) -> Self {
        Self {
            gold_outcomes_verified,
            permission_verified,
            mutation_verified,
            corruption_recovery_verified,
            concurrent_lifecycle_verified,
            package_footprint_verified,
            peak_memory_verified,
            license_and_rust_compatibility_verified,
        }
    }

    pub const fn all_passed() -> Self {
        Self::new(true, true, true, true, true, true, true, true)
    }

    const fn all_verified(self) -> bool {
        self.gold_outcomes_verified
            && self.permission_verified
            && self.mutation_verified
            && self.corruption_recovery_verified
            && self.concurrent_lifecycle_verified
            && self.package_footprint_verified
            && self.peak_memory_verified
            && self.license_and_rust_compatibility_verified
    }
}

/// Candidate-private aggregate; it does not expose query, content, result order, path or ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct P1CandidateScorecard {
    engine: P1CandidateEngine,
    evidence: KnowledgeSearchEvidenceSet,
    hard_gates: P1CandidateHardGates,
}

impl P1CandidateScorecard {
    pub fn new(
        engine: P1CandidateEngine,
        evidence: KnowledgeSearchEvidenceSet,
        expected_fingerprint: &KnowledgeCorpusFingerprint,
        hard_gates: P1CandidateHardGates,
    ) -> Result<Self, P1CandidateScorecardError> {
        evidence
            .validate_corpus_fingerprint(expected_fingerprint)
            .map_err(|_| P1CandidateScorecardError::FingerprintMismatch)?;
        if !evidence.scenarios().iter().all(|scenario| {
            scenario.evidence().meets_slo()
                && scenario.evidence().origin() == KnowledgeEvidenceOrigin::Measured
        }) {
            return Err(P1CandidateScorecardError::LatencyEvidenceFailed);
        }
        if !hard_gates.all_verified() {
            return Err(P1CandidateScorecardError::HardGateFailed);
        }
        Ok(Self {
            engine,
            evidence,
            hard_gates,
        })
    }

    pub const fn engine(&self) -> P1CandidateEngine {
        self.engine
    }

    pub fn evidence(&self) -> &KnowledgeSearchEvidenceSet {
        &self.evidence
    }

    pub const fn hard_gates(&self) -> P1CandidateHardGates {
        self.hard_gates
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P1CandidateScorecardError {
    FingerprintMismatch,
    LatencyEvidenceFailed,
    HardGateFailed,
}

impl P1CandidateScorecardError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::FingerprintMismatch => "p1_candidate_scorecard.fingerprint_mismatch",
            Self::LatencyEvidenceFailed => "p1_candidate_scorecard.latency_evidence_failed",
            Self::HardGateFailed => "p1_candidate_scorecard.hard_gate_failed",
        }
    }
}

/// Complete, safe comparison input for one already-gated candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct P1CandidateDecisionInput {
    scorecard: P1CandidateScorecard,
    package_footprint_packages: usize,
    peak_memory_bytes: u64,
}

impl P1CandidateDecisionInput {
    pub fn new(
        scorecard: P1CandidateScorecard,
        package_footprint_packages: usize,
        peak_memory_bytes: u64,
    ) -> Result<Self, P1CandidateDecisionError> {
        if package_footprint_packages == 0 || peak_memory_bytes == 0 {
            return Err(P1CandidateDecisionError::MissingResourceEvidence);
        }
        Ok(Self {
            scorecard,
            package_footprint_packages,
            peak_memory_bytes,
        })
    }
}

/// Decision outcome keeps the non-selected engine explicitly deferred, not silently discarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P1CandidateDecision {
    selected_engine: P1CandidateEngine,
    deferred_engine: P1CandidateEngine,
}

impl P1CandidateDecision {
    pub const fn selected_engine(self) -> P1CandidateEngine {
        self.selected_engine
    }

    pub const fn deferred_engine(self) -> P1CandidateEngine {
        self.deferred_engine
    }
}

/// Applies the approved resource-first tie rule only after both complete scorecards pass.
pub fn decide_candidate(
    left: P1CandidateDecisionInput,
    right: P1CandidateDecisionInput,
) -> Result<P1CandidateDecision, P1CandidateDecisionError> {
    if left.scorecard.engine == right.scorecard.engine {
        return Err(P1CandidateDecisionError::DuplicateEngine);
    }
    if left.scorecard.evidence.corpus_fingerprint() != right.scorecard.evidence.corpus_fingerprint()
    {
        return Err(P1CandidateDecisionError::FingerprintMismatch);
    }
    let left_key = decision_key(&left);
    let right_key = decision_key(&right);
    let (selected_engine, deferred_engine) = if left_key <= right_key {
        (left.scorecard.engine, right.scorecard.engine)
    } else {
        (right.scorecard.engine, left.scorecard.engine)
    };
    Ok(P1CandidateDecision {
        selected_engine,
        deferred_engine,
    })
}

fn decision_key(input: &P1CandidateDecisionInput) -> (usize, u64, u64, u64, u8) {
    let max_search = input
        .scorecard
        .evidence
        .scenarios()
        .iter()
        .map(|scenario| scenario.evidence().search_p95_ms())
        .max()
        .unwrap_or(u64::MAX);
    let max_freshness = input
        .scorecard
        .evidence
        .scenarios()
        .iter()
        .map(|scenario| scenario.evidence().commit_to_search_p95_ms())
        .max()
        .unwrap_or(u64::MAX);
    (
        input.package_footprint_packages,
        input.peak_memory_bytes,
        max_search,
        max_freshness,
        runtime_dependency_rank(input.scorecard.engine),
    )
}

const fn runtime_dependency_rank(engine: P1CandidateEngine) -> u8 {
    match engine {
        P1CandidateEngine::Fts5 => 0,
        P1CandidateEngine::Tantivy => 1,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P1CandidateDecisionError {
    MissingResourceEvidence,
    DuplicateEngine,
    FingerprintMismatch,
}
