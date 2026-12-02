use cabinet_domain::workspace::WorkspaceId;

pub trait CurrentWorkspaceCatalog {
    fn list_current_workspaces(
        &self,
        limit: usize,
    ) -> Result<Vec<WorkspaceId>, CurrentWorkspaceCatalogError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrentWorkspaceCatalogError {
    InvalidLimit,
    LimitExceeded,
    StorageUnavailable,
    CorruptedRecord,
}
