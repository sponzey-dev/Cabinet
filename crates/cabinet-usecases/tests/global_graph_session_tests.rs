use cabinet_usecases::global_graph_session::{
    GlobalGraphCatalog, GlobalGraphSession, GlobalGraphSessionError,
};

#[test]
fn global_graph_session_tracks_document_and_relation_cursors_independently() {
    let started = GlobalGraphSession::start("revision-7").unwrap();
    let documents_done = started
        .apply_page(GlobalGraphCatalog::Documents, "revision-7", None)
        .unwrap();
    assert!(documents_done.documents_exhausted());
    assert!(!documents_done.relations_exhausted());
    assert_eq!(
        documents_done.complete("revision-7"),
        Err(GlobalGraphSessionError::CatalogIncomplete)
    );

    let relations_continue = documents_done
        .apply_page(
            GlobalGraphCatalog::Relations,
            "revision-7",
            Some("relation-cursor-1"),
        )
        .unwrap();
    assert_eq!(
        relations_continue.relation_cursor(),
        Some("relation-cursor-1")
    );
    assert_eq!(relations_continue.document_cursor(), None);
}

#[test]
fn global_graph_session_completes_only_after_both_catalogs_exhaust_at_one_revision() {
    let session = GlobalGraphSession::start("revision-9")
        .unwrap()
        .apply_page(
            GlobalGraphCatalog::Documents,
            "revision-9",
            Some("document-cursor-1"),
        )
        .unwrap()
        .apply_page(GlobalGraphCatalog::Relations, "revision-9", None)
        .unwrap()
        .apply_page(GlobalGraphCatalog::Documents, "revision-9", None)
        .unwrap();

    let completed = session.complete("revision-9").unwrap();
    assert_eq!(completed.source_revision(), "revision-9");
}

#[test]
fn global_graph_session_rejects_revision_change_without_advancing_a_cursor() {
    let started = GlobalGraphSession::start("revision-1").unwrap();
    assert_eq!(
        started.clone().apply_page(
            GlobalGraphCatalog::Documents,
            "revision-2",
            Some("document-cursor-1"),
        ),
        Err(GlobalGraphSessionError::RevisionChanged)
    );
    assert_eq!(started.document_cursor(), None);
    assert!(!started.documents_exhausted());
}

#[test]
fn global_graph_session_rejects_invalid_revision_and_cursor_values() {
    assert_eq!(
        GlobalGraphSession::start(" "),
        Err(GlobalGraphSessionError::InvalidInput)
    );
    assert_eq!(
        GlobalGraphSession::start("revision-1").unwrap().apply_page(
            GlobalGraphCatalog::Relations,
            "revision-1",
            Some("\n")
        ),
        Err(GlobalGraphSessionError::InvalidInput)
    );
}
