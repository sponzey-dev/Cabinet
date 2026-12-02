use cabinet_core::performance::{KnowledgeEvidenceOrigin, KnowledgeSearchEvidenceSet};

use crate::p1_candidate_fixture::P1CandidateCorpusMaterializer;
use crate::p1_candidate_license_compatibility::P1CandidateLicenseCompatibilityRecord;
use crate::p1_candidate_probe_evidence::P1CandidateProcessResourceEvidence;
use crate::p1_candidate_runner::{P1CandidateEngine, P1CandidateRunOutput};
use crate::p1_candidate_scorecard::{
    P1CandidateDecisionInput, P1CandidateHardGates, P1CandidateScorecard,
};

pub fn derive_decision_input(
    engine: P1CandidateEngine,
    fixture: &P1CandidateCorpusMaterializer,
    evidence: KnowledgeSearchEvidenceSet,
    runs: &[P1CandidateRunOutput],
    process: P1CandidateProcessResourceEvidence,
    license_compatibility: P1CandidateLicenseCompatibilityRecord,
) -> Result<P1CandidateDecisionInput, P1CandidateHardGateDerivationError> {
    let gates = derive_hard_gates(
        engine,
        fixture,
        &evidence,
        runs,
        &process,
        license_compatibility,
    )?;
    let scorecard =
        P1CandidateScorecard::new(engine, evidence, &fixture.corpus_fingerprint(), gates)
            .map_err(|_| P1CandidateHardGateDerivationError::IncompleteEvidence)?;
    process
        .decision_input(scorecard)
        .map_err(|_| P1CandidateHardGateDerivationError::Mismatch)
}

pub fn derive_hard_gates(
    engine: P1CandidateEngine,
    fixture: &P1CandidateCorpusMaterializer,
    evidence: &KnowledgeSearchEvidenceSet,
    runs: &[P1CandidateRunOutput],
    process: &P1CandidateProcessResourceEvidence,
    license_compatibility: P1CandidateLicenseCompatibilityRecord,
) -> Result<P1CandidateHardGates, P1CandidateHardGateDerivationError> {
    if evidence.corpus_fingerprint() != &fixture.corpus_fingerprint()
        || process.engine() != engine
        || process.corpus_fingerprint() != &fixture.corpus_fingerprint()
        || process.indexed_records() != fixture.document_count() + fixture.asset_count()
        || runs.len() != fixture.scenarios().len()
    {
        return Err(P1CandidateHardGateDerivationError::Mismatch);
    }
    if !evidence.scenarios().iter().all(|value| {
        value.evidence().origin() == KnowledgeEvidenceOrigin::Measured
            && value.evidence().meets_slo()
    }) {
        return Err(P1CandidateHardGateDerivationError::IncompleteEvidence);
    }
    let mut mutation = false;
    let mut corruption = false;
    let mut concurrent = false;
    for expected in fixture.scenarios() {
        let output = runs
            .iter()
            .find(|value| value.scenario() == expected.kind())
            .ok_or(P1CandidateHardGateDerivationError::IncompleteEvidence)?;
        if output.engine() != engine
            || output.source_kinds() != expected.expected_source_kinds()
            || output.resource_metrics().indexed_record_count() != process.indexed_records()
        {
            return Err(P1CandidateHardGateDerivationError::Mismatch);
        }
        mutation |= output.incremental_lifecycle_verified();
        corruption |= output.corruption_recovery_verified();
        concurrent |= output.concurrent_lifecycle_verified();
    }
    Ok(P1CandidateHardGates::new(
        true,
        true,
        mutation,
        corruption,
        concurrent,
        process.package_footprint_packages() > 0,
        process.peak_memory_bytes() > 0,
        license_compatibility.is_approved_for(engine),
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P1CandidateHardGateDerivationError {
    Mismatch,
    IncompleteEvidence,
}
