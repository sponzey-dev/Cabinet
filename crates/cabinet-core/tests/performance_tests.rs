use cabinet_core::performance::{
    FixturePermissionVisibility, KnowledgeCorpusFingerprint, KnowledgeCorpusLanguage,
    KnowledgeCorpusSpecification, KnowledgeCorpusSpecificationError, KnowledgeEvidenceOrigin,
    KnowledgeFixtureDescriptorError, KnowledgeSearchConsumerBoundary, KnowledgeSearchEvidence,
    KnowledgeSearchEvidenceError, KnowledgeSearchEvidenceScenario, KnowledgeSearchEvidenceSet,
    KnowledgeSearchEvidenceSetError, KnowledgeSearchFixture, KnowledgeSearchMeasurementEnvironment,
    KnowledgeSearchMeasurementProtocol, KnowledgeSearchMeasurementProtocolError,
    KnowledgeSearchQueryPath, KnowledgeSearchScenarioEvidence, MeasurementEnvironment,
    PerformanceFixtureProfile, PerformanceReport, PerformanceSample, PerformanceTarget,
};

#[test]
fn p0_fixture_descriptors_are_deterministic_content_safe_and_bounded() {
    let specification = KnowledgeCorpusSpecification::local_10k();
    let korean = specification.descriptor_at(0).expect("first descriptor");
    let english = specification
        .descriptor_at(4_000)
        .expect("english descriptor");
    let mixed = specification
        .descriptor_at(8_000)
        .expect("mixed descriptor");

    assert_eq!(korean.ordinal(), 0);
    assert_eq!(korean.language(), KnowledgeCorpusLanguage::Korean);
    assert_eq!(english.language(), KnowledgeCorpusLanguage::English);
    assert_eq!(mixed.language(), KnowledgeCorpusLanguage::Mixed);
    assert_eq!(
        korean.permission_visibility(),
        FixturePermissionVisibility::Filtered
    );
    assert_eq!(
        specification
            .descriptor_at(2_500)
            .expect("visible descriptor"),
        specification
            .descriptor_at(2_500)
            .expect("repeat descriptor")
    );
    assert!(korean.assigned_link_count() <= 8);
    assert!(korean.has_assigned_asset());
    assert_eq!(
        specification
            .descriptor_at(10_000)
            .expect_err("out of range ordinal"),
        KnowledgeFixtureDescriptorError::OrdinalOutOfRange
    );
}

#[test]
fn p0_corpus_specifications_fix_deterministic_language_permission_and_relation_composition() {
    let local = KnowledgeCorpusSpecification::local_10k();
    let shared = KnowledgeCorpusSpecification::shared_100k();

    assert_eq!(local.fixture(), KnowledgeSearchFixture::local_10k());
    assert_eq!(local.document_count(), 10_000);
    assert_eq!(local.korean_document_count(), 4_000);
    assert_eq!(local.english_document_count(), 4_000);
    assert_eq!(local.mixed_document_count(), 2_000);
    assert_eq!(local.permission_filtered_document_count(), 2_500);
    assert_eq!(local.link_count(), 75_000);
    assert_eq!(local.asset_count(), 5_000);
    assert_ne!(local.seed(), 0);
    assert!(local.is_current_release_scope());

    assert_eq!(shared.document_count(), 100_000);
    assert_eq!(shared.permission_filtered_document_count(), 50_000);
    assert!(!shared.is_current_release_scope());
}

#[test]
fn p0_corpus_specification_rejects_invalid_seed_language_permission_and_density() {
    assert_eq!(
        KnowledgeCorpusSpecification::new(
            KnowledgeSearchFixture::local_10k(),
            0,
            4_000,
            4_000,
            2_000,
            2_500,
            75_000,
            5_000,
        )
        .expect_err("zero seed"),
        KnowledgeCorpusSpecificationError::ZeroSeed
    );
    assert_eq!(
        KnowledgeCorpusSpecification::new(
            KnowledgeSearchFixture::local_10k(),
            7,
            4_000,
            4_000,
            1_999,
            2_500,
            75_000,
            5_000,
        )
        .expect_err("language total mismatch"),
        KnowledgeCorpusSpecificationError::LanguageDistributionMismatch
    );
    assert_eq!(
        KnowledgeCorpusSpecification::new(
            KnowledgeSearchFixture::local_10k(),
            7,
            4_000,
            4_000,
            2_000,
            0,
            75_000,
            5_000,
        )
        .expect_err("no permission density"),
        KnowledgeCorpusSpecificationError::InvalidPermissionDensity
    );
}

