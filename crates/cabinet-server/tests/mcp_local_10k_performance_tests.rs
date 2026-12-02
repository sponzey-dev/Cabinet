use std::{
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use cabinet_adapters::{
    durable_asset_metadata_catalog::DurableAssetMetadataCatalog,
    durable_knowledge_access_audit::DurableKnowledgeAccessAudit,
    durable_local_link_index::DurableLocalLinkIndex,
    durable_recent_changes_projection::DurableRecentChangesProjection,
    in_memory_knowledge_access_rate_limit::{
        InMemoryKnowledgeAccessRateLimit, KnowledgeAccessRateLimitClock,
        KnowledgeAccessRateLimitPolicy,
    },
    local_document_repository::LocalDocumentRepository,
};
use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    asset::{
        AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
        AssetMetadata, AssetPreviewCapability,
    },
    document::{
        DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
    },
    link::{Backlink, SourceRange},
    projection_work::{ProjectionChangeKind, ProjectionKind, ProjectionWorkIdentity},
    tool::ToolScope,
    user::UserId,
    version::{CurrentDocumentSnapshot, VersionId},
    workspace::WorkspaceId,
};
use cabinet_platform::{
    fts5_search_index::Fts5SearchIndex, personal_local_knowledge_ports::PersonalLocalKnowledgePorts,
};
use cabinet_ports::{
    asset_metadata_catalog::AssetMetadataCatalog,
    document_repository::{CurrentDocumentRecord, DocumentRepository},
    knowledge_recent_changes_projection::KnowledgeRecentChangesProjectionPort,
    link_index::{LinkIndex, LinkProjectionRecord},
    search_index::SearchDocumentRecord,
};
use cabinet_server::{
    mcp_knowledge_access_guard::McpKnowledgeAccessGuard,
    mcp_knowledge_session::McpKnowledgeSession, mcp_knowledge_tool_executor::McpKnowledgePorts,
};

const DOCUMENT_COUNT: usize = 10_000;
const WARM_UP_SAMPLES: usize = 20;
const SAMPLES: usize = 200;
const P95_BUDGET_MS: u128 = 300;

#[test]
#[ignore = "release-only local-10k MCP current read/query latency acceptance evidence"]
fn local_10k_current_mcp_read_query_paths_meet_the_300ms_p95_goal() {
    let root = TempRoot::new();
    let fixture = seed(root.path());
    let ports = PersonalLocalKnowledgePorts::open(root.path(), body_policy()).unwrap();

    // The production guard remains measured.  The larger benchmark bucket avoids intentionally
    // rate-limiting the required 20 warm-up plus 200 sample requests per operation.
    let rate_limit = InMemoryKnowledgeAccessRateLimit::new(
        KnowledgeAccessRateLimitPolicy::new(((WARM_UP_SAMPLES + SAMPLES) * 2 + 1) as u16, 60, 8)
            .unwrap(),
        FixedRateLimitClock,
    );
    let mut audit = DurableKnowledgeAccessAudit::new(root.path().to_path_buf());
    let guard = McpKnowledgeAccessGuard::new(&rate_limit, &mut audit).unwrap();
    let mut session = McpKnowledgeSession::with_access_guard(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports).with_asset_metadata(&ports),
        guard,
    );
    initialize(&mut session);

    for request in fixture.requests() {
        let p95 = measure_p95(&mut session, &request);
        println!(
            "mcp_local_10k_p95_ms operation={} p95={p95}",
            request.operation
        );
        assert!(
            p95 <= P95_BUDGET_MS,
            "{} p95={p95}ms exceeds {P95_BUDGET_MS}ms",
            request.operation
        );
    }
}

fn measure_p95(session: &mut McpKnowledgeSession<'_>, request: &McpRequest) -> u128 {
    for _ in 0..WARM_UP_SAMPLES {
        assert_success(session, request);
    }

    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let started = Instant::now();
        assert_success(session, request);
        samples.push(started.elapsed().as_millis());
    }
    samples.sort_unstable();
    samples[(SAMPLES * 95).div_ceil(100) - 1]
}

fn assert_success(session: &mut McpKnowledgeSession<'_>, request: &McpRequest) {
    let response = session
        .handle_transport_bytes(request.json.as_bytes())
        .expect("response-required MCP request");
    assert!(
        response.get("result").is_some(),
        "{} must not be rate-limited or fail",
        request.operation
    );
}

struct Fixture {
    document_uri: String,
    asset_uri: String,
}

impl Fixture {
    fn requests(&self) -> [McpRequest; 6] {
        [
            McpRequest::new(
                "search_knowledge",
                r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"cabinet.search_knowledge","arguments":{"text":"benchmark","sources":["document"]}}}"#,
            ),
            McpRequest::new(
                "read_document",
                format!(
                    r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"cabinet.read_document","arguments":{{"uri":"{}"}}}}}}"#,
                    self.document_uri
                ),
            ),
            McpRequest::new(
                "read_document_resource",
                format!(
                    r#"{{"jsonrpc":"2.0","id":3,"method":"resources/read","params":{{"uri":"{}"}}}}"#,
                    self.document_uri
                ),
            ),
            McpRequest::new(
                "read_asset_resource",
                format!(
                    r#"{{"jsonrpc":"2.0","id":4,"method":"resources/read","params":{{"uri":"{}"}}}}"#,
                    self.asset_uri
                ),
            ),
            McpRequest::new(
                "list_related",
                format!(
                    r#"{{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{{"name":"cabinet.list_related","arguments":{{"uri":"{}","limit":20}}}}}}"#,
                    self.document_uri
                ),
            ),
            McpRequest::new(
                "get_recent_changes",
                r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"cabinet.get_recent_changes","arguments":{"limit":20}}}"#,
            ),
        ]
    }
}

