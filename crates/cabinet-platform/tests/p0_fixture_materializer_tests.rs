use cabinet_core::performance::{
    FixturePermissionVisibility, KnowledgeCorpusLanguage, KnowledgeCorpusSpecification,
};
use cabinet_platform::p0_fixture_materializer::{
    P0FixtureBenchmarkEligibility, P0FixtureMaterializer,
};

#[test]
fn local_materializer_exposes_deterministic_descriptor_assignments_for_the_current_candidate() {
    let materializer = P0FixtureMaterializer::current_local();
    let descriptor = materializer.descriptor_at(4_000).expect("descriptor");

    assert_eq!(materializer.document_count(), 10_000);
    assert_eq!(
        materializer.benchmark_eligibility(),
        P0FixtureBenchmarkEligibility::CurrentLocalCandidate
    );
    assert_eq!(descriptor.language(), KnowledgeCorpusLanguage::English);
    assert_eq!(
        materializer
            .descriptor_at(0)
            .expect("descriptor")
            .permission_visibility(),
        FixturePermissionVisibility::Filtered
    );
}

#[test]
fn shared_fixture_materializer_remains_deferred_for_current_benchmark_evidence() {
    let materializer =
        P0FixtureMaterializer::from_specification(KnowledgeCorpusSpecification::shared_100k());

    assert_eq!(materializer.document_count(), 100_000);
    assert_eq!(
        materializer.benchmark_eligibility(),
        P0FixtureBenchmarkEligibility::DeferredSharedEvidence
    );
}