#[test]
fn p0_knowledge_evidence_fixes_local_and_shared_slos_without_release_scope_expansion() {
    let local = KnowledgeSearchFixture::local_10k();
    let shared = KnowledgeSearchFixture::shared_100k();

    assert_eq!(local.document_count(), 10_000);
    assert_eq!(local.search_p95_budget_ms(), 150);
    assert_eq!(shared.document_count(), 100_000);
    assert_eq!(shared.search_p95_budget_ms(), 300);
    assert_eq!(local.commit_to_search_p95_budget_ms(), 1_000);
    assert!(!shared.is_current_release_scope());
}

#[test]
fn p0_knowledge_evidence_fails_closed_for_full_scans_slo_misses_and_non_measured_results() {
    assert_eq!(
        KnowledgeSearchEvidence::new(
            KnowledgeSearchFixture::local_10k(),
            KnowledgeEvidenceOrigin::Measured,
            KnowledgeSearchQueryPath::FullScan,
            10,
            10,
            local_protocol(),
        )
        .expect_err("full scan is never valid P0 evidence"),
        KnowledgeSearchEvidenceError::FullScanQueryPath
    );

    let over_budget = KnowledgeSearchEvidence::new(
        KnowledgeSearchFixture::local_10k(),
        KnowledgeEvidenceOrigin::Measured,
        KnowledgeSearchQueryPath::IndexedProjection,
        151,
        1_001,
        local_protocol(),
    )
    .expect("measured evidence");
    assert!(!over_budget.meets_slo());
    assert!(!over_budget.is_current_release_eligible());

    let simulated_shared = KnowledgeSearchEvidence::new(
        KnowledgeSearchFixture::shared_100k(),
        KnowledgeEvidenceOrigin::Simulated,
        KnowledgeSearchQueryPath::IndexedProjection,
        200,
        900,
        shared_protocol(),
    )
    .expect("contract evidence");
    assert!(simulated_shared.meets_slo());
    assert!(!simulated_shared.is_current_release_eligible());
}

#[test]
fn p1_evidence_requires_reproducible_measurement_protocol_and_fixture_boundary() {
    let environment = KnowledgeSearchMeasurementEnvironment::macos_arm64_release();
    assert_eq!(
        KnowledgeSearchMeasurementProtocol::new(
            KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
            environment,
            19,
            200,
            100,
        )
        .expect_err("warm-up must be recorded at the P1 minimum"),
        KnowledgeSearchMeasurementProtocolError::InsufficientWarmUpSamples
    );
    assert_eq!(
        KnowledgeSearchMeasurementProtocol::new(
            KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
            environment,
            20,
            199,
            100,
        )
        .expect_err("query sample count must be recorded at the P1 minimum"),
        KnowledgeSearchMeasurementProtocolError::InsufficientQuerySamples
    );
    assert_eq!(
        KnowledgeSearchMeasurementProtocol::new(
            KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
            environment,
            20,
            200,
            99,
        )
        .expect_err("mutation sample count must be recorded at the P1 minimum"),
        KnowledgeSearchMeasurementProtocolError::InsufficientMutationSamples
    );

    let local_protocol = KnowledgeSearchMeasurementProtocol::new(
        KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
        environment,
        20,
        200,
        100,
    )
    .expect("complete local protocol");
    assert!(KnowledgeSearchEvidence::new(
        KnowledgeSearchFixture::local_10k(),
        KnowledgeEvidenceOrigin::Measured,
        KnowledgeSearchQueryPath::IndexedProjection,
        100,
        500,
        local_protocol,
    )
    .is_ok());

    assert_eq!(
        KnowledgeSearchEvidence::new(
            KnowledgeSearchFixture::shared_100k(),
            KnowledgeEvidenceOrigin::Measured,
            KnowledgeSearchQueryPath::IndexedProjection,
            100,
            500,
            local_protocol,
        )
        .expect_err("shared evidence must identify the shared mapper boundary"),
        KnowledgeSearchEvidenceError::UnexpectedConsumerBoundary
    );
}

#[test]
fn p0_evidence_set_requires_every_required_scenario_and_a_matching_corpus_fingerprint() {
    let fingerprint =
        KnowledgeCorpusFingerprint::new("corpus:v1:local_10k_seed_7").expect("opaque fingerprint");
    assert_eq!(
        KnowledgeSearchEvidenceSet::new(
            KnowledgeSearchFixture::local_10k(),
            fingerprint.clone(),
            vec![scenario_evidence(
                KnowledgeSearchEvidenceScenario::KoreanQuery
            )],
        )
        .expect_err("missing scenarios"),
        KnowledgeSearchEvidenceSetError::MissingScenario(
            KnowledgeSearchEvidenceScenario::EnglishQuery
        )
    );

    let evidence = KnowledgeSearchEvidenceSet::new(
        KnowledgeSearchFixture::local_10k(),
        fingerprint,
        required_scenarios()
            .into_iter()
            .map(scenario_evidence)
            .collect(),
    )
    .expect("complete evidence");
    assert_eq!(
        evidence
            .validate_corpus_fingerprint(
                &KnowledgeCorpusFingerprint::new("corpus:v1:other_seed").expect("fingerprint")
            )
            .expect_err("wrong corpus"),
        KnowledgeSearchEvidenceSetError::FingerprintMismatch
    );
}

