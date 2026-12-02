use cabinet_core::public_knowledge_schema::{PublicKnowledgeError, PublicKnowledgeSchema};
use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::asset::{
    AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
    AssetMetadata, AssetPreviewCapability,
};
use cabinet_domain::document::{
    DocumentBody, DocumentBodyPolicy, DocumentId, DocumentPath, DocumentTitle,
};
use cabinet_domain::tool::ToolScope;
use cabinet_domain::user::UserId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::asset_search_index::AssetSearchProjectionWriter;
use cabinet_ports::knowledge_search::{
    KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
    KnowledgeSearchPage, KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchResult,
    KnowledgeSnippet, KnowledgeSourceKind, KnowledgeSourceRevision,
};
use cabinet_ports::search_index::{SearchDocumentRecord, SearchIndex};
use cabinet_server::mcp_knowledge_search::McpKnowledgeSearchTool;
use cabinet_server::v1_knowledge_search::{
    V1KnowledgeSearchError, V1KnowledgeSearchRequest, V1KnowledgeSearchSource,
    V1KnowledgeSearchUsecaseMapper,
};
use std::time::Instant;

#[test]
fn v1_mapper_accepts_only_search_payload_and_returns_opaque_safe_result_fields() {
    let output = V1KnowledgeSearchUsecaseMapper::new()
        .execute(
            trusted_context(),
            V1KnowledgeSearchRequest::new(
                "Cabinet",
                vec![V1KnowledgeSearchSource::Document],
                20,
                None,
            )
            .expect("request"),
            &FakePort::succeeding(),
        )
        .expect("response");

    assert_eq!(output.items().len(), 1);
    assert_eq!(output.items()[0].resource(), "resource:v1:document_42");
    assert_eq!(output.items()[0].title(), "Cabinet Search Contract");
    assert_eq!(
        output.items()[0].source(),
        V1KnowledgeSearchSource::Document
    );
    assert_eq!(output.next_cursor(), Some("search:v1:page_2"));
    assert_eq!(
        output.schema_fields(),
        PublicKnowledgeSchema::v1().search_fields()
    );
    assert_eq!(
        output.page_schema_fields(),
        PublicKnowledgeSchema::v1().search_page_fields()
    );
}

#[test]
fn v1_mapper_rejects_unbounded_request_and_maps_stale_failure_without_transport_types() {
    assert!(V1KnowledgeSearchRequest::new(
        "query",
        vec![V1KnowledgeSearchSource::Document],
        101,
        None,
    )
    .is_err());
    let error = V1KnowledgeSearchUsecaseMapper::new()
        .execute(
            trusted_context(),
            V1KnowledgeSearchRequest::new(
                "query",
                vec![V1KnowledgeSearchSource::Document],
                20,
                None,
            )
            .expect("request"),
            &FakePort::failing(KnowledgeSearchPortError::IndexStale),
        )
        .expect_err("stale");
    assert_eq!(error, V1KnowledgeSearchError::IndexStale);
}

#[test]
fn v1_search_errors_have_shared_public_meanings() {
    assert_eq!(
        V1KnowledgeSearchError::InvalidRequest.public_error(),
        PublicKnowledgeError::InvalidRequest
    );
    assert_eq!(
        V1KnowledgeSearchError::AccessDenied.public_error(),
        PublicKnowledgeError::AccessDenied
    );
    assert_eq!(
        V1KnowledgeSearchError::IndexStale.public_error(),
        PublicKnowledgeError::IndexStale
    );
}

#[test]
fn mcp_tool_uses_trusted_mcp_context_and_the_same_safe_response_contract() {
    let output = McpKnowledgeSearchTool::new()
        .execute(
            mcp_context(),
            McpKnowledgeSearchTool::request(
                "Cabinet",
                vec![V1KnowledgeSearchSource::Document],
                20,
                None,
            )
            .unwrap(),
            &FakePort::succeeding(),
        )
        .unwrap();
    assert_eq!(output.items()[0].resource(), "resource:v1:document_42");
    assert_eq!(
        output.schema_fields(),
        PublicKnowledgeSchema::v1().search_fields()
    );
}

