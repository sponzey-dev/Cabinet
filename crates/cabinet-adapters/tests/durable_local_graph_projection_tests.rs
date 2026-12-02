use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_local_graph_projection::DurableLocalGraphProjectionStore;
use cabinet_domain::document::DocumentId;
use cabinet_domain::graph::{
    GraphEdge, GraphEdgeKind, GraphNode, GraphProjectionStatus, KnowledgeGraph,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::graph_projection::{
    GraphProjectionError, GraphProjectionRecord, GraphProjectionStore,
};

#[test]
fn durable_graph_projection_survives_adapter_restart_with_revision() {
    let temp = TempRoot::new("restart");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let center = DocumentId::new("center-doc").expect("center");
    let mut writer = DurableLocalGraphProjectionStore::new(temp.path.clone());
    writer
        .replace_projection(
            &workspace,
            GraphProjectionRecord::new_with_revision(graph_fixture(), "version-7").expect("record"),
        )
        .expect("write");
    drop(writer);

    let reader = DurableLocalGraphProjectionStore::new(temp.path.clone());
    let stored = reader
        .get_projection(&workspace, &center)
        .expect("read")
        .expect("record");

    assert_eq!(stored.freshness_revision(), "version-7");
    assert_eq!(stored.graph().status(), GraphProjectionStatus::Degraded);
    assert_eq!(stored.graph().nodes().len(), 3);
    assert_eq!(stored.graph().edges().len(), 2);
}

#[test]
fn durable_graph_projection_separates_workspace_and_reports_missing() {
    let temp = TempRoot::new("isolation");
    let first = WorkspaceId::new("workspace-1").expect("workspace");
    let second = WorkspaceId::new("workspace-2").expect("workspace");
    let center = DocumentId::new("center-doc").expect("center");
    let mut store = DurableLocalGraphProjectionStore::new(temp.path.clone());
    store
        .replace_projection(
            &first,
            GraphProjectionRecord::new_with_revision(graph_fixture(), "version-1").expect("record"),
        )
        .expect("write");

    assert!(
        store
            .get_projection(&second, &center)
            .expect("read")
            .is_none()
    );
    assert!(
        store
            .get_projection(&first, &DocumentId::new("other-doc").expect("other"))
            .expect("read")
            .is_none()
    );
}

#[test]
fn durable_graph_projection_delete_is_idempotent_and_survives_restart() {
    let temp = TempRoot::new("delete");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let center = DocumentId::new("center-doc").expect("center");
    let mut store = DurableLocalGraphProjectionStore::new(temp.path.clone());
    store
        .replace_projection(
            &workspace,
            GraphProjectionRecord::new_with_revision(graph_fixture(), "version-1").expect("record"),
        )
        .expect("write");
    store
        .delete_projection(&workspace, &center)
        .expect("delete");
    store
        .delete_projection(&workspace, &center)
        .expect("idempotent delete");
    drop(store);

    assert!(
        DurableLocalGraphProjectionStore::new(temp.path.clone())
            .get_projection(&workspace, &center)
            .expect("read")
            .is_none()
    );
}

#[test]
fn durable_graph_projection_rejects_invalid_revision_and_corrupt_schema() {
    assert_eq!(
        GraphProjectionRecord::new_with_revision(graph_fixture(), "\n").unwrap_err(),
        GraphProjectionError::InvalidInput,
    );

    let temp = TempRoot::new("corrupt");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let center = DocumentId::new("center-doc").expect("center");
    let mut store = DurableLocalGraphProjectionStore::new(temp.path.clone());
    store
        .replace_projection(
            &workspace,
            GraphProjectionRecord::new_with_revision(graph_fixture(), "version-1").expect("record"),
        )
        .expect("write");
    let snapshot = find_snapshot(&temp.path);
    fs::write(&snapshot, "schema\t999\nprivate-document-body\n").expect("corrupt");

    let error = store.get_projection(&workspace, &center).unwrap_err();
    assert_eq!(error, GraphProjectionError::CorruptedProjection);
    assert!(!format!("{error:?}").contains("private-document-body"));
    assert!(!format!("{error:?}").contains(&temp.path.display().to_string()));
}

#[test]
fn durable_graph_projection_cache_observes_an_external_atomic_replacement() {
    let temp = TempRoot::new("cache-revision");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let center = DocumentId::new("center-doc").expect("center");
    let mut writer = DurableLocalGraphProjectionStore::new(temp.path.clone());
    writer
        .replace_projection(
            &workspace,
            GraphProjectionRecord::new_with_revision(graph_fixture(), "version-1").expect("record"),
        )
        .expect("first write");
    let reader = DurableLocalGraphProjectionStore::new(temp.path.clone());
    assert_eq!(
        reader
            .get_projection(&workspace, &center)
            .expect("first read")
            .expect("record")
            .freshness_revision(),
        "version-1"
    );
    writer
        .replace_projection(
            &workspace,
            GraphProjectionRecord::new_with_revision(graph_fixture(), "version-2").expect("record"),
        )
        .expect("replacement");
    assert_eq!(
        reader
            .get_projection(&workspace, &center)
            .expect("second read")
            .expect("record")
            .freshness_revision(),
        "version-2"
    );
}

fn graph_fixture() -> KnowledgeGraph {
    let center_id = DocumentId::new("center-doc").expect("center");
    let center = GraphNode::new_document(center_id.clone());
    let neighbor = GraphNode::new_document(DocumentId::new("neighbor-doc").expect("neighbor"));
    let unresolved = GraphNode::new_unresolved("missing-doc").expect("unresolved");
    let edges = vec![
        GraphEdge::new(
            "edge-1",
            center.id().to_string(),
            neighbor.id().to_string(),
            GraphEdgeKind::DocumentLink,
        )
        .expect("edge"),
        GraphEdge::new(
            "edge-2",
            center.id().to_string(),
            unresolved.id().to_string(),
            GraphEdgeKind::DocumentLink,
        )
        .expect("edge"),
    ];
    KnowledgeGraph::new_with_center(
        center_id,
        vec![center, neighbor, unresolved],
        edges,
        GraphProjectionStatus::Degraded,
    )
    .expect("graph")
}

#[cfg(unix)]
#[test]
fn durable_graph_rejects_redirected_namespace_for_every_entry_even_with_warm_cache() {
    use cabinet_ports::graph_projection::WorkspaceGraphProjectionReader;
    for action in ["get", "list", "replace", "delete"] {
        let temp = TempRoot::new("namespace-redirect");
        let foreign = TempRoot::new("foreign-namespace");
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let center = DocumentId::new("center-doc").unwrap();
        let mut store = DurableLocalGraphProjectionStore::new(temp.path.clone());
        store.replace_projection(&workspace, GraphProjectionRecord::new_with_revision(graph_fixture(), "version-1").unwrap()).unwrap();
        assert!(store.get_projection(&workspace, &center).unwrap().is_some());
        let original = find_snapshot(&temp.path);
        let relative = original.strip_prefix(temp.path.join("graph-projections")).unwrap().to_path_buf();
        let moved = foreign.path.join("moved-projections");
        fs::rename(temp.path.join("graph-projections"), &moved).unwrap();
        std::os::unix::fs::symlink(&moved, temp.path.join("graph-projections")).unwrap();
        let external_snapshot = moved.join(relative);
        let bytes = fs::read(&external_snapshot).unwrap();
        let result = match action {
            "get" => store.get_projection(&workspace, &center).map(|_| ()),
            "list" => store.list_workspace_projections(&workspace, None, 10).map(|_| ()),
            "replace" => store.replace_projection(&workspace, GraphProjectionRecord::new_with_revision(graph_fixture(), "version-2").unwrap()),
            "delete" => store.delete_projection(&workspace, &center),
            _ => unreachable!(),
        };
        assert_eq!(result, Err(GraphProjectionError::CorruptedProjection), "{action} must reject redirected namespace before cache or I/O");
        assert_eq!(fs::read(&external_snapshot).unwrap(), bytes, "{action} preserves external bytes");
        assert!(fs::symlink_metadata(temp.path.join("graph-projections")).unwrap().file_type().is_symlink());
    }
}

#[cfg(unix)]
#[test]
fn durable_graph_rejects_redirected_snapshot_for_every_entry_even_with_warm_cache() {
    use cabinet_ports::graph_projection::WorkspaceGraphProjectionReader;
    for action in ["get", "list", "replace", "delete"] {
        let temp = TempRoot::new("leaf-redirect");
        let foreign = TempRoot::new("foreign-leaf");
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let center = DocumentId::new("center-doc").unwrap();
        let mut store = DurableLocalGraphProjectionStore::new(temp.path.clone());
        store.replace_projection(&workspace, GraphProjectionRecord::new_with_revision(graph_fixture(), "version-1").unwrap()).unwrap();
        assert!(store.get_projection(&workspace, &center).unwrap().is_some());
        let snapshot = find_snapshot(&temp.path);
        let moved = foreign.path.join("moved.snapshot");
        fs::rename(&snapshot, &moved).unwrap();
        std::os::unix::fs::symlink(&moved, &snapshot).unwrap();
        let bytes = fs::read(&moved).unwrap();
        let result = match action {
            "get" => store.get_projection(&workspace, &center).map(|_| ()),
            "list" => store.list_workspace_projections(&workspace, None, 10).map(|_| ()),
            "replace" => store.replace_projection(&workspace, GraphProjectionRecord::new_with_revision(graph_fixture(), "version-2").unwrap()),
            "delete" => store.delete_projection(&workspace, &center),
            _ => unreachable!(),
        };
        assert_eq!(result, Err(GraphProjectionError::CorruptedProjection), "{action} must reject redirected leaf before warm cache or mutation");
        assert_eq!(fs::read(&moved).unwrap(), bytes);
        assert!(fs::symlink_metadata(&snapshot).unwrap().file_type().is_symlink(), "failed action preserves owned leaf");
    }
}

#[test]
fn durable_graph_rejects_directory_occupied_snapshot_for_every_entry_with_warm_cache() {
    use cabinet_ports::graph_projection::WorkspaceGraphProjectionReader;
    for action in ["get", "list", "replace", "delete"] {
        let temp = TempRoot::new("occupied-leaf");
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let center = DocumentId::new("center-doc").unwrap();
        let mut store = DurableLocalGraphProjectionStore::new(temp.path.clone());
        store.replace_projection(&workspace, GraphProjectionRecord::new_with_revision(graph_fixture(), "version-1").unwrap()).unwrap();
        assert!(store.get_projection(&workspace, &center).unwrap().is_some());
        let snapshot = find_snapshot(&temp.path);
        let preserved = temp.path.join("preserved.snapshot");
        let bytes = fs::read(&snapshot).unwrap();
        fs::rename(&snapshot, &preserved).unwrap();
        fs::create_dir(&snapshot).unwrap();
        let marker = snapshot.join("preserve.txt");
        fs::write(&marker, b"occupied-leaf-content").unwrap();
        let result = match action {
            "get" => store.get_projection(&workspace, &center).map(|_| ()),
            "list" => store.list_workspace_projections(&workspace, None, 10).map(|_| ()),
            "replace" => store.replace_projection(&workspace, GraphProjectionRecord::new_with_revision(graph_fixture(), "version-2").unwrap()),
            "delete" => store.delete_projection(&workspace, &center),
            _ => unreachable!(),
        };
        assert_eq!(result, Err(GraphProjectionError::CorruptedProjection), "{action} must reject an occupied snapshot, including a warm-cache read");
        assert!(fs::symlink_metadata(&snapshot).unwrap().is_dir());
        assert_eq!(fs::read(&marker).unwrap(), b"occupied-leaf-content");
        assert_eq!(fs::read(&preserved).unwrap(), bytes);
    }
}

fn find_snapshot(root: &PathBuf) -> PathBuf {
    let workspace_dir = fs::read_dir(root.join("graph-projections"))
        .expect("graph root")
        .next()
        .expect("workspace")
        .expect("workspace entry")
        .path();
    fs::read_dir(workspace_dir)
        .expect("workspace dir")
        .next()
        .expect("snapshot")
        .expect("snapshot entry")
        .path()
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sponzey-cabinet-phase012-graph-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp root");
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
