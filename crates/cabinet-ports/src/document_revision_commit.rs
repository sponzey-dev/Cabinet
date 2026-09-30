use cabinet_domain::document_revision::{
    DocumentMutationKind, DocumentOperationId, DocumentOperationIdentity,
};
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};

use crate::version_store::VersionRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentRevisionCommitRequest {
    identity: DocumentOperationIdentity,
    record: VersionRecord,
}

impl DocumentRevisionCommitRequest {
    pub fn new(
        identity: DocumentOperationIdentity,
        record: VersionRecord,
    ) -> Result<Self, DocumentRevisionCommitError> {
        if identity.document_id() != record.document_id() {
            return Err(DocumentRevisionCommitError::IdentityMismatch);
        }
        Ok(Self { identity, record })
    }

    pub const fn identity(&self) -> &DocumentOperationIdentity {
        &self.identity
    }

    pub const fn record(&self) -> &VersionRecord {
        &self.record
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentRevisionCommitResult {
    version_id: VersionId,
    revision_number: DocumentRevisionNumber,
}

impl DocumentRevisionCommitResult {
    pub const fn new(version_id: VersionId, revision_number: DocumentRevisionNumber) -> Self {
        Self {
            version_id,
            revision_number,
        }
    }

    pub const fn version_id(&self) -> &VersionId {
        &self.version_id
    }

    pub const fn revision_number(&self) -> DocumentRevisionNumber {
        self.revision_number
    }
}

pub trait DocumentRevisionCommitPort {
    fn commit_revision(
        &mut self,
        request: DocumentRevisionCommitRequest,
    ) -> Result<DocumentRevisionCommitResult, DocumentRevisionCommitError>;
}

pub trait DocumentRevisionRecoveryPort {
    fn recover_revision(
        &mut self,
        identity: DocumentOperationIdentity,
    ) -> Result<DocumentRevisionCommitResult, DocumentRevisionCommitError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentRevisionCommitError {
    IdentityMismatch,
    Conflict,
    StorageUnavailable,
    RecoveryRequired,
}

impl DocumentRevisionCommitError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::IdentityMismatch => "document_revision_commit.identity_mismatch",
            Self::Conflict => "document_revision_commit.conflict",
            Self::StorageUnavailable => "document_revision_commit.storage_unavailable",
            Self::RecoveryRequired => "document_revision_commit.recovery_required",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Durable operation outcome; a published version may still require current-projection recovery.
pub enum DocumentOperationJournalState {
    Claimed,
    Committed,
    RecoveryRequired,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentOperationTerminalFailure {
    Conflict,
    InvalidRequest,
}

impl DocumentOperationTerminalFailure {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Conflict => "document_operation.conflict",
            Self::InvalidRequest => "document_operation.invalid_request",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Preserves one immutable operation identity with exactly one legal lifecycle outcome.
pub struct DocumentOperationJournalRecord {
    identity: DocumentOperationIdentity,
    outcome: DocumentOperationJournalOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum DocumentOperationJournalOutcome {
    Claimed,
    Committed(DocumentRevisionCommitResult),
    RecoveryRequired(DocumentRevisionCommitResult),
    Failed(DocumentOperationTerminalFailure),
}

impl DocumentOperationJournalRecord {
    pub const fn claimed(identity: DocumentOperationIdentity) -> Self {
        Self {
            identity,
            outcome: DocumentOperationJournalOutcome::Claimed,
        }
    }

    pub fn complete(
        mut self,
        result: DocumentRevisionCommitResult,
    ) -> Result<Self, DocumentOperationJournalError> {
        if !matches!(&self.outcome, DocumentOperationJournalOutcome::Claimed) {
            return Err(DocumentOperationJournalError::AlreadyCompleted);
        }
        self.outcome = DocumentOperationJournalOutcome::Committed(result);
        Ok(self)
    }

    pub fn fail(
        mut self,
        failure: DocumentOperationTerminalFailure,
    ) -> Result<Self, DocumentOperationJournalError> {
        if !matches!(&self.outcome, DocumentOperationJournalOutcome::Claimed) {
            return Err(DocumentOperationJournalError::AlreadyCompleted);
        }
        self.outcome = DocumentOperationJournalOutcome::Failed(failure);
        Ok(self)
    }

    /// Records a published restore version as nonterminal before current projections are applied.
    /// A crash after this write can recover the exact version without reporting success.
    pub fn record_recovery_required(
        mut self,
        result: DocumentRevisionCommitResult,
    ) -> Result<Self, DocumentOperationJournalError> {
        if self.identity.kind() != DocumentMutationKind::Restore {
            return Err(DocumentOperationJournalError::IdentityConflict);
        }
        if !matches!(&self.outcome, DocumentOperationJournalOutcome::Claimed) {
            return Err(DocumentOperationJournalError::AlreadyCompleted);
        }
        self.outcome = DocumentOperationJournalOutcome::RecoveryRequired(result);
        Ok(self)
    }

    /// Retains the committed version identity while withholding terminal success until restore projections converge.
    pub fn require_recovery(mut self) -> Result<Self, DocumentOperationJournalError> {
        if self.identity.kind() != DocumentMutationKind::Restore {
            return Err(DocumentOperationJournalError::IdentityConflict);
        }
        self.outcome = match self.outcome {
            DocumentOperationJournalOutcome::Committed(result)
            | DocumentOperationJournalOutcome::RecoveryRequired(result) => {
                DocumentOperationJournalOutcome::RecoveryRequired(result)
            }
            DocumentOperationJournalOutcome::Claimed
            | DocumentOperationJournalOutcome::Failed(_) => {
                return Err(DocumentOperationJournalError::NotClaimed);
            }
        };
        Ok(self)
    }

    /// Closes a previously incomplete restore attempt only after durable current readback succeeds.
    pub fn finish_recovery(mut self) -> Result<Self, DocumentOperationJournalError> {
        self.outcome = match self.outcome {
            DocumentOperationJournalOutcome::RecoveryRequired(result) => {
                DocumentOperationJournalOutcome::Committed(result)
            }
            DocumentOperationJournalOutcome::Claimed
            | DocumentOperationJournalOutcome::Committed(_)
            | DocumentOperationJournalOutcome::Failed(_) => {
                return Err(DocumentOperationJournalError::AlreadyCompleted);
            }
        };
        Ok(self)
    }

    pub const fn identity(&self) -> &DocumentOperationIdentity {
        &self.identity
    }

    pub const fn state(&self) -> DocumentOperationJournalState {
        match &self.outcome {
            DocumentOperationJournalOutcome::Claimed => DocumentOperationJournalState::Claimed,
            DocumentOperationJournalOutcome::Committed(_) => {
                DocumentOperationJournalState::Committed
            }
            DocumentOperationJournalOutcome::RecoveryRequired(_) => {
                DocumentOperationJournalState::RecoveryRequired
            }
            DocumentOperationJournalOutcome::Failed(_) => DocumentOperationJournalState::Failed,
        }
    }

    pub const fn result(&self) -> Option<&DocumentRevisionCommitResult> {
        match &self.outcome {
            DocumentOperationJournalOutcome::Committed(result)
            | DocumentOperationJournalOutcome::RecoveryRequired(result) => Some(result),
            DocumentOperationJournalOutcome::Claimed
            | DocumentOperationJournalOutcome::Failed(_) => None,
        }
    }

    pub const fn failure(&self) -> Option<DocumentOperationTerminalFailure> {
        match &self.outcome {
            DocumentOperationJournalOutcome::Failed(failure) => Some(*failure),
            DocumentOperationJournalOutcome::Claimed
            | DocumentOperationJournalOutcome::Committed(_)
            | DocumentOperationJournalOutcome::RecoveryRequired(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentOperationJournalClaim {
    Claimed,
    Existing(DocumentOperationJournalRecord),
}

pub trait DocumentOperationJournalPort {
    fn load_operation(
        &self,
        operation_id: &DocumentOperationId,
    ) -> Result<Option<DocumentOperationJournalRecord>, DocumentOperationJournalError>;

    fn claim_operation(
        &mut self,
        identity: DocumentOperationIdentity,
    ) -> Result<DocumentOperationJournalClaim, DocumentOperationJournalError>;

    fn complete_operation(
        &mut self,
        operation_id: &DocumentOperationId,
        result: DocumentRevisionCommitResult,
    ) -> Result<(), DocumentOperationJournalError>;

    fn fail_operation(
        &mut self,
        operation_id: &DocumentOperationId,
        failure: DocumentOperationTerminalFailure,
    ) -> Result<(), DocumentOperationJournalError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentOperationJournalError {
    IdentityConflict,
    NotClaimed,
    AlreadyCompleted,
    StorageUnavailable,
    CorruptedJournal,
}

impl DocumentOperationJournalError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::IdentityConflict => "document_operation_journal.identity_conflict",
            Self::NotClaimed => "document_operation_journal.not_claimed",
            Self::AlreadyCompleted => "document_operation_journal.already_completed",
            Self::StorageUnavailable => "document_operation_journal.storage_unavailable",
            Self::CorruptedJournal => "document_operation_journal.corrupted",
        }
    }
}
