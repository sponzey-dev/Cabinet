use cabinet_domain::capture_note::CaptureFacts;
use cabinet_domain::workspace::WorkspaceId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureNoteJournalRecord {
    workspace_id: WorkspaceId,
    facts: CaptureFacts,
}

impl CaptureNoteJournalRecord {
    pub const fn new(workspace_id: WorkspaceId, facts: CaptureFacts) -> Self {
        Self {
            workspace_id,
            facts,
        }
    }

    pub const fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    pub const fn facts(&self) -> &CaptureFacts {
        &self.facts
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureNoteJournalClaim {
    Claimed,
    Existing(CaptureNoteJournalRecord),
}

pub trait CaptureNoteJournalPort {
    fn claim(
        &mut self,
        record: CaptureNoteJournalRecord,
    ) -> Result<CaptureNoteJournalClaim, CaptureNoteJournalError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteJournalError {
    StorageUnavailable,
    CorruptedRecord,
}

impl CaptureNoteJournalError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::StorageUnavailable => "capture_note_journal.storage_unavailable",
            Self::CorruptedRecord => "capture_note_journal.corrupted_record",
        }
    }
}
