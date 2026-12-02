use cabinet_domain::capture_note::CaptureFacts;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_note_journal::{
    CaptureNoteJournalClaim, CaptureNoteJournalError, CaptureNoteJournalPort,
    CaptureNoteJournalRecord,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureNoteClaimInput {
    workspace_id: String,
    facts: CaptureFacts,
}

impl CaptureNoteClaimInput {
    pub fn new(workspace_id: &str, facts: CaptureFacts) -> Self {
        Self {
            workspace_id: workspace_id.to_string(),
            facts,
        }
    }

    pub const fn facts(&self) -> &CaptureFacts {
        &self.facts
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteClaimOutcomeKind {
    Claimed,
    Replayed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureNoteClaimOutput {
    kind: CaptureNoteClaimOutcomeKind,
    facts: CaptureFacts,
}

impl CaptureNoteClaimOutput {
    pub const fn kind(&self) -> CaptureNoteClaimOutcomeKind {
        self.kind
    }

    pub const fn facts(&self) -> &CaptureFacts {
        &self.facts
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteClaimError {
    InvalidInput,
    OperationConflict,
    JournalUnavailable,
}

impl CaptureNoteClaimError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "claim_capture_note.invalid_input",
            Self::OperationConflict => "claim_capture_note.operation_conflict",
            Self::JournalUnavailable => "claim_capture_note.journal_unavailable",
        }
    }
}

pub struct ClaimCaptureNoteUsecase;

impl ClaimCaptureNoteUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute<J: CaptureNoteJournalPort>(
        &self,
        input: CaptureNoteClaimInput,
        journal: &mut J,
    ) -> Result<CaptureNoteClaimOutput, CaptureNoteClaimError> {
        let workspace_id = WorkspaceId::new(&input.workspace_id)
            .map_err(|_| CaptureNoteClaimError::InvalidInput)?;
        let expected = CaptureNoteJournalRecord::new(workspace_id, input.facts);

        match journal.claim(expected.clone()).map_err(map_journal_error)? {
            CaptureNoteJournalClaim::Claimed => Ok(CaptureNoteClaimOutput {
                kind: CaptureNoteClaimOutcomeKind::Claimed,
                facts: expected.facts().clone(),
            }),
            CaptureNoteJournalClaim::Existing(existing) if existing == expected => {
                Ok(CaptureNoteClaimOutput {
                    kind: CaptureNoteClaimOutcomeKind::Replayed,
                    facts: existing.facts().clone(),
                })
            }
            CaptureNoteJournalClaim::Existing(_) => Err(CaptureNoteClaimError::OperationConflict),
        }
    }
}

const fn map_journal_error(error: CaptureNoteJournalError) -> CaptureNoteClaimError {
    match error {
        CaptureNoteJournalError::StorageUnavailable | CaptureNoteJournalError::CorruptedRecord => {
            CaptureNoteClaimError::JournalUnavailable
        }
    }
}
