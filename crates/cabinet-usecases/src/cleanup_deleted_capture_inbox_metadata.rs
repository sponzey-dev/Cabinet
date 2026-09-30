use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata_deletion::{
    CaptureInboxMetadataDelete, CaptureInboxMetadataDeletionPort,
};

pub struct CleanupDeletedCaptureInboxMetadataInput {
    workspace_id: String,
    document_id: String,
}
impl CleanupDeletedCaptureInboxMetadataInput {
    pub fn new(workspace_id: &str, document_id: &str) -> Self {
        Self {
            workspace_id: workspace_id.to_string(),
            document_id: document_id.to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanupDeletedCaptureInboxMetadataOutcome {
    Deleted,
    NoCaptureMetadata,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanupDeletedCaptureInboxMetadataError {
    InvalidInput,
    RecoveryRequired,
}
pub struct CleanupDeletedCaptureInboxMetadataUsecase;
impl CleanupDeletedCaptureInboxMetadataUsecase {
    pub const fn new() -> Self {
        Self
    }
    pub fn execute<P: CaptureInboxMetadataDeletionPort>(
        &self,
        input: CleanupDeletedCaptureInboxMetadataInput,
        port: &mut P,
    ) -> Result<CleanupDeletedCaptureInboxMetadataOutcome, CleanupDeletedCaptureInboxMetadataError>
    {
        let workspace = WorkspaceId::new(&input.workspace_id)
            .map_err(|_| CleanupDeletedCaptureInboxMetadataError::InvalidInput)?;
        let document = DocumentId::new(&input.document_id)
            .map_err(|_| CleanupDeletedCaptureInboxMetadataError::InvalidInput)?;
        match port
            .delete_capture_inbox_metadata(&workspace, &document)
            .map_err(|_| CleanupDeletedCaptureInboxMetadataError::RecoveryRequired)?
        {
            CaptureInboxMetadataDelete::Deleted => {
                Ok(CleanupDeletedCaptureInboxMetadataOutcome::Deleted)
            }
            CaptureInboxMetadataDelete::Missing => {
                Ok(CleanupDeletedCaptureInboxMetadataOutcome::NoCaptureMetadata)
            }
        }
    }
}
