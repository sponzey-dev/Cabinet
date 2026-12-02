use cabinet_domain::capture_note::{CaptureFacts, CaptureInboxMetadata};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata::{
    CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryError,
    CaptureInboxMetadataRepositoryPort,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordCaptureInboxMetadataInput {
    workspace_id: String,
    facts: CaptureFacts,
}

impl RecordCaptureInboxMetadataInput {
    pub fn new(workspace_id: &str, facts: CaptureFacts) -> Self {
        Self {
            workspace_id: workspace_id.to_string(),
            facts,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordCaptureInboxMetadataOutcomeKind {
    Created,
    Replayed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordCaptureInboxMetadataOutput {
    kind: RecordCaptureInboxMetadataOutcomeKind,
    metadata: CaptureInboxMetadata,
}

impl RecordCaptureInboxMetadataOutput {
    pub const fn kind(&self) -> RecordCaptureInboxMetadataOutcomeKind {
        self.kind
    }

    pub const fn metadata(&self) -> &CaptureInboxMetadata {
        &self.metadata
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordCaptureInboxMetadataError {
    InvalidInput,
    MetadataConflict,
    MetadataUnavailable,
}

impl RecordCaptureInboxMetadataError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "record_capture_inbox_metadata.invalid_input",
            Self::MetadataConflict => "record_capture_inbox_metadata.metadata_conflict",
            Self::MetadataUnavailable => "record_capture_inbox_metadata.metadata_unavailable",
        }
    }
}

pub struct RecordCaptureInboxMetadataUsecase;

impl RecordCaptureInboxMetadataUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute<R: CaptureInboxMetadataRepositoryPort>(
        &self,
        input: RecordCaptureInboxMetadataInput,
        repository: &mut R,
    ) -> Result<RecordCaptureInboxMetadataOutput, RecordCaptureInboxMetadataError> {
        let workspace_id = WorkspaceId::new(&input.workspace_id)
            .map_err(|_| RecordCaptureInboxMetadataError::InvalidInput)?;
        let expected = CaptureInboxMetadata::pending(input.facts);

        match repository
            .create_pending(&workspace_id, expected.clone())
            .map_err(map_repository_error)?
        {
            CaptureInboxMetadataCreate::Created => Ok(RecordCaptureInboxMetadataOutput {
                kind: RecordCaptureInboxMetadataOutcomeKind::Created,
                metadata: expected,
            }),
            CaptureInboxMetadataCreate::Existing(existing) if existing == expected => {
                Ok(RecordCaptureInboxMetadataOutput {
                    kind: RecordCaptureInboxMetadataOutcomeKind::Replayed,
                    metadata: existing,
                })
            }
            CaptureInboxMetadataCreate::Existing(_) => {
                Err(RecordCaptureInboxMetadataError::MetadataConflict)
            }
        }
    }
}

const fn map_repository_error(
    error: CaptureInboxMetadataRepositoryError,
) -> RecordCaptureInboxMetadataError {
    match error {
        CaptureInboxMetadataRepositoryError::StorageUnavailable
        | CaptureInboxMetadataRepositoryError::CorruptedRecord => {
            RecordCaptureInboxMetadataError::MetadataUnavailable
        }
    }
}
