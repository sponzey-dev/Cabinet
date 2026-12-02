use cabinet_domain::capture_note::{CaptureInboxCompletionKind, CaptureMetadataRevision};
use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata::{
    CaptureInboxMetadataCompareAndReplace, CaptureInboxMetadataRepositoryError,
    CaptureInboxMetadataRepositoryPort,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompleteInboxItemInput {
    workspace_id: String,
    document_id: String,
    expected_revision: u64,
}

impl CompleteInboxItemInput {
    pub fn new(workspace_id: &str, document_id: &str, expected_revision: u64) -> Self {
        Self {
            workspace_id: workspace_id.to_string(),
            document_id: document_id.to_string(),
            expected_revision,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompleteInboxItemOutcomeKind {
    Applied,
    AlreadyProcessed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompleteInboxItemOutput {
    kind: CompleteInboxItemOutcomeKind,
    revision: CaptureMetadataRevision,
}

impl CompleteInboxItemOutput {
    pub const fn kind(&self) -> CompleteInboxItemOutcomeKind {
        self.kind
    }

    pub const fn revision(&self) -> CaptureMetadataRevision {
        self.revision
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompleteInboxItemError {
    InvalidInput,
    NotFound,
    StaleRevision,
    MetadataUnavailable,
}

impl CompleteInboxItemError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "complete_inbox_item.invalid_input",
            Self::NotFound => "complete_inbox_item.not_found",
            Self::StaleRevision => "complete_inbox_item.stale_revision",
            Self::MetadataUnavailable => "complete_inbox_item.metadata_unavailable",
        }
    }
}

pub struct CompleteInboxItemUsecase;

impl CompleteInboxItemUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute<R: CaptureInboxMetadataRepositoryPort>(
        &self,
        input: CompleteInboxItemInput,
        repository: &mut R,
    ) -> Result<CompleteInboxItemOutput, CompleteInboxItemError> {
        let workspace_id = WorkspaceId::new(&input.workspace_id)
            .map_err(|_| CompleteInboxItemError::InvalidInput)?;
        let document_id = DocumentId::new(&input.document_id)
            .map_err(|_| CompleteInboxItemError::InvalidInput)?;
        let expected_revision = CaptureMetadataRevision::new(input.expected_revision)
            .map_err(|_| CompleteInboxItemError::InvalidInput)?;
        let current = repository
            .load_current(&workspace_id, &document_id)
            .map_err(map_repository_error)?
            .ok_or(CompleteInboxItemError::NotFound)?;
        let completed = current
            .complete(expected_revision)
            .map_err(|_| CompleteInboxItemError::StaleRevision)?;

        if completed.kind() == CaptureInboxCompletionKind::AlreadyProcessed {
            return Ok(CompleteInboxItemOutput {
                kind: CompleteInboxItemOutcomeKind::AlreadyProcessed,
                revision: completed.metadata().revision(),
            });
        }

        match repository
            .compare_and_replace(
                &workspace_id,
                &document_id,
                expected_revision,
                completed.metadata().clone(),
            )
            .map_err(map_repository_error)?
        {
            CaptureInboxMetadataCompareAndReplace::Applied => Ok(CompleteInboxItemOutput {
                kind: CompleteInboxItemOutcomeKind::Applied,
                revision: completed.metadata().revision(),
            }),
            CaptureInboxMetadataCompareAndReplace::Missing => Err(CompleteInboxItemError::NotFound),
            CaptureInboxMetadataCompareAndReplace::StaleRevision => {
                Err(CompleteInboxItemError::StaleRevision)
            }
        }
    }
}

const fn map_repository_error(
    error: CaptureInboxMetadataRepositoryError,
) -> CompleteInboxItemError {
    match error {
        CaptureInboxMetadataRepositoryError::StorageUnavailable
        | CaptureInboxMetadataRepositoryError::CorruptedRecord => {
            CompleteInboxItemError::MetadataUnavailable
        }
    }
}
