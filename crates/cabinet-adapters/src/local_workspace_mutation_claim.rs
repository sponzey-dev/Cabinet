//! One OS-backed mutation authority per bootstrap-owned app root and workspace.
//! Lock files are stable and empty: never unlink or replace them while the app is running.
//! The lease owns its file descriptor, so drop and process termination release the OS lock.
//! Workspace writers share a store gate; whole-store migration holds it exclusively,
//! including against writers for workspaces absent from any discovery snapshot.
//! Explicit borrowed admission retains that exclusive proof instead of reacquiring the gate.
//! Separate durable generations fence interrupted recovery against later participating admissions.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read};
use std::path::PathBuf;

use crate::local_atomic_file::write_text_atomically;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimLease, WorkspaceMutationClaimPort,
};
use cabinet_usecases::workspace_asset_mutation_guard::WorkspaceAssetMutationGuard;
use sha2::{Digest, Sha256};

/// Local admission evidence, not a reservation or successful mutation certificate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalMutationGeneration {
    pub(crate) store: u64,
    pub(crate) workspace: u64,
}

impl LocalMutationGeneration {
    pub(crate) fn follows(self, previous: Self) -> bool {
        self.store == previous.store
            && (self.workspace == previous.workspace
                || previous.workspace.checked_add(1) == Some(self.workspace))
    }
}

/// Nonblocking workspace claim adapter; sharing the app root shares the OS lock authority.
#[derive(Debug, Clone)]
pub struct LocalWorkspaceMutationClaim {
    lock_root: PathBuf,
    evidence: AdmissionEvidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AdmissionEvidence {
    MutationGeneration,
    SerializationOnly,
}

impl LocalWorkspaceMutationClaim {
    /// Receives the validated app-data root from composition; construction performs no I/O.
    pub fn new(app_data_root: PathBuf) -> Self {
        Self {
            lock_root: app_data_root.join("workspace-mutation-locks"),
            evidence: AdmissionEvidence::MutationGeneration,
        }
    }

    /// Internal auxiliary journal gate, never a canonical workspace mutation issuer.
    /// Serialization retains the same OS protocol without unrelated fencing records.
    pub(crate) fn serialization_only(journal_root: PathBuf) -> Self {
        Self {
            lock_root: journal_root.join("workspace-mutation-locks"),
            evidence: AdmissionEvidence::SerializationOnly,
        }
    }

    /// Compares the immutable bootstrap-owned lock namespace without filesystem I/O.
    /// Different path spellings fail closed: this does not canonicalize an alias or prove
    /// lease provenance. Borrowing callers must also validate the guard's exact origin.
    pub fn shares_authority_with(&self, other: &Self) -> bool {
        self.lock_root == other.lock_root && self.evidence == other.evidence
    }