#[test]
fn p0_evidence_set_never_certifies_simulated_or_shared_scenarios_for_current_release() {
    let simulated = KnowledgeSearchEvidence::new(
        KnowledgeSearchFixture::local_10k(),
        KnowledgeEvidenceOrigin::Simulated,
        KnowledgeSearchQueryPath::IndexedProjection,
        100,
        500,
        local_protocol(),
    )
    .expect("simulated evidence");
    let evidence = KnowledgeSearchEvidenceSet::new(
        KnowledgeSearchFixture::local_10k(),
        KnowledgeCorpusFingerprint::new("corpus:v1:local_10k_seed_7").expect("fingerprint"),
        required_scenarios()
            .into_iter()
            .map(|scenario| KnowledgeSearchScenarioEvidence::new(scenario, simulated))
            .collect(),
    )
    .expect("complete evidence");

    assert!(!evidence.is_current_release_eligible());
}

fn required_scenarios() -> [KnowledgeSearchEvidenceScenario; 12] {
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
}

fn scenario_evidence(scenario: KnowledgeSearchEvidenceScenario) -> KnowledgeSearchScenarioEvidence {
    KnowledgeSearchScenarioEvidence::new(
        scenario,
        KnowledgeSearchEvidence::new(
            KnowledgeSearchFixture::local_10k(),
            KnowledgeEvidenceOrigin::Measured,
            KnowledgeSearchQueryPath::IndexedProjection,
            100,
            500,
            local_protocol(),
        )
        .expect("evidence"),
    )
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

fn shared_protocol() -> KnowledgeSearchMeasurementProtocol {
    KnowledgeSearchMeasurementProtocol::new(
        KnowledgeSearchConsumerBoundary::SharedOfflineMapperToSafeResponse,
        KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
        20,
        200,
        100,
    )
    .expect("shared protocol")
}

#[test]
fn fixture_profiles_are_deterministic_and_record_scale() {
    let small = PerformanceFixtureProfile::small();
    let medium = PerformanceFixtureProfile::medium();
    let large = PerformanceFixtureProfile::large();

    assert_eq!(small.name(), "small");
    assert_eq!(small.document_count(), 50);
    assert_eq!(small.average_body_bytes(), 2_048);
    assert_eq!(small.link_count(), 150);
    assert_eq!(small.asset_count(), 25);

    assert!(small.document_count() < medium.document_count());
    assert!(medium.document_count() < large.document_count());
}

#[test]
fn report_calculates_p95_by_target_and_checks_300ms_goal() {
    let report = PerformanceReport::new(
        PerformanceFixtureProfile::small(),
        MeasurementEnvironment::new("local-test", "deterministic"),
        vec![
            PerformanceSample::new(PerformanceTarget::CurrentDocumentLookup, 10),
            PerformanceSample::new(PerformanceTarget::CurrentDocumentLookup, 30),
            PerformanceSample::new(PerformanceTarget::CurrentDocumentLookup, 70),
            PerformanceSample::new(PerformanceTarget::CurrentDocumentLookup, 120),
            PerformanceSample::new(PerformanceTarget::CurrentDocumentLookup, 280),
            PerformanceSample::new(PerformanceTarget::SearchLookup, 301),
        ],
    );

    assert_eq!(
        report.p95_ms(PerformanceTarget::CurrentDocumentLookup),
        Some(280)
    );
    assert!(report.passes_ms_goal(PerformanceTarget::CurrentDocumentLookup, 300));
    assert!(!report.passes_ms_goal(PerformanceTarget::SearchLookup, 300));
    assert_eq!(report.environment().name(), "local-test");
}

#[test]
fn report_keeps_standard_diff_and_restore_preview_latency_targets_separate() {
    let report = PerformanceReport::new(
        PerformanceFixtureProfile::medium(),
        MeasurementEnvironment::new("local-standard-markdown", "fixed warm-up and sample protocol"),
        vec![
            PerformanceSample::new(PerformanceTarget::CurrentToVersionDiff, 210),
            PerformanceSample::new(PerformanceTarget::VersionToVersionDiff, 220),
            PerformanceSample::new(PerformanceTarget::RestorePreview, 230),
        ],
    );

    for target in [
        PerformanceTarget::CurrentToVersionDiff,
        PerformanceTarget::VersionToVersionDiff,
        PerformanceTarget::RestorePreview,
    ] {
        assert!(report.passes_ms_goal(target, 300));
    }
}

#[test]
fn report_tracks_inbox_page_lookup_against_the_local_300ms_goal() {
    let report = PerformanceReport::new(
        PerformanceFixtureProfile::large(),
        MeasurementEnvironment::new("local-inbox-10k", "durable index-backed Inbox page"),
        vec![
            PerformanceSample::new(PerformanceTarget::InboxPageLookup, 20),
            PerformanceSample::new(PerformanceTarget::InboxPageLookup, 35),
            PerformanceSample::new(PerformanceTarget::InboxPageLookup, 90),
            PerformanceSample::new(PerformanceTarget::InboxPageLookup, 120),
            PerformanceSample::new(PerformanceTarget::InboxPageLookup, 299),
        ],
    );

    assert_eq!(report.p95_ms(PerformanceTarget::InboxPageLookup), Some(299));
    assert!(report.passes_ms_goal(PerformanceTarget::InboxPageLookup, 300));
}

#[test]
fn report_tracks_durable_capture_success_against_the_local_300ms_goal() {
    let report = PerformanceReport::new(
        PerformanceFixtureProfile::small(),
        MeasurementEnvironment::new(
            "local-quick-capture",
            "canonical commit, metadata, handoff and readback",
        ),
        vec![
            PerformanceSample::new(PerformanceTarget::CaptureDurableSuccess, 30),
            PerformanceSample::new(PerformanceTarget::CaptureDurableSuccess, 45),
            PerformanceSample::new(PerformanceTarget::CaptureDurableSuccess, 110),
            PerformanceSample::new(PerformanceTarget::CaptureDurableSuccess, 160),
            PerformanceSample::new(PerformanceTarget::CaptureDurableSuccess, 298),
        ],
    );

    assert_eq!(
        report.p95_ms(PerformanceTarget::CaptureDurableSuccess),
        Some(298)
    );
    assert!(report.passes_ms_goal(PerformanceTarget::CaptureDurableSuccess, 300));
}

#[test]
fn permission_aware_query_targets_have_300ms_p95_fixture() {
    let report = PerformanceReport::new(
        PerformanceFixtureProfile::medium(),
        MeasurementEnvironment::new(
            "permission-aware-local-fixture",
            "current, search, and asset lookup use index or projection paths",
        ),
        vec![
            PerformanceSample::new(PerformanceTarget::PermissionAwareCurrentDocumentLookup, 42),
            PerformanceSample::new(PerformanceTarget::PermissionAwareCurrentDocumentLookup, 57),
            PerformanceSample::new(PerformanceTarget::PermissionAwareCurrentDocumentLookup, 61),
            PerformanceSample::new(PerformanceTarget::PermissionAwareCurrentDocumentLookup, 74),
            PerformanceSample::new(PerformanceTarget::PermissionAwareCurrentDocumentLookup, 81),
            PerformanceSample::new(PerformanceTarget::PermissionAwareSearchLookup, 108),
            PerformanceSample::new(PerformanceTarget::PermissionAwareSearchLookup, 132),
            PerformanceSample::new(PerformanceTarget::PermissionAwareSearchLookup, 174),
            PerformanceSample::new(PerformanceTarget::PermissionAwareSearchLookup, 205),
            PerformanceSample::new(PerformanceTarget::PermissionAwareSearchLookup, 246),
            PerformanceSample::new(PerformanceTarget::PermissionAwareAssetMetadataLookup, 34),
            PerformanceSample::new(PerformanceTarget::PermissionAwareAssetMetadataLookup, 48),
            PerformanceSample::new(PerformanceTarget::PermissionAwareAssetMetadataLookup, 63),
            PerformanceSample::new(PerformanceTarget::PermissionAwareAssetMetadataLookup, 71),
            PerformanceSample::new(PerformanceTarget::PermissionAwareAssetMetadataLookup, 85),
            PerformanceSample::new(PerformanceTarget::PermissionAwareAssetContentLookup, 88),
            PerformanceSample::new(PerformanceTarget::PermissionAwareAssetContentLookup, 114),
            PerformanceSample::new(PerformanceTarget::PermissionAwareAssetContentLookup, 149),
            PerformanceSample::new(PerformanceTarget::PermissionAwareAssetContentLookup, 201),
            PerformanceSample::new(PerformanceTarget::PermissionAwareAssetContentLookup, 278),
        ],
    );

    assert_eq!(report.fixture().document_count(), 1_000);
    assert_eq!(report.fixture().asset_count(), 500);
    assert!(report.passes_ms_goal(PerformanceTarget::PermissionAwareCurrentDocumentLookup, 300));
    assert!(report.passes_ms_goal(PerformanceTarget::PermissionAwareSearchLookup, 300));
    assert!(report.passes_ms_goal(PerformanceTarget::PermissionAwareAssetMetadataLookup, 300));
    assert!(report.passes_ms_goal(PerformanceTarget::PermissionAwareAssetContentLookup, 300));
}
