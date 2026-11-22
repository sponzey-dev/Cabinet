use cabinet_adapters::{
    durable_local_graph_projection::DurableLocalGraphProjectionStore,
    durable_local_link_index::DurableLocalLinkIndex,
    local_create_document_revision_runtime::LOCAL_DOCUMENT_POINTER_ROOT,
    local_current_document_version_pointer::LocalCurrentDocumentVersionPointer,
    local_document_repository::LocalDocumentRepository,
};
use cabinet_desktop_shell::document_backlinks_runtime::{
    DesktopDocumentBacklinksRequest, DesktopDocumentBacklinksRuntime,
};
use cabinet_domain::{
    document::{
        DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
    },
    graph::{GraphEdge, GraphEdgeKind, GraphNode, GraphProjectionStatus, KnowledgeGraph},
    link::{Backlink, SourceRange},
    version::{CurrentDocumentSnapshot, VersionId},
    workspace::WorkspaceId,
};
use cabinet_ports::{
    current_document_version::CurrentDocumentVersionPointerPort,
    document_repository::{CurrentDocumentRecord, DocumentRepository},
    graph_projection::{GraphProjectionRecord, GraphProjectionStore},
    link_index::{LinkIndex, LinkProjectionRecord},
};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn native_backlinks_return_current_title_once_and_omit_deleted_sources_after_reopen() {
    let temp = Temp::new();
    seed_document(&temp.0, "target", "대상");
    seed_document(&temp.0, "source", "바뀐 제목");
    seed_links(&temp.0, "source", 2);
    seed_links(&temp.0, "deleted-source", 1);
    let before = tree(&temp.0);
    let response = DesktopDocumentBacklinksRuntime::new(temp.0.clone()).execute(request());
    assert!(response.ok, "{response:?}");
    let data = response.data.unwrap();
    assert_eq!(data["backlinks"].as_array().unwrap().len(), 1);
    assert_eq!(data["backlinks"][0]["sourceDocumentId"], "source");
    assert_eq!(data["backlinks"][0]["sourceTitle"], "바뀐 제목");
    let json = serde_json::to_string(&data).unwrap();
    assert!(!json.contains("private-body"));
    assert!(!json.contains(&temp.0.to_string_lossy().to_string()));
    assert!(!json.contains("orphanDocuments"));
    assert_eq!(before, tree(&temp.0), "read must not write");
}

#[test]
fn native_backlinks_distinguish_empty_missing_target_invalid_and_corrupt_projection() {
    let temp = Temp::new();
    seed_document(&temp.0, "target", "대상");
    seed_links(&temp.0, "target", 0);
    let runtime = DesktopDocumentBacklinksRuntime::new(temp.0.clone());
    let empty = runtime.execute(request());
    assert!(empty.ok, "{empty:?}");
    assert_eq!(empty.data.unwrap()["backlinks"], serde_json::json!([]));
    let mut missing = request();
    missing.document_id = "missing".into();
    assert_eq!(
        runtime.execute(missing).error_code,
        Some("LINK_OVERVIEW_DOCUMENT_NOT_FOUND")
    );
    let mut invalid = request();
    invalid.limit = 0;
    assert_eq!(
        runtime.execute(invalid).error_code,
        Some("LINK_OVERVIEW_INVALID_INPUT")
    );
    fs::write(
        temp.0
            .join("link-projections")
            .join(hex("workspace-1"))
            .join(format!("{}.snapshot", hex("target"))),
        "private-body broken",
    )
    .unwrap();
    let failed = runtime.execute(request());
    assert!(!failed.ok);
    assert_eq!(
        failed.error_code,
        Some("LINK_OVERVIEW_PROJECTION_UNAVAILABLE")
    );
    assert!(
        !serde_json::to_string(&failed)
            .unwrap()
            .contains("private-body")
    );
}