    /// Explicitly borrows an exact-namespace exclusive store proof. A foreign proof
    /// fails before I/O; the returned port cannot outlive the issuer or store lease.
    /// This does not validate reservations or certify complete rebuild inputs.
    pub fn borrow_store_authority<'store>(
        &'store self,
        store: &'store LocalStoreMutationGuard,
    ) -> Result<BorrowedStoreWorkspaceMutationClaim<'store>, WorkspaceMutationClaimError> {
        if !store.matches(self) {
            return Err(WorkspaceMutationClaimError::Conflict);
        }
        Ok(BorrowedStoreWorkspaceMutationClaim {
            origin: self,
            store,
        })
    }

    /// Excludes every participating workspace writer until drop. Acquire before any
    /// whole-store discovery, staging or publication; never nest inside a workspace lease.
    /// The same stable gate participates in normal workspace claims in shared mode.
    pub fn acquire_store_exclusive(
        &self,
    ) -> Result<LocalStoreMutationGuard, WorkspaceMutationClaimError> {
        let file = self.open_checked_file("store.gate")?;
        lock_exclusive(&file)?;
        if self.evidence == AdmissionEvidence::MutationGeneration {
            self.advance_generation("store.generation")?;
        }
        Ok(LocalStoreMutationGuard {
            lock_root: self.lock_root.clone(),
            evidence: self.evidence,
            _file: file,
        })
    }

    /// Reads bounded local evidence only under this exact issuer's still-live workspace guard.
    /// Cloned/foreign ports cannot authorize hidden reads or nested acquisition.
    pub fn generation_under(
        &self,
        guard: &WorkspaceAssetMutationGuard<'_>,
    ) -> Result<LocalMutationGeneration, WorkspaceMutationClaimError> {
        if self.evidence != AdmissionEvidence::MutationGeneration || !guard.was_acquired_from(self)
        {
            return Err(WorkspaceMutationClaimError::Conflict);
        }
        self.read_workspace_generation(guard.workspace_id())
    }

    fn read_workspace_generation(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<LocalMutationGeneration, WorkspaceMutationClaimError> {
        Ok(LocalMutationGeneration {
            store: self.read_generation("store.generation")?,
            workspace: self.read_generation(&workspace_generation_name(workspace))?,
        })
    }

    fn read_generation(&self, name: &str) -> Result<u64, WorkspaceMutationClaimError> {
        let root = std::fs::symlink_metadata(&self.lock_root)
            .map_err(|_| WorkspaceMutationClaimError::StorageUnavailable)?;
        if !root.is_dir() || root.file_type().is_symlink() {
            return Err(WorkspaceMutationClaimError::CorruptedLock);
        }
        let path = self.lock_root.join(name);
        let witness = self.lock_root.join(format!("{name}.established"));
        let established = match std::fs::symlink_metadata(&witness) {
            Ok(metadata)
                if metadata.is_file()
                    && !metadata.file_type().is_symlink()
                    && metadata.len() == 0 =>
            {
                true
            }
            Ok(_) => return Err(WorkspaceMutationClaimError::CorruptedLock),
            Err(error) if error.kind() == ErrorKind::NotFound => false,
            Err(_) => return Err(WorkspaceMutationClaimError::StorageUnavailable),
        };
        match std::fs::symlink_metadata(&path) {
            Ok(metadata)
                if metadata.is_file()
                    && !metadata.file_type().is_symlink()
                    && metadata.len() <= 21 => {}
            Ok(_) => return Err(WorkspaceMutationClaimError::CorruptedLock),
            Err(error) if error.kind() == ErrorKind::NotFound && !established => return Ok(0),
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Err(WorkspaceMutationClaimError::CorruptedLock);
            }
            Err(_) => return Err(WorkspaceMutationClaimError::StorageUnavailable),
        }
        let mut text = String::new();
        File::open(&path)
            .map_err(|_| WorkspaceMutationClaimError::StorageUnavailable)?
            .take(22)
            .read_to_string(&mut text)
            .map_err(|_| WorkspaceMutationClaimError::CorruptedLock)?;
        let number = text
            .strip_suffix('\n')
            .and_then(|value| value.parse::<u64>().ok())
            .filter(|value| *value > 0 && text == format!("{value}\n"))
            .ok_or(WorkspaceMutationClaimError::CorruptedLock)?;
        Ok(number)
    }

    fn advance_generation(&self, name: &str) -> Result<(), WorkspaceMutationClaimError> {
        self.advance_generation_with_directory_barrier(name, || self.sync_generation_directories())
    }

    fn advance_generation_with_directory_barrier(&self, name: &str,
        mut barrier: impl FnMut() -> Result<(), WorkspaceMutationClaimError>,
    ) -> Result<(), WorkspaceMutationClaimError> {
        let next = self
            .read_generation(name)?
            .checked_add(1)
            .ok_or(WorkspaceMutationClaimError::CorruptedLock)?;
        // The stable witness is made durable first. A crash between witness and
        // counter publication cannot cause a previously established counter to reset.
        self.open_checked_file(&format!("{name}.established"))?
            .sync_all()
            .map_err(|_| WorkspaceMutationClaimError::StorageUnavailable)?;
        barrier()?;
        write_text_atomically(&self.lock_root.join(name), format!("{next}\n"))
            .map_err(|_| WorkspaceMutationClaimError::StorageUnavailable)?;
        barrier()?;
        if self.read_generation(name)? != next {
            return Err(WorkspaceMutationClaimError::CorruptedLock);
        }
        Ok(())
    }

    fn sync_generation_directories(&self) -> Result<(), WorkspaceMutationClaimError> {
        self.sync_generation_directories_with(|directory, full| {
            if full { return directory.sync_all(); }
            #[cfg(target_os = "macos")]
            {
                use std::os::fd::AsRawFd;
                loop {
                    // The borrowed File owns this descriptor throughout fsync.
                    if unsafe { libc::fsync(directory.as_raw_fd()) } == 0 { return Ok(()); }
                    let error = std::io::Error::last_os_error();
                    if error.kind() != ErrorKind::Interrupted { return Err(error); }
                }
            }
            #[cfg(not(target_os = "macos"))]
            { directory.sync_all() }
        })
    }

    // Argument-owned I/O seam; both witness and counter retain their original
    // barrier positions and propagate errors before issuing mutation authority.
    fn sync_generation_directories_with(
        &self,
        mut sync: impl FnMut(&File, bool) -> std::io::Result<()>,
    ) -> Result<(), WorkspaceMutationClaimError> {
        #[cfg(target_os = "macos")]
        {
            use std::os::unix::fs::MetadataExt;
            let unavailable = |_| WorkspaceMutationClaimError::StorageUnavailable;
            let parent = self.lock_root.parent().ok_or(WorkspaceMutationClaimError::StorageUnavailable)?;
            let directories = [File::open(&self.lock_root).map_err(unavailable)?, File::open(parent).map_err(unavailable)?];
            let devices = directories.iter().map(|file| {
                let metadata = file.metadata()?;
                if !metadata.is_dir() { return Err(std::io::Error::from(ErrorKind::InvalidData)); }
                Ok(metadata.dev())
            }).collect::<std::io::Result<Vec<_>>>().map_err(unavailable)?;
            return crate::local_atomic_file::sync_publication_directory_devices(&devices,
                |index, full| sync(&directories[index], full)).map_err(unavailable);
        }
        #[cfg(not(target_os = "macos"))]
        {
        File::open(&self.lock_root)
            .and_then(|directory| sync(&directory, true))
            .map_err(|_| WorkspaceMutationClaimError::StorageUnavailable)?;
        File::open(
            self.lock_root.parent().ok_or(WorkspaceMutationClaimError::StorageUnavailable)?,
        )
        .and_then(|directory| sync(&directory, true))
        .map_err(|_| WorkspaceMutationClaimError::StorageUnavailable)
        }
    }

    fn open_checked_file(&self, name: &str) -> Result<File, WorkspaceMutationClaimError> {
        if self
            .lock_root
            .parent()
            .is_none_or(|parent| parent.as_os_str().is_empty())
        {
            return Err(WorkspaceMutationClaimError::StorageUnavailable);
        }
        std::fs::create_dir_all(&self.lock_root)
            .map_err(|_| WorkspaceMutationClaimError::StorageUnavailable)?;
        let root_metadata = std::fs::symlink_metadata(&self.lock_root)
            .map_err(|_| WorkspaceMutationClaimError::StorageUnavailable)?;
        if !root_metadata.is_dir() || root_metadata.file_type().is_symlink() {
            return Err(WorkspaceMutationClaimError::CorruptedLock);
        }
        let path = self.lock_root.join(name);
        match std::fs::symlink_metadata(&path) {
            Ok(metadata) if !metadata.is_file() || metadata.file_type().is_symlink() => {
                return Err(WorkspaceMutationClaimError::CorruptedLock);
            }
            Ok(_) => (),
            Err(error) if error.kind() == ErrorKind::NotFound => (),
            Err(_) => return Err(WorkspaceMutationClaimError::StorageUnavailable),
        }
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let file = options
            .open(&path)
            .map_err(|_| WorkspaceMutationClaimError::StorageUnavailable)?;
        let metadata = file
            .metadata()
            .map_err(|_| WorkspaceMutationClaimError::StorageUnavailable)?;
        if !metadata.is_file() || metadata.len() != 0 {
            return Err(WorkspaceMutationClaimError::CorruptedLock);
        }
        Ok(file)
    }
}

