use cabinet_domain::capture_note::{CaptureInboxMetadata, CaptureMetadataRevision};
use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureInboxMetadataCompareAndReplace {
    Applied,
    Missing,
    StaleRevision,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureInboxMetadataCreate {
    Created,
    Existing(CaptureInboxMetadata),
}

pub trait CaptureInboxMetadataRepositoryPort {
    fn create_pending(
        &mut self,
        workspace_id: &WorkspaceId,
        metadata: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryError>;

    fn load_current(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<Option<CaptureInboxMetadata>, CaptureInboxMetadataRepositoryError>;

    fn compare_and_replace(
        &mut self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
        expected_revision: CaptureMetadataRevision,
        replacement: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCompareAndReplace, CaptureInboxMetadataRepositoryError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureInboxMetadataRepositoryError {
    StorageUnavailable,
    CorruptedRecord,
}

impl CaptureInboxMetadataRepositoryError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::StorageUnavailable => "capture_inbox_metadata.storage_unavailable",
            Self::CorruptedRecord => "capture_inbox_metadata.corrupted_record",
        }
    }
}