#[test]
fn native_backlinks_reject_stale_source_graph_then_exclude_removed_current_relation() {
    let temp = Temp::new();
    seed_document(&temp.0, "target", "대상");
    seed_document(&temp.0, "source", "기존 출처");
    seed_links(&temp.0, "source", 2);
    seed_document(&temp.0, "source", "현재 출처");
    LocalCurrentDocumentVersionPointer::new(temp.0.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .compare_and_set_current_version(
            &WorkspaceId::new("workspace-1").unwrap(),
            &DocumentId::new("source").unwrap(),
            Some(&VersionId::new("source-v1").unwrap()),
            VersionId::new("source-v2").unwrap(),
        )
        .unwrap();
    let before = tree(&temp.0);
    let response = DesktopDocumentBacklinksRuntime::new(temp.0.clone()).execute(request());
    assert!(
        !response.ok,
        "a stale graph must not prove a current backlink"
    );
    assert_eq!(
        response.error_code,
        Some("LINK_OVERVIEW_PROJECTION_UNAVAILABLE")
    );
    assert!(response.retryable);
    assert_eq!(before, tree(&temp.0));
    seed_graph(&temp.0, "source", "source-v2", 0);
    let before = tree(&temp.0);
    let response = DesktopDocumentBacklinksRuntime::new(temp.0.clone()).execute(request());
    assert!(response.ok, "response={response:?}");
    assert_eq!(response.data.unwrap()["backlinks"], serde_json::json!([]));
    assert_eq!(
        before,
        tree(&temp.0),
        "query must not repair/rewrite the stale index"
    );
}

#[test]
fn unavailable_source_authority_returns_sanitized_retryable_failure_without_writes() {
    use cabinet_ports::current_document_version::CurrentDocumentVersionPointerDeletionPort;
    for fault in ["missing-pointer", "missing-graph", "corrupt-graph"] {
        let temp = Temp::new();
        seed_document(&temp.0, "target", "대상");
        seed_document(&temp.0, "source", "출처");
        seed_links(&temp.0, "source", 1);
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let source = DocumentId::new("source").unwrap();
        match fault {
            "missing-pointer" => {
                LocalCurrentDocumentVersionPointer::new(temp.0.join(LOCAL_DOCUMENT_POINTER_ROOT))
                    .compare_and_delete_current_version(
                        &workspace,
                        &source,
                        &VersionId::new("source-v1").unwrap(),
                    )
                    .unwrap()
            }
            "missing-graph" => DurableLocalGraphProjectionStore::new(temp.0.clone())
                .delete_projection(&workspace, &source)
                .unwrap(),
            "corrupt-graph" => fs::write(
                temp.0
                    .join("graph-projections")
                    .join(hex("workspace-1"))
                    .join(format!("{}.snapshot", hex("source"))),
                "schema\t999\nprivate-body",
            )
            .unwrap(),
            _ => unreachable!(),
        }
        let before = tree(&temp.0);
        let response = DesktopDocumentBacklinksRuntime::new(temp.0.clone()).execute(request());
        assert!(!response.ok, "fault={fault}");
        assert_eq!(
            response.error_code,
            Some("LINK_OVERVIEW_PROJECTION_UNAVAILABLE")
        );
        assert!(response.retryable);
        let json = serde_json::to_string(&response).unwrap();
        assert!(!json.contains("private-body"));
        assert!(!json.contains(&temp.0.to_string_lossy().to_string()));
        assert_eq!(before, tree(&temp.0));
    }
}

fn request() -> DesktopDocumentBacklinksRequest {
    DesktopDocumentBacklinksRequest {
        workspace_id: "workspace-1".into(),
        document_id: "target".into(),
        cursor: None,
        limit: 50,
    }
}
fn seed_document(root: &PathBuf, id: &str, title: &str) {
    let id = DocumentId::new(id).unwrap();
    let body = DocumentBody::new(
        &format!("# {title}\nprivate-body"),
        DocumentBodyPolicy::new(4096).unwrap(),
    )
    .unwrap();
    LocalDocumentRepository::new(root.join("authoring-current"))
        .put_current(
            &WorkspaceId::new("workspace-1").unwrap(),
            CurrentDocumentRecord::new(
                DocumentMetadata::new(
                    id.clone(),
                    DocumentTitle::new("old metadata").unwrap(),
                    DocumentPath::new(&format!("notes/{}.md", id.as_str())).unwrap(),
                )
                .unwrap(),
                CurrentDocumentSnapshot::new(id, body),
            )
            .unwrap(),
        )
        .unwrap();
}
fn seed_links(root: &PathBuf, source: &str, count: usize) {
    let id = DocumentId::new(source).unwrap();
    let backlinks = (0..count)
        .map(|i| {
            Backlink::new(
                id.clone(),
                DocumentId::new("target").unwrap(),
                SourceRange::new(i, i + 1).unwrap(),
            )
        })
        .collect();
    DurableLocalLinkIndex::new(root.clone())
        .replace_document_links(
            &WorkspaceId::new("workspace-1").unwrap(),
            LinkProjectionRecord::new(id, backlinks, vec![]).unwrap(),
        )
        .unwrap();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .compare_and_set_current_version(
            &workspace,
            &DocumentId::new(source).unwrap(),
            None,
            VersionId::new(&format!("{source}-v1")).unwrap(),
        )
        .unwrap();
    seed_graph(root, source, &format!("{source}-v1"), count);
}
fn seed_graph(root: &PathBuf, source: &str, revision: &str, count: usize) {
    let center = DocumentId::new(source).unwrap();
    let mut nodes = vec![GraphNode::new_document(center.clone())];
    if count > 0 && source != "target" {
        nodes.push(GraphNode::new_document(DocumentId::new("target").unwrap()));
    }
    let edges = (0..count)
        .map(|i| {
            GraphEdge::new(
                &format!("link-{i}"),
                source.into(),
                "target".into(),
                GraphEdgeKind::DocumentLink,
            )
            .unwrap()
        })
        .collect();
    DurableLocalGraphProjectionStore::new(root.clone())
        .replace_projection(
            &WorkspaceId::new("workspace-1").unwrap(),
            GraphProjectionRecord::new_with_revision(
                KnowledgeGraph::new_with_center(center, nodes, edges, GraphProjectionStatus::Clean)
                    .unwrap(),
                revision,
            )
            .unwrap(),
        )
        .unwrap();
}
fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
fn tree(root: &PathBuf) -> Vec<(PathBuf, Vec<u8>)> {
    fn visit(root: &PathBuf, base: &PathBuf, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        for e in fs::read_dir(root).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                visit(&p, base, out);
            } else {
                out.push((
                    p.strip_prefix(base).unwrap().to_path_buf(),
                    fs::read(&p).unwrap(),
                ));
            }
        }
    }
    let mut out = vec![];
    visit(root, root, &mut out);
    out.sort();
    out
}
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "cabinet-backlinks-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