struct McpRequest {
    operation: &'static str,
    json: String,
}

impl McpRequest {
    fn new(operation: &'static str, json: impl Into<String>) -> Self {
        Self {
            operation,
            json: json.into(),
        }
    }
}

fn seed(root: &Path) -> Fixture {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let policy = body_policy();
    let mut documents =
        LocalDocumentRepository::with_body_policy(root.join("authoring-current"), policy);
    let mut search = Fts5SearchIndex::open(&root.join("search-projection.sqlite")).unwrap();
    let mut search_records = Vec::with_capacity(DOCUMENT_COUNT);

    for index in 0..DOCUMENT_COUNT {
        let id = DocumentId::new(&format!("doc-{index:05}")).unwrap();
        let title = DocumentTitle::new(&format!("Benchmark {index:05}")).unwrap();
        let path = DocumentPath::new(&format!("fixture/{index:05}.md")).unwrap();
        let body =
            DocumentBody::new(&format!("benchmark indexed content {index:05}"), policy).unwrap();
        documents
            .put_current(
                &workspace,
                CurrentDocumentRecord::new(
                    DocumentMetadata::new(id.clone(), title.clone(), path.clone()).unwrap(),
                    CurrentDocumentSnapshot::new(id.clone(), body.clone()),
                )
                .unwrap(),
            )
            .unwrap();
        search_records.push(SearchDocumentRecord::new(id, title, path, body));
    }
    search
        .upsert_documents(&workspace, &search_records)
        .unwrap();

    let source = DocumentId::new("doc-09999").unwrap();
    let related = DocumentId::new("doc-09998").unwrap();
    let document_resource = search
        .resource_for_document(&workspace, &source)
        .unwrap()
        .unwrap();
    let mut links = DurableLocalLinkIndex::new(root.to_path_buf());
    links
        .replace_document_links(
            &workspace,
            LinkProjectionRecord::new(
                source.clone(),
                vec![Backlink::new(
                    source.clone(),
                    related,
                    SourceRange::new(0, 1).unwrap(),
                )],
                vec![],
            )
            .unwrap(),
        )
        .unwrap();
    let mut changes = DurableRecentChangesProjection::new(root.to_path_buf());
    changes
        .replace_current_document_change(
            ProjectionWorkIdentity::for_change(
                workspace.clone(),
                source,
                VersionId::new("v1").unwrap(),
                ProjectionKind::Search,
                ProjectionChangeKind::Updated,
            )
            .with_occurred_at_epoch_ms(1_723_960_000_123)
            .unwrap(),
        )
        .unwrap();

    let asset = AssetCatalogRecord::new(
        AssetMetadata::new(
            AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
            AssetFileName::new("benchmark.pdf").unwrap(),
            AssetMediaType::new("application/pdf").unwrap(),
            12,
        )
        .unwrap(),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap();
    DurableAssetMetadataCatalog::new(root.to_path_buf())
        .put(&workspace, asset.clone())
        .unwrap();
    search
        .upsert_asset_projections(&workspace, &[asset.clone()])
        .unwrap();
    let asset_resource = search
        .resource_for_asset(&workspace, asset.metadata().id())
        .unwrap()
        .unwrap();

    Fixture {
        document_uri: V2PublicResourceUri::from_handle(
            V2PublicResourceKind::Document,
            &document_resource,
        )
        .as_str()
        .to_owned(),
        asset_uri: V2PublicResourceUri::from_handle(V2PublicResourceKind::Asset, &asset_resource)
            .as_str()
            .to_owned(),
    }
}

fn initialize(session: &mut McpKnowledgeSession<'_>) {
    let initialized = session
        .handle_transport_bytes(
            br#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"bench","version":"1"}}}"#,
        )
        .expect("initialize response");
    assert!(initialized.get("result").is_some());
    assert!(
        session
            .handle_transport_bytes(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
            .is_none()
    );
}

fn body_policy() -> DocumentBodyPolicy {
    DocumentBodyPolicy::new(4096).unwrap()
}

fn context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("desktop-local-user").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        AccessAudience::new("mcp").unwrap(),
        vec![ToolScope::Search, ToolScope::Read, ToolScope::Query],
    )
    .unwrap()
}

struct FixedRateLimitClock;

impl KnowledgeAccessRateLimitClock for FixedRateLimitClock {
    fn now_seconds(&self) -> u64 {
        1
    }
}

struct TempRoot(PathBuf);

impl TempRoot {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-mcp-local-10k-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
