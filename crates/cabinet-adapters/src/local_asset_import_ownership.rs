//! Live compensation authority, deliberately outside every workspace backup payload.
//! Callers retain the common workspace lease. Fresh opaque epochs prevent a missing
//! record or a foreign/restored payload from recreating an earlier cleanup authority.
use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError;

use crate::local_atomic_file::write_text_atomically;
use crate::local_reference_snapshot_io::{read_bounded_text, validate_directories};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OwnershipError {
    Corrupted,
    Unavailable,
}

fn epoch_path(root: &Path, workspace: &WorkspaceId) -> PathBuf {
    let identity: String = workspace
        .as_str()
        .bytes()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    root.join("asset-import-authority")
        .join(format!("{identity}.epoch"))
}

pub(crate) fn valid_epoch(epoch: &str) -> bool {
    uuid::Uuid::parse_str(epoch).is_ok_and(|value| {
        value.get_version() == Some(uuid::Version::Random) && value.simple().to_string() == epoch
    })
}

pub(crate) fn read_epoch(
    root: &Path,
    workspace: &WorkspaceId,
) -> Result<Option<String>, OwnershipError> {
    let path = epoch_path(root, workspace);
    validate_directories(root, path.parent().ok_or(OwnershipError::Corrupted)?)
        .map_err(map_read_error)?;
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(OwnershipError::Unavailable),
        Ok(metadata) if !metadata.is_file() || metadata.file_type().is_symlink() => {
            return Err(OwnershipError::Corrupted)
        }
        Ok(_) => (),
    }
    let text = read_bounded_text(
        &path,
        128,
        CurrentAssetReferenceReaderError::CorruptedSource,
    )
    .map_err(map_read_error)?;
    let epoch = text
        .strip_prefix("schema\t1\nepoch\t")
        .and_then(|value| value.strip_suffix('\n'))
        .filter(|value| valid_epoch(value))
        .ok_or(OwnershipError::Corrupted)?;
    Ok(Some(epoch.to_owned()))
}

pub(crate) fn ensure_epoch(root: &Path, workspace: &WorkspaceId) -> Result<String, OwnershipError> {
    match read_epoch(root, workspace)? {
        Some(epoch) => Ok(epoch),
        None => invalidate_epoch(root, workspace),
    }
}

/// Publish before any restore target effects, even if that attempt later rolls back.
/// Retry may issue another fresh epoch, but can never re-authorize an older payload.
pub(crate) fn invalidate_epoch(
    root: &Path,
    workspace: &WorkspaceId,
) -> Result<String, OwnershipError> {
    read_epoch(root, workspace)?;
    let epoch = uuid::Uuid::new_v4().simple().to_string();
    let path = epoch_path(root, workspace);
    write_text_atomically(&path, format!("schema\t1\nepoch\t{epoch}\n"))
        .map_err(|_| OwnershipError::Unavailable)?;
    for directory in [path.parent().ok_or(OwnershipError::Corrupted)?, root] {
        File::open(directory)
            .and_then(|file| file.sync_all())
            .map_err(|_| OwnershipError::Unavailable)?;
    }
    if read_epoch(root, workspace)? != Some(epoch.clone()) {
        return Err(OwnershipError::Corrupted);
    }
    Ok(epoch)
}

fn map_read_error(error: CurrentAssetReferenceReaderError) -> OwnershipError {
    match error {
        CurrentAssetReferenceReaderError::StorageUnavailable => OwnershipError::Unavailable,
        _ => OwnershipError::Corrupted,
    }
}
