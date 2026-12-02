use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::local_workspace_graph_snapshot::{
    DurableWorkspaceGraphRevisionSource, LocalWorkspaceGraphSnapshotAdapter,
    WorkspaceGraphRevisionSource,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::document_repository::{
    CurrentDocumentPage, CurrentDocumentReader, DocumentRepositoryError,
};
use cabinet_ports::graph_projection::{
    GraphProjectionError, WorkspaceGraphProjectionPage, WorkspaceGraphProjectionReader,
};
use cabinet_ports::workspace_graph_snapshot::{
    WorkspaceGraphSnapshotError, WorkspaceGraphSnapshotPort, WorkspaceGraphSnapshotValidity,
};

#[test]
fn durable_revision_is_stable_for_same_state_and_changes_after_catalog_mutation() {
    let temp = Temp::new();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let source = DurableWorkspaceGraphRevisionSource::new(
        temp.path.join("authoring-current"),
        temp.path.clone(),
    );
    let initial = source.current_revision(&workspace).unwrap();
    assert_eq!(source.current_revision(&workspace).unwrap(), initial);

    let document_dir = temp
        .path
        .join("authoring-current/workspace-1/documents/by-id/doc-a");
    fs::create_dir_all(&document_dir).unwrap();
    fs::write(document_dir.join("body.md"), "# changed").unwrap();
    let changed = source.current_revision(&workspace).unwrap();
    assert_ne!(changed, initial);
}

#[test]
fn snapshot_adapter_delegates_independent_cursors_and_rejects_expired_reads() {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let revisions = MutableRevision::new("revision-1");
    let documents = RecordingDocuments::default();
    let relations = RecordingRelations::default();
    let adapter = LocalWorkspaceGraphSnapshotAdapter::new(documents, relations, revisions);
    let snapshot = adapter.open_snapshot(&workspace).unwrap();

    adapter
        .list_current_documents(&workspace, &snapshot, Some("doc-cursor"), 12)
        .unwrap();
    adapter
        .list_graph_projections(&workspace, &snapshot, Some("relation-cursor"), 8)
        .unwrap();
    assert_eq!(
        adapter.verify_snapshot(&workspace, &snapshot).unwrap(),
        WorkspaceGraphSnapshotValidity::Current
    );
    assert_eq!(
        adapter.documents().calls.borrow().as_slice(),
        ["doc-cursor:12"]
    );
    assert_eq!(
        adapter.relations().calls.borrow().as_slice(),
        ["relation-cursor:8"]
    );

    adapter.revision_source().set("revision-2");
    assert_eq!(
        adapter.verify_snapshot(&workspace, &snapshot).unwrap(),
        WorkspaceGraphSnapshotValidity::Expired
    );
    assert!(matches!(
        adapter.list_current_documents(&workspace, &snapshot, None, 12),
        Err(WorkspaceGraphSnapshotError::SnapshotExpired)
    ));
}

struct MutableRevision {
    value: RefCell<String>,
}

impl MutableRevision {
    fn new(value: &str) -> Self {
        Self {
            value: RefCell::new(value.to_string()),
        }
    }

    fn set(&self, value: &str) {
        *self.value.borrow_mut() = value.to_string();
    }
}

impl WorkspaceGraphRevisionSource for MutableRevision {
    fn current_revision(&self, _: &WorkspaceId) -> Result<String, WorkspaceGraphSnapshotError> {
        Ok(self.value.borrow().clone())
    }
}

#[derive(Default)]
struct RecordingDocuments {
    calls: RefCell<Vec<String>>,
}

impl CurrentDocumentReader for RecordingDocuments {
    fn list_current_documents(
        &self,
        _: &WorkspaceId,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<CurrentDocumentPage, DocumentRepositoryError> {
        self.calls
            .borrow_mut()
            .push(format!("{}:{limit}", cursor.unwrap_or("start")));
        Ok(CurrentDocumentPage::new(vec![], None))
    }
}

#[derive(Default)]
struct RecordingRelations {
    calls: RefCell<Vec<String>>,
}

impl WorkspaceGraphProjectionReader for RecordingRelations {
    fn list_workspace_projections(
        &self,
        _: &WorkspaceId,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<WorkspaceGraphProjectionPage, GraphProjectionError> {
        self.calls
            .borrow_mut()
            .push(format!("{}:{limit}", cursor.unwrap_or("start")));
        Ok(WorkspaceGraphProjectionPage::new(vec![], None))
    }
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
        let path = std::env::temp_dir().join(format!(
            "cabinet-workspace-graph-snapshot-{}-{nonce}",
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