/// Lifetime-bound local claim port for caller-owned whole-store exclusion.
/// Core admission still validates the workspace's complete reservation scope.
///
/// A live borrowed lease cannot escape its exclusive store proof:
/// ```compile_fail
/// use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
/// use cabinet_domain::workspace::WorkspaceId;
/// use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
/// let origin = LocalWorkspaceMutationClaim::new("synthetic-root".into());
/// let store = origin.acquire_store_exclusive().unwrap();
/// let borrowed = origin.borrow_store_authority(&store).unwrap();
/// let lease = borrowed.acquire(&WorkspaceId::new("workspace").unwrap()).unwrap();
/// drop(store);
/// drop(lease);
/// ```
pub struct BorrowedStoreWorkspaceMutationClaim<'store> {
    origin: &'store LocalWorkspaceMutationClaim,
    store: &'store LocalStoreMutationGuard,
}

impl WorkspaceMutationClaimPort for BorrowedStoreWorkspaceMutationClaim<'_> {
    fn acquire<'a>(
        &'a self,
        workspace_id: &WorkspaceId,
    ) -> Result<Box<dyn WorkspaceMutationClaimLease + 'a>, WorkspaceMutationClaimError> {
        let file = self.origin.open_checked_file(&format!(
            "{:x}.lock",
            Sha256::digest(workspace_id.as_str().as_bytes())
        ))?;
        lock_exclusive(&file)?;
        if self.origin.evidence == AdmissionEvidence::MutationGeneration {
            self.origin.read_generation("store.generation")?;
            self.origin
                .advance_generation(&workspace_generation_name(workspace_id))?;
        }
        Ok(Box::new(BorrowedStoreWorkspaceMutationLease {
            _file: file,
            _store: self.store,
        }))
    }
}

