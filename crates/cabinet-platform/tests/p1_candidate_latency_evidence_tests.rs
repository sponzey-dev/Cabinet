#![cfg(feature = "p1-candidates")]

use cabinet_platform::p1_candidate_latency_evidence::{
    P1CandidateLatencyAggregate, P1CandidateLatencyAggregateError, P1CandidateLatencyBoundary,
};

#[test]
fn release_latency_aggregate_rejects_missing_invalid_and_incomplete_evidence() {
    for (value, expected) in [
        ("engine=fts5\nscenario_count=12\nmax_search_p95_ms=1\nmax_commit_to_search_p95_ms=1", P1CandidateLatencyAggregateError::Malformed),
        ("engine=fts5\ncorpus_fingerprint=corpus:v1:local_10k_seed_7\nboundary=local_ui\nscenario_count=11\nmax_search_p95_ms=1\nmax_commit_to_search_p95_ms=1", P1CandidateLatencyAggregateError::Incomplete),
        ("engine=fts5\ncorpus_fingerprint=corpus:v1:local_10k_seed_7\nboundary=debug\nscenario_count=12\nmax_search_p95_ms=1\nmax_commit_to_search_p95_ms=1", P1CandidateLatencyAggregateError::Malformed),
    ] { assert_eq!(P1CandidateLatencyAggregate::parse(value), Err(expected)); }
}

#[test]
fn release_latency_aggregate_accepts_the_complete_safe_local_shape() {
    let aggregate = P1CandidateLatencyAggregate::parse("engine=fts5\ncorpus_fingerprint=corpus:v1:local_10k_seed_7\nboundary=local_ui\nscenario_count=12\nmax_search_p95_ms=0\nmax_commit_to_search_p95_ms=0\n").unwrap();
    assert_eq!(aggregate.scenario_count(), 12);
    assert_eq!(aggregate.boundary(), P1CandidateLatencyBoundary::LocalUi);
    assert!(aggregate.meets_slo());
}

#[test]
fn release_latency_aggregate_applies_the_boundary_specific_slo() {
    let local = P1CandidateLatencyAggregate::parse("engine=fts5\ncorpus_fingerprint=corpus:v1:local_10k_seed_7\nboundary=local_ui\nscenario_count=12\nmax_search_p95_ms=151\nmax_commit_to_search_p95_ms=1\n").unwrap();
    let shared = P1CandidateLatencyAggregate::parse("engine=fts5\ncorpus_fingerprint=corpus:v1:local_10k_seed_7\nboundary=shared_offline\nscenario_count=12\nmax_search_p95_ms=151\nmax_commit_to_search_p95_ms=1001\n").unwrap();
    assert!(!local.meets_slo());
    assert!(!shared.meets_slo());
}
