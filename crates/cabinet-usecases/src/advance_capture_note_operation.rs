use cabinet_domain::capture_note::{
    CaptureNoteEvent, CaptureNoteOperationError, CaptureNoteOperationTransition,
    transition_capture_note,
};
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_note_operation_state::{
    CaptureNoteOperationStateCompareAndReplace, CaptureNoteOperationStatePort,
    CaptureNoteOperationStateRecord, CaptureNoteOperationStateRepositoryError,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdvanceCaptureNoteOperationInput {
    workspace_id: String,
    operation_id: String,
    event: CaptureNoteEvent,
}

impl AdvanceCaptureNoteOperationInput {
    pub fn new(workspace_id: &str, operation_id: &str, event: CaptureNoteEvent) -> Self {
        Self {
            workspace_id: workspace_id.to_string(),
            operation_id: operation_id.to_string(),
            event,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdvanceCaptureNoteOperationOutput {
    transition: CaptureNoteOperationTransition,
}

impl AdvanceCaptureNoteOperationOutput {
    pub const fn transition(&self) -> CaptureNoteOperationTransition {
        self.transition
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvanceCaptureNoteOperationError {
    InvalidInput,
    NotFound,
    InvalidTransition,
    StaleState,
    StateUnavailable,
}

impl AdvanceCaptureNoteOperationError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "advance_capture_note_operation.invalid_input",
            Self::NotFound => "advance_capture_note_operation.not_found",
            Self::InvalidTransition => "advance_capture_note_operation.invalid_transition",
            Self::StaleState => "advance_capture_note_operation.stale_state",
            Self::StateUnavailable => "advance_capture_note_operation.state_unavailable",
        }
    }
}

pub struct AdvanceCaptureNoteOperationUsecase;

impl AdvanceCaptureNoteOperationUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute<P: CaptureNoteOperationStatePort>(
        &self,
        input: AdvanceCaptureNoteOperationInput,
        state_port: &mut P,
    ) -> Result<AdvanceCaptureNoteOperationOutput, AdvanceCaptureNoteOperationError> {
        let workspace_id = WorkspaceId::new(&input.workspace_id)
            .map_err(|_| AdvanceCaptureNoteOperationError::InvalidInput)?;
        let operation_id = DocumentOperationId::new(&input.operation_id)
            .map_err(|_| AdvanceCaptureNoteOperationError::InvalidInput)?;
        let current = state_port
            .load(&workspace_id, &operation_id)
            .map_err(map_repository_error)?
            .ok_or(AdvanceCaptureNoteOperationError::NotFound)?;
        if current.workspace_id() != &workspace_id
            || current.facts().operation_id() != &operation_id
        {
            return Err(AdvanceCaptureNoteOperationError::StateUnavailable);
        }
        if input.event == CaptureNoteEvent::DocumentCommitRetryRequested
            && current.commit_receipt().is_some()
        {
            return Err(AdvanceCaptureNoteOperationError::InvalidTransition);
        }
        let transition =
            transition_capture_note(current.state(), input.event).map_err(map_transition_error)?;
        let mut replacement = CaptureNoteOperationStateRecord::new(
            workspace_id.clone(),
            current.facts().clone(),
            transition.next_state,
        );
        if let Some(receipt) = current.commit_receipt() {
            replacement = replacement.with_commit_receipt(receipt.clone());
        }

        match state_port
            .compare_and_replace(&workspace_id, &operation_id, current.state(), replacement)
            .map_err(map_repository_error)?
        {
            CaptureNoteOperationStateCompareAndReplace::Applied => {
                Ok(AdvanceCaptureNoteOperationOutput { transition })
            }
            CaptureNoteOperationStateCompareAndReplace::Missing => {
                Err(AdvanceCaptureNoteOperationError::NotFound)
            }
            CaptureNoteOperationStateCompareAndReplace::StaleState => {
                Err(AdvanceCaptureNoteOperationError::StaleState)
            }
        }
    }
}

const fn map_transition_error(
    _error: CaptureNoteOperationError,
) -> AdvanceCaptureNoteOperationError {
    AdvanceCaptureNoteOperationError::InvalidTransition
}

const fn map_repository_error(
    _error: CaptureNoteOperationStateRepositoryError,
) -> AdvanceCaptureNoteOperationError {
    AdvanceCaptureNoteOperationError::StateUnavailable
}
