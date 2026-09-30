#![cfg(feature = "p1-candidates")]

use cabinet_core::performance::{KnowledgeCorpusSpecification, KnowledgeSearchEvidenceScenario};
use cabinet_platform::p1_candidate_fixture::{
    CandidateFixtureSourceKind, P1CandidateCorpusMaterializer,
};
use cabinet_platform::p1_candidate_runner::{P1CandidateEngine, P1CandidateRunner};
use std::collections::BTreeSet;

#[test]
fn fts5_runs_the_fixture_without_returning_filtered_assets() {
    assert_asset_permission_result(P1CandidateEngine::Fts5);
}

#[test]
fn tantivy_runs_the_fixture_without_returning_filtered_assets() {
    assert_asset_permission_result(P1CandidateEngine::Tantivy);
}

fn assert_asset_permission_result(engine: P1CandidateEngine) {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());
    let result = P1CandidateRunner::new(engine)
        .run(&fixture, KnowledgeSearchEvidenceScenario::AssetPermission)
        .expect("candidate run");

    assert_eq!(result.engine(), engine);
    assert_eq!(
        result.scenario(),
        KnowledgeSearchEvidenceScenario::AssetPermission
    );
    assert_eq!(
        result.source_kinds(),
        &[CandidateFixtureSourceKind::AssetMetadata]
    );
    assert_eq!(result.visible_result_count(), 2_500);
    assert_eq!(result.resource_metrics().indexed_record_count(), 15_000);
    assert!(result.resource_metrics().index_bytes() > 0);
    assert!(result.resource_metrics().rebuild_completed());
    assert!(!result.contains_raw_content_or_locator());
}

#[test]
fn candidate_runner_returns_no_public_result_for_the_gold_zero_result_query() {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());
    let result = P1CandidateRunner::new(P1CandidateEngine::Fts5)
        .run(&fixture, KnowledgeSearchEvidenceScenario::ZeroResult)
        .expect("zero result candidate run");

    assert_eq!(result.visible_result_count(), 0);
    assert!(result.source_kinds().is_empty());
}

#[test]
fn both_candidates_expose_the_same_bounded_canonical_first_page_for_mixed_results() {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());
    let fts5 = P1CandidateRunner::new(P1CandidateEngine::Fts5)
        .run(
            &fixture,
            KnowledgeSearchEvidenceScenario::MixedDocumentAssetRank,
        )
        .expect("fts5 candidate run");
    let tantivy = P1CandidateRunner::new(P1CandidateEngine::Tantivy)
        .run(
            &fixture,
            KnowledgeSearchEvidenceScenario::MixedDocumentAssetRank,
        )
        .expect("tantivy candidate run");

    assert_eq!(
        fts5.first_page_source_kinds(),
        tantivy.first_page_source_kinds()
    );
    assert_eq!(
        fts5.first_page_source_kinds(),
        vec![CandidateFixtureSourceKind::AssetMetadata; 20]
    );
}

#[test]
fn both_candidates_expose_the_same_non_overlapping_canonical_deep_page() {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());
    let fts5 = P1CandidateRunner::new(P1CandidateEngine::Fts5)
        .run(&fixture, KnowledgeSearchEvidenceScenario::DeepPage)
        .expect("fts5 candidate run");
    let tantivy = P1CandidateRunner::new(P1CandidateEngine::Tantivy)
        .run(&fixture, KnowledgeSearchEvidenceScenario::DeepPage)
        .expect("tantivy candidate run");

    assert_eq!(
        fts5.deep_page_source_kinds(),
        tantivy.deep_page_source_kinds()
    );
    assert_eq!(fts5.deep_page_source_kinds().len(), 20);
    assert_ne!(fts5.first_page_fingerprint(), fts5.deep_page_fingerprint());
    assert_eq!(
        fts5.deep_page_fingerprint(),
        tantivy.deep_page_fingerprint()
    );
}

#[test]
fn both_candidates_satisfy_every_synthetic_gold_source_kind_outcome() {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());
    for scenario in fixture.scenarios() {
        let fts5 = P1CandidateRunner::new(P1CandidateEngine::Fts5)
            .run(&fixture, scenario.kind())
            .expect("fts5 candidate run");
        let tantivy = P1CandidateRunner::new(P1CandidateEngine::Tantivy)
            .run(&fixture, scenario.kind())
            .expect("tantivy candidate run");
        let expected = scenario
            .expected_source_kinds()
            .iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();

        assert_eq!(fts5.source_kinds(), expected, "fts5 {:?}", scenario.kind());
        assert_eq!(
            tantivy.source_kinds(),
            expected,
            "tantivy {:?}",
            scenario.kind()
        );
        assert_eq!(fts5.source_kinds(), tantivy.source_kinds());
    }
}

#[test]
fn fts5_runs_the_shared_100k_fixture_with_typed_resource_metrics() {
    assert_shared_100k_result(P1CandidateEngine::Fts5);
}

#[test]
fn tantivy_runs_the_shared_100k_fixture_with_typed_resource_metrics() {
    assert_shared_100k_result(P1CandidateEngine::Tantivy);
}

