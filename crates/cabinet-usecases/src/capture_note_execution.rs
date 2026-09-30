use cabinet_domain::capture_note::{
    CaptureCommitReceipt, CaptureFacts, CaptureNoteEvent, CaptureNoteOperationState,
};
use cabinet_domain::document::{DocumentBody, DocumentBodyPolicy, DocumentId};
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryPort;
use cabinet_ports::capture_note_execution::{
    CaptureNoteCanonicalReadback, CaptureNoteCanonicalReadbackPort, CaptureNoteCommittedDocument,
    CaptureNoteDocumentCommitPort, CaptureNoteDocumentCommitRequest,
    CaptureNoteProjectionHandoffPort,
};
use cabinet_ports::capture_note_journal::CaptureNoteJournalPort;
use cabinet_ports::capture_note_operation_state::{
    CaptureNoteOperationStateCompareAndReplace, CaptureNoteOperationStatePort,
    CaptureNoteOperationStateRecord,
};

use crate::advance_capture_note_operation::{
    AdvanceCaptureNoteOperationInput, AdvanceCaptureNoteOperationUsecase,
};
use crate::record_capture_inbox_metadata::{
    RecordCaptureInboxMetadataInput, RecordCaptureInboxMetadataUsecase,
};
use crate::resume_capture_note_recovery::{
    ResumeCaptureNoteRecoveryInput, ResumeCaptureNoteRecoveryUsecase,
};
use crate::start_capture_note_operation::{
    StartCaptureNoteOperationError, StartCaptureNoteOperationInput,
    StartCaptureNoteOperationUsecase,
};

pub const CAPTURE_NOTE_MAX_BODY_BYTES: usize = 65_536;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureNoteInput {
    workspace_id: String,
    facts: CaptureFacts,
    markdown: String,
}

