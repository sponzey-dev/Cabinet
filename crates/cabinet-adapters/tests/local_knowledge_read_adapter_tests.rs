use cabinet_adapters::{
    durable_local_search_index::DurableLocalSearchIndex,
    local_document_repository::LocalDocumentRepository,
    local_knowledge_read::LocalKnowledgeReadAdapter,
};
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    document::{
        DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
    },
    tool::ToolScope,
    user::UserId,
    version::CurrentDocumentSnapshot,
    workspace::WorkspaceId,
};
use cabinet_ports::{
    document_repository::{CurrentDocumentRecord, DocumentRepository},
    knowledge_read::{KnowledgeReadPort, KnowledgeReadPortError},
    knowledge_search::{KnowledgeSearchPort, KnowledgeSearchQuery, KnowledgeSourceKind},
    search_index::{SearchDocumentRecord, SearchIndex},
};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn local_read_returns_only_safe_current_document_for_a_search_resource() {
    let temp = Temp::new("read");
    let workspace = workspace();
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let mut search = DurableLocalSearchIndex::new(temp.path.clone(), policy);
    search.upsert_document(&workspace, search_record()).unwrap();
    let handle = search
        .search_current(&search_context(), search_query())
        .unwrap()
        .results()[0]
        .resource()
        .clone();
    let mut documents = LocalDocumentRepository::with_body_policy(temp.path.clone(), policy);
    documents.put_current(&workspace, current_record()).unwrap();
    let adapter = LocalKnowledgeReadAdapter::new(search, documents);
    let current = adapter.read_current(&read_context(), &handle).unwrap();
    let rendered = format!("{current:?}");
    assert_eq!(current.title().as_str(), "Architecture");
    assert_eq!(current.markdown().as_str(), "cabinet body");
    assert!(!rendered.contains("doc-private-1"));
    assert!(!rendered.contains("private/architecture.md"));
}

#[test]
fn local_read_hides_denied_and_missing_resources_and_rejects_stale_projection() {
    let temp = Temp::new("guards");
    let workspace = workspace();
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let mut search = DurableLocalSearchIndex::new(temp.path.clone(), policy);
    search.upsert_document(&workspace, search_record()).unwrap();
    let handle = search
        .search_current(&search_context(), search_query())
        .unwrap()
        .results()[0]
        .resource()
        .clone();
    let mut documents = LocalDocumentRepository::with_body_policy(temp.path.clone(), policy);
    documents.put_current(&workspace, current_record()).unwrap();
    let adapter = LocalKnowledgeReadAdapter::new(search, documents);
    assert_eq!(
        adapter
            .read_current(&context(vec![ToolScope::Search]), &handle)
            .unwrap_err(),
        KnowledgeReadPortError::NotFound
    );
    let mut changed = LocalDocumentRepository::with_body_policy(temp.path.clone(), policy);
    changed
        .put_current(&workspace, record_with_body("changed current body"))
        .unwrap();
    assert_eq!(
        adapter.read_current(&read_context(), &handle).unwrap_err(),
        KnowledgeReadPortError::IndexStale
    );
}

fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").unwrap()
}
fn context(scopes: Vec<ToolScope>) -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("local-user").unwrap(),
        workspace(),
        AccessAudience::new("desktop").unwrap(),
        scopes,
    )
    .unwrap()
}
fn search_context() -> TrustedAccessContext {
    context(vec![ToolScope::Search])
}
fn read_context() -> TrustedAccessContext {
    context(vec![ToolScope::Read])
}
fn search_query() -> KnowledgeSearchQuery {
    KnowledgeSearchQuery::new("cabinet", vec![KnowledgeSourceKind::Document], 10, None).unwrap()
}
fn search_record() -> SearchDocumentRecord {
    SearchDocumentRecord::new(
        DocumentId::new("doc-private-1").unwrap(),
        DocumentTitle::new("Architecture").unwrap(),
        DocumentPath::new("private/architecture.md").unwrap(),
        DocumentBody::new("cabinet body", DocumentBodyPolicy::new(4096).unwrap()).unwrap(),
    )
}
fn current_record() -> CurrentDocumentRecord {
    record_with_body("cabinet body")
}
fn record_with_body(body: &str) -> CurrentDocumentRecord {
    let metadata = DocumentMetadata::new(
        DocumentId::new("doc-private-1").unwrap(),
        DocumentTitle::new("Architecture").unwrap(),
        DocumentPath::new("private/architecture.md").unwrap(),
    )
    .unwrap();
    CurrentDocumentRecord::new(
        metadata,
        CurrentDocumentSnapshot::new(
            DocumentId::new("doc-private-1").unwrap(),
            DocumentBody::new(body, DocumentBodyPolicy::new(4096).unwrap()).unwrap(),
        ),
    )
    .unwrap()
}
struct Temp {
    path: PathBuf,
}
impl Temp {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-local-read-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
