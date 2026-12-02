use crate::document::DocumentId;
use crate::document_revision::DocumentOperationId;
use crate::version::{DocumentRevisionNumber, VersionId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureOrigin {
    GlobalShortcut,
    StatusBar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CaptureInboxStatus {
    #[default]
    Pending,
    Processed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureMetadataRevision(u64);

impl CaptureMetadataRevision {
    pub const fn initial() -> Self {
        Self(1)
    }

    pub fn new(value: u64) -> Result<Self, CaptureInboxMetadataError> {
        if value == 0 {
            return Err(CaptureInboxMetadataError::InvalidRevision);
        }
        Ok(Self(value))
    }

    pub const fn as_u64(self) -> u64 {
        self.0
    }

    fn next(self) -> Result<Self, CaptureInboxMetadataError> {
        self.0
            .checked_add(1)
            .map(Self)
            .ok_or(CaptureInboxMetadataError::RevisionExhausted)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureInboxMetadata {
    facts: CaptureFacts,
    status: CaptureInboxStatus,
    revision: CaptureMetadataRevision,
}

impl CaptureInboxMetadata {
    pub const fn pending(facts: CaptureFacts) -> Self {
        Self {
            facts,
            status: CaptureInboxStatus::Pending,
            revision: CaptureMetadataRevision::initial(),
        }
    }

    pub const fn facts(&self) -> &CaptureFacts {
        &self.facts
    }

    pub const fn status(&self) -> CaptureInboxStatus {
        self.status
    }

    pub const fn revision(&self) -> CaptureMetadataRevision {
        self.revision
    }

    pub fn complete(
        &self,
        expected_revision: CaptureMetadataRevision,
    ) -> Result<CaptureInboxCompletion, CaptureInboxMetadataError> {
        if expected_revision != self.revision {
            return Err(CaptureInboxMetadataError::StaleRevision);
        }
        match self.status {
            CaptureInboxStatus::Pending => Ok(CaptureInboxCompletion {
                kind: CaptureInboxCompletionKind::Applied,
                metadata: Self {
                    facts: self.facts.clone(),
                    status: CaptureInboxStatus::Processed,
                    revision: self.revision.next()?,
                },
            }),
            CaptureInboxStatus::Processed => Ok(CaptureInboxCompletion {
                kind: CaptureInboxCompletionKind::AlreadyProcessed,
                metadata: self.clone(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureInboxCompletionKind {
    Applied,
    AlreadyProcessed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureInboxCompletion {
    kind: CaptureInboxCompletionKind,
    metadata: CaptureInboxMetadata,
}

impl CaptureInboxCompletion {
    pub const fn kind(&self) -> CaptureInboxCompletionKind {
        self.kind
    }

    pub const fn metadata(&self) -> &CaptureInboxMetadata {
        &self.metadata
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureInboxMetadataError {
    InvalidRevision,
    RevisionExhausted,
    StaleRevision,
}

impl CaptureInboxMetadataError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidRevision => "capture_inbox.invalid_revision",
            Self::RevisionExhausted => "capture_inbox.revision_exhausted",
            Self::StaleRevision => "capture_inbox.stale_revision",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureTimestamp(i64);

impl CaptureTimestamp {
    pub fn new(unix_millis: i64) -> Result<Self, CaptureNoteFactsError> {
        if unix_millis < 0 {
            return Err(CaptureNoteFactsError::InvalidCapturedAt);
        }
        Ok(Self(unix_millis))
    }

    pub const fn as_unix_millis(self) -> i64 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureFacts {
    operation_id: DocumentOperationId,
    document_id: DocumentId,
    captured_at: CaptureTimestamp,
    origin: CaptureOrigin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureCommitReceipt {
    version_id: VersionId,
    revision_number: DocumentRevisionNumber,
}

impl CaptureCommitReceipt {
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

impl CaptureFacts {
    pub const fn new(
        operation_id: DocumentOperationId,
        document_id: DocumentId,
        captured_at: CaptureTimestamp,
        origin: CaptureOrigin,
    ) -> Self {
        Self {
            operation_id,
            document_id,
            captured_at,
            origin,
        }
    }

    pub const fn operation_id(&self) -> &DocumentOperationId {
        &self.operation_id
    }

    pub const fn document_id(&self) -> &DocumentId {
        &self.document_id
    }

    pub const fn captured_at(&self) -> CaptureTimestamp {
        self.captured_at
    }

    pub const fn origin(&self) -> CaptureOrigin {
        self.origin
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteFactsError {
    InvalidCapturedAt,
}

impl CaptureNoteFactsError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidCapturedAt => "capture_note.invalid_captured_at",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteOperationState {
    Draft,
    Validating,
    Claiming,
    CommittingDocument,
    RecordingMetadata,
    SecuringProjectionHandoff,
    VerifyingCanonicalReadback,
    Completed,
    Cancelled,
    Failed,
    RecoveryRequired,
}

impl CaptureNoteOperationState {
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled | Self::Failed)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteEvent {
    ValidationRequested,
    ValidationSucceeded,
    ValidationFailed,
    ClaimPersisted,
    ClaimFailed,
    DocumentCommitted,
    DocumentCommitFailed,
    /// Retry an exact idempotent commit only when no durable receipt exists.
    /// The application boundary must reject this event for receipt-bearing records.
    DocumentCommitRetryRequested,
    MetadataRecorded,
    MetadataRecordFailed,
    ProjectionHandoffSecured,
    ProjectionHandoffFailed,
    CanonicalReadbackMatched,
    CanonicalReadbackFailed,
    CancelRequested,
    RepairRequested,
    PermanentFailureRecorded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteOperationSideEffect {
    None,
    Validate,
    ClaimFacts,
    CommitDocument,
    RecordMetadata,
    SecureProjectionHandoff,
    VerifyCanonicalReadback,
    RepairAndVerify,
    DiscardDraft,
    PersistTerminalResult,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureNoteOperationTransition {
    pub previous_state: CaptureNoteOperationState,
    pub event: CaptureNoteEvent,
    pub next_state: CaptureNoteOperationState,
    pub side_effect: CaptureNoteOperationSideEffect,
    pub product_log_event: Option<&'static str>,
    pub error_code: Option<&'static str>,
    pub retryable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureNoteOperationError {
    InvalidTransition {
        state: CaptureNoteOperationState,
        event: CaptureNoteEvent,
    },
}

pub fn transition_capture_note(
    state: CaptureNoteOperationState,
    event: CaptureNoteEvent,
) -> Result<CaptureNoteOperationTransition, CaptureNoteOperationError> {
    use CaptureNoteEvent as E;
    use CaptureNoteOperationSideEffect as Fx;
    use CaptureNoteOperationState as S;

    let (next_state, side_effect, product_log_event, error_code, retryable) = match (state, event) {
        (S::Draft, E::ValidationRequested) => (
            S::Validating,
            Fx::Validate,
            Some("capture_note.started"),
            None,
            false,
        ),
        (S::Validating, E::ValidationSucceeded) => success(S::Claiming, Fx::ClaimFacts),
        (S::Claiming, E::ClaimPersisted) => success(S::CommittingDocument, Fx::CommitDocument),
        (S::CommittingDocument, E::DocumentCommitted) => {
            success(S::RecordingMetadata, Fx::RecordMetadata)
        }
        (S::RecordingMetadata, E::MetadataRecorded) => {
            success(S::SecuringProjectionHandoff, Fx::SecureProjectionHandoff)
        }
        (S::SecuringProjectionHandoff, E::ProjectionHandoffSecured) => {
            success(S::VerifyingCanonicalReadback, Fx::VerifyCanonicalReadback)
        }
        (S::VerifyingCanonicalReadback, E::CanonicalReadbackMatched) => (
            S::Completed,
            Fx::PersistTerminalResult,
            Some("capture_note.completed"),
            None,
            false,
        ),
        (S::Draft | S::Validating | S::Claiming, E::CancelRequested) => (
            S::Cancelled,
            Fx::DiscardDraft,
            Some("capture_note.cancelled"),
            None,
            false,
        ),
        (
            S::CommittingDocument
            | S::RecordingMetadata
            | S::SecuringProjectionHandoff
            | S::VerifyingCanonicalReadback,
            E::CancelRequested,
        ) => recovery(Fx::RepairAndVerify, "CAPTURE_POST_COMMIT_RECOVERY"),
        (S::Validating, E::ValidationFailed) => failed("CAPTURE_VALIDATION_FAILED"),
        (S::Claiming, E::ClaimFailed) => {
            recovery(Fx::RepairAndVerify, "CAPTURE_CLAIM_RECOVERY_REQUIRED")
        }
        (S::CommittingDocument, E::DocumentCommitFailed) => {
            recovery(Fx::RepairAndVerify, "CAPTURE_DOCUMENT_RECOVERY_REQUIRED")
        }
        (S::RecordingMetadata, E::MetadataRecordFailed) => {
            recovery(Fx::RepairAndVerify, "CAPTURE_METADATA_RECOVERY_REQUIRED")
        }
        (S::SecuringProjectionHandoff, E::ProjectionHandoffFailed) => {
            recovery(Fx::RepairAndVerify, "CAPTURE_PROJECTION_RECOVERY_REQUIRED")
        }
        (S::VerifyingCanonicalReadback, E::CanonicalReadbackFailed) => {
            recovery(Fx::RepairAndVerify, "CAPTURE_READBACK_RECOVERY_REQUIRED")
        }
        (S::RecoveryRequired, E::RepairRequested) => (
            S::SecuringProjectionHandoff,
            Fx::RepairAndVerify,
            None,
            None,
            true,
        ),
        (S::RecoveryRequired, E::DocumentCommitRetryRequested) => {
            (S::CommittingDocument, Fx::CommitDocument, None, None, true)
        }
        (S::Completed, E::CanonicalReadbackMatched) => replay(S::Completed),
        (S::Cancelled, E::CancelRequested) => replay(S::Cancelled),
        (S::Failed, E::PermanentFailureRecorded) => replay(S::Failed),
        _ => return Err(CaptureNoteOperationError::InvalidTransition { state, event }),
    };

    Ok(CaptureNoteOperationTransition {
        previous_state: state,
        event,
        next_state,
        side_effect,
        product_log_event,
        error_code,
        retryable,
    })
}

const fn success(
    state: CaptureNoteOperationState,
    side_effect: CaptureNoteOperationSideEffect,
) -> (
    CaptureNoteOperationState,
    CaptureNoteOperationSideEffect,
    Option<&'static str>,
    Option<&'static str>,
    bool,
) {
    (state, side_effect, None, None, false)
}

const fn failed(
    error_code: &'static str,
) -> (
    CaptureNoteOperationState,
    CaptureNoteOperationSideEffect,
    Option<&'static str>,
    Option<&'static str>,
    bool,
) {
    (
        CaptureNoteOperationState::Failed,
        CaptureNoteOperationSideEffect::DiscardDraft,
        Some("capture_note.failed"),
        Some(error_code),
        false,
    )
}

const fn recovery(
    side_effect: CaptureNoteOperationSideEffect,
    error_code: &'static str,
) -> (
    CaptureNoteOperationState,
    CaptureNoteOperationSideEffect,
    Option<&'static str>,
    Option<&'static str>,
    bool,
) {
    (
        CaptureNoteOperationState::RecoveryRequired,
        side_effect,
        Some("capture_note.recovery_required"),
        Some(error_code),
        true,
    )
}

const fn replay(
    state: CaptureNoteOperationState,
) -> (
    CaptureNoteOperationState,
    CaptureNoteOperationSideEffect,
    Option<&'static str>,
    Option<&'static str>,
    bool,
) {
    (
        state,
        CaptureNoteOperationSideEffect::None,
        None,
        None,
        false,
    )
}
