use cabinet_adapters::{
    durable_local_link_index::DurableLocalLinkIndex,
    durable_local_search_index::DurableLocalSearchIndex,
    local_document_repository::LocalDocumentRepository,
    local_knowledge_related::LocalKnowledgeRelatedAdapter,
};
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    document::{
        DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
    },
    link::{Backlink, SourceRange},
    tool::ToolScope,
    user::UserId,
    version::CurrentDocumentSnapshot,
    workspace::WorkspaceId,
};
use cabinet_ports::{
    document_repository::{CurrentDocumentRecord, DocumentRepository},
    knowledge_related::{KnowledgeRelatedPort, KnowledgeRelatedRequest, KnowledgeRelationKind},
    knowledge_search::{KnowledgeSearchPort, KnowledgeSearchQuery, KnowledgeSourceKind},
    link_index::{LinkIndex, LinkProjectionRecord},
    search_index::{SearchDocumentRecord, SearchIndex},
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[test]
fn local_related_returns_safe_outgoing_and_incoming_current_candidates() {
    let temp = Temp::new();
    let workspace = workspace();
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let mut search = DurableLocalSearchIndex::new(temp.path.clone(), policy);
    let mut docs = LocalDocumentRepository::with_body_policy(temp.path.clone(), policy);
    for (id, title) in [
        ("doc-1", "Center"),
        ("doc-2", "Outgoing"),
        ("doc-3", "Incoming"),
    ] {
        search
            .upsert_document(&workspace, search_record(id, title))
            .unwrap();
        docs.put_current(&workspace, current_record(id, title))
            .unwrap();
    }
    let handle = search
        .search_current(&search_context(), query("Center"))
        .unwrap()
        .results()[0]
        .resource()
        .clone();
    let mut links = DurableLocalLinkIndex::new(temp.path.clone());
    links
        .replace_document_links(&workspace, relation_record("doc-1", &["doc-2"]))
        .unwrap();
    links
        .replace_document_links(&workspace, relation_record("doc-3", &["doc-1"]))
        .unwrap();
    let adapter = LocalKnowledgeRelatedAdapter::new(search, links, docs);
    let page = adapter
        .list_current_related(
            &read_context(),
            KnowledgeRelatedRequest::new(handle, 10).unwrap(),
        )
        .unwrap();
    assert_eq!(page.items().len(), 2);
    assert!(
        page.items()
            .iter()
            .any(|item| item.title().as_str() == "Outgoing"
                && item.kind() == KnowledgeRelationKind::OutgoingLink)
    );
    assert!(
        page.items()
            .iter()
            .any(|item| item.title().as_str() == "Incoming"
                && item.kind() == KnowledgeRelationKind::IncomingLink)
    );
    assert!(!format!("{page:?}").contains("doc-2"));
}

#[test]
fn local_related_hides_deleted_candidates_and_denies_missing_read_scope() {
    let temp = Temp::new();
    let workspace = workspace();
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let mut search = DurableLocalSearchIndex::new(temp.path.clone(), policy);
    let mut docs = LocalDocumentRepository::with_body_policy(temp.path.clone(), policy);
    for (id, title) in [("doc-1", "Center"), ("doc-2", "Deleted")] {
        search
            .upsert_document(&workspace, search_record(id, title))
            .unwrap();
        docs.put_current(&workspace, current_record(id, title))
            .unwrap();
    }
    let handle = search
        .search_current(&search_context(), query("Center"))
        .unwrap()
        .results()[0]
        .resource()
        .clone();
    docs.delete_current(&workspace, &DocumentId::new("doc-2").unwrap())
        .unwrap();
    let mut links = DurableLocalLinkIndex::new(temp.path.clone());
    links
        .replace_document_links(&workspace, relation_record("doc-1", &["doc-2"]))
        .unwrap();
    let adapter = LocalKnowledgeRelatedAdapter::new(search, links, docs);
    assert!(
        adapter
            .list_current_related(
                &read_context(),
                KnowledgeRelatedRequest::new(handle.clone(), 10).unwrap()
            )
            .unwrap()
            .items()
            .is_empty()
    );
    assert_eq!(
        adapter
            .list_current_related(
                &context(vec![ToolScope::Search]),
                KnowledgeRelatedRequest::new(handle, 10).unwrap()
            )
            .unwrap_err(),
        cabinet_ports::knowledge_related::KnowledgeRelatedPortError::NotFound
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
fn query(text: &str) -> KnowledgeSearchQuery {
    KnowledgeSearchQuery::new(text, vec![KnowledgeSourceKind::Document], 10, None).unwrap()
}
fn search_record(id: &str, title: &str) -> SearchDocumentRecord {
    SearchDocumentRecord::new(
        DocumentId::new(id).unwrap(),
        DocumentTitle::new(title).unwrap(),
        DocumentPath::new(&format!("private/{id}.md")).unwrap(),
        DocumentBody::new(title, DocumentBodyPolicy::new(4096).unwrap()).unwrap(),
    )
}
fn current_record(id: &str, title: &str) -> CurrentDocumentRecord {
    let metadata = DocumentMetadata::new(
        DocumentId::new(id).unwrap(),
        DocumentTitle::new(title).unwrap(),
        DocumentPath::new(&format!("private/{id}.md")).unwrap(),
    )
    .unwrap();
    CurrentDocumentRecord::new(
        metadata,
        CurrentDocumentSnapshot::new(
            DocumentId::new(id).unwrap(),
            DocumentBody::new(title, DocumentBodyPolicy::new(4096).unwrap()).unwrap(),
        ),
    )
    .unwrap()
}
fn relation_record(source: &str, targets: &[&str]) -> LinkProjectionRecord {
    let source = DocumentId::new(source).unwrap();
    LinkProjectionRecord::new(
        source.clone(),
        targets
            .iter()
            .map(|target| {
                Backlink::new(
                    source.clone(),
                    DocumentId::new(target).unwrap(),
                    SourceRange::new(0, 1).unwrap(),
                )
            })
            .collect(),
        vec![],
    )
    .unwrap()
}
struct Temp {
    path: PathBuf,
}
impl Temp {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "cabinet-related-{}-{nonce}-{sequence}",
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
