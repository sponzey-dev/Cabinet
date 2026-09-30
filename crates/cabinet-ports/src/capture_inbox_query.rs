use cabinet_domain::capture_note::{CaptureInboxMetadata, CaptureInboxStatus};
use cabinet_domain::workspace::WorkspaceId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureInboxMetadataPage {
    records: Vec<CaptureInboxMetadata>,
    next_cursor: Option<String>,
}

impl CaptureInboxMetadataPage {
    pub fn new(records: Vec<CaptureInboxMetadata>, next_cursor: Option<String>) -> Self {
        Self {
            records,
            next_cursor,
        }
    }
    pub fn records(&self) -> &[CaptureInboxMetadata] {
        &self.records
    }
    pub fn next_cursor(&self) -> Option<&str> {
        self.next_cursor.as_deref()
    }
}

pub trait CaptureInboxMetadataPageReader {
    fn list_inbox_metadata(
        &self,
        workspace_id: &WorkspaceId,
        cursor: Option<&str>,
        status: Option<CaptureInboxStatus>,
        limit: usize,
    ) -> Result<CaptureInboxMetadataPage, CaptureInboxQueryError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureInboxQueryError {
    InvalidCursor,
    InvalidLimit,
    LimitExceeded,
    StorageUnavailable,
    CorruptedRecord,
}
