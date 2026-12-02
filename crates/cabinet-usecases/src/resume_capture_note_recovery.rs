use cabinet_domain::capture_note::{CaptureFacts, CaptureNoteEvent, CaptureNoteOperationState};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryPort;
use cabinet_ports::capture_note_execution::{
    CaptureNoteCanonicalReadback, CaptureNoteCanonicalReadbackPort, CaptureNoteCommittedDocument,
    CaptureNoteProjectionHandoffPort,
};
use cabinet_ports::capture_note_operation_state::CaptureNoteOperationStatePort;

use crate::advance_capture_note_operation::{
    AdvanceCaptureNoteOperationInput, AdvanceCaptureNoteOperationUsecase,
};
use crate::record_capture_inbox_metadata::{
    RecordCaptureInboxMetadataInput, RecordCaptureInboxMetadataUsecase,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumeCaptureNoteRecoveryInput {
    workspace_id: String,
    facts: CaptureFacts,
}

impl ResumeCaptureNoteRecoveryInput {
    pub fn new(workspace_id: &str, facts: CaptureFacts) -> Self {
        Self {
            workspace_id: workspace_id.to_string(),
            facts,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumeCaptureNoteRecoveryError {
    InvalidInput,
    NotRecoverable,
    RecoveryRequired,
}

pub struct ResumeCaptureNoteRecoveryUsecase;

impl ResumeCaptureNoteRecoveryUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute<S, M, X>(
        &self,
        input: ResumeCaptureNoteRecoveryInput,
        state: &mut S,
        metadata: &mut M,
        execution: &mut X,
    ) -> Result<(), ResumeCaptureNoteRecoveryError>
    where
        S: CaptureNoteOperationStatePort,
        M: CaptureInboxMetadataRepositoryPort,
        X: CaptureNoteProjectionHandoffPort + CaptureNoteCanonicalReadbackPort,
    {
        let workspace = WorkspaceId::new(&input.workspace_id)
            .map_err(|_| ResumeCaptureNoteRecoveryError::InvalidInput)?;
        let current = state
            .load(&workspace, input.facts.operation_id())
            .map_err(|_| ResumeCaptureNoteRecoveryError::RecoveryRequired)?
            .ok_or(ResumeCaptureNoteRecoveryError::NotRecoverable)?;
        if current.workspace_id() != &workspace
            || current.facts() != &input.facts
            || current.state() != CaptureNoteOperationState::RecoveryRequired
        {
            return Err(ResumeCaptureNoteRecoveryError::NotRecoverable);
        }
        let receipt = current
            .commit_receipt()
            .ok_or(ResumeCaptureNoteRecoveryError::NotRecoverable)?;
        let committed = CaptureNoteCommittedDocument::new(
            receipt.version_id().clone(),
            receipt.revision_number(),
        );
        RecordCaptureInboxMetadataUsecase::new()
            .execute(
                RecordCaptureInboxMetadataInput::new(&input.workspace_id, input.facts.clone()),
                metadata,
            )
            .map_err(|_| ResumeCaptureNoteRecoveryError::RecoveryRequired)?;
        self.advance(&input, CaptureNoteEvent::RepairRequested, state)?;
        if execution
            .handoff_projection(&workspace, &input.facts, &committed)
            .is_err()
        {
            return self.fail(&input, CaptureNoteEvent::ProjectionHandoffFailed, state);
        }
        self.advance(&input, CaptureNoteEvent::ProjectionHandoffSecured, state)?;
        match execution.verify_canonical_readback(&workspace, &input.facts, &committed) {
            Ok(CaptureNoteCanonicalReadback::Verified) => {
                self.advance(&input, CaptureNoteEvent::CanonicalReadbackMatched, state)
            }
            Ok(
                CaptureNoteCanonicalReadback::Missing | CaptureNoteCanonicalReadback::Mismatched,
            )
            | Err(_) => self.fail(&input, CaptureNoteEvent::CanonicalReadbackFailed, state),
        }
    }

    fn advance<S: CaptureNoteOperationStatePort>(
        &self,
        input: &ResumeCaptureNoteRecoveryInput,
        event: CaptureNoteEvent,
        state: &mut S,
    ) -> Result<(), ResumeCaptureNoteRecoveryError> {
        AdvanceCaptureNoteOperationUsecase::new()
            .execute(
                AdvanceCaptureNoteOperationInput::new(
                    &input.workspace_id,
                    input.facts.operation_id().as_str(),
                    event,
                ),
                state,
            )
            .map(|_| ())
            .map_err(|_| ResumeCaptureNoteRecoveryError::RecoveryRequired)
    }

    fn fail<S: CaptureNoteOperationStatePort>(
        &self,
        input: &ResumeCaptureNoteRecoveryInput,
        event: CaptureNoteEvent,
        state: &mut S,
    ) -> Result<(), ResumeCaptureNoteRecoveryError> {
        let _ = self.advance(input, event, state);
        Err(ResumeCaptureNoteRecoveryError::RecoveryRequired)
    }
}

impl Default for ResumeCaptureNoteRecoveryUsecase {
    fn default() -> Self {
        Self::new()
    }
}
