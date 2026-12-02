use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtomicWriteState {
    Prepared,
    WritingTemp,
    Syncing,
    Replacing,
    Completed,
    Failed,
    Recovering,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtomicWriteOutcome {
    final_state: AtomicWriteState,
}

impl AtomicWriteOutcome {
    pub fn final_state(self) -> AtomicWriteState {
        self.final_state
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtomicRecoveryOutcome {
    final_state: AtomicWriteState,
    removed_temp: bool,
}

impl AtomicRecoveryOutcome {
    pub fn final_state(self) -> AtomicWriteState {
        self.final_state
    }

    pub fn removed_temp(self) -> bool {
        self.removed_temp
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtomicWriteError {
    PrepareFailed,
    WriteFailed,
    SyncFailed,
    ReplaceFailed,
    RecoveryFailed,
}

impl AtomicWriteError {
    pub fn failed_state(self) -> AtomicWriteState {
        AtomicWriteState::Failed
    }
}

pub fn write_text_atomically(
    path: &Path,
    content: impl AsRef<str>,
) -> Result<AtomicWriteOutcome, AtomicWriteError> {
    write_bytes_atomically(path, content.as_ref().as_bytes())
}

pub fn write_bytes_atomically(
    path: &Path,
    bytes: &[u8],
) -> Result<AtomicWriteOutcome, AtomicWriteError> {
    write_bytes_atomically_with_synced_file(path, bytes, |_| Ok(()))
}

// Shared only by owned attachment and current-document publication boundaries. The caller
// supplies devices from opened directory descriptors, not from pathname guesses.
#[cfg(target_os = "macos")]
pub(crate) fn sync_publication_directory_devices(
    devices: &[u64],
    mut sync: impl FnMut(usize, bool) -> std::io::Result<()>,
) -> std::io::Result<()> {
    for index in 0..devices.len() { sync(index, false)?; }
    for (index, device) in devices.iter().enumerate() {
        if !devices[index + 1..].contains(device) { sync(index, true)?; }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub(crate) fn sync_publication_directory_chain(files: &[File]) -> std::io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    let devices = files.iter().map(|file| {
        let metadata = file.metadata()?;
        if !metadata.is_dir() { return Err(std::io::Error::from(std::io::ErrorKind::InvalidData)); }
        Ok(metadata.dev())
    }).collect::<std::io::Result<Vec<_>>>()?;
    sync_publication_directory_devices(&devices, |index, full| {
        if full { return files[index].sync_all(); }
        use std::os::fd::AsRawFd;
        loop {
            // SAFETY: the borrowed directory File keeps this descriptor alive;
            // fsync neither retains nor closes it.
            if unsafe { libc::fsync(files[index].as_raw_fd()) } == 0 { return Ok(()); }
            let error = std::io::Error::last_os_error();
            if error.kind() != std::io::ErrorKind::Interrupted { return Err(error); }
        }
    })
}

#[cfg(all(test, target_os = "macos"))]
mod publication_directory_policy_tests {
    use super::*;

    fn expected(devices: &[u64]) -> Vec<(usize, bool)> {
        let mut stages: Vec<_> = (0..devices.len()).map(|index| (index, false)).collect();
        stages.extend(devices.iter().enumerate().filter_map(|(index, device)| {
            (!devices[index + 1..].contains(device)).then_some((index, true))
        }));
        stages
    }

    #[test]
    fn actual_directory_descriptors_sync_and_regular_files_fail_closed() {
        struct OwnedRoot(PathBuf);
        impl Drop for OwnedRoot { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let root = OwnedRoot(std::env::temp_dir().join(format!("cabinet-publication-descriptors-{}", uuid::Uuid::new_v4())));
        fs::create_dir(&root.0).unwrap();
        let child = root.0.join("child");
        fs::create_dir(&child).unwrap();
        let files = [File::open(&child).unwrap(), File::open(&root.0).unwrap()];
        use std::os::unix::fs::MetadataExt;
        let identities = || files.iter().map(|file| {
            let metadata = file.metadata().unwrap();
            (metadata.dev(), metadata.ino())
        }).collect::<Vec<_>>();
        let before = identities();
        sync_publication_directory_chain(&files).unwrap();
        assert_eq!(identities(), before);
        let record = child.join("synthetic-record");
        fs::write(&record, b"preserved bytes").unwrap();
        assert_eq!(sync_publication_directory_chain(&[File::open(&record).unwrap()]).unwrap_err().kind(), std::io::ErrorKind::InvalidData);
        assert_eq!(fs::read(record).unwrap(), b"preserved bytes");
    }

    #[test]
    fn all_metadata_precedes_last_full_sync_per_actual_device() {
        for devices in [&[7, 7, 7, 7][..], &[7, 8, 7, 8][..], &[][..]] {
            let mut stages = Vec::new();
            sync_publication_directory_devices(devices, |index, full| {
                stages.push((index, full));
                Ok(())
            }).unwrap();
            assert_eq!(stages, expected(devices));
        }
    }

    #[test]
    fn every_metadata_and_full_stage_failure_stops_completion() {
        let devices = [7, 8, 7, 8];
        let expected = expected(&devices);
        for fail_at in 0..expected.len() {
            let mut stages = Vec::new();
            let result = sync_publication_directory_devices(&devices, |index, full| {
                stages.push((index, full));
                if stages.len() == fail_at + 1 { Err(std::io::Error::from(std::io::ErrorKind::Other)) } else { Ok(()) }
            });
            assert!(result.is_err());
            assert_eq!(stages, expected[..=fail_at]);
        }
    }
}

// Private boundary seam: consumers must not infer a synced device from a
// reopened pathname. The borrowed file is the actual temp descriptor synced
// by this attempt; it cannot escape the callback.
pub(crate) fn write_bytes_atomically_with_synced_file(
    path: &Path,
    bytes: &[u8],
    after_sync: impl FnOnce(&File) -> Result<(), AtomicWriteError>,
) -> Result<AtomicWriteOutcome, AtomicWriteError> {
    write_bytes_atomically_with_publication(
        path,
        bytes,
        |file| {
            file.sync_all().map_err(|_| AtomicWriteError::SyncFailed)?;
            after_sync(file)
        },
        || Ok(()),
    )
}

// Boundary-owned hooks separate pre-rename preparation from post-rename
// completion. The caller must sync the temp in prepare and secure publication
// in complete; no successful outcome is returned between these stages.
pub(crate) fn write_bytes_atomically_with_publication(
    path: &Path,
    bytes: &[u8],
    prepare: impl FnOnce(&File) -> Result<(), AtomicWriteError>,
    complete: impl FnOnce() -> Result<(), AtomicWriteError>,
) -> Result<AtomicWriteOutcome, AtomicWriteError> {
    let parent = path.parent().ok_or(AtomicWriteError::PrepareFailed)?;
    fs::create_dir_all(parent).map_err(|_| AtomicWriteError::PrepareFailed)?;

    let (temp_path, mut file) = create_unique_temp_file(path)?;
    if file.write_all(bytes).is_err() {
        drop(file);
        let _ = fs::remove_file(&temp_path);
        return Err(AtomicWriteError::WriteFailed);
    }
    if let Err(error) = prepare(&file) {
        drop(file);
        let _ = fs::remove_file(&temp_path);
        return Err(error);
    }
    drop(file);
    fs::rename(&temp_path, path).map_err(|_| {
        let _ = fs::remove_file(&temp_path);
        AtomicWriteError::ReplaceFailed
    })?;
    complete()?;
    Ok(AtomicWriteOutcome {
        final_state: AtomicWriteState::Completed,
    })
}

#[cfg(test)]
mod synced_file_tests {
    use super::*;

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    fn fixture() -> (Fixture, PathBuf) {
        let root = Fixture(std::env::temp_dir().join(format!("cabinet-synced-file-{}", uuid::Uuid::new_v4())));
        fs::create_dir(&root.0).unwrap();
        let path = root.0.join("target");
        fs::write(&path, b"previous").unwrap();
        (root, path)
    }

    #[test]
    fn publication_hooks_observe_previous_then_replacement_without_early_success() {
        let (_root, path) = fixture();
        let prepared = std::cell::Cell::new(false);
        let completed = std::cell::Cell::new(false);
        let result = write_bytes_atomically_with_publication(&path, b"replacement", |file| {
            assert_eq!(fs::read(&path).unwrap(), b"previous");
            assert_eq!(file.metadata().unwrap().len(), 11);
            file.sync_all().map_err(|_| AtomicWriteError::SyncFailed)?;
            prepared.set(true);
            Ok(())
        }, || {
            assert!(prepared.get());
            assert_eq!(fs::read(&path).unwrap(), b"replacement");
            completed.set(true);
            Ok(())
        });
        assert!(result.is_ok());
        assert!(completed.get());
    }

    #[test]
    fn publication_completion_failure_preserves_published_and_foreign_bytes() {
        let (root, path) = fixture();
        let foreign = root.0.join("target.foreign.tmp");
        fs::write(&foreign, b"foreign").unwrap();
        let result = write_bytes_atomically_with_publication(&path, b"replacement", |file| {
            file.sync_all().map_err(|_| AtomicWriteError::SyncFailed)
        }, || Err(AtomicWriteError::SyncFailed));
        assert_eq!(result, Err(AtomicWriteError::SyncFailed));
        assert_eq!(fs::read(&path).unwrap(), b"replacement");
        assert_eq!(fs::read(foreign).unwrap(), b"foreign");
        assert_eq!(fs::read_dir(&root.0).unwrap().count(), 2);
    }

    #[test]
    fn synced_file_callback_precedes_publication() {
        let (_root, path) = fixture();
        let result = write_bytes_atomically_with_synced_file(&path, b"replacement", |file| {
            assert_eq!(file.metadata().unwrap().len(), 11);
            if fs::read(&path).unwrap() != b"previous" { return Err(AtomicWriteError::SyncFailed); }
            Ok(())
        });
        assert!(result.is_ok(), "synced descriptor must be observed before target replacement");
        assert_eq!(fs::read(path).unwrap(), b"replacement");
    }

    #[test]
    fn synced_file_callback_failure_preserves_target_and_foreign_temp() {
        let (root, path) = fixture();
        let foreign = root.0.join("target.foreign.tmp");
        fs::write(&foreign, b"foreign").unwrap();
        let result = write_bytes_atomically_with_synced_file(&path, b"replacement", |_| Err(AtomicWriteError::SyncFailed));
        assert_eq!(result, Err(AtomicWriteError::SyncFailed));
        assert_eq!(fs::read(&path).unwrap(), b"previous");
        assert_eq!(fs::read(foreign).unwrap(), b"foreign");
        assert_eq!(fs::read_dir(&root.0).unwrap().count(), 2, "only this attempt's temp may be cleaned up");
    }

    #[cfg(unix)]
    #[test]
    fn synced_file_callback_borrows_exact_published_inode_and_device() {
        use std::os::unix::fs::MetadataExt;
        let (_root, path) = fixture();
        let mut synced = None;
        write_bytes_atomically_with_synced_file(&path, b"replacement", |file| {
            let metadata = file.metadata().unwrap();
            synced = Some((metadata.dev(), metadata.ino()));
            Ok(())
        }).unwrap();
        let published = fs::metadata(path).unwrap();
        assert_eq!(synced, Some((published.dev(), published.ino())));
    }
}

pub fn recover_stale_temp(path: &Path) -> Result<AtomicRecoveryOutcome, AtomicWriteError> {
    let temp_path = atomic_temp_path(path).ok_or(AtomicWriteError::RecoveryFailed)?;
    let mut removed_temp = false;
    if temp_path.exists() {
        fs::remove_file(&temp_path).map_err(|_| AtomicWriteError::RecoveryFailed)?;
        removed_temp = true;
    }
    let parent = path.parent().ok_or(AtomicWriteError::RecoveryFailed)?;
    let prefix = unique_temp_prefix(path).ok_or(AtomicWriteError::RecoveryFailed)?;
    match fs::read_dir(parent) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry.map_err(|_| AtomicWriteError::RecoveryFailed)?;
                if entry.file_name().to_string_lossy().starts_with(&prefix) {
                    fs::remove_file(entry.path()).map_err(|_| AtomicWriteError::RecoveryFailed)?;
                    removed_temp = true;
                }
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(AtomicWriteError::RecoveryFailed),
    }

    Ok(AtomicRecoveryOutcome {
        final_state: AtomicWriteState::Completed,
        removed_temp,
    })
}

pub fn atomic_temp_path(path: &Path) -> Option<PathBuf> {
    let mut file_name: OsString = path.file_name()?.to_os_string();
    file_name.push(".tmp");
    Some(path.with_file_name(file_name))
}

fn create_unique_temp_file(path: &Path) -> Result<(PathBuf, File), AtomicWriteError> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| AtomicWriteError::PrepareFailed)?
        .as_nanos();
    let prefix = unique_temp_prefix(path).ok_or(AtomicWriteError::PrepareFailed)?;
    for attempt in 0..8 {
        let candidate = path.with_file_name(format!(
            "{prefix}{}.{}.{}",
            std::process::id(),
            nonce,
            attempt
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => return Ok((candidate, file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(AtomicWriteError::WriteFailed),
        }
    }
    Err(AtomicWriteError::WriteFailed)
}

fn unique_temp_prefix(path: &Path) -> Option<String> {
    Some(format!("{}.tmp.", path.file_name()?.to_string_lossy()))
}
