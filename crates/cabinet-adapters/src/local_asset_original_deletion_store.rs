//! Current-publisher deletion/presence boundary. The usecase retains Root admission.
//! Metadata mutation remains a separate port effect; no original bytes are read for presence.
use crate::{
    durable_asset_metadata_catalog::DurableAssetMetadataCatalog,
    local_reference_snapshot_io::validate_directories,
};
use cabinet_domain::{asset::AssetId, workspace::WorkspaceId};
use cabinet_ports::{
    asset_metadata_catalog::AssetMetadataCatalog,
    asset_store::{AssetOriginalDeletionStore, AssetStoreError},
};
use std::{
    fs::{self, File},
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub struct LocalAssetOriginalDeletionStore {
    root: PathBuf,
}
impl LocalAssetOriginalDeletionStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
    fn object_path(&self, workspace: &WorkspaceId, asset: &AssetId) -> PathBuf {
        self.root
            .join("assets/objects")
            .join(hex(workspace.as_str()))
            .join(&asset.as_str()[..2])
            .join(format!("{}.bin", asset.as_str()))
    }
    fn remove_with_completion(
        &mut self,
        workspace: &WorkspaceId,
        asset: &AssetId,
        complete: impl FnOnce(&Path, &Path) -> Result<(), AssetStoreError>,
    ) -> Result<(), AssetStoreError> {
        let path = self.object_path(workspace, asset);
        plain_object_presence(&self.root, &path)?;
        match fs::remove_file(&path) {
            Ok(()) => (),
            Err(error) if error.kind() == ErrorKind::NotFound => (),
            Err(_) => return Err(AssetStoreError::StorageUnavailable),
        }
        complete(&self.root, path.parent().ok_or(AssetStoreError::Conflict)?)?;
        if plain_object_presence(&self.root, &path)? {
            return Err(AssetStoreError::Conflict);
        }
        Ok(())
    }
}
impl AssetOriginalDeletionStore for LocalAssetOriginalDeletionStore {
    fn remove_asset(
        &mut self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<(), AssetStoreError> {
        self.remove_with_completion(workspace, asset, sync_owned_deletion_directories)
    }
    fn contains_object(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<bool, AssetStoreError> {
        plain_object_presence(&self.root, &self.object_path(workspace, asset))
    }
    fn contains_metadata(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<bool, AssetStoreError> {
        DurableAssetMetadataCatalog::new(self.root.clone())
            .get(workspace, asset)
            .map(|record| record.is_some())
            .map_err(|_| AssetStoreError::CorruptedMetadata)
    }
}

fn plain_object_presence(root: &Path, path: &Path) -> Result<bool, AssetStoreError> {
    if root.as_os_str().is_empty() {
        return Err(AssetStoreError::Conflict);
    }
    validate_directories(root, path.parent().ok_or(AssetStoreError::Conflict)?)
        .map_err(|_| AssetStoreError::Conflict)?;
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(true),
        Ok(_) => Err(AssetStoreError::CorruptedMetadata),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(_) => Err(AssetStoreError::StorageUnavailable),
    }
}

/// Completes the actual removal before a durable journal advances its checkpoint.
/// Missing-file replay syncs existing owned ancestors without creating directories.
pub(crate) fn sync_owned_deletion_directories(
    root: &Path,
    parent: &Path,
) -> Result<(), AssetStoreError> {
    if root.as_os_str().is_empty() {
        return Err(AssetStoreError::Conflict);
    }
    validate_directories(root, parent).map_err(|_| AssetStoreError::Conflict)?;
    let mut directory = parent;
    let mut files = Vec::new();
    loop {
        directory
            .strip_prefix(root)
            .map_err(|_| AssetStoreError::Conflict)?;
        validate_directories(root, directory).map_err(|_| AssetStoreError::Conflict)?;
        match fs::symlink_metadata(directory) {
            Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {
                let file =
                    File::open(directory).map_err(|_| AssetStoreError::StorageUnavailable)?;
                if !file
                    .metadata()
                    .map_err(|_| AssetStoreError::StorageUnavailable)?
                    .is_dir()
                {
                    return Err(AssetStoreError::Conflict);
                }
                files.push(file);
            }
            Ok(_) => return Err(AssetStoreError::Conflict),
            Err(error) if error.kind() == ErrorKind::NotFound => (),
            Err(_) => return Err(AssetStoreError::StorageUnavailable),
        }
        if directory == root {
            break;
        }
        directory = directory.parent().ok_or(AssetStoreError::Conflict)?;
    }
    if files.is_empty() {
        return Err(AssetStoreError::StorageUnavailable);
    }
    #[cfg(target_os = "macos")]
    crate::local_atomic_file::sync_publication_directory_chain(&files)
        .map_err(|_| AssetStoreError::StorageUnavailable)?;
    #[cfg(not(target_os = "macos"))]
    for file in &files {
        file.sync_all()
            .map_err(|_| AssetStoreError::StorageUnavailable)?;
    }
    validate_directories(root, parent).map_err(|_| AssetStoreError::Conflict)
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod original_deletion_completion_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    struct Root(PathBuf);
    impl Drop for Root {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    fn fixture() -> (
        Root,
        WorkspaceId,
        AssetId,
        LocalAssetOriginalDeletionStore,
        PathBuf,
    ) {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Root(std::env::temp_dir().join(format!(
            "cabinet-original-barrier-{}-{nonce}",
            std::process::id()
        )));
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
        let store = LocalAssetOriginalDeletionStore::new(root.0.clone());
        let path = store.object_path(&workspace, &asset);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"synthetic original").unwrap();
        (root, workspace, asset, store, path)
    }
    #[test]
    fn object_completion_error_rejects_success_and_reopened_absence_retry_finishes() {
        let (root, workspace, asset, mut store, path) = fixture();
        assert_eq!(
            store.remove_with_completion(&workspace, &asset, |_, _| Err(
                AssetStoreError::StorageUnavailable
            )),
            Err(AssetStoreError::StorageUnavailable)
        );
        assert!(!path.exists());
        let mut reopened = LocalAssetOriginalDeletionStore::new(root.0.clone());
        reopened.remove_asset(&workspace, &asset).unwrap();
        assert!(!reopened.contains_object(&workspace, &asset).unwrap());
    }
    #[test]
    fn replacement_during_completion_is_not_rolled_back_or_reported_absent() {
        let (_root, workspace, asset, mut store, path) = fixture();
        assert_eq!(
            store.remove_with_completion(&workspace, &asset, |_, _| {
                fs::write(&path, b"replacement original").unwrap();
                Ok(())
            }),
            Err(AssetStoreError::Conflict)
        );
        assert_eq!(fs::read(&path).unwrap(), b"replacement original");
        assert!(store.contains_object(&workspace, &asset).unwrap());
    }
}