mod sealed {
    pub trait LocalOrigin {}
    impl LocalOrigin for super::LocalWorkspaceMutationClaim {}
    impl LocalOrigin for super::BorrowedStoreWorkspaceMutationClaim<'_> {}
}

/// Only locally issued normal/borrowed ports can establish a local namespace.
/// Namespace equality is not lease provenance: consumers must also verify the
/// guard's exact issuing-port identity. External fake ports cannot implement this seal.
/// ```compile_fail
/// use cabinet_adapters::local_workspace_mutation_claim::{
///     LocalWorkspaceMutationClaim, LocalWorkspaceMutationOrigin,
/// };
/// use cabinet_domain::workspace::WorkspaceId;
/// use cabinet_ports::workspace_mutation_claim::{
///     WorkspaceMutationClaimPort, WorkspaceMutationClaimLease, WorkspaceMutationClaimError,
/// };
/// struct Fake;
/// impl WorkspaceMutationClaimPort for Fake {
///     fn acquire<'a>(&'a self, _: &WorkspaceId)
///         -> Result<Box<dyn WorkspaceMutationClaimLease + 'a>, WorkspaceMutationClaimError> {
///         Err(WorkspaceMutationClaimError::Conflict)
///     }
/// }
/// impl LocalWorkspaceMutationOrigin for Fake {
///     fn shares_local_authority_with(&self, _: &LocalWorkspaceMutationClaim) -> bool { true }
/// }
/// ```
pub trait LocalWorkspaceMutationOrigin: WorkspaceMutationClaimPort + sealed::LocalOrigin {
    /// Compares immutable namespaces without filesystem access or path normalization.
    fn shares_local_authority_with(&self, origin: &LocalWorkspaceMutationClaim) -> bool;
}

impl LocalWorkspaceMutationOrigin for LocalWorkspaceMutationClaim {
    fn shares_local_authority_with(&self, origin: &LocalWorkspaceMutationClaim) -> bool {
        self.shares_authority_with(origin)
    }
}