fn assert_shared_100k_result(engine: P1CandidateEngine) {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::shared_100k());
    let result = P1CandidateRunner::new(engine)
        .run(&fixture, KnowledgeSearchEvidenceScenario::EnglishQuery)
        .expect("shared candidate run");

    assert_eq!(result.engine(), engine);
    assert_eq!(
        result.source_kinds(),
        &[CandidateFixtureSourceKind::Document]
    );
    assert!(result.visible_result_count() > 0);
    assert_eq!(result.resource_metrics().indexed_record_count(), 150_000);
    assert!(result.resource_metrics().index_bytes() > 0);
}

#[test]
fn both_candidates_verify_incremental_delete_and_reinsert_readback() {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());
    for engine in [P1CandidateEngine::Fts5, P1CandidateEngine::Tantivy] {
        let result = P1CandidateRunner::new(engine)
            .run(&fixture, KnowledgeSearchEvidenceScenario::IncrementalUpdate)
            .unwrap_or_else(|error| panic!("incremental candidate run {engine:?}: {error:?}"));

        assert!(result.incremental_lifecycle_verified(), "{engine:?}");
    }
}

#[test]
fn both_candidates_detect_a_missing_index_marker_and_rebuild() {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());
    for engine in [P1CandidateEngine::Fts5, P1CandidateEngine::Tantivy] {
        let result = P1CandidateRunner::new(engine)
            .run(
                &fixture,
                KnowledgeSearchEvidenceScenario::CorruptionRecovery,
            )
            .unwrap_or_else(|error| panic!("corruption candidate run {engine:?}: {error:?}"));

        assert!(result.corruption_recovery_verified(), "{engine:?}");
    }
}

#[test]
fn both_candidates_complete_a_reader_writer_lifecycle() {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());
    for engine in [P1CandidateEngine::Fts5, P1CandidateEngine::Tantivy] {
        let result = P1CandidateRunner::new(engine)
            .run(
                &fixture,
                KnowledgeSearchEvidenceScenario::ConcurrentReadWrite,
            )
            .unwrap_or_else(|error| panic!("concurrent candidate run {engine:?}: {error:?}"));

        assert!(result.concurrent_lifecycle_verified(), "{engine:?}");
    }
}

#[test]
fn both_candidates_cover_every_shared_100k_gold_outcome_from_one_index_build() {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::shared_100k());
    for engine in [P1CandidateEngine::Fts5, P1CandidateEngine::Tantivy] {
        let outcomes = P1CandidateRunner::new(engine)
            .run_gold_source_kind_outcomes(&fixture)
            .expect("shared gold candidate run");

        assert_eq!(outcomes.len(), fixture.scenarios().len());
        for outcome in outcomes {
            let scenario = fixture
                .scenarios()
                .iter()
                .copied()
                .find(|scenario| scenario.kind() == outcome.scenario())
                .expect("scenario catalog entry");
            let expected = fixture
                .expected_source_kinds(scenario)
                .iter()
                .copied()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();

            assert_eq!(
                outcome.source_kinds(),
                expected,
                "{engine:?} {:?}",
                outcome.scenario()
            );
        }
    }
}

#[test]
fn both_candidates_measure_query_p95_after_the_required_warm_up_without_rebuilding_per_sample() {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());
    let protocol = cabinet_core::performance::KnowledgeSearchMeasurementProtocol::new(
        cabinet_core::performance::KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
        cabinet_core::performance::KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
        20,
        200,
        100,
    )
    .expect("protocol");
    for engine in [P1CandidateEngine::Fts5, P1CandidateEngine::Tantivy] {
        let measurement = P1CandidateRunner::new(engine)
            .measure_query_p95(
                &fixture,
                KnowledgeSearchEvidenceScenario::EnglishQuery,
                protocol,
            )
            .expect("query p95");

        assert_eq!(measurement.engine(), engine);
        assert_eq!(measurement.warm_up_samples(), 20);
        assert_eq!(measurement.query_samples(), 200);
        assert!(measurement.query_p95().as_nanos() > 0);
    }
}

#[test]
fn both_candidates_measure_mutation_p95_with_commit_to_search_readback() {
    let fixture = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());
    let protocol = cabinet_core::performance::KnowledgeSearchMeasurementProtocol::new(
        cabinet_core::performance::KnowledgeSearchConsumerBoundary::LocalUiActionToRenderModel,
        cabinet_core::performance::KnowledgeSearchMeasurementEnvironment::macos_arm64_release(),
        20,
        200,
        100,
    )
    .expect("protocol");
    for engine in [P1CandidateEngine::Fts5, P1CandidateEngine::Tantivy] {
        let measurement = P1CandidateRunner::new(engine)
            .measure_mutation_p95(
                &fixture,
                KnowledgeSearchEvidenceScenario::IncrementalUpdate,
                protocol,
            )
            .expect("mutation p95");

        assert_eq!(measurement.engine(), engine);
        assert_eq!(measurement.mutation_samples(), 100);
        assert!(measurement.commit_to_search_p95().as_nanos() > 0);
    }
}
