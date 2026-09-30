use cabinet_adapters::{
    durable_local_link_index::DurableLocalLinkIndex,
    local_document_repository::LocalDocumentRepository,
};
use cabinet_desktop_shell::{DesktopV2KnowledgeAccessRuntime, DesktopV2KnowledgeReadRequestDto};
use cabinet_domain::{
    document::{
        DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
    },
    version::CurrentDocumentSnapshot,
    workspace::WorkspaceId,
};
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::{
    document_repository::{CurrentDocumentRecord, DocumentRepository},
    link_index::{LinkIndex, LinkProjectionRecord},
    search_index::{SearchDocumentRecord, SearchIndex},
};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn desktop_v2_current_read_serializes_only_safe_fields() {
    let temp = Temp::new();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let mut search = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    search.upsert_document(&workspace, search_record()).unwrap();
    let handle = search
        .resource_for_document(&workspace, &DocumentId::new("doc-1").unwrap())
        .unwrap()
        .unwrap();
    let mut docs =
        LocalDocumentRepository::with_body_policy(temp.path.join("authoring-current"), policy);
    docs.put_current(&workspace, current_record()).unwrap();
    let mut links = DurableLocalLinkIndex::new(temp.path.clone());
    links
        .replace_document_links(
            &workspace,
            LinkProjectionRecord::new(DocumentId::new("doc-1").unwrap(), vec![], vec![]).unwrap(),
        )
        .unwrap();
    let runtime = DesktopV2KnowledgeAccessRuntime::new(
        temp.path.clone(),
        policy,
        "workspace-1",
        "desktop-local-user",
    )
    .unwrap();
    let response = runtime.read_current(DesktopV2KnowledgeReadRequestDto {
        resource: handle.as_str().to_string(),
    });
    let json = serde_json::to_string(&response).unwrap();
    assert!(response.ok);
    assert!(json.contains("\"markdown\""));
    assert!(!json.contains("documentId"));
    assert!(!json.contains("private/doc.md"));
    assert!(!json.contains("workspace-1"));
}
fn search_record() -> SearchDocumentRecord {
    SearchDocumentRecord::new(
        DocumentId::new("doc-1").unwrap(),
        DocumentTitle::new("Architecture").unwrap(),
        DocumentPath::new("private/doc.md").unwrap(),
        DocumentBody::new("cabinet", DocumentBodyPolicy::new(4096).unwrap()).unwrap(),
    )
}
fn current_record() -> CurrentDocumentRecord {
    let metadata = DocumentMetadata::new(
        DocumentId::new("doc-1").unwrap(),
        DocumentTitle::new("Architecture").unwrap(),
        DocumentPath::new("private/doc.md").unwrap(),
    )
    .unwrap();
    CurrentDocumentRecord::new(
        metadata,
        CurrentDocumentSnapshot::new(
            DocumentId::new("doc-1").unwrap(),
            DocumentBody::new("cabinet", DocumentBodyPolicy::new(4096).unwrap()).unwrap(),
        ),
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
        let path =
            std::env::temp_dir().join(format!("cabinet-v2-access-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