#[test]
fn mcp_selected_fts5_document_context_remains_bounded_and_path_safe() {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    index
        .upsert_document(
            &workspace,
            SearchDocumentRecord::new(
                DocumentId::new("private-document").unwrap(),
                DocumentTitle::new("Public title").unwrap(),
                DocumentPath::new("private/path.md").unwrap(),
                DocumentBody::new(
                    "[검색 결과](private/path.md) needle 문맥",
                    DocumentBodyPolicy::new(1024).unwrap(),
                )
                .unwrap(),
            ),
        )
        .unwrap();

    let output = McpKnowledgeSearchTool::new()
        .execute(
            mcp_context(),
            McpKnowledgeSearchTool::request(
                "검색",
                vec![V1KnowledgeSearchSource::Document],
                10,
                None,
            )
            .unwrap(),
            &index,
        )
        .unwrap();
    let item = &output.items()[0];
    assert!(item.snippet().contains("검색 결과"));
    assert!(!item.snippet().contains("private/path.md"));
    assert!(!item.snippet().contains('['));
    assert!(!item.resource().contains("private-document"));
    assert!(item.snippet().chars().count() <= 240);
}

#[test]
fn mcp_tool_rejects_non_mcp_trusted_context() {
    let error = McpKnowledgeSearchTool::new()
        .execute(
            trusted_context(),
            McpKnowledgeSearchTool::request(
                "Cabinet",
                vec![V1KnowledgeSearchSource::Document],
                20,
                None,
            )
            .unwrap(),
            &FakePort::succeeding(),
        )
        .unwrap_err();
    assert_eq!(error, V1KnowledgeSearchError::AccessDenied);
}

