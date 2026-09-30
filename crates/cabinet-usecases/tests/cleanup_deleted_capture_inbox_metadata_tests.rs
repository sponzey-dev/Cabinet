use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata_deletion::{
    CaptureInboxMetadataDelete, CaptureInboxMetadataDeletionError, CaptureInboxMetadataDeletionPort,
};
use cabinet_usecases::cleanup_deleted_capture_inbox_metadata::{
    CleanupDeletedCaptureInboxMetadataError, CleanupDeletedCaptureInboxMetadataInput,
    CleanupDeletedCaptureInboxMetadataOutcome, CleanupDeletedCaptureInboxMetadataUsecase,
};

struct Fake {
    result: Result<CaptureInboxMetadataDelete, CaptureInboxMetadataDeletionError>,
    calls: usize,
}
impl CaptureInboxMetadataDeletionPort for Fake {
    fn delete_capture_inbox_metadata(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
    ) -> Result<CaptureInboxMetadataDelete, CaptureInboxMetadataDeletionError> {
        self.calls += 1;
        self.result
    }
}

#[test]
fn deletes_capture_metadata_or_treats_missing_metadata_as_an_idempotent_noop() {
    let usecase = CleanupDeletedCaptureInboxMetadataUsecase::new();
    let mut deleted = Fake {
        result: Ok(CaptureInboxMetadataDelete::Deleted),
        calls: 0,
    };
    assert_eq!(
        usecase.execute(
            CleanupDeletedCaptureInboxMetadataInput::new("workspace-1", "doc-1"),
            &mut deleted
        ),
        Ok(CleanupDeletedCaptureInboxMetadataOutcome::Deleted)
    );
    let mut missing = Fake {
        result: Ok(CaptureInboxMetadataDelete::Missing),
        calls: 0,
    };
    assert_eq!(
        usecase.execute(
            CleanupDeletedCaptureInboxMetadataInput::new("workspace-1", "doc-1"),
            &mut missing
        ),
        Ok(CleanupDeletedCaptureInboxMetadataOutcome::NoCaptureMetadata)
    );
}

#[test]
fn fails_recovery_required_after_delete_when_cleanup_cannot_be_durably_completed() {
    let usecase = CleanupDeletedCaptureInboxMetadataUsecase::new();
    let mut failing = Fake {
        result: Err(CaptureInboxMetadataDeletionError::StorageUnavailable),
        calls: 0,
    };
    assert_eq!(
        usecase.execute(
            CleanupDeletedCaptureInboxMetadataInput::new("workspace-1", "doc-1"),
            &mut failing
        ),
        Err(CleanupDeletedCaptureInboxMetadataError::RecoveryRequired)
    );
    assert_eq!(failing.calls, 1);
}
