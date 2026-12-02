use cabinet_domain::capture_note::{
    CaptureFacts, CaptureInboxMetadata, CaptureOrigin, CaptureTimestamp,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::version::VersionId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_query::{
    CaptureInboxMetadataPage, CaptureInboxMetadataPageReader, CaptureInboxQueryError,
};
use cabinet_ports::current_document_version::{
    CurrentDocumentVersionPointerError, CurrentDocumentVersionPointerPort,
};
use cabinet_usecases::list_inbox::{ListInboxInput, ListInboxUsecase};

struct MetadataIndex(Vec<CaptureInboxMetadata>);

#[test]
fn inbox_cache_limit_error_is_not_collapsed_into_a_generic_index_failure() {
    struct OversizedIndex;
    impl CaptureInboxMetadataPageReader for OversizedIndex {
        fn list_inbox_metadata(&self, _: &WorkspaceId, _: Option<&str>,
            _: Option<cabinet_domain::capture_note::CaptureInboxStatus>, _: usize)
            -> Result<CaptureInboxMetadataPage, CaptureInboxQueryError> {
            Err(CaptureInboxQueryError::LimitExceeded)
        }
    }
    let error = ListInboxUsecase::new().execute(
        ListInboxInput::new("workspace-1", None, None, 1), &OversizedIndex, &CurrentDocuments(vec![]),
    ).map(|_| ()).unwrap_err();
    assert_eq!(format!("{error:?}"), "CacheLimitExceeded");
}

impl CaptureInboxMetadataPageReader for MetadataIndex {
    fn list_inbox_metadata(
        &self,
        _: &WorkspaceId,
        _: Option<&str>,
        _: Option<cabinet_domain::capture_note::CaptureInboxStatus>,
        _: usize,
    ) -> Result<CaptureInboxMetadataPage, CaptureInboxQueryError> {
        Ok(CaptureInboxMetadataPage::new(self.0.clone(), None))
    }
}

struct CurrentDocuments(Vec<DocumentId>);
impl CurrentDocumentVersionPointerPort for CurrentDocuments {
    fn load_current_version(
        &self,
        _: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<Option<VersionId>, CurrentDocumentVersionPointerError> {
        Ok(self
            .0
            .iter()
            .any(|current| current == document)
            .then(|| VersionId::new("current-v1").unwrap()))
    }
    fn compare_and_set_current_version(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
        _: Option<&VersionId>,
        _: VersionId,
    ) -> Result<(), CurrentDocumentVersionPointerError> {
        unreachable!()
    }
}

fn metadata(document: &str, time: i64) -> CaptureInboxMetadata {
    CaptureInboxMetadata::pending(CaptureFacts::new(
        DocumentOperationId::new(&format!("op-{document}")).unwrap(),
        DocumentId::new(document).unwrap(),
        CaptureTimestamp::new(time).unwrap(),
        CaptureOrigin::GlobalShortcut,
    ))
}

#[test]
fn lists_only_metadata_with_a_live_current_document_pointer() {
    let usecase = ListInboxUsecase::new();
    let index = MetadataIndex(vec![metadata("deleted", 20), metadata("current", 10)]);
    let pointers = CurrentDocuments(vec![DocumentId::new("current").unwrap()]);

    let output = usecase
        .execute(
            ListInboxInput::new("workspace-1", None, None, 20),
            &index,
            &pointers,
        )
        .unwrap();

    assert_eq!(output.items().len(), 1);
    assert_eq!(output.items()[0].captured_at().as_unix_millis(), 10);
}

#[test]
fn rejects_invalid_workspace_and_unbounded_limit_before_port_io() {
    let usecase = ListInboxUsecase::new();
    let index = MetadataIndex(vec![]);
    let pointers = CurrentDocuments(vec![]);

    assert!(
        usecase
            .execute(ListInboxInput::new("", None, None, 20), &index, &pointers)
            .is_err()
    );
    assert!(
        usecase
            .execute(
                ListInboxInput::new("workspace-1", None, None, 0),
                &index,
                &pointers
            )
            .is_err()
    );
}

#[test]
fn rejects_an_index_page_that_is_not_newest_first() {
    let usecase = ListInboxUsecase::new();
    let index = MetadataIndex(vec![metadata("older", 10), metadata("newer", 20)]);
    let pointers = CurrentDocuments(vec![
        DocumentId::new("older").unwrap(),
        DocumentId::new("newer").unwrap(),
    ]);

    assert!(
        usecase
            .execute(
                ListInboxInput::new("workspace-1", None, None, 20),
                &index,
                &pointers
            )
            .is_err()
    );
}
