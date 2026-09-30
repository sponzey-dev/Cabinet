use cabinet_adapters::durable_local_search_index::DurableLocalSearchIndex;
use cabinet_domain::{
    document::{DocumentBody, DocumentBodyPolicy, DocumentId, DocumentPath, DocumentTitle},
    workspace::WorkspaceId,
};
use cabinet_ports::{
    knowledge_search::{KnowledgeSearchPort, KnowledgeSearchQuery, KnowledgeSourceKind},
    search_index::{SearchDocumentRecord, SearchIndex},
};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn durable_reference_catalog_resolves_only_current_same_workspace_resources_after_restart() {
    let temp = Temp::new("restart");
    let workspace_id = workspace("workspace-1");
    let other = workspace("workspace-2");
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let mut index = DurableLocalSearchIndex::new(temp.path.clone(), policy);
    index
        .upsert_document(
            &workspace_id,
            record("doc-1", "Architecture", "private/a.md", "cabinet"),
        )
        .unwrap();
    let handle = index
        .search_current(&context(&workspace_id), query())
        .unwrap()
        .results()[0]
        .resource()
        .clone();
    drop(index);

    let restarted = DurableLocalSearchIndex::new(temp.path.clone(), policy);
    assert_eq!(
        restarted
            .resolve_current_resource(&workspace_id, &handle)
            .unwrap()
            .unwrap()
            .as_str(),
        "doc-1"
    );
    assert_eq!(
        restarted.resolve_current_resource(&other, &handle).unwrap(),
        None
    );
}

#[test]
fn durable_reference_catalog_removes_deleted_current_document_and_never_persists_path_or_body() {
    let temp = Temp::new("delete");
    let workspace = workspace("workspace-1");
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let mut index = DurableLocalSearchIndex::new(temp.path.clone(), policy);
    index
        .upsert_document(
            &workspace,
            record(
                "doc-1",
                "Private",
                "private/secret.md",
                "cabinet body-secret",
            ),
        )
        .unwrap();
    let handle = index
        .search_current(&context(&workspace), query())
        .unwrap()
        .results()[0]
        .resource()
        .clone();
    index
        .delete_document(&workspace, &DocumentId::new("doc-1").unwrap())
        .unwrap();
    assert_eq!(
        index.resolve_current_resource(&workspace, &handle).unwrap(),
        None
    );

    let catalog = fs::read_dir(temp.path.join("knowledge-references"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let stored = fs::read_to_string(catalog).unwrap();
    assert!(!stored.contains("private/secret.md"));
    assert!(!stored.contains("body-secret"));
}

fn query() -> KnowledgeSearchQuery {
    KnowledgeSearchQuery::new("cabinet", vec![KnowledgeSourceKind::Document], 10, None).unwrap()
}
fn context(workspace: &WorkspaceId) -> cabinet_domain::access_context::TrustedAccessContext {
    cabinet_domain::access_context::TrustedAccessContext::new(
        cabinet_domain::user::UserId::new("local-user").unwrap(),
        workspace.clone(),
        cabinet_domain::access_context::AccessAudience::new("desktop").unwrap(),
        vec![cabinet_domain::tool::ToolScope::Search],
    )
    .unwrap()
}
fn record(id: &str, title: &str, path: &str, body: &str) -> SearchDocumentRecord {
    SearchDocumentRecord::new(
        DocumentId::new(id).unwrap(),
        DocumentTitle::new(title).unwrap(),
        DocumentPath::new(path).unwrap(),
        DocumentBody::new(body, DocumentBodyPolicy::new(4096).unwrap()).unwrap(),
    )
}
fn workspace(value: &str) -> WorkspaceId {
    WorkspaceId::new(value).unwrap()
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
            "cabinet-reference-catalog-{label}-{}-{nonce}",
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
