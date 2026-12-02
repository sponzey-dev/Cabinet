use cabinet_domain::capture_note::{CaptureCommitReceipt, CaptureFacts, CaptureNoteOperationState};
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureNoteOperationStateRecord {
    workspace_id: WorkspaceId,
    facts: CaptureFacts,
    state: CaptureNoteOperationState,
    commit_receipt: Option<CaptureCommitReceipt>,
}

impl CaptureNoteOperationStateRecord {
    pub const fn new(
        workspace_id: WorkspaceId,
        facts: CaptureFacts,
        state: CaptureNoteOperationState,
    ) -> Self {
        Self {
            workspace_id,
            facts,
            state,
            commit_receipt: None,
        }
    }

    pub const fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    pub const fn facts(&self) -> &CaptureFacts {
        &self.facts
    }

    pub const fn state(&self) -> CaptureNoteOperationState {
        self.state
    }

    pub fn with_commit_receipt(mut self, receipt: CaptureCommitReceipt) -> Self {
        self.commit_receipt = Some(receipt);
        self
    }

    pub const fn commit_receipt(&self) -> Option<&CaptureCommitReceipt> {
        self.commit_receipt.as_ref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureNoteOperationStateUpsert {
    Created,
    Existing(CaptureNoteOperationStateRecord),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteOperationStateCompareAndReplace {
    Applied,
    Missing,
    StaleState,
}

pub trait CaptureNoteOperationStatePort {
    fn create(
        &mut self,
        record: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateUpsert, CaptureNoteOperationStateRepositoryError>;

    fn load(
        &self,
        workspace_id: &WorkspaceId,
        operation_id: &DocumentOperationId,
    ) -> Result<Option<CaptureNoteOperationStateRecord>, CaptureNoteOperationStateRepositoryError>;

    fn compare_and_replace(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &DocumentOperationId,
        expected_state: CaptureNoteOperationState,
        replacement: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateCompareAndReplace, CaptureNoteOperationStateRepositoryError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteOperationStateRepositoryError {
    StorageUnavailable,
    CorruptedRecord,
}

impl CaptureNoteOperationStateRepositoryError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::StorageUnavailable => "capture_note_operation_state.storage_unavailable",
            Self::CorruptedRecord => "capture_note_operation_state.corrupted_record",
        }
    }
}
