//! Bounded current-document workspace namespace discovery, never version/history inference.
//! Enumeration is read-only; a maintenance caller owns the whole-store snapshot authority.
//! The separate Search recovery catalog unions canonical metadata-only namespaces;
//! the original current-document catalog remains document-only.

use std::collections::BTreeSet;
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
    /// Receives an immutable bootstrap root; construction performs no I/O.
    pub fn new(app_data_root: PathBuf) -> Self {
        Self { app_data_root }
    }
}

impl CurrentWorkspaceCatalog for LocalCurrentWorkspaceCatalog {
    /// Returns complete current-document workspace identities or an error, not a
    /// partial prefix. Redirected parents/aliases fail closed; discovery stops at
    /// limit+1. This does not enumerate asset-only workspaces or acquire authority.
    fn list_current_workspaces(
        &self,
        limit: usize,
    ) -> Result<Vec<WorkspaceId>, CurrentWorkspaceCatalogError> {
        if limit == 0 {
            return Err(CurrentWorkspaceCatalogError::InvalidLimit);
        }
        if self.app_data_root.as_os_str().is_empty() {
            return Err(CurrentWorkspaceCatalogError::StorageUnavailable);
        }
        for path in [
            &self.app_data_root,
            &self.app_data_root.join("authoring-current"),
        ] {
            match fs::symlink_metadata(path) {
                Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => (),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
                Ok(_) => return Err(CurrentWorkspaceCatalogError::CorruptedRecord),
                Err(_) => return Err(CurrentWorkspaceCatalogError::StorageUnavailable),
            }
        }
        let entries = match fs::read_dir(self.app_data_root.join("authoring-current")) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(CurrentWorkspaceCatalogError::StorageUnavailable),
        };
        let mut workspaces = Vec::new();
        let mut seen = BTreeSet::new();
        for entry in entries {
            if workspaces.len() == limit {
                return Err(CurrentWorkspaceCatalogError::LimitExceeded);
            }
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
            let workspace = WorkspaceId::new(&decoded)
                .map_err(|_| CurrentWorkspaceCatalogError::CorruptedRecord)?;
            if !seen.insert(workspace.as_str().to_owned()) {
                return Err(CurrentWorkspaceCatalogError::CorruptedRecord);
            }
            workspaces.push(workspace);
        }
        workspaces.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        Ok(workspaces)
    }
}

/// Search maintenance input includes current-document and canonical asset-only workspaces.
/// Read-only union discovery is not a lease; callers retain whole-store authority.
pub struct LocalSearchRecoveryWorkspaceCatalog {
    app_data_root: PathBuf,
}

impl LocalSearchRecoveryWorkspaceCatalog {
    /// Construction performs no I/O and preserves the bootstrap namespace spelling.
    pub fn new(app_data_root: PathBuf) -> Self {
        Self { app_data_root }
    }
}

impl CurrentWorkspaceCatalog for LocalSearchRecoveryWorkspaceCatalog {
    fn list_current_workspaces(
        &self,
        limit: usize,
    ) -> Result<Vec<WorkspaceId>, CurrentWorkspaceCatalogError> {
        use crate::durable_asset_metadata_catalog::{
            AssetMetadataSnapshotError, DurableAssetMetadataCatalog,
        };
        let documents = LocalCurrentWorkspaceCatalog::new(self.app_data_root.clone())
            .list_current_workspaces(limit)?;
        let assets = DurableAssetMetadataCatalog::new(self.app_data_root.clone())
            .list_workspaces_complete(limit)
            .map_err(|error| match error {
                AssetMetadataSnapshotError::InvalidLimit => {
                    CurrentWorkspaceCatalogError::InvalidLimit
                }
                AssetMetadataSnapshotError::LimitExceeded => {
                    CurrentWorkspaceCatalogError::LimitExceeded
                }
                AssetMetadataSnapshotError::StorageUnavailable => {
                    CurrentWorkspaceCatalogError::StorageUnavailable
                }
                AssetMetadataSnapshotError::CorruptedRecord => {
                    CurrentWorkspaceCatalogError::CorruptedRecord
                }
            })?;
        let mut seen = BTreeSet::new();
        let mut workspaces = Vec::new();
        for workspace in documents.into_iter().chain(assets) {
            if !seen.insert(workspace.as_str().to_owned()) {
                continue;
            }
            if workspaces.len() == limit {
                return Err(CurrentWorkspaceCatalogError::LimitExceeded);
            }
            workspaces.push(workspace);
        }
        workspaces.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        Ok(workspaces)
    }
}
