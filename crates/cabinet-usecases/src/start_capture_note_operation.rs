use cabinet_domain::capture_note::{CaptureFacts, CaptureNoteOperationState};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_note_journal::CaptureNoteJournalPort;
use cabinet_ports::capture_note_operation_state::{
    CaptureNoteOperationStatePort, CaptureNoteOperationStateRecord,
    CaptureNoteOperationStateRepositoryError, CaptureNoteOperationStateUpsert,
};

use crate::claim_capture_note::{
    CaptureNoteClaimError, CaptureNoteClaimInput, ClaimCaptureNoteUsecase,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartCaptureNoteOperationInput {
    workspace_id: String,
    facts: CaptureFacts,
}

impl StartCaptureNoteOperationInput {
    pub fn new(workspace_id: &str, facts: CaptureFacts) -> Self {
        Self {
            workspace_id: workspace_id.to_string(),
            facts,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartCaptureNoteOperationOutcomeKind {
    Started,
    Replayed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartCaptureNoteOperationOutput {
    kind: StartCaptureNoteOperationOutcomeKind,
    state: CaptureNoteOperationState,
}

impl StartCaptureNoteOperationOutput {
    pub const fn kind(&self) -> StartCaptureNoteOperationOutcomeKind {
        self.kind
    }
    pub const fn state(&self) -> CaptureNoteOperationState {
        self.state
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartCaptureNoteOperationError {
    InvalidInput,
    OperationConflict,
    JournalUnavailable,
    RecoveryRequired,
}

impl StartCaptureNoteOperationError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "start_capture_note_operation.invalid_input",
            Self::OperationConflict => "start_capture_note_operation.operation_conflict",
            Self::JournalUnavailable => "start_capture_note_operation.journal_unavailable",
            Self::RecoveryRequired => "start_capture_note_operation.recovery_required",
        }
    }
}

pub struct StartCaptureNoteOperationUsecase;

impl StartCaptureNoteOperationUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute<J: CaptureNoteJournalPort, S: CaptureNoteOperationStatePort>(
        &self,
        input: StartCaptureNoteOperationInput,
        journal: &mut J,
        state_port: &mut S,
    ) -> Result<StartCaptureNoteOperationOutput, StartCaptureNoteOperationError> {
        let workspace_id = WorkspaceId::new(&input.workspace_id)
            .map_err(|_| StartCaptureNoteOperationError::InvalidInput)?;
        let claimed = ClaimCaptureNoteUsecase::new()
            .execute(
                CaptureNoteClaimInput::new(&input.workspace_id, input.facts),
                journal,
            )
            .map_err(map_claim_error)?;
        let expected = CaptureNoteOperationStateRecord::new(
            workspace_id,
            claimed.facts().clone(),
            CaptureNoteOperationState::Draft,
        );
        match state_port
            .create(expected.clone())
            .map_err(map_state_error)?
        {
            CaptureNoteOperationStateUpsert::Created => Ok(StartCaptureNoteOperationOutput {
                kind: StartCaptureNoteOperationOutcomeKind::Started,
                state: CaptureNoteOperationState::Draft,
            }),
            CaptureNoteOperationStateUpsert::Existing(existing)
                if existing.workspace_id() == expected.workspace_id()
                    && existing.facts() == expected.facts() =>
            {
                Ok(StartCaptureNoteOperationOutput {
                    kind: StartCaptureNoteOperationOutcomeKind::Replayed,
                    state: existing.state(),
                })
            }
            CaptureNoteOperationStateUpsert::Existing(_) => {
                Err(StartCaptureNoteOperationError::OperationConflict)
            }
        }
    }
}

const fn map_claim_error(error: CaptureNoteClaimError) -> StartCaptureNoteOperationError {
    match error {
        CaptureNoteClaimError::InvalidInput => StartCaptureNoteOperationError::InvalidInput,
        CaptureNoteClaimError::OperationConflict => {
            StartCaptureNoteOperationError::OperationConflict
        }
        CaptureNoteClaimError::JournalUnavailable => {
            StartCaptureNoteOperationError::JournalUnavailable
        }
    }
}

const fn map_state_error(
    _error: CaptureNoteOperationStateRepositoryError,
) -> StartCaptureNoteOperationError {
    StartCaptureNoteOperationError::RecoveryRequired
}
