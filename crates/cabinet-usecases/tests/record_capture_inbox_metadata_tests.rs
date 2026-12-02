use cabinet_domain::capture_note::{CaptureFacts, CaptureOrigin, CaptureTimestamp};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata::{
    CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryError,
    CaptureInboxMetadataRepositoryPort,
};
use cabinet_usecases::record_capture_inbox_metadata::{
    RecordCaptureInboxMetadataError, RecordCaptureInboxMetadataInput,
    RecordCaptureInboxMetadataOutcomeKind, RecordCaptureInboxMetadataUsecase,
};

#[derive(Default)]
struct FakeMetadataRepository {
    stored: Option<cabinet_domain::capture_note::CaptureInboxMetadata>,
    unavailable: bool,
}

impl CaptureInboxMetadataRepositoryPort for FakeMetadataRepository {
    fn create_pending(
        &mut self,
        _workspace_id: &WorkspaceId,
        metadata: cabinet_domain::capture_note::CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryError> {
        if self.unavailable {
            return Err(CaptureInboxMetadataRepositoryError::StorageUnavailable);
        }
        match self.stored.clone() {
            Some(existing) => Ok(CaptureInboxMetadataCreate::Existing(existing)),
            None => {
                self.stored = Some(metadata);
                Ok(CaptureInboxMetadataCreate::Created)
            }
        }
    }

    fn load_current(
        &self,
        _workspace_id: &WorkspaceId,
        _document_id: &DocumentId,
    ) -> Result<
        Option<cabinet_domain::capture_note::CaptureInboxMetadata>,
        CaptureInboxMetadataRepositoryError,
    > {
        Ok(self.stored.clone())
    }

    fn compare_and_replace(
        &mut self,
        _workspace_id: &WorkspaceId,
        _document_id: &DocumentId,
        _expected_revision: cabinet_domain::capture_note::CaptureMetadataRevision,
        _replacement: cabinet_domain::capture_note::CaptureInboxMetadata,
    ) -> Result<
        cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataCompareAndReplace,
        CaptureInboxMetadataRepositoryError,
    > {
        unreachable!("not used by record test")
    }
}

fn input(document_id: &str, captured_at: i64) -> RecordCaptureInboxMetadataInput {
    RecordCaptureInboxMetadataInput::new(
        "workspace-1",
        CaptureFacts::new(
            DocumentOperationId::new("capture-op-1").expect("operation"),
            DocumentId::new(document_id).expect("document"),
            CaptureTimestamp::new(captured_at).expect("time"),
            CaptureOrigin::StatusBar,
        ),
    )
}

#[test]
fn records_pending_metadata_once_and_replays_the_exact_capture_facts() {
    let usecase = RecordCaptureInboxMetadataUsecase::new();
    let mut repository = FakeMetadataRepository::default();

    let created = usecase
        .execute(input("document-1", 42), &mut repository)
        .expect("created");
    assert_eq!(
        created.kind(),
        RecordCaptureInboxMetadataOutcomeKind::Created
    );
    assert_eq!(created.metadata().revision().as_u64(), 1);

    let replayed = usecase
        .execute(input("document-1", 42), &mut repository)
        .expect("replayed");
    assert_eq!(
        replayed.kind(),
        RecordCaptureInboxMetadataOutcomeKind::Replayed
    );
    assert_eq!(replayed.metadata(), created.metadata());
}

#[test]
fn rejects_conflicting_facts_and_storage_failure() {
    let usecase = RecordCaptureInboxMetadataUsecase::new();
    let mut repository = FakeMetadataRepository::default();
    usecase
        .execute(input("document-1", 42), &mut repository)
        .expect("created");

    assert_eq!(
        usecase.execute(input("document-2", 42), &mut repository),
        Err(RecordCaptureInboxMetadataError::MetadataConflict),
    );

    let mut unavailable = FakeMetadataRepository {
        unavailable: true,
        ..FakeMetadataRepository::default()
    };
    assert_eq!(
        usecase.execute(input("document-1", 42), &mut unavailable),
        Err(RecordCaptureInboxMetadataError::MetadataUnavailable),
    );
}
