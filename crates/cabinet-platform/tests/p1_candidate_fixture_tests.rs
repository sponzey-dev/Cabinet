use cabinet_core::performance::{
    FixturePermissionVisibility, KnowledgeCorpusSpecification, KnowledgeSearchEvidenceScenario,
};
use cabinet_platform::p1_candidate_fixture::{
    CandidateFixtureSourceKind, P1CandidateCorpusMaterializer,
};

#[test]
fn candidate_fixture_materializes_deterministic_bounded_document_asset_and_visibility_records() {
    let materializer = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());

    let document = materializer.document_at(0).expect("document");
    assert_eq!(document.ordinal(), 0);
    assert_eq!(document.source_kind(), CandidateFixtureSourceKind::Document);
    assert_eq!(document.visibility(), FixturePermissionVisibility::Filtered);
    assert!(document.title().contains("검색"));
    assert_eq!(document.tags(), &["search/performance"]);
    assert!(!document.body().is_empty());

    let asset = materializer.asset_at(0).expect("asset");
    assert_eq!(asset.ordinal(), 0);
    assert_eq!(asset.source_kind(), CandidateFixtureSourceKind::AssetMetadata);
    assert_eq!(asset.visibility(), FixturePermissionVisibility::Filtered);
    assert!(asset.title().ends_with(".pdf"));
    assert!(asset.tags().is_empty());
    assert_eq!(asset.media_type(), Some("application/pdf"));

    assert_eq!(document, materializer.document_at(0).expect("repeat document"));
    assert!(materializer.asset_at(5_000).is_none());
}

#[test]
fn candidate_fixture_catalog_covers_p1_relevance_permission_and_pagination_scenarios() {
    let materializer = P1CandidateCorpusMaterializer::new(KnowledgeCorpusSpecification::local_10k());
    let scenarios = materializer.scenarios();

    assert!(scenarios.iter().any(|scenario| {
        scenario.kind() == KnowledgeSearchEvidenceScenario::MixedDocumentAssetRank
            && scenario.expected_source_kinds()
                == &[CandidateFixtureSourceKind::Document, CandidateFixtureSourceKind::AssetMetadata]
    }));
    assert!(scenarios.iter().any(|scenario| {
        scenario.kind() == KnowledgeSearchEvidenceScenario::AssetPermission
            && scenario.requires_permission_filter()
    }));
    assert!(scenarios.iter().any(|scenario| {
        scenario.kind() == KnowledgeSearchEvidenceScenario::DeepPage
            && scenario.requires_deep_page()
    }));
    assert!(scenarios.iter().any(|scenario| {
        scenario.kind() == KnowledgeSearchEvidenceScenario::ConcurrentReadWrite
            && scenario.requires_concurrent_read_write()
    }));
}
