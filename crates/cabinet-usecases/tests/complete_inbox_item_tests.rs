use cabinet_domain::capture_note::{
    CaptureFacts, CaptureInboxMetadata, CaptureMetadataRevision, CaptureOrigin, CaptureTimestamp,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata::{
    CaptureInboxMetadataCompareAndReplace, CaptureInboxMetadataCreate,
    CaptureInboxMetadataRepositoryError, CaptureInboxMetadataRepositoryPort,
};
use cabinet_usecases::complete_inbox_item::{
    CompleteInboxItemError, CompleteInboxItemInput, CompleteInboxItemOutcomeKind,
    CompleteInboxItemUsecase,
};

#[derive(Default)]
struct FakeMetadataRepository {
    metadata: Option<CaptureInboxMetadata>,
    unavailable: bool,
}

impl CaptureInboxMetadataRepositoryPort for FakeMetadataRepository {
    fn create_pending(
        &mut self,
        _workspace_id: &WorkspaceId,
        metadata: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryError> {
        if self.unavailable {
            return Err(CaptureInboxMetadataRepositoryError::StorageUnavailable);
        }
        match self.metadata.clone() {
            Some(existing) => Ok(CaptureInboxMetadataCreate::Existing(existing)),
            None => {
                self.metadata = Some(metadata);
                Ok(CaptureInboxMetadataCreate::Created)
            }
        }
    }

    fn load_current(
        &self,
        _workspace_id: &WorkspaceId,
        _document_id: &DocumentId,
    ) -> Result<Option<CaptureInboxMetadata>, CaptureInboxMetadataRepositoryError> {
        if self.unavailable {
            return Err(CaptureInboxMetadataRepositoryError::StorageUnavailable);
        }
        Ok(self.metadata.clone())
    }

    fn compare_and_replace(
        &mut self,
        _workspace_id: &WorkspaceId,
        _document_id: &DocumentId,
        expected_revision: CaptureMetadataRevision,
        replacement: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCompareAndReplace, CaptureInboxMetadataRepositoryError> {
        if self.unavailable {
            return Err(CaptureInboxMetadataRepositoryError::StorageUnavailable);
        }
        match self.metadata.as_ref() {
            None => Ok(CaptureInboxMetadataCompareAndReplace::Missing),
            Some(current) if current.revision() != expected_revision => {
                Ok(CaptureInboxMetadataCompareAndReplace::StaleRevision)
            }
            Some(_) => {
                self.metadata = Some(replacement);
                Ok(CaptureInboxMetadataCompareAndReplace::Applied)
            }
        }
    }
}

fn pending_metadata() -> CaptureInboxMetadata {
    CaptureInboxMetadata::pending(CaptureFacts::new(
        DocumentOperationId::new("capture-op-1").expect("operation"),
        DocumentId::new("document-1").expect("document"),
        CaptureTimestamp::new(42).expect("time"),
        CaptureOrigin::GlobalShortcut,
    ))
}

fn input(revision: u64) -> CompleteInboxItemInput {
    CompleteInboxItemInput::new("workspace-1", "document-1", revision)
}

#[test]
fn completes_pending_metadata_with_compare_and_replace_only() {
    let usecase = CompleteInboxItemUsecase::new();
    let mut repository = FakeMetadataRepository {
        metadata: Some(pending_metadata()),
        ..FakeMetadataRepository::default()
    };

    let output = usecase
        .execute(input(1), &mut repository)
        .expect("completed");
    assert_eq!(output.kind(), CompleteInboxItemOutcomeKind::Applied);
    assert_eq!(output.revision().as_u64(), 2);
    assert_eq!(
        repository
            .metadata
            .expect("stored")
            .facts()
            .document_id()
            .as_str(),
        "document-1"
    );
}

#[test]
fn repeats_processed_completion_without_a_second_metadata_revision() {
    let usecase = CompleteInboxItemUsecase::new();
    let processed = pending_metadata()
        .complete(CaptureMetadataRevision::initial())
        .expect("processed")
        .metadata()
        .clone();
    let mut repository = FakeMetadataRepository {
        metadata: Some(processed),
        ..FakeMetadataRepository::default()
    };

    let output = usecase
        .execute(input(2), &mut repository)
        .expect("replayed");
    assert_eq!(
        output.kind(),
        CompleteInboxItemOutcomeKind::AlreadyProcessed
    );
    assert_eq!(output.revision().as_u64(), 2);
}

#[test]
fn rejects_missing_stale_invalid_and_unavailable_metadata_without_document_mutation() {
    let usecase = CompleteInboxItemUsecase::new();
    let mut missing = FakeMetadataRepository::default();
    assert_eq!(
        usecase.execute(input(1), &mut missing),
        Err(CompleteInboxItemError::NotFound),
    );

    let mut stale = FakeMetadataRepository {
        metadata: Some(pending_metadata()),
        ..FakeMetadataRepository::default()
    };
    assert_eq!(
        usecase.execute(input(2), &mut stale),
        Err(CompleteInboxItemError::StaleRevision),
    );

    let mut unavailable = FakeMetadataRepository {
        unavailable: true,
        ..FakeMetadataRepository::default()
    };
    assert_eq!(
        usecase.execute(input(1), &mut unavailable),
        Err(CompleteInboxItemError::MetadataUnavailable),
    );
    assert_eq!(
        usecase.execute(
            CompleteInboxItemInput::new("workspace-1", "document-1", 0),
            &mut missing
        ),
        Err(CompleteInboxItemError::InvalidInput),
    );
}
