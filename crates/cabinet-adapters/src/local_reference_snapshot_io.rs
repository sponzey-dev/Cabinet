//! Bounded, non-redirected filesystem reads for complete current-reference snapshots.
//! Callers coordinate the entire snapshot with the shared workspace mutation claim.
use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::Path;

pub(crate) fn validate_directories(root: &Path, target: &Path) -> Result<(), Error> {
    let relative = target
        .strip_prefix(root)
        .map_err(|_| Error::CorruptedSource)?;
    let mut path = root.to_path_buf();
    for part in std::iter::once(None).chain(relative.components().map(Some)) {
        if let Some(part) = part {
            path.push(part);
        }
        match fs::symlink_metadata(&path) {
            Ok(metadata) if !metadata.is_dir() || metadata.file_type().is_symlink() => {
                return Err(Error::CorruptedSource);
            }
            Ok(_) => (),
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(_) => return Err(Error::StorageUnavailable),
        }
    }
    Ok(())
}
pub(crate) fn validate_regular_file(path: &Path, missing: Error) -> Result<fs::Metadata, Error> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(metadata),
        Ok(_) => Err(Error::CorruptedSource),
        Err(error) if error.kind() == ErrorKind::NotFound => Err(missing),
        Err(_) => Err(Error::StorageUnavailable),
    }
}
pub(crate) fn read_bounded_text(path: &Path, max: u64, missing: Error) -> Result<String, Error> {
    if validate_regular_file(path, missing)?.len() > max {
        return Err(Error::LimitExceeded);
    }
    let file = File::open(path).map_err(|_| Error::StorageUnavailable)?;
    let mut bytes = Vec::new();
    file.take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::StorageUnavailable)?;
    if bytes.len() as u64 > max {
        return Err(Error::LimitExceeded);
    }
    String::from_utf8(bytes).map_err(|_| Error::CorruptedSource)
}