/// Release-only acceptance evidence for the in-process MCP mapper with the selected adapter.
/// No listener is started: the measured boundary is trusted context through safe response mapping.
#[test]
#[ignore = "release-only P1 shared offline MCP latency acceptance evidence"]
fn selected_fts5_mcp_mapper_meets_shared_100k_p95() {
    const DOCUMENT_COUNT: usize = 100_000;
    const ASSET_COUNT: usize = 50_000;
    const WARM_UP_SAMPLES: usize = 20;
    const QUERY_SAMPLES: usize = 200;
    const MUTATION_SAMPLES: usize = 100;
    const SHARED_OFFLINE_P95_LIMIT_MS: u128 = 300;
    const COMMIT_TO_SEARCH_P95_LIMIT_MS: u128 = 1_000;

    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    let records = (0..DOCUMENT_COUNT)
        .map(|ordinal| {
            SearchDocumentRecord::new(
                DocumentId::new(&format!("doc-{ordinal:05}")).unwrap(),
                DocumentTitle::new(&format!("Shared knowledge {ordinal:05}")).unwrap(),
                DocumentPath::new(&format!("shared/{ordinal:05}.md")).unwrap(),
                DocumentBody::new("selected-fts5-mcp-runtime-needle", policy).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    index.upsert_documents(&workspace, &records).unwrap();
    let asset_records = (0..ASSET_COUNT)
        .map(|ordinal| {
            AssetCatalogRecord::new(
                AssetMetadata::new(
                    AssetId::from_sha256_hex(&format!("{:064x}", ordinal + DOCUMENT_COUNT))
                        .unwrap(),
                    AssetFileName::new(&format!(
                        "selected-fts5-mcp-runtime-needle-{ordinal:05}.pdf"
                    ))
                    .unwrap(),
                    AssetMediaType::new("application/pdf").unwrap(),
                    12,
                )
                .unwrap(),
                1,
                AssetPreviewCapability::Pdf,
                AssetExtractionStatus::NotRequested,
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    index
        .upsert_asset_projections(&workspace, &asset_records)
        .unwrap();
    let request = McpKnowledgeSearchTool::request(
        "selected-fts5-mcp-runtime-needle",
        vec![
            V1KnowledgeSearchSource::Document,
            V1KnowledgeSearchSource::AssetMetadata,
        ],
        20,
        None,
    )
    .unwrap();

    for _ in 0..WARM_UP_SAMPLES {
        assert!(McpKnowledgeSearchTool::new()
            .execute(mcp_context(), request.clone(), &index)
            .is_ok());
    }
    let mut samples = Vec::with_capacity(QUERY_SAMPLES);
    for _ in 0..QUERY_SAMPLES {
        let started = Instant::now();
        assert!(McpKnowledgeSearchTool::new()
            .execute(mcp_context(), request.clone(), &index)
            .is_ok());
        samples.push(started.elapsed());
    }
    samples.sort_unstable();
    let p95 = samples[(samples.len() * 95).div_ceil(100) - 1];
    assert!(
        p95.as_millis() <= SHARED_OFFLINE_P95_LIMIT_MS,
        "selected FTS5 MCP mapper p95={}ms exceeds {}ms",
        p95.as_millis(),
        SHARED_OFFLINE_P95_LIMIT_MS
    );
    println!("selected_fts5_mcp_shared_100k_p95_ms={}", p95.as_millis());

    let mutation = SearchDocumentRecord::new(
        DocumentId::new("doc-00000").unwrap(),
        DocumentTitle::new("Shared knowledge 00000").unwrap(),
        DocumentPath::new("shared/00000.md").unwrap(),
        DocumentBody::new("selected-fts5-mcp-runtime-needle", policy).unwrap(),
    );
    let mut mutation_samples = Vec::with_capacity(MUTATION_SAMPLES);
    for _ in 0..MUTATION_SAMPLES {
        let started = Instant::now();
        index.upsert_document(&workspace, mutation.clone()).unwrap();
        assert!(McpKnowledgeSearchTool::new()
            .execute(mcp_context(), request.clone(), &index)
            .is_ok());
        mutation_samples.push(started.elapsed());
    }
    mutation_samples.sort_unstable();
    let commit_to_search_p95 = mutation_samples[(mutation_samples.len() * 95).div_ceil(100) - 1];
    assert!(
        commit_to_search_p95.as_millis() <= COMMIT_TO_SEARCH_P95_LIMIT_MS,
        "selected FTS5 MCP commit-to-search p95={}ms exceeds {}ms",
        commit_to_search_p95.as_millis(),
        COMMIT_TO_SEARCH_P95_LIMIT_MS
    );
    println!(
        "selected_fts5_mcp_shared_100k_commit_to_search_p95_ms={}",
        commit_to_search_p95.as_millis()
    );

    let asset_mutation = asset_records[0].clone();
    let mut asset_mutation_samples = Vec::with_capacity(MUTATION_SAMPLES);
    for _ in 0..MUTATION_SAMPLES {
        let started = Instant::now();
        index
            .upsert_asset_projection(&workspace, asset_mutation.clone())
            .unwrap();
        assert!(McpKnowledgeSearchTool::new()
            .execute(mcp_context(), request.clone(), &index)
            .is_ok());
        asset_mutation_samples.push(started.elapsed());
    }
    asset_mutation_samples.sort_unstable();
    let asset_commit_to_search_p95 =
        asset_mutation_samples[(asset_mutation_samples.len() * 95).div_ceil(100) - 1];
    assert!(
        asset_commit_to_search_p95.as_millis() <= COMMIT_TO_SEARCH_P95_LIMIT_MS,
        "selected FTS5 MCP asset commit-to-search p95={}ms exceeds {}ms",
        asset_commit_to_search_p95.as_millis(),
        COMMIT_TO_SEARCH_P95_LIMIT_MS
    );
    println!(
        "selected_fts5_mcp_shared_100k_asset_commit_to_search_p95_ms={}",
        asset_commit_to_search_p95.as_millis()
    );
}

struct FakePort {
    failure: Option<KnowledgeSearchPortError>,
}

impl FakePort {
    fn succeeding() -> Self {
        Self { failure: None }
    }
    fn failing(failure: KnowledgeSearchPortError) -> Self {
        Self {
            failure: Some(failure),
        }
    }
}

impl KnowledgeSearchPort for FakePort {
    fn search_current(
        &self,
        _context: &TrustedAccessContext,
        _query: cabinet_ports::knowledge_search::KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        if let Some(failure) = self.failure {
            return Err(failure);
        }
        KnowledgeSearchPage::new(
            vec![KnowledgeSearchResult::new(
                KnowledgeResourceHandle::new("resource:v1:document_42").expect("resource"),
                KnowledgePresentationTitle::new("Cabinet Search Contract").expect("title"),
                KnowledgeSnippet::new("Current safe result.").expect("snippet"),
                KnowledgeCitationAnchor::new("citation:v1:anchor_1").expect("citation"),
                KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
                KnowledgeSourceKind::Document,
            )],
            KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
            Some(
                cabinet_ports::knowledge_search::KnowledgeSearchCursor::new("search:v1:page_2")
                    .expect("cursor"),
            ),
        )
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)
    }
}

fn trusted_context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-server").expect("audience"),
        vec![ToolScope::Read, ToolScope::Search],
    )
    .expect("context")
}

fn mcp_context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("actor-1").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        AccessAudience::new("mcp").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap()
}
