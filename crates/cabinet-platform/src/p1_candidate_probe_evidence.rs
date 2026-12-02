use cabinet_core::performance::KnowledgeCorpusFingerprint;

use crate::p1_candidate_runner::P1CandidateEngine;
use crate::p1_candidate_scorecard::{
    P1CandidateDecisionError, P1CandidateDecisionInput, P1CandidateScorecard,
};

/// Typed aggregate resource evidence emitted by an isolated candidate child process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct P1CandidateProcessResourceEvidence {
    engine: P1CandidateEngine,
    corpus_fingerprint: KnowledgeCorpusFingerprint,
    indexed_records: usize,
    peak_memory_bytes: u64,
    package_footprint_packages: usize,
}

impl P1CandidateProcessResourceEvidence {
    pub fn parse(text: &str) -> Result<Self, P1CandidateProcessResourceEvidenceError> {
        let mut engine = None;
        let mut corpus_fingerprint = None;
        let mut indexed_records = None;
        let mut peak_memory_bytes = None;
        let mut package_footprint_packages = None;
        for line in text.lines() {
            let (name, value) = line
                .split_once('=')
                .ok_or(P1CandidateProcessResourceEvidenceError::Malformed)?;
            let duplicate = match name {
                "engine" => engine.replace(parse_engine(value)?).is_some(),
                "corpus_fingerprint" => corpus_fingerprint
                    .replace(
                        KnowledgeCorpusFingerprint::new(value)
                            .map_err(|_| P1CandidateProcessResourceEvidenceError::Malformed)?,
                    )
                    .is_some(),
                "indexed_records" => indexed_records.replace(parse_nonzero(value)?).is_some(),
                "peak_memory_bytes" => peak_memory_bytes
                    .replace(parse_nonzero(value)? as u64)
                    .is_some(),
                "package_footprint_packages" => package_footprint_packages
                    .replace(parse_nonzero(value)?)
                    .is_some(),
                _ => return Err(P1CandidateProcessResourceEvidenceError::Malformed),
            };
            if duplicate {
                return Err(P1CandidateProcessResourceEvidenceError::Malformed);
            }
        }
        Ok(Self {
            engine: engine.ok_or(P1CandidateProcessResourceEvidenceError::Malformed)?,
            corpus_fingerprint: corpus_fingerprint
                .ok_or(P1CandidateProcessResourceEvidenceError::Malformed)?,
            indexed_records: indexed_records
                .ok_or(P1CandidateProcessResourceEvidenceError::Malformed)?,
            peak_memory_bytes: peak_memory_bytes
                .ok_or(P1CandidateProcessResourceEvidenceError::Malformed)?,
            package_footprint_packages: package_footprint_packages
                .ok_or(P1CandidateProcessResourceEvidenceError::Malformed)?,
        })
    }
    pub fn decision_input(
        self,
        scorecard: P1CandidateScorecard,
    ) -> Result<P1CandidateDecisionInput, P1CandidateProcessResourceEvidenceError> {
        if self.engine != scorecard.engine()
            || self.corpus_fingerprint != *scorecard.evidence().corpus_fingerprint()
        {
            return Err(P1CandidateProcessResourceEvidenceError::Mismatch);
        }
        P1CandidateDecisionInput::new(
            scorecard,
            self.package_footprint_packages,
            self.peak_memory_bytes,
        )
        .map_err(|error| match error {
            P1CandidateDecisionError::MissingResourceEvidence => {
                P1CandidateProcessResourceEvidenceError::Malformed
            }
            _ => P1CandidateProcessResourceEvidenceError::Mismatch,
        })
    }
    pub const fn indexed_records(&self) -> usize {
        self.indexed_records
    }
    pub const fn engine(&self) -> P1CandidateEngine {
        self.engine
    }
    pub fn corpus_fingerprint(&self) -> &KnowledgeCorpusFingerprint {
        &self.corpus_fingerprint
    }
    pub const fn peak_memory_bytes(&self) -> u64 {
        self.peak_memory_bytes
    }
    pub const fn package_footprint_packages(&self) -> usize {
        self.package_footprint_packages
    }
}

fn parse_engine(value: &str) -> Result<P1CandidateEngine, P1CandidateProcessResourceEvidenceError> {
    match value {
        "fts5" => Ok(P1CandidateEngine::Fts5),
        "tantivy" => Ok(P1CandidateEngine::Tantivy),
        _ => Err(P1CandidateProcessResourceEvidenceError::Malformed),
    }
}
fn parse_nonzero(value: &str) -> Result<usize, P1CandidateProcessResourceEvidenceError> {
    value
        .parse::<usize>()
        .ok()
        .filter(|value| *value > 0)
        .ok_or(P1CandidateProcessResourceEvidenceError::Malformed)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P1CandidateProcessResourceEvidenceError {
    Malformed,
    Mismatch,
}
