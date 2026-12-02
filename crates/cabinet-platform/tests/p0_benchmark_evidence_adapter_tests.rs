use cabinet_core::performance::{
    KnowledgeCorpusFingerprint, KnowledgeSearchConsumerBoundary, KnowledgeSearchEvidenceScenario,
    KnowledgeSearchMeasurementEnvironment, KnowledgeSearchMeasurementProtocol,
    KnowledgeSearchQueryPath,
};
use cabinet_platform::p0_benchmark_evidence_adapter::{
    P0BenchmarkEvidenceAdapter, P0BenchmarkEvidenceAdapterError, P0BenchmarkMeasurement,
};
use cabinet_platform::p0_fixture_materializer::P0FixtureMaterializer;

#[test]
fn local_structured_measurements_map_to_complete_current_evidence_without_stdout_parsing() {
    let evidence = P0BenchmarkEvidenceAdapter::new(P0FixtureMaterializer::current_local())
        .map_measurements(
            KnowledgeCorpusFingerprint::new("corpus:v1:local_10k_seed_7").expect("fingerprint"),
            required_measurements(),
        )
        .expect("structured evidence");

    assert!(evidence.is_current_release_eligible());
    assert_eq!(evidence.scenarios().len(), 12);
}

#[test]
fn p1_mapper_preserves_complete_measurement_protocol_instead_of_accepting_p95_alone() {
    let protocol = KnowledgeSearchMeasurementProtocol::new(
        KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
        KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
        20,
        200,
        100,
    )
    .expect("protocol");
    let evidence = P0BenchmarkEvidenceAdapter::new(P0FixtureMaterializer::current_local())
        .map_measurements(
            KnowledgeCorpusFingerprint::new("corpus:v1:local_10k_seed_7")
                .expect("fingerprint"),
            required_measurements_with_protocol(protocol),
        )
        .expect("structured P1 evidence");

    assert!(evidence.is_current_release_eligible());
    assert_eq!(
        evidence.scenarios()[0].evidence().measurement_protocol(),
        protocol
    );
}

#[test]
fn benchmark_evidence_adapter_rejects_full_scan_missing_and_deferred_measurements() {
    let full_scan = P0BenchmarkEvidenceAdapter::new(P0FixtureMaterializer::current_local())
        .map_measurements(
            KnowledgeCorpusFingerprint::new("corpus:v1:local_10k_seed_7").expect("fingerprint"),
            vec![P0BenchmarkMeasurement::new(
                KnowledgeSearchEvidenceScenario::KoreanQuery,
                KnowledgeSearchQueryPath::FullScan,
                10,
                10,
                local_protocol(),
            )],
        )
        .expect_err("full scan");
    assert_eq!(
        full_scan,
        P0BenchmarkEvidenceAdapterError::UnsupportedQueryPath
    );

    let missing = P0BenchmarkEvidenceAdapter::new(P0FixtureMaterializer::current_local())
        .map_measurements(
            KnowledgeCorpusFingerprint::new("corpus:v1:local_10k_seed_7").expect("fingerprint"),
            vec![P0BenchmarkMeasurement::new(
                KnowledgeSearchEvidenceScenario::KoreanQuery,
                KnowledgeSearchQueryPath::IndexedProjection,
                100,
                500,
                local_protocol(),
            )],
        )
        .expect_err("missing scenario");
    assert_eq!(missing, P0BenchmarkEvidenceAdapterError::IncompleteEvidence);

    let deferred = P0BenchmarkEvidenceAdapter::new(P0FixtureMaterializer::from_specification(
        cabinet_core::performance::KnowledgeCorpusSpecification::shared_100k(),
    ))
    .map_measurements(
        KnowledgeCorpusFingerprint::new("corpus:v1:shared_100k_seed_7").expect("fingerprint"),
        required_measurements(),
    )
    .expect_err("shared remains deferred");
    assert_eq!(deferred, P0BenchmarkEvidenceAdapterError::DeferredFixture);
}

fn required_measurements() -> Vec<P0BenchmarkMeasurement> {
    required_measurements_with_protocol(
        KnowledgeSearchMeasurementProtocol::new(
            KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
            KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
            20,
            200,
            100,
        )
        .expect("default P1 protocol"),
    )
}

fn required_measurements_with_protocol(
    protocol: KnowledgeSearchMeasurementProtocol,
) -> Vec<P0BenchmarkMeasurement> {
    [
        KnowledgeSearchEvidenceScenario::KoreanQuery,
        KnowledgeSearchEvidenceScenario::EnglishQuery,
        KnowledgeSearchEvidenceScenario::ShortQuery,
        KnowledgeSearchEvidenceScenario::MixedDocumentAssetRank,
        KnowledgeSearchEvidenceScenario::PermissionDense,
        KnowledgeSearchEvidenceScenario::AssetPermission,
        KnowledgeSearchEvidenceScenario::ZeroResult,
        KnowledgeSearchEvidenceScenario::IncrementalUpdate,
        KnowledgeSearchEvidenceScenario::CorruptionRecovery,
        KnowledgeSearchEvidenceScenario::FirstPage,
        KnowledgeSearchEvidenceScenario::DeepPage,
        KnowledgeSearchEvidenceScenario::ConcurrentReadWrite,
    ]
    .into_iter()
        .map(|scenario| {
            P0BenchmarkMeasurement::new(
                scenario,
                KnowledgeSearchQueryPath::IndexedProjection,
                100,
                500,
                protocol,
            )
        })
    .collect()
}

fn local_protocol() -> KnowledgeSearchMeasurementProtocol {
    KnowledgeSearchMeasurementProtocol::new(
        KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
        KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
        20,
        200,
        100,
    )
    .expect("local protocol")
}
