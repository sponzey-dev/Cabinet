use cabinet_domain::capture_note::{CaptureFacts, CaptureNoteEvent, CaptureNoteOperationState};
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
        self.execute_at_checkpoint(input, CaptureNoteOperationState::Draft, journal, state_port)
    }

    // Only the validated Capture execution path may start at commit intent.
    // Public Start retains its Draft contract; existing records are never reset.
    pub(crate) fn execute_for_validated_capture<J: CaptureNoteJournalPort, S: CaptureNoteOperationStatePort>(
        &self,
        input: StartCaptureNoteOperationInput,
        journal: &mut J,
        state_port: &mut S,
    ) -> Result<StartCaptureNoteOperationOutput, StartCaptureNoteOperationError> {
        let checkpoint = commit_intent_state(CaptureNoteOperationState::Draft)?;
        let result = self.execute_at_checkpoint(input.clone(), checkpoint, journal, state_port);
        if matches!(result, Err(StartCaptureNoteOperationError::RecoveryRequired)) {
            let workspace = WorkspaceId::new(&input.workspace_id)
                .map_err(|_| StartCaptureNoteOperationError::InvalidInput)?;
            // Preserve the prior retryable Draft on a definite pre-publication
            // failure. Unknown/corrupt or ambiguously published state must not
            // be overwritten. create remains create-if-absent under the port.
            if matches!(state_port.load(&workspace, input.facts.operation_id()), Ok(None)) {
                let _ = state_port.create(CaptureNoteOperationStateRecord::new(
                    workspace, input.facts, CaptureNoteOperationState::Draft,
                ));
            }
        }
        result
    }

    fn execute_at_checkpoint<J: CaptureNoteJournalPort, S: CaptureNoteOperationStatePort>(
        &self,
        input: StartCaptureNoteOperationInput,
        checkpoint: CaptureNoteOperationState,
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
            checkpoint,
        );
        match state_port
            .create(expected.clone())
            .map_err(map_state_error)?
        {
            CaptureNoteOperationStateUpsert::Created => Ok(StartCaptureNoteOperationOutput {
                kind: StartCaptureNoteOperationOutcomeKind::Started,
                state: checkpoint,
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

pub(crate) fn commit_intent_state(
    current: CaptureNoteOperationState,
) -> Result<CaptureNoteOperationState, StartCaptureNoteOperationError> {
    use CaptureNoteOperationState::{Draft, Validating, Claiming};
    let events = [CaptureNoteEvent::ValidationRequested,
        CaptureNoteEvent::ValidationSucceeded, CaptureNoteEvent::ClaimPersisted];
    let remaining = match current {
        Draft => &events[..],
        Validating => &events[1..],
        Claiming => &events[2..],
        _ => return Err(StartCaptureNoteOperationError::RecoveryRequired),
    };
    let mut next = current;
    for event in remaining {
        next = cabinet_domain::capture_note::transition_capture_note(next, *event)
            .map_err(|_| StartCaptureNoteOperationError::RecoveryRequired)?.next_state;
    }
    Ok(next)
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
