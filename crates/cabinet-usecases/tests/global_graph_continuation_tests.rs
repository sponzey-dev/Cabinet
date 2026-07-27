use cabinet_usecases::authoritative_global_graph::{
    GetAuthoritativeGlobalGraphError, GlobalGraphContinuation, GlobalGraphContinuationState,
};

#[test]
fn global_graph_continuation_exports_and_restores_an_equivalent_validated_state() {
    let state = GlobalGraphContinuationState::new(
        "workspace-1",
        "revision-7",
        "snapshot-7",
        Some("document-cursor-2"),
        None,
        false,
        true,
    )
    .unwrap();
    let continuation = GlobalGraphContinuation::restore(state.clone()).unwrap();

    assert_eq!(continuation.export_state(), state);
    assert_eq!(continuation.document_cursor(), Some("document-cursor-2"));
    assert_eq!(continuation.relation_cursor(), None);
    assert_eq!(continuation.source_revision(), "revision-7");
}

#[test]
fn global_graph_continuation_rejects_cursor_on_an_exhausted_catalog() {
    assert_eq!(
        GlobalGraphContinuationState::new(
            "workspace-1",
            "revision-7",
            "snapshot-7",
            Some("document-cursor-2"),
            None,
            true,
            true,
        ),
        Err(GetAuthoritativeGlobalGraphError::InvalidInput)
    );
}

#[test]
fn global_graph_continuation_rejects_invalid_workspace_revision_and_snapshot_values() {
    for (workspace, revision, snapshot) in [
        (" ", "revision-1", "snapshot-1"),
        ("workspace-1", "\n", "snapshot-1"),
        ("workspace-1", "revision-1", ""),
    ] {
        assert_eq!(
            GlobalGraphContinuationState::new(
                workspace, revision, snapshot, None, None, false, false,
            ),
            Err(GetAuthoritativeGlobalGraphError::InvalidInput)
        );
    }
}
