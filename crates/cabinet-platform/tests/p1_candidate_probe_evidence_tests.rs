#![cfg(feature = "p1-candidates")]

use cabinet_core::performance::{KnowledgeCorpusFingerprint, KnowledgeSearchEvidenceSet};
use cabinet_platform::p1_candidate_probe_evidence::{
    P1CandidateProcessResourceEvidence, P1CandidateProcessResourceEvidenceError,
};

#[test]
fn process_resource_evidence_rejects_malformed_duplicate_and_zero_values() {
    for value in ["engine=fts5\nindexed_records=1\npeak_memory_bytes=1\npackage_footprint_packages=1", "engine=fts5\ncorpus_fingerprint=corpus:v1:local_10k_seed_7\nindexed_records=0\npeak_memory_bytes=1\npackage_footprint_packages=1", "engine=fts5\nengine=fts5\ncorpus_fingerprint=corpus:v1:local_10k_seed_7\nindexed_records=1\npeak_memory_bytes=1\npackage_footprint_packages=1"] {
        assert_eq!(P1CandidateProcessResourceEvidence::parse(value), Err(P1CandidateProcessResourceEvidenceError::Malformed));
    }
}

#[test]
fn process_resource_evidence_retains_only_typed_aggregate_fields() {
    let evidence = P1CandidateProcessResourceEvidence::parse("engine=fts5\ncorpus_fingerprint=corpus:v1:local_10k_seed_7\nindexed_records=15000\npeak_memory_bytes=100\npackage_footprint_packages=1\n").unwrap();
    assert_eq!(evidence.indexed_records(), 15_000);
    let _ = KnowledgeCorpusFingerprint::new("corpus:v1:local_10k_seed_7").unwrap();
    let _: Option<KnowledgeSearchEvidenceSet> = None;
}