impl LocalWorkspaceMutationOrigin for BorrowedStoreWorkspaceMutationClaim<'_> {
    fn shares_local_authority_with(&self, origin: &LocalWorkspaceMutationClaim) -> bool {
        self.origin.shares_authority_with(origin)
    }
}

struct BorrowedStoreWorkspaceMutationLease<'store> {
    _file: File,
    _store: &'store LocalStoreMutationGuard,
}

impl WorkspaceMutationClaimLease for BorrowedStoreWorkspaceMutationLease<'_> {}

/// Owned non-cloneable proof of whole-store exclusion; contains no workspace or document data.
pub struct LocalStoreMutationGuard {
    lock_root: PathBuf,
    evidence: AdmissionEvidence,
    _file: File,
}

impl LocalStoreMutationGuard {
    /// Checks the exact immutable local namespace without path normalization or I/O.
    pub fn matches(&self, origin: &LocalWorkspaceMutationClaim) -> bool {
        self.lock_root == origin.lock_root && self.evidence == origin.evidence
    }
}

struct LocalWorkspaceMutationLease {
    _file: File,
    _store_gate: File,
}

impl WorkspaceMutationClaimLease for LocalWorkspaceMutationLease {}

impl WorkspaceMutationClaimPort for LocalWorkspaceMutationClaim {
    /// Retains a shared whole-store gate and an exclusive workspace file until lease drop.
    /// Creates stable empty files on first use and returns Conflict without waiting on a lease.
    /// Unexpected namespace/file type or content fails closed instead of creating another lock.
    fn acquire<'a>(
        &'a self,
        workspace_id: &WorkspaceId,
    ) -> Result<Box<dyn WorkspaceMutationClaimLease + 'a>, WorkspaceMutationClaimError> {
        let gate = self.open_checked_file("store.gate")?;
        gate.try_lock_shared().map_err(map_lock_error)?;
        let file = self.open_checked_file(&format!(
            "{:x}.lock",
            Sha256::digest(workspace_id.as_str().as_bytes())
        ))?;
        lock_exclusive(&file)?;
        // Both counters are checked before issuing any mutation authority. The store
        // generation cannot change while the shared gate is retained.
        if self.evidence == AdmissionEvidence::MutationGeneration {
            self.read_generation("store.generation")?;
            self.advance_generation(&workspace_generation_name(workspace_id))?;
        }
        Ok(Box::new(LocalWorkspaceMutationLease {
            _file: file,
            _store_gate: gate,
        }))
    }
}

fn workspace_generation_name(workspace: &WorkspaceId) -> String {
    format!(
        "{:x}.generation",
        Sha256::digest(workspace.as_str().as_bytes())
    )
}

fn lock_exclusive(file: &File) -> Result<(), WorkspaceMutationClaimError> {
    file.try_lock().map_err(map_lock_error)
}

fn map_lock_error(error: TryLockError) -> WorkspaceMutationClaimError {
    match error {
        TryLockError::WouldBlock => WorkspaceMutationClaimError::Conflict,
        TryLockError::Error(_) => WorkspaceMutationClaimError::StorageUnavailable,
    }
}

#[cfg(all(test, target_os = "macos"))]
mod generation_directory_tests {
    use super::*;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::MetadataExt;

    struct Root(PathBuf);
    impl Drop for Root {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }
    fn fixture() -> (Root, LocalWorkspaceMutationClaim) {
        let root = Root(std::env::temp_dir().join(format!("cabinet-generation-dir-{}", uuid::Uuid::new_v4())));
        let claim = LocalWorkspaceMutationClaim::new(root.0.clone());
        std::fs::create_dir_all(&claim.lock_root).unwrap();
        (root, claim)
    }
    fn actual_sync(file: &File, full: bool) -> std::io::Result<()> {
        if full { return file.sync_all(); }
        loop {
            if unsafe { libc::fsync(file.as_raw_fd()) } == 0 { return Ok(()); }
            let error = std::io::Error::last_os_error();
            if error.kind() != ErrorKind::Interrupted { return Err(error); }
        }
    }

