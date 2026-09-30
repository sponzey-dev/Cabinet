//! Durable, operation-bound association preimage for legacy version snapshots without a sidecar.
//! This contains asset identities and labels only; asset bytes remain in the asset store.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use cabinet_domain::asset::{AssetAssociation, AssetId, AssetReference};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::version::VersionId;
use cabinet_domain::workspace::WorkspaceId;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const SCHEMA_VERSION: u32 = 1;
const MAX_PREIMAGE_BYTES: u64 = 256 * 1024;
const MAX_ASSOCIATIONS: usize = 500;
pub const LOCAL_RESTORE_ATTACHMENT_PREIMAGE_ROOT: &str = "restore-attachment-preimages";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RestoreAttachmentPreimageError {
    StorageUnavailable,
    CorruptedData,
    IdentityConflict,
}

#[derive(Debug, Clone)]
pub(crate) struct LocalRestoreAttachmentPreimageStore {
    root: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PreimagePayload {
    schema_version: u32,
    operation_id: String,
    workspace_id: String,
    document_id: String,
    previous_version_id: String,
    references: Vec<ReferenceFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReferenceFile {
    asset_id: String,
    label: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PreimageFile {
    payload: PreimagePayload,
    sha256: String,
}

impl LocalRestoreAttachmentPreimageStore {
    pub(crate) fn new(app_data_root: PathBuf) -> Self {
        Self {
            root: app_data_root.join(LOCAL_RESTORE_ATTACHMENT_PREIMAGE_ROOT),
        }
    }

    /// Writes an immutable preimage before the restore can change the current pointer.
    /// Reuse is allowed only for the same operation, previous version, and exact associations.
    pub(crate) fn save_if_absent(
        &self,
        operation_id: &DocumentOperationId,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
        previous_version_id: &VersionId,
        associations: &[AssetAssociation],
    ) -> Result<(), RestoreAttachmentPreimageError> {
        if associations.len() > MAX_ASSOCIATIONS {
            return Err(RestoreAttachmentPreimageError::CorruptedData);
        }
        let payload = PreimagePayload {
            schema_version: SCHEMA_VERSION,
            operation_id: operation_id.as_str().to_string(),
            workspace_id: workspace_id.as_str().to_string(),
            document_id: document_id.as_str().to_string(),
            previous_version_id: previous_version_id.as_str().to_string(),
            references: associations
                .iter()
                .map(|association| ReferenceFile {
                    asset_id: association.asset_id().as_str().to_string(),
                    label: association.label().to_string(),
                })
                .collect(),
        };
        validate_references(&payload)?;
        if let Some(existing) = self.read(operation_id)? {
            return if existing == payload {
                Ok(())
            } else {
                Err(RestoreAttachmentPreimageError::IdentityConflict)
            };
        }
        let sha256 = checksum(&payload)?;
        let bytes = serde_json::to_vec(&PreimageFile {
            payload: payload.clone(),
            sha256,
        })
        .map_err(|_| RestoreAttachmentPreimageError::StorageUnavailable)?;
        if bytes.len() as u64 > MAX_PREIMAGE_BYTES {
            return Err(RestoreAttachmentPreimageError::CorruptedData);
        }
        fs::create_dir_all(&self.root)
            .map_err(|_| RestoreAttachmentPreimageError::StorageUnavailable)?;
        let path = self.path(operation_id);
        match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(mut file) => {
                file.write_all(&bytes)
                    .and_then(|_| file.sync_all())
                    .map_err(|_| RestoreAttachmentPreimageError::StorageUnavailable)?;
                fs::File::open(&self.root)
                    .and_then(|dir| dir.sync_all())
                    .map_err(|_| RestoreAttachmentPreimageError::StorageUnavailable)?;
                Ok(())
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                if self.read(operation_id)? == Some(payload) {
                    Ok(())
                } else {
                    Err(RestoreAttachmentPreimageError::IdentityConflict)
                }
            }
            Err(_) => Err(RestoreAttachmentPreimageError::StorageUnavailable),
        }
    }

    /// A missing or invalid preimage must never be synthesized from the modified projection.
    pub(crate) fn load_references(
        &self,
        operation_id: &DocumentOperationId,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
        previous_version_id: &VersionId,
    ) -> Result<Option<Vec<AssetReference>>, RestoreAttachmentPreimageError> {
        let Some(payload) = self.read(operation_id)? else {
            return Ok(None);
        };
        if payload.workspace_id != workspace_id.as_str()
            || payload.document_id != document_id.as_str()
            || payload.previous_version_id != previous_version_id.as_str()
        {
            return Err(RestoreAttachmentPreimageError::IdentityConflict);
        }
        payload
            .references
            .into_iter()
            .map(|reference| {
                let asset_id = AssetId::from_sha256_hex(&reference.asset_id)
                    .map_err(|_| RestoreAttachmentPreimageError::CorruptedData)?;
                AssetReference::new(asset_id, &reference.label)
                    .map_err(|_| RestoreAttachmentPreimageError::CorruptedData)
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Some)
    }

    fn read(
        &self,
        operation_id: &DocumentOperationId,
    ) -> Result<Option<PreimagePayload>, RestoreAttachmentPreimageError> {
        let path = self.path(operation_id);
        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(RestoreAttachmentPreimageError::StorageUnavailable),
        };
        if !metadata.is_file() || metadata.len() > MAX_PREIMAGE_BYTES {
            return Err(RestoreAttachmentPreimageError::CorruptedData);
        }
        let bytes =
            fs::read(path).map_err(|_| RestoreAttachmentPreimageError::StorageUnavailable)?;
        let record: PreimageFile = serde_json::from_slice(&bytes)
            .map_err(|_| RestoreAttachmentPreimageError::CorruptedData)?;
        if record.payload.schema_version != SCHEMA_VERSION
            || record.payload.operation_id != operation_id.as_str()
            || checksum(&record.payload)? != record.sha256
        {
            return Err(RestoreAttachmentPreimageError::CorruptedData);
        }
        validate_references(&record.payload)?;
        Ok(Some(record.payload))
    }

    fn path(&self, operation_id: &DocumentOperationId) -> PathBuf {
        self.root
            .join(format!("{}.json", hex(operation_id.as_str())))
    }
}

fn validate_references(payload: &PreimagePayload) -> Result<(), RestoreAttachmentPreimageError> {
    if payload.references.len() > MAX_ASSOCIATIONS {
        return Err(RestoreAttachmentPreimageError::CorruptedData);
    }
    let mut seen = std::collections::HashSet::new();
    for reference in &payload.references {
        let asset_id = AssetId::from_sha256_hex(&reference.asset_id)
            .map_err(|_| RestoreAttachmentPreimageError::CorruptedData)?;
        AssetReference::new(asset_id, &reference.label)
            .map_err(|_| RestoreAttachmentPreimageError::CorruptedData)?;
        if !seen.insert(&reference.asset_id) {
            return Err(RestoreAttachmentPreimageError::CorruptedData);
        }
    }
    Ok(())
}

fn checksum(payload: &PreimagePayload) -> Result<String, RestoreAttachmentPreimageError> {
    let bytes =
        serde_json::to_vec(payload).map_err(|_| RestoreAttachmentPreimageError::CorruptedData)?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

fn hex(value: &str) -> String {
    value.bytes().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn preimage_is_immutable_and_bound_to_exact_restore_identity() {
        let temp = TempRoot::new("identity");
        let store = LocalRestoreAttachmentPreimageStore::new(temp.path.clone());
        let (operation, workspace, document, previous, associations) = fixture();
        store
            .save_if_absent(&operation, &workspace, &document, &previous, &associations)
            .unwrap();
        store
            .save_if_absent(&operation, &workspace, &document, &previous, &associations)
            .unwrap();
        assert_eq!(
            store
                .load_references(&operation, &workspace, &document, &previous)
                .unwrap()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            store.load_references(
                &operation,
                &WorkspaceId::new("other-workspace").unwrap(),
                &document,
                &previous,
            ),
            Err(RestoreAttachmentPreimageError::IdentityConflict)
        );
        let changed = vec![
            AssetAssociation::new(
                AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
                document.clone(),
                "changed",
            )
            .unwrap(),
        ];
        assert_eq!(
            store.save_if_absent(&operation, &workspace, &document, &previous, &changed),
            Err(RestoreAttachmentPreimageError::IdentityConflict)
        );
    }

    #[test]
    fn corrupt_preimage_fails_closed_without_replacing_it() {
        let temp = TempRoot::new("corrupt");
        let store = LocalRestoreAttachmentPreimageStore::new(temp.path.clone());
        let (operation, workspace, document, previous, associations) = fixture();
        store
            .save_if_absent(&operation, &workspace, &document, &previous, &associations)
            .unwrap();
        fs::write(store.path(&operation), b"corrupt").unwrap();
        assert_eq!(
            store.load_references(&operation, &workspace, &document, &previous),
            Err(RestoreAttachmentPreimageError::CorruptedData)
        );
        assert_eq!(
            store.save_if_absent(&operation, &workspace, &document, &previous, &associations),
            Err(RestoreAttachmentPreimageError::CorruptedData)
        );
    }

    fn fixture() -> (
        DocumentOperationId,
        WorkspaceId,
        DocumentId,
        VersionId,
        Vec<AssetAssociation>,
    ) {
        let document = DocumentId::new("doc-1").unwrap();
        (
            DocumentOperationId::new("restore-1").unwrap(),
            WorkspaceId::new("workspace-1").unwrap(),
            document.clone(),
            VersionId::new("version-1").unwrap(),
            vec![
                AssetAssociation::new(
                    AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
                    document,
                    "자료",
                )
                .unwrap(),
            ],
        )
    }

    struct TempRoot {
        path: PathBuf,
    }

    impl TempRoot {
        fn new(label: &str) -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "sponzey-restore-preimage-{label}-{}-{nonce}",
                std::process::id(),
            ));
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
