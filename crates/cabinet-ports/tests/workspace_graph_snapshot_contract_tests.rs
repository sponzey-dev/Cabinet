use std::cell::RefCell;

use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::document_repository::CurrentDocumentPage;
use cabinet_ports::graph_projection::WorkspaceGraphProjectionPage;
use cabinet_ports::workspace_graph_snapshot::{
    WorkspaceGraphSnapshot, WorkspaceGraphSnapshotError, WorkspaceGraphSnapshotPort,
    WorkspaceGraphSnapshotValidity,
};

#[test]
fn workspace_graph_snapshot_rejects_blank_or_control_character_identity() {
    assert_eq!(
        WorkspaceGraphSnapshot::new("revision-1", " "),
        Err(WorkspaceGraphSnapshotError::InvalidInput)
    );
    assert_eq!(
        WorkspaceGraphSnapshot::new("\n", "snapshot-1"),
        Err(WorkspaceGraphSnapshotError::InvalidInput)
    );
}

#[test]
fn workspace_graph_snapshot_port_is_replaceable_and_keeps_catalog_cursors_independent() {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let port = FakeSnapshotPort::default();
    let snapshot = port.open_snapshot(&workspace).unwrap();

    let documents = port
        .list_current_documents(&workspace, &snapshot, Some("doc-cursor"), 20)
        .unwrap();
    let relations = port
        .list_graph_projections(&workspace, &snapshot, Some("relation-cursor"), 10)
        .unwrap();
    let validity = port.verify_snapshot(&workspace, &snapshot).unwrap();

    assert!(documents.records().is_empty());
    assert!(relations.records().is_empty());
    assert_eq!(validity, WorkspaceGraphSnapshotValidity::Current);
    assert_eq!(
        port.calls.into_inner(),
        vec![
            "open",
            "documents:doc-cursor:20",
            "relations:relation-cursor:10",
            "verify",
        ]
    );
}

#[derive(Default)]
struct FakeSnapshotPort {
    calls: RefCell<Vec<String>>,
}

impl WorkspaceGraphSnapshotPort for FakeSnapshotPort {
    fn open_snapshot(
        &self,
        _: &WorkspaceId,
    ) -> Result<WorkspaceGraphSnapshot, WorkspaceGraphSnapshotError> {
        self.calls.borrow_mut().push("open".into());
        WorkspaceGraphSnapshot::new("revision-1", "snapshot-1")
    }

    fn list_current_documents(
        &self,
        _: &WorkspaceId,
        _: &WorkspaceGraphSnapshot,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<CurrentDocumentPage, WorkspaceGraphSnapshotError> {
        self.calls
            .borrow_mut()
            .push(format!("documents:{}:{limit}", cursor.unwrap_or("none")));
        Ok(CurrentDocumentPage::new(vec![], None))
    }

    fn list_graph_projections(
        &self,
        _: &WorkspaceId,
        _: &WorkspaceGraphSnapshot,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<WorkspaceGraphProjectionPage, WorkspaceGraphSnapshotError> {
        self.calls
            .borrow_mut()
            .push(format!("relations:{}:{limit}", cursor.unwrap_or("none")));
        Ok(WorkspaceGraphProjectionPage::new(vec![], None))
    }

    fn verify_snapshot(
        &self,
        _: &WorkspaceId,
        _: &WorkspaceGraphSnapshot,
    ) -> Result<WorkspaceGraphSnapshotValidity, WorkspaceGraphSnapshotError> {
        self.calls.borrow_mut().push("verify".into());
        Ok(WorkspaceGraphSnapshotValidity::Current)
    }
}