    #[test]
    fn generation_directories_sync_metadata_before_last_flush_on_actual_device() {
        let (root, claim) = fixture();
        let paths = [&claim.lock_root, &root.0];
        let metadata = paths.map(|path| std::fs::metadata(path).unwrap());
        let identities = metadata.each_ref().map(|item| (item.dev(), item.ino()));
        let mut events = Vec::new();
        claim.sync_generation_directories_with(|file, full| {
            let item = file.metadata()?;
            assert!(item.is_dir());
            let index = identities.iter().position(|identity| *identity == (item.dev(), item.ino())).unwrap();
            events.push((index, full));
            actual_sync(file, full)
        }).unwrap();
        let mut expected = vec![(0, false), (1, false)];
        for index in 0..metadata.len() {
            if !metadata[index + 1..].iter().any(|later| later.dev() == metadata[index].dev()) {
                expected.push((index, true));
            }
        }
        assert_eq!(events, expected);
    }

    #[test]
    fn generation_directory_every_sync_error_stops_without_touching_foreign_bytes() {
        let (root, claim) = fixture();
        let foreign = root.0.join("foreign-sentinel");
        std::fs::write(&foreign, b"foreign bytes").unwrap();
        let mut stages = 0;
        claim.sync_generation_directories_with(|file, full| {
            stages += 1;
            actual_sync(file, full)
        }).unwrap();
        assert!(stages >= 3);
        for fail_at in 0..stages {
            let mut visited = 0;
            let result = claim.sync_generation_directories_with(|file, full| {
                let index = visited;
                visited += 1;
                if index == fail_at { return Err(std::io::Error::other("synthetic sync failure")); }
                actual_sync(file, full)
            });
            assert_eq!(result, Err(WorkspaceMutationClaimError::StorageUnavailable));
            assert_eq!(visited, fail_at + 1);
            assert_eq!(std::fs::read(&foreign).unwrap(), b"foreign bytes");
        }
    }

    #[test]
    fn generation_witness_and_counter_barriers_fail_closed_and_reopen_monotonically() {
        for fail_at in 0..2 {
            let (root, claim) = fixture();
            let name = "synthetic.generation";
            claim.advance_generation(name).unwrap();
            let before = std::fs::read(claim.lock_root.join(name)).unwrap();
            let mut visited = 0;
            let result = claim.advance_generation_with_directory_barrier(name, || {
                let index = visited;
                visited += 1;
                assert!(claim.lock_root.join(format!("{name}.established")).is_file());
                assert_eq!(claim.read_generation(name).unwrap(), if index == 0 { 1 } else { 2 });
                if index == fail_at { return Err(WorkspaceMutationClaimError::StorageUnavailable); }
                claim.sync_generation_directories()
            });
            assert_eq!(result, Err(WorkspaceMutationClaimError::StorageUnavailable));
            assert_eq!(visited, fail_at + 1);
            if fail_at == 0 { assert_eq!(std::fs::read(claim.lock_root.join(name)).unwrap(), before); }
            else { assert_eq!(claim.read_generation(name).unwrap(), 2); }
            let reopened = LocalWorkspaceMutationClaim::new(root.0.clone());
            reopened.advance_generation(name).unwrap();
            assert_eq!(reopened.read_generation(name).unwrap(), if fail_at == 0 { 2 } else { 3 });
        }
    }

    #[test]
    fn generation_counter_readback_rejects_drift_without_rollback() {
        let (_root, claim) = fixture();
        let name = "synthetic.generation";
        claim.advance_generation(name).unwrap();
        let mut visited = 0;
        let result = claim.advance_generation_with_directory_barrier(name, || {
            visited += 1;
            claim.sync_generation_directories()?;
            if visited == 2 { std::fs::write(claim.lock_root.join(name), b"9\n").unwrap(); }
            Ok(())
        });
        assert_eq!(result, Err(WorkspaceMutationClaimError::CorruptedLock));
        assert_eq!(claim.read_generation(name).unwrap(), 9);
    }
}
