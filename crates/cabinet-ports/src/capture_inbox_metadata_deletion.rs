use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureInboxMetadataDelete {
    Deleted,
    Missing,
}

pub trait CaptureInboxMetadataDeletionPort {
    fn delete_capture_inbox_metadata(
        &mut self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<CaptureInboxMetadataDelete, CaptureInboxMetadataDeletionError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureInboxMetadataDeletionError {
    StorageUnavailable,
    CorruptedRecord,
}
