use std::fs;
use std::path::PathBuf;

use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::current_workspace_catalog::{
    CurrentWorkspaceCatalog, CurrentWorkspaceCatalogError,
};

use crate::local_current_document_projection_catalog::decode_document_segment;

#[derive(Debug, Clone)]
pub struct LocalCurrentWorkspaceCatalog {
    app_data_root: PathBuf,
}

impl LocalCurrentWorkspaceCatalog {
    pub fn new(app_data_root: PathBuf) -> Self {
        Self { app_data_root }
    }
}

impl CurrentWorkspaceCatalog for LocalCurrentWorkspaceCatalog {
    fn list_current_workspaces(
        &self,
        limit: usize,
    ) -> Result<Vec<WorkspaceId>, CurrentWorkspaceCatalogError> {
        if limit == 0 {
            return Err(CurrentWorkspaceCatalogError::InvalidLimit);
        }
        let entries = match fs::read_dir(self.app_data_root.join("authoring-current")) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(CurrentWorkspaceCatalogError::StorageUnavailable),
        };
        let mut workspaces = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|_| CurrentWorkspaceCatalogError::StorageUnavailable)?;
            let metadata = fs::symlink_metadata(entry.path())
                .map_err(|_| CurrentWorkspaceCatalogError::StorageUnavailable)?;
            if metadata.file_type().is_symlink() || !metadata.is_dir() {
                return Err(CurrentWorkspaceCatalogError::CorruptedRecord);
            }
            let encoded = entry
                .file_name()
                .into_string()
                .map_err(|_| CurrentWorkspaceCatalogError::CorruptedRecord)?;
            let decoded = decode_document_segment(&encoded)
                .map_err(|_| CurrentWorkspaceCatalogError::CorruptedRecord)?;
            workspaces.push(
                WorkspaceId::new(&decoded)
                    .map_err(|_| CurrentWorkspaceCatalogError::CorruptedRecord)?,
            );
        }
        workspaces.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        if workspaces.len() > limit {
            return Err(CurrentWorkspaceCatalogError::LimitExceeded);
        }
        Ok(workspaces)
    }
}