impl CaptureNoteInput {
    pub fn new(workspace_id: &str, facts: CaptureFacts, markdown: &str) -> Self {
        Self {
            workspace_id: workspace_id.to_string(),
            facts,
            markdown: markdown.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureNoteOutput {
    document_id: DocumentId,
    version_id: VersionId,
    revision_number: DocumentRevisionNumber,
}

impl CaptureNoteOutput {
    pub const fn document_id(&self) -> &DocumentId {
        &self.document_id
    }
    pub const fn version_id(&self) -> &VersionId {
        &self.version_id
    }
    pub const fn revision_number(&self) -> DocumentRevisionNumber {
        self.revision_number
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteError {
    InvalidInput,
    OperationConflict,
    JournalUnavailable,
    RecoveryRequired,
}

impl CaptureNoteError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "capture_note.invalid_input",
            Self::OperationConflict => "capture_note.operation_conflict",
            Self::JournalUnavailable => "capture_note.journal_unavailable",
            Self::RecoveryRequired => "capture_note.recovery_required",
        }
    }
}

pub struct CaptureNoteUsecase {
    body_policy: DocumentBodyPolicy,
}

impl CaptureNoteUsecase {
    pub fn new() -> Self {
        Self {
            body_policy: DocumentBodyPolicy::new(CAPTURE_NOTE_MAX_BODY_BYTES)
                .expect("constant policy"),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn execute<J, S, M, X>(
        &self,
        input: CaptureNoteInput,
        journal: &mut J,
        state: &mut S,
        metadata: &mut M,
        execution: &mut X,
    ) -> Result<CaptureNoteOutput, CaptureNoteError>
    where
        J: CaptureNoteJournalPort,
        S: CaptureNoteOperationStatePort,
        M: CaptureInboxMetadataRepositoryPort,
        X: CaptureNoteDocumentCommitPort
            + CaptureNoteProjectionHandoffPort
            + CaptureNoteCanonicalReadbackPort,
    {
        let workspace =
            WorkspaceId::new(&input.workspace_id).map_err(|_| CaptureNoteError::InvalidInput)?;
        if input.markdown.trim().is_empty() {
            return Err(CaptureNoteError::InvalidInput);
        }
        let body = DocumentBody::new(&input.markdown, self.body_policy)
            .map_err(|_| CaptureNoteError::InvalidInput)?;
        let facts = input.facts;
        let started = StartCaptureNoteOperationUsecase::new()
            .execute(
                StartCaptureNoteOperationInput::new(&input.workspace_id, facts.clone()),
                journal,
                state,
            )
            .map_err(map_start_error)?;
        if started.state() == CaptureNoteOperationState::RecoveryRequired {
            ResumeCaptureNoteRecoveryUsecase::new()
                .execute(
                    ResumeCaptureNoteRecoveryInput::new(&input.workspace_id, facts.clone()),
                    state,
                    metadata,
                    execution,
                )
                .map_err(|_| CaptureNoteError::RecoveryRequired)?;
            let receipt = state
                .load(&workspace, facts.operation_id())
                .map_err(|_| CaptureNoteError::RecoveryRequired)?
                .and_then(|record| record.commit_receipt().cloned())
                .ok_or(CaptureNoteError::RecoveryRequired)?;
            return Ok(output(
                facts.document_id().clone(),
                CaptureNoteCommittedDocument::new(
                    receipt.version_id().clone(),
                    receipt.revision_number(),
                ),
            ));
        }
        if started.state() != CaptureNoteOperationState::Draft {
            return Err(CaptureNoteError::RecoveryRequired);
        }

        self.advance(
            &input.workspace_id,
            &facts,
            CaptureNoteEvent::ValidationRequested,
            state,
        )?;
        self.advance(
            &input.workspace_id,
            &facts,
            CaptureNoteEvent::ValidationSucceeded,
            state,
        )?;
        self.advance(
            &input.workspace_id,
            &facts,
            CaptureNoteEvent::ClaimPersisted,
            state,
        )?;
        let committed = match execution.commit_canonical_markdown(
            CaptureNoteDocumentCommitRequest::new(workspace.clone(), facts.clone(), body),
        ) {
            Ok(committed) => committed,
            Err(_) => {
                return self.recover(
                    &input.workspace_id,
                    &facts,
                    CaptureNoteEvent::DocumentCommitFailed,
                    state,
                );
            }
        };
        self.persist_commit_receipt(&workspace, &facts, &committed, state)?;
        self.advance(
            &input.workspace_id,
            &facts,
            CaptureNoteEvent::DocumentCommitted,
            state,
        )?;
        if RecordCaptureInboxMetadataUsecase::new()
            .execute(
                RecordCaptureInboxMetadataInput::new(&input.workspace_id, facts.clone()),
                metadata,
            )
            .is_err()
        {
            return self.recover(
                &input.workspace_id,
                &facts,
                CaptureNoteEvent::MetadataRecordFailed,
                state,
            );
        }
        self.advance(
            &input.workspace_id,
            &facts,
            CaptureNoteEvent::MetadataRecorded,
            state,
        )?;
        if execution
            .handoff_projection(&workspace, &facts, &committed)
            .is_err()
        {
            return self.recover(
                &input.workspace_id,
                &facts,
                CaptureNoteEvent::ProjectionHandoffFailed,
                state,
            );
        }
        self.advance(
            &input.workspace_id,
            &facts,
            CaptureNoteEvent::ProjectionHandoffSecured,
            state,
        )?;
        match execution.verify_canonical_readback(&workspace, &facts, &committed) {
            Ok(CaptureNoteCanonicalReadback::Verified) => self.advance(
                &input.workspace_id,
                &facts,
                CaptureNoteEvent::CanonicalReadbackMatched,
                state,
            )?,
            Ok(
                CaptureNoteCanonicalReadback::Missing | CaptureNoteCanonicalReadback::Mismatched,
            )
            | Err(_) => {
                return self.recover(
                    &input.workspace_id,
                    &facts,
                    CaptureNoteEvent::CanonicalReadbackFailed,
                    state,
                );
            }
        };
        Ok(output(facts.document_id().clone(), committed))
    }

    fn advance<S: CaptureNoteOperationStatePort>(
        &self,
        workspace: &str,
        facts: &CaptureFacts,
        event: CaptureNoteEvent,
        state: &mut S,
    ) -> Result<(), CaptureNoteError> {
        AdvanceCaptureNoteOperationUsecase::new()
            .execute(
                AdvanceCaptureNoteOperationInput::new(
                    workspace,
                    facts.operation_id().as_str(),
                    event,
                ),
                state,
            )
            .map(|_| ())
            .map_err(|_| CaptureNoteError::RecoveryRequired)
    }

    fn persist_commit_receipt<S: CaptureNoteOperationStatePort>(
        &self,
        workspace: &WorkspaceId,
        facts: &CaptureFacts,
        committed: &CaptureNoteCommittedDocument,
        state: &mut S,
    ) -> Result<(), CaptureNoteError> {
        let current = state
            .load(workspace, facts.operation_id())
            .map_err(|_| CaptureNoteError::RecoveryRequired)?
            .ok_or(CaptureNoteError::RecoveryRequired)?;
        if current.workspace_id() != workspace
            || current.facts() != facts
            || current.state() != CaptureNoteOperationState::CommittingDocument
        {
            return Err(CaptureNoteError::RecoveryRequired);
        }
        let receipt =
            CaptureCommitReceipt::new(committed.version_id().clone(), committed.revision_number());
        let replacement = CaptureNoteOperationStateRecord::new(
            workspace.clone(),
            facts.clone(),
            CaptureNoteOperationState::CommittingDocument,
        )
        .with_commit_receipt(receipt);
        match state
            .compare_and_replace(
                workspace,
                facts.operation_id(),
                CaptureNoteOperationState::CommittingDocument,
                replacement,
            )
            .map_err(|_| CaptureNoteError::RecoveryRequired)?
        {
            CaptureNoteOperationStateCompareAndReplace::Applied => Ok(()),
            CaptureNoteOperationStateCompareAndReplace::Missing
            | CaptureNoteOperationStateCompareAndReplace::StaleState => {
                Err(CaptureNoteError::RecoveryRequired)
            }
        }
    }

    fn recover<S: CaptureNoteOperationStatePort, T>(
        &self,
        workspace: &str,
        facts: &CaptureFacts,
        event: CaptureNoteEvent,
        state: &mut S,
    ) -> Result<T, CaptureNoteError> {
        let _ = self.advance(workspace, facts, event, state);
        Err(CaptureNoteError::RecoveryRequired)
    }
}

impl Default for CaptureNoteUsecase {
    fn default() -> Self {
        Self::new()
    }
}

fn output(document_id: DocumentId, committed: CaptureNoteCommittedDocument) -> CaptureNoteOutput {
    CaptureNoteOutput {
        document_id,
        version_id: committed.version_id().clone(),
        revision_number: committed.revision_number(),
    }
}

const fn map_start_error(error: StartCaptureNoteOperationError) -> CaptureNoteError {
    match error {
        StartCaptureNoteOperationError::InvalidInput => CaptureNoteError::InvalidInput,
        StartCaptureNoteOperationError::OperationConflict => CaptureNoteError::OperationConflict,
        StartCaptureNoteOperationError::JournalUnavailable => CaptureNoteError::JournalUnavailable,
        StartCaptureNoteOperationError::RecoveryRequired => CaptureNoteError::RecoveryRequired,
    }
}
