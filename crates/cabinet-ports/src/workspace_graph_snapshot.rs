use cabinet_domain::workspace::WorkspaceId;

use crate::document_repository::CurrentDocumentPage;
use crate::graph_projection::WorkspaceGraphProjectionPage;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceGraphSnapshot {
    source_revision: String,
    identity: String,
}

impl WorkspaceGraphSnapshot {
    pub fn new(source_revision: &str, identity: &str) -> Result<Self, WorkspaceGraphSnapshotError> {
        validate_opaque_value(source_revision)?;
        validate_opaque_value(identity)?;
        Ok(Self {
            source_revision: source_revision.to_string(),
            identity: identity.to_string(),
        })
    }

    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }

    pub fn identity(&self) -> &str {
        &self.identity
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceGraphSnapshotValidity {
    Current,
    Expired,
}

pub trait WorkspaceGraphSnapshotPort {
    fn open_snapshot(
        &self,
        workspace_id: &WorkspaceId,
    ) -> Result<WorkspaceGraphSnapshot, WorkspaceGraphSnapshotError>;

    fn list_current_documents(
        &self,
        workspace_id: &WorkspaceId,
        snapshot: &WorkspaceGraphSnapshot,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<CurrentDocumentPage, WorkspaceGraphSnapshotError>;

    fn list_graph_projections(
        &self,
        workspace_id: &WorkspaceId,
        snapshot: &WorkspaceGraphSnapshot,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<WorkspaceGraphProjectionPage, WorkspaceGraphSnapshotError>;

    fn verify_snapshot(
        &self,
        workspace_id: &WorkspaceId,
        snapshot: &WorkspaceGraphSnapshot,
    ) -> Result<WorkspaceGraphSnapshotValidity, WorkspaceGraphSnapshotError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceGraphSnapshotError {
    InvalidInput,
    StorageUnavailable,
    SnapshotExpired,
    CorruptedSnapshot,
}

impl WorkspaceGraphSnapshotError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "workspace_graph_snapshot.invalid_input",
            Self::StorageUnavailable => "workspace_graph_snapshot.storage_unavailable",
            Self::SnapshotExpired => "workspace_graph_snapshot.expired",
            Self::CorruptedSnapshot => "workspace_graph_snapshot.corrupted",
        }
    }
}

fn validate_opaque_value(value: &str) -> Result<(), WorkspaceGraphSnapshotError> {
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        return Err(WorkspaceGraphSnapshotError::InvalidInput);
    }
    Ok(())
}
