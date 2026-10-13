//! Durable idempotent projection queue with non-redirected namespace/record reads.
//! Publication syncs its directory chain and verifies exact record readback.
//! Callers retain mutation authority through writes and durable readback;
//! this repository does not acquire workspace claims or authorize asset scope.
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cabinet_domain::document::DocumentId;
use cabinet_domain::projection_work::{
    ProjectionChangeKind, ProjectionKind, ProjectionWork, ProjectionWorkIdentity,
    ProjectionWorkState,
};
use cabinet_domain::version::VersionId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::projection_work::{
    ProjectionEnqueueOutcome, ProjectionWorkRepository, ProjectionWorkRepositoryError,
};

use crate::local_atomic_file::write_text_atomically;
use crate::local_reference_snapshot_io::{read_bounded_text, validate_directories};

const CURRENT_SCHEMA_HEADER: &str = "schema\t3";
const PREVIOUS_SCHEMA_HEADER: &str = "schema\t2";
const LEGACY_SCHEMA_HEADER: &str = "schema\t1";
const MAX_WORK_BYTES: usize = 1_048_576;

#[derive(Debug, Clone)]
pub struct DurableProjectionWorkRepository {
    root: PathBuf,
}

impl DurableProjectionWorkRepository {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn records_root(&self) -> PathBuf {
        self.root.join("operations").join("projection")
    }

    fn validate_records_root(&self) -> Result<(), ProjectionWorkRepositoryError> {
        validate_directories(&self.root, &self.records_root()).map_err(|error| {
            if error == cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable {
                ProjectionWorkRepositoryError::StorageUnavailable
            } else {
                ProjectionWorkRepositoryError::CorruptedRecord
            }
        })
    }

    fn record_path(&self, identity: &ProjectionWorkIdentity) -> PathBuf {
        let key = identity.idempotency_key();
        let first = checksum_with_seed(key.as_bytes(), 0xcbf29ce484222325);
        let second = checksum_with_seed(key.as_bytes(), 0x84222325cbf29ce4);
        self.records_root()
            .join(format!("v2-{first:016x}{second:016x}.work"))
    }

    fn legacy_record_path(&self, identity: &ProjectionWorkIdentity) -> Option<PathBuf> {
        let file_name = format!("{}.work", hex_encode(&identity.idempotency_key()));
        (file_name.len() <= 255).then(|| self.records_root().join(file_name))
    }

    fn enqueue_batch_with_sync(
        &mut self,
        works: Vec<ProjectionWork>,
        sync: impl FnOnce(&Path) -> Result<(), ProjectionWorkRepositoryError>,
    ) -> Result<Vec<ProjectionEnqueueOutcome>, ProjectionWorkRepositoryError> {
        if works.is_empty() || works.len() > 3 {
            return Err(ProjectionWorkRepositoryError::InvalidLimit);
        }
        for work in &works {
            validate_work_size(work)?;
        }
        // Preflight every identity/record before publishing a prefix. Keep exact
        // existing state on replay, including legacy-path records and Ready work.
        let mut publications: Vec<(ProjectionWork, bool)> = Vec::new();
        let mut outcomes = Vec::with_capacity(works.len());
        for work in works {
            if publications.iter().any(|(prior, _)|
                same_idempotency_identity(prior.identity(), work.identity())) {
                outcomes.push(ProjectionEnqueueOutcome::AlreadyExists);
            } else if let Some(existing) = self.get(work.identity())? {
                publications.push((existing, false));
                outcomes.push(ProjectionEnqueueOutcome::AlreadyExists);
            } else {
                publications.push((work, true));
                outcomes.push(ProjectionEnqueueOutcome::Enqueued);
            }
        }
        let records: Vec<_> = publications.iter().filter(|(_, is_new)| *is_new)
            .map(|(work, _)| (self.record_path(work.identity()), encode_work(work))).collect();
        publish_work_records(&records, |path, encoded| {
            write_text_atomically(path, encoded)
                .map(|_| ()).map_err(|_| ProjectionWorkRepositoryError::StorageUnavailable)
        })?;
        // All records share operations/projection. File-sync/rename remains per
        // record; only the common directory chain's durability barrier is shared.
        // Existing-only retry still completes this barrier before certification.
        sync(&self.record_path(publications[0].0.identity()))?;
        for (work, _) in publications {
            if self.get(work.identity())? != Some(work) {
                return Err(ProjectionWorkRepositoryError::CorruptedRecord);
            }
        }
        Ok(outcomes)
    }
}

impl ProjectionWorkRepository for DurableProjectionWorkRepository {
    fn enqueue_batch(
        &mut self,
        works: Vec<ProjectionWork>,
    ) -> Result<Vec<ProjectionEnqueueOutcome>, ProjectionWorkRepositoryError> {
        self.enqueue_batch_with_sync(works, sync_work_parent_directories)
    }

    fn enqueue(
        &mut self,
        work: ProjectionWork,
    ) -> Result<ProjectionEnqueueOutcome, ProjectionWorkRepositoryError> {
        validate_work_size(&work)?;
        let path = self.record_path(work.identity());
        if let Some(existing) = self.get(work.identity())? {
            if !same_idempotency_identity(existing.identity(), work.identity()) {
                return Err(ProjectionWorkRepositoryError::Conflict);
            }
            // A previous attempt may have renamed the record before a sync error.
            // Idempotent replay must finish publication rather than certify visibility alone.
            sync_work_parent_directories(&path)?;
            if self.get(work.identity())? != Some(existing) {
                return Err(ProjectionWorkRepositoryError::CorruptedRecord);
            }
            return Ok(ProjectionEnqueueOutcome::AlreadyExists);
        }
        write_work(&path, &work)?;
        Ok(ProjectionEnqueueOutcome::Enqueued)
    }

    fn get(
        &self,
        identity: &ProjectionWorkIdentity,
    ) -> Result<Option<ProjectionWork>, ProjectionWorkRepositoryError> {
        self.validate_records_root()?;
        match read_work(&self.record_path(identity)) {
            Ok(work) if same_idempotency_identity(work.identity(), identity) => Ok(Some(work)),
            Ok(_) => Err(ProjectionWorkRepositoryError::Conflict),
            Err(ReadWorkError::NotFound) => {
                let Some(legacy_path) = self.legacy_record_path(identity) else {
                    return Ok(None);
                };
                match read_work(&legacy_path) {
                    Ok(work) if same_idempotency_identity(work.identity(), identity) => {
                        Ok(Some(work))
                    }
                    Ok(_) => Err(ProjectionWorkRepositoryError::Conflict),
                    Err(ReadWorkError::NotFound) => Ok(None),
                    Err(ReadWorkError::Repository(error)) => Err(error),
                }
            }
            Err(ReadWorkError::Repository(error)) => Err(error),
        }
    }

    fn replace(
        &mut self,
        work: ProjectionWork,
        expected_state: ProjectionWorkState,
    ) -> Result<(), ProjectionWorkRepositoryError> {
        validate_work_size(&work)?;
        self.validate_records_root()?;
        let primary_path = self.record_path(work.identity());
        let (path, current) = match read_work(&primary_path) {
            Ok(current) => (primary_path, current),
            Err(ReadWorkError::NotFound) => {
                let Some(legacy_path) = self.legacy_record_path(work.identity()) else {
                    return Err(ProjectionWorkRepositoryError::NotFound);
                };
                match read_work(&legacy_path) {
                    Ok(current) => (legacy_path, current),
                    Err(ReadWorkError::NotFound) => {
                        return Err(ProjectionWorkRepositoryError::NotFound);
                    }
                    Err(ReadWorkError::Repository(error)) => return Err(error),
                }
            }
            Err(ReadWorkError::Repository(error)) => return Err(error),
        };
        if !same_idempotency_identity(current.identity(), work.identity()) {
            return Err(ProjectionWorkRepositoryError::Conflict);
        }
        if current.state() != expected_state {
            return Err(ProjectionWorkRepositoryError::Conflict);
        }
        write_work(&path, &work)
    }

    fn list_resumable(
        &self,
        limit: usize,
    ) -> Result<Vec<ProjectionWork>, ProjectionWorkRepositoryError> {
        if limit == 0 {
            return Err(ProjectionWorkRepositoryError::InvalidLimit);
        }
        self.validate_records_root()?;
        let entries = match fs::read_dir(self.records_root()) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(ProjectionWorkRepositoryError::StorageUnavailable),
        };
        let mut paths = entries
            .map(|entry| {
                entry
                    .map(|entry| entry.path())
                    .map_err(|_| ProjectionWorkRepositoryError::StorageUnavailable)
            })
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let mut resumable = Vec::new();
        for path in paths {
            if path.extension().and_then(|value| value.to_str()) != Some("work") {
                continue;
            }
            let work = match read_work(&path) {
                Ok(work) => work,
                Err(ReadWorkError::NotFound) => continue,
                Err(ReadWorkError::Repository(error)) => return Err(error),
            };
            if work.state().is_resumable() {
                resumable.push(work);
                if resumable.len() == limit {
                    break;
                }
            }
        }
        Ok(resumable)
    }
}

fn same_idempotency_identity(
    left: &ProjectionWorkIdentity,
    right: &ProjectionWorkIdentity,
) -> bool {
    left.idempotency_key() == right.idempotency_key()
}

fn publish_work_records(
    records: &[(PathBuf, String)],
    publish: impl Fn(&Path, &str) -> Result<(), ProjectionWorkRepositoryError> + Sync,
) -> Result<(), ProjectionWorkRepositoryError> {
    if records.len() > 3 { return Err(ProjectionWorkRepositoryError::InvalidLimit); }
    for (index, (path, _)) in records.iter().enumerate() {
        if records[..index].iter().any(|(prior, _)| prior == path) {
            return Err(ProjectionWorkRepositoryError::Conflict);
        }
    }
    std::thread::scope(|scope| {
        let mut workers = Vec::with_capacity(records.len());
        let mut failure = None;
        for (path, encoded) in records {
            let publish = &publish;
            match std::thread::Builder::new().spawn_scoped(scope, move || publish(path, encoded)) {
                Ok(worker) => workers.push(worker),
                Err(_) => { failure = Some(ProjectionWorkRepositoryError::StorageUnavailable); break; }
            }
        }
        // Never return while a started publication still owns a file operation,
        // even after a spawn/write failure or panic. Partial records are retried,
        // not rolled back; the caller's directory barrier/readback follows only
        // after all publications succeeded.
        for worker in workers {
            let result = worker.join().unwrap_or(Err(ProjectionWorkRepositoryError::StorageUnavailable));
            if let Err(error) = result { if failure.is_none() { failure = Some(error); } }
        }
        failure.map_or(Ok(()), Err)
    })
}

fn write_work(path: &Path, work: &ProjectionWork) -> Result<(), ProjectionWorkRepositoryError> {
    write_text_atomically(path, encode_work(work))
        .map_err(|_| ProjectionWorkRepositoryError::StorageUnavailable)?;
    sync_work_parent_directories(path)?;
    match read_work(path) {
        Ok(published) if published == *work => Ok(()),
        Ok(_) => Err(ProjectionWorkRepositoryError::CorruptedRecord),
        Err(ReadWorkError::NotFound) => Err(ProjectionWorkRepositoryError::StorageUnavailable),
        Err(ReadWorkError::Repository(error)) => Err(error),
    }
}

fn sync_work_parent_directories(path: &Path) -> Result<(), ProjectionWorkRepositoryError> {
    let mut directory = path.parent().ok_or(ProjectionWorkRepositoryError::StorageUnavailable)?;
    #[cfg(target_os = "macos")]
    let mut chain = Vec::with_capacity(3);
    // operations/projection, operations, then the bootstrap-owned app root.
    // Persist every newly created directory entry without walking above that authority.
    for depth in 0..3 {
        let file = fs::File::open(directory)
            .map_err(|_| ProjectionWorkRepositoryError::StorageUnavailable)?;
        #[cfg(target_os = "macos")]
        {
            use std::os::unix::fs::MetadataExt;
            let device = file.metadata().map_err(|_| ProjectionWorkRepositoryError::StorageUnavailable)?.dev();
            chain.push((file, device));
        }
        #[cfg(not(target_os = "macos"))]
        file.sync_all().map_err(|_| ProjectionWorkRepositoryError::StorageUnavailable)?;
        if depth < 2 {
            directory = directory.parent().ok_or(ProjectionWorkRepositoryError::StorageUnavailable)?;
        }
    }
    #[cfg(target_os = "macos")]
    {
        let devices: Vec<_> = chain.iter().map(|(_, device)| *device).collect();
        sync_work_directory_devices(&devices, |index, full| {
            let file = &chain[index].0;
            if full { file.sync_all() } else { sync_work_directory_metadata(file) }
        }).map_err(|_| ProjectionWorkRepositoryError::StorageUnavailable)?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn sync_work_directory_devices(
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
fn sync_work_directory_metadata(file: &fs::File) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    loop {
        // SAFETY: the borrowed File keeps this descriptor alive; fsync neither
        // retains nor closes it.
        if unsafe { libc::fsync(file.as_raw_fd()) } == 0 { return Ok(()); }
        let error = std::io::Error::last_os_error();
        if error.kind() != ErrorKind::Interrupted { return Err(error); }
    }
}

#[cfg(test)]
mod byte_budget_tests {
    use super::*;

    fn work(ids: [&str; 3], state: ProjectionWorkState, attempt: u32, kind: ProjectionKind, change: ProjectionChangeKind, timestamp: Option<u64>) -> ProjectionWork {
        let identity = ProjectionWorkIdentity::for_change(WorkspaceId::new(ids[0]).unwrap(),
            DocumentId::new(ids[1]).unwrap(), VersionId::new(ids[2]).unwrap(), kind, change);
        let identity = timestamp.map_or_else(|| identity.clone(), |time| identity.clone().with_occurred_at_epoch_ms(time).unwrap());
        ProjectionWork::restore(identity, state, attempt).unwrap()
    }

    #[test]
    fn checked_projection_budget_matches_codec_fields_and_decimal_widths() {
        for state in [ProjectionWorkState::Pending, ProjectionWorkState::Indexing, ProjectionWorkState::Ready,
            ProjectionWorkState::RetryScheduled, ProjectionWorkState::Failed] {
            let attempts: &[u32] = if state == ProjectionWorkState::Pending { &[0] } else { &[1, 10, u32::MAX] };
            for &attempt in attempts {
                for kind in [ProjectionKind::Search, ProjectionKind::Links, ProjectionKind::Graph] {
                    for change in [ProjectionChangeKind::Created, ProjectionChangeKind::Updated, ProjectionChangeKind::Restored,
                        ProjectionChangeKind::Renamed, ProjectionChangeKind::Deleted, ProjectionChangeKind::AssetAttached, ProjectionChangeKind::AssetDetached] {
                        for timestamp in [None, Some(1), Some(u64::MAX)] {
                            let value = work(["한😀", "문서😀", "버전😀"], state, attempt, kind, change, timestamp);
                            let encoded = encode_work(&value);
                            assert_eq!(encoded_work_size(&value), Some(encoded.len()));
                            assert_eq!(decode_work(&encoded).unwrap(), value);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn each_unicode_identity_field_counts_toward_the_exact_producer_limit() {
        let mut saw_exact = false;
        for field in 0..3 {
            for attempt in [1, 10] {
                let ids = ["한😀", "문😀", "버😀"];
                let seed = work(ids, ProjectionWorkState::Indexing, attempt, ProjectionKind::Graph, ProjectionChangeKind::Updated, Some(u64::MAX));
                let remaining = (MAX_WORK_BYTES - encoded_work_size(&seed).unwrap()) / 2;
                for extra in [0, 1] {
                    let large = ids[field].to_owned() + &"w".repeat(remaining + extra);
                    let mut candidate = ids;
                    candidate[field] = &large;
                    let value = work(candidate, ProjectionWorkState::Indexing, attempt, ProjectionKind::Graph, ProjectionChangeKind::Updated, Some(u64::MAX));
                    let encoded = encode_work(&value);
                    assert_eq!(encoded_work_size(&value), Some(encoded.len()));
                    assert_eq!(validate_work_size(&value).is_ok(), encoded.len() <= MAX_WORK_BYTES);
                    saw_exact |= encoded.len() == MAX_WORK_BYTES;
                    assert_eq!(decode_work(&encoded).unwrap(), value);
                }
            }
        }
        assert!(saw_exact);
    }
}

#[cfg(test)]
mod batch_publication_tests {
    use super::*;

    fn publication_records() -> Vec<(PathBuf, String)> {
        (0..3).map(|index| (PathBuf::from(index.to_string()), index.to_string())).collect()
    }

    #[test]
    fn work_file_publication_overlaps_three_records_and_joins() {
        use std::sync::{Condvar, Mutex};
        let entered = Mutex::new(0);
        let changed = Condvar::new();
        let completed = std::sync::atomic::AtomicUsize::new(0);
        let result = publish_work_records(&publication_records(), |_, _| {
            let mut count = entered.lock().unwrap();
            *count += 1;
            changed.notify_all();
            let (count, timeout) = changed.wait_timeout_while(count, std::time::Duration::from_secs(2), |count| *count < 3).unwrap();
            if timeout.timed_out() && *count < 3 { return Err(ProjectionWorkRepositoryError::StorageUnavailable); }
            completed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        });
        assert_eq!(result, Ok(()));
        assert_eq!(completed.load(std::sync::atomic::Ordering::SeqCst), 3);
    }

    #[test]
    fn work_file_publication_error_joins_every_started_record() {
        let completed = std::sync::atomic::AtomicUsize::new(0);
        let result = publish_work_records(&publication_records(), |_, encoded| {
            completed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if encoded == "0" { Err(ProjectionWorkRepositoryError::StorageUnavailable) } else { Ok(()) }
        });
        assert_eq!(result, Err(ProjectionWorkRepositoryError::StorageUnavailable));
        assert_eq!(completed.load(std::sync::atomic::Ordering::SeqCst), 3);
    }

    #[test]
    fn work_file_publication_panic_is_typed_and_other_records_are_joined() {
        let completed = std::sync::atomic::AtomicUsize::new(0);
        let result = publish_work_records(&publication_records(), |_, encoded| {
            completed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if encoded == "0" { panic!("synthetic publication failure"); }
            Ok(())
        });
        assert_eq!(result, Err(ProjectionWorkRepositoryError::StorageUnavailable));
        assert_eq!(completed.load(std::sync::atomic::Ordering::SeqCst), 3);
    }

    #[test]
    fn work_file_publication_rejects_aliases_and_excess_before_any_write() {
        let called = std::sync::atomic::AtomicUsize::new(0);
        let publish = |_: &Path, _: &str| { called.fetch_add(1, std::sync::atomic::Ordering::SeqCst); Ok(()) };
        let mut oversized = publication_records();
        oversized.push((PathBuf::from("3"), "3".to_string()));
        assert_eq!(publish_work_records(&oversized, publish), Err(ProjectionWorkRepositoryError::InvalidLimit));
        let aliases = vec![(PathBuf::from("same"), "a".to_string()), (PathBuf::from("same"), "b".to_string())];
        assert_eq!(publish_work_records(&aliases, publish), Err(ProjectionWorkRepositoryError::Conflict));
        assert_eq!(publish_work_records(&[], publish), Ok(()));
        assert_eq!(called.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    #[test]
    fn work_file_publication_partial_failure_retains_completed_records_for_restart_retry() {
        let profile = Profile::new();
        let repository = DurableProjectionWorkRepository::new(profile.0.clone());
        let batch = works();
        let records: Vec<_> = batch.iter().map(|work| (repository.record_path(work.identity()), encode_work(work))).collect();
        let failed = &records[0].0;
        let result = publish_work_records(&records, |path, encoded| {
            if path == failed { return Err(ProjectionWorkRepositoryError::StorageUnavailable); }
            write_text_atomically(path, encoded).map(|_| ())
                .map_err(|_| ProjectionWorkRepositoryError::StorageUnavailable)
        });
        assert_eq!(result, Err(ProjectionWorkRepositoryError::StorageUnavailable));
        let mut restarted = DurableProjectionWorkRepository::new(profile.0.clone());
        assert_eq!(restarted.get(batch[0].identity()).unwrap(), None);
        for work in &batch[1..] { assert_eq!(restarted.get(work.identity()).unwrap(), Some(work.clone())); }
        assert_eq!(restarted.enqueue_batch(batch.clone()).unwrap(), vec![ProjectionEnqueueOutcome::Enqueued,
            ProjectionEnqueueOutcome::AlreadyExists, ProjectionEnqueueOutcome::AlreadyExists]);
        for work in batch { assert_eq!(restarted.get(work.identity()).unwrap(), Some(work)); }
    }

    #[cfg(unix)]
    #[test]
    fn batch_directory_open_failure_preserves_records_and_restart_retry_finishes() {
        use std::os::unix::fs::PermissionsExt;
        struct RestorePermissions(PathBuf, fs::Permissions);
        impl Drop for RestorePermissions {
            fn drop(&mut self) { fs::set_permissions(&self.0, self.1.clone()).unwrap(); }
        }
        for depth in 0..3 {
            let profile = Profile::new();
            let mut repository = DurableProjectionWorkRepository::new(profile.0.clone());
            let batch = works();
            let directories = [repository.records_root(), profile.0.join("operations"), profile.0.clone()];
            fs::create_dir_all(&directories[0]).unwrap();
            let denied = &directories[depth];
            let restore = RestorePermissions(denied.clone(), fs::metadata(denied).unwrap().permissions());
            fs::set_permissions(denied, fs::Permissions::from_mode(0o300)).unwrap();
            assert_eq!(fs::File::open(denied).unwrap_err().kind(), ErrorKind::PermissionDenied);
            assert_eq!(repository.enqueue_batch(batch.clone()), Err(ProjectionWorkRepositoryError::StorageUnavailable));
            drop(restore);
            let mut restarted = DurableProjectionWorkRepository::new(profile.0.clone());
            for work in &batch { assert_eq!(restarted.get(work.identity()).unwrap(), Some(work.clone())); }
            assert_eq!(restarted.enqueue_batch(batch.clone()).unwrap(), vec![ProjectionEnqueueOutcome::AlreadyExists; 3]);
            for work in batch { assert_eq!(restarted.get(work.identity()).unwrap(), Some(work)); }
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn work_directory_device_policy_orders_metadata_before_last_full_per_device() {
        for (devices, expected) in [
            (vec![7, 7, 7], vec![(0, false), (1, false), (2, false), (2, true)]),
            (vec![7, 8, 7], vec![(0, false), (1, false), (2, false), (1, true), (2, true)]),
            (vec![7, 8, 9], vec![(0, false), (1, false), (2, false), (0, true), (1, true), (2, true)]),
        ] {
            let mut calls = Vec::new();
            sync_work_directory_devices(&devices, |index, full| { calls.push((index, full)); Ok(()) }).unwrap();
            assert_eq!(calls, expected);
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn work_directory_device_policy_propagates_every_barrier_error() {
        let expected = [(0, false), (1, false), (2, false), (0, true), (1, true), (2, true)];
        for failure in 0..expected.len() {
            let mut calls = Vec::new();
            let result = sync_work_directory_devices(&[7, 8, 9], |index, full| {
                calls.push((index, full));
                if calls.len() == failure + 1 { Err(std::io::Error::from(ErrorKind::PermissionDenied)) }
                else { Ok(()) }
            });
            assert_eq!(result.unwrap_err().kind(), ErrorKind::PermissionDenied);
            assert_eq!(calls, expected[..=failure]);
        }
    }

    struct Profile(PathBuf);
    impl Profile {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!("cabinet-projection-batch-{}", uuid::Uuid::new_v4()));
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }
    impl Drop for Profile {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    fn works() -> Vec<ProjectionWork> {
        [ProjectionKind::Search, ProjectionKind::Links, ProjectionKind::Graph].into_iter().map(|kind|
            ProjectionWork::pending(ProjectionWorkIdentity::for_change(
                WorkspaceId::new("workspace-1").unwrap(), DocumentId::new("doc-1").unwrap(),
                VersionId::new("version-1").unwrap(), kind, ProjectionChangeKind::Created,
            ))).collect()
    }

    #[test]
    fn batch_shares_one_directory_barrier_and_reads_back_every_record_after_restart() {
        let profile = Profile::new();
        let mut repository = DurableProjectionWorkRepository::new(profile.0.clone());
        let batch = works();
        let mut barriers = 0;
        let outcomes = repository.enqueue_batch_with_sync(batch.clone(), |path| {
            barriers += 1;
            sync_work_parent_directories(path)
        }).unwrap();
        assert_eq!(barriers, 1);
        assert_eq!(outcomes, vec![ProjectionEnqueueOutcome::Enqueued; 3]);
        let restarted = DurableProjectionWorkRepository::new(profile.0.clone());
        for work in batch { assert_eq!(restarted.get(work.identity()).unwrap(), Some(work)); }
    }

    #[test]
    fn failed_batch_barrier_is_not_success_and_existing_only_retry_finishes_publication() {
        let profile = Profile::new();
        let mut repository = DurableProjectionWorkRepository::new(profile.0.clone());
        let batch = works();
        assert_eq!(repository.enqueue_batch_with_sync(batch.clone(), |_| Err(ProjectionWorkRepositoryError::StorageUnavailable)),
            Err(ProjectionWorkRepositoryError::StorageUnavailable));
        let mut barriers = 0;
        assert_eq!(repository.enqueue_batch_with_sync(batch.clone(), |path| {
            barriers += 1;
            sync_work_parent_directories(path)
        }).unwrap(), vec![ProjectionEnqueueOutcome::AlreadyExists; 3]);
        assert_eq!(barriers, 1, "visible records alone cannot certify the interrupted barrier");
        for work in batch { assert_eq!(repository.get(work.identity()).unwrap(), Some(work)); }
    }

    #[test]
    fn readback_drift_after_batch_barrier_is_not_reported_as_success() {
        let profile = Profile::new();
        let mut repository = DurableProjectionWorkRepository::new(profile.0.clone());
        let batch = works();
        let target = repository.record_path(batch[2].identity());
        let error = repository.enqueue_batch_with_sync(batch, |path| {
            sync_work_parent_directories(path)?;
            fs::write(&target, b"corrupted after sync").unwrap();
            Ok(())
        }).unwrap_err();
        assert_eq!(error, ProjectionWorkRepositoryError::CorruptedRecord);
    }

    #[test]
    fn incomplete_publication_retry_preserves_existing_work_and_fills_only_the_missing_record() {
        let profile = Profile::new();
        let mut repository = DurableProjectionWorkRepository::new(profile.0.clone());
        let batch = works();
        let missing = repository.record_path(batch[2].identity());
        assert_eq!(repository.enqueue_batch_with_sync(batch.clone(), |_| {
            fs::remove_file(&missing).unwrap();
            Err(ProjectionWorkRepositoryError::StorageUnavailable)
        }), Err(ProjectionWorkRepositoryError::StorageUnavailable));
        let outcomes = repository.enqueue_batch(batch.clone()).unwrap();
        assert_eq!(outcomes, vec![ProjectionEnqueueOutcome::AlreadyExists,
            ProjectionEnqueueOutcome::AlreadyExists, ProjectionEnqueueOutcome::Enqueued]);
        let restarted = DurableProjectionWorkRepository::new(profile.0.clone());
        for work in batch { assert_eq!(restarted.get(work.identity()).unwrap(), Some(work)); }
    }

    #[test]
    fn late_corruption_preflight_does_not_publish_an_earlier_new_record() {
        let profile = Profile::new();
        let mut repository = DurableProjectionWorkRepository::new(profile.0.clone());
        let batch = works();
        let fresh = repository.record_path(batch[0].identity());
        let bad = repository.record_path(batch[2].identity());
        fs::create_dir_all(bad.parent().unwrap()).unwrap();
        fs::write(&bad, b"corrupted existing record").unwrap();
        assert_eq!(repository.enqueue_batch(batch), Err(ProjectionWorkRepositoryError::CorruptedRecord));
        assert!(!fresh.exists());
        assert_eq!(fs::read(bad).unwrap(), b"corrupted existing record");
    }

    #[test]
    fn duplicate_input_keeps_existing_state_and_invalid_batches_have_no_effects() {
        let profile = Profile::new();
        let mut repository = DurableProjectionWorkRepository::new(profile.0.clone());
        let pending = works().remove(0);
        let indexing = pending.clone().transition(cabinet_domain::projection_work::ProjectionWorkEvent::Start).unwrap();
        repository.enqueue(indexing.clone()).unwrap();
        assert_eq!(repository.enqueue_batch(vec![pending.clone(), pending.clone()]).unwrap(),
            vec![ProjectionEnqueueOutcome::AlreadyExists; 2]);
        assert_eq!(repository.get(pending.identity()).unwrap(), Some(indexing));
        assert_eq!(repository.enqueue_batch(Vec::new()), Err(ProjectionWorkRepositoryError::InvalidLimit));
        assert_eq!(repository.enqueue_batch(vec![pending; 4]), Err(ProjectionWorkRepositoryError::InvalidLimit));
    }
}

enum ReadWorkError {
    NotFound,
    Repository(ProjectionWorkRepositoryError),
}

fn read_work(path: &Path) -> Result<ProjectionWork, ReadWorkError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => (),
        Ok(_) => return Err(ReadWorkError::Repository(ProjectionWorkRepositoryError::CorruptedRecord)),
        Err(error) if error.kind() == ErrorKind::NotFound => return Err(ReadWorkError::NotFound),
        Err(_) => return Err(ReadWorkError::Repository(ProjectionWorkRepositoryError::StorageUnavailable)),
    }
    use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
    let text = read_bounded_text(path, MAX_WORK_BYTES as u64, Error::StorageUnavailable).map_err(|error| {
        ReadWorkError::Repository(match error {
            Error::StorageUnavailable => ProjectionWorkRepositoryError::StorageUnavailable,
            _ => ProjectionWorkRepositoryError::CorruptedRecord,
        })
    })?;
    decode_work(&text).map_err(ReadWorkError::Repository)
}

fn encode_work(work: &ProjectionWork) -> String {
    let identity = work.identity();
    encode_work_with_ids(work, &hex_encode(identity.workspace_id().as_str()),
        &hex_encode(identity.document_id().as_str()), &hex_encode(identity.version_id().as_str()))
}
fn encoded_work_size(work: &ProjectionWork) -> Option<usize> {
    let identity = work.identity();
    let envelope = encode_work_with_ids(work, "", "", "").len();
    [identity.workspace_id().as_str(), identity.document_id().as_str(), identity.version_id().as_str()]
        .iter().try_fold(envelope, |size, value| size.checked_add(value.len().checked_mul(2)?))
}
fn validate_work_size(work: &ProjectionWork) -> Result<(), ProjectionWorkRepositoryError> {
    match encoded_work_size(work) {
        Some(size) if size <= MAX_WORK_BYTES => Ok(()),
        _ => Err(ProjectionWorkRepositoryError::CorruptedRecord),
    }
}
fn encode_work_with_ids(work: &ProjectionWork, workspace: &str, document: &str, version: &str) -> String {
    let identity = work.identity();
    let payload = format!(
        "workspace\t{}\ndocument\t{}\nversion\t{}\nkind\t{}\nchange\t{}\noccurred_at_epoch_ms\t{}\nstate\t{}\nattempt\t{}\n",
        workspace,
        document,
        version,
        identity.kind().as_str(),
        identity.change_kind().as_str(),
        identity
            .occurred_at_epoch_ms()
            .map(|value| value.to_string())
            .unwrap_or_default(),
        encode_state(work.state()),
        work.attempt(),
    );
    format!(
        "{CURRENT_SCHEMA_HEADER}\nchecksum\t{:016x}\n{payload}",
        checksum(payload.as_bytes())
    )
}

fn decode_work(text: &str) -> Result<ProjectionWork, ProjectionWorkRepositoryError> {
    let mut lines = text.lines();
    let schema = match lines.next() {
        Some(CURRENT_SCHEMA_HEADER) => 3,
        Some(PREVIOUS_SCHEMA_HEADER) => 2,
        Some(LEGACY_SCHEMA_HEADER) => 1,
        Some(line) if line.starts_with("schema\t") => {
            return Err(ProjectionWorkRepositoryError::UnsupportedSchema);
        }
        _ => return Err(ProjectionWorkRepositoryError::CorruptedRecord),
    };
    let expected = lines
        .next()
        .and_then(|line| line.strip_prefix("checksum\t"))
        .and_then(|value| u64::from_str_radix(value, 16).ok())
        .ok_or(ProjectionWorkRepositoryError::CorruptedRecord)?;
    let payload = format!("{}\n", lines.collect::<Vec<_>>().join("\n"));
    if checksum(payload.as_bytes()) != expected {
        return Err(ProjectionWorkRepositoryError::CorruptedRecord);
    }
    let fields = payload
        .lines()
        .map(|line| line.split_once('\t'))
        .collect::<Option<Vec<_>>>()
        .ok_or(ProjectionWorkRepositoryError::CorruptedRecord)?;
    if fields.len()
        != if schema == 3 {
            8
        } else if schema == 2 {
            7
        } else {
            6
        }
    {
        return Err(ProjectionWorkRepositoryError::CorruptedRecord);
    }
    let find = |name: &str| {
        fields
            .iter()
            .find_map(|(key, value)| (*key == name).then_some(*value))
            .ok_or(ProjectionWorkRepositoryError::CorruptedRecord)
    };
    let workspace = WorkspaceId::new(&hex_decode(find("workspace")?)?)
        .map_err(|_| ProjectionWorkRepositoryError::CorruptedRecord)?;
    let document = DocumentId::new(&hex_decode(find("document")?)?)
        .map_err(|_| ProjectionWorkRepositoryError::CorruptedRecord)?;
    let version = VersionId::new(&hex_decode(find("version")?)?)
        .map_err(|_| ProjectionWorkRepositoryError::CorruptedRecord)?;
    let kind = decode_kind(find("kind")?)?;
    let change_kind = if schema >= 2 {
        decode_change_kind(find("change")?)?
    } else {
        ProjectionChangeKind::Updated
    };
    let identity =
        ProjectionWorkIdentity::for_change(workspace, document, version, kind, change_kind);
    let identity = if schema == 3 {
        let value = find("occurred_at_epoch_ms")?;
        if value.is_empty() {
            identity
        } else {
            identity
                .with_occurred_at_epoch_ms(
                    value
                        .parse::<u64>()
                        .map_err(|_| ProjectionWorkRepositoryError::CorruptedRecord)?,
                )
                .map_err(|_| ProjectionWorkRepositoryError::CorruptedRecord)?
        }
    } else {
        identity
    };
    let attempt = find("attempt")?
        .parse::<u32>()
        .map_err(|_| ProjectionWorkRepositoryError::CorruptedRecord)?;
    ProjectionWork::restore(identity, decode_state(find("state")?)?, attempt)
        .map_err(|_| ProjectionWorkRepositoryError::CorruptedRecord)
}

const fn encode_state(state: ProjectionWorkState) -> &'static str {
    match state {
        ProjectionWorkState::Pending => "pending",
        ProjectionWorkState::Indexing => "indexing",
        ProjectionWorkState::Ready => "ready",
        ProjectionWorkState::RetryScheduled => "retry_scheduled",
        ProjectionWorkState::Failed => "failed",
    }
}

fn decode_state(value: &str) -> Result<ProjectionWorkState, ProjectionWorkRepositoryError> {
    match value {
        "pending" => Ok(ProjectionWorkState::Pending),
        "indexing" => Ok(ProjectionWorkState::Indexing),
        "ready" => Ok(ProjectionWorkState::Ready),
        "retry_scheduled" => Ok(ProjectionWorkState::RetryScheduled),
        "failed" => Ok(ProjectionWorkState::Failed),
        _ => Err(ProjectionWorkRepositoryError::CorruptedRecord),
    }
}

fn decode_kind(value: &str) -> Result<ProjectionKind, ProjectionWorkRepositoryError> {
    match value {
        "search" => Ok(ProjectionKind::Search),
        "links" => Ok(ProjectionKind::Links),
        "graph" => Ok(ProjectionKind::Graph),
        _ => Err(ProjectionWorkRepositoryError::CorruptedRecord),
    }
}

fn decode_change_kind(value: &str) -> Result<ProjectionChangeKind, ProjectionWorkRepositoryError> {
    match value {
        "created" => Ok(ProjectionChangeKind::Created),
        "updated" => Ok(ProjectionChangeKind::Updated),
        "restored" => Ok(ProjectionChangeKind::Restored),
        "renamed" => Ok(ProjectionChangeKind::Renamed),
        "deleted" => Ok(ProjectionChangeKind::Deleted),
        "asset_attached" => Ok(ProjectionChangeKind::AssetAttached),
        "asset_detached" => Ok(ProjectionChangeKind::AssetDetached),
        _ => Err(ProjectionWorkRepositoryError::CorruptedRecord),
    }
}

fn checksum(bytes: &[u8]) -> u64 {
    checksum_with_seed(bytes, 0xcbf29ce484222325)
}

fn checksum_with_seed(bytes: &[u8], seed: u64) -> u64 {
    bytes.iter().fold(seed, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

fn hex_encode(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn hex_decode(value: &str) -> Result<String, ProjectionWorkRepositoryError> {
    if value.len() % 2 != 0 {
        return Err(ProjectionWorkRepositoryError::CorruptedRecord);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let text = std::str::from_utf8(pair)
                .map_err(|_| ProjectionWorkRepositoryError::CorruptedRecord)?;
            u8::from_str_radix(text, 16).map_err(|_| ProjectionWorkRepositoryError::CorruptedRecord)
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|_| ProjectionWorkRepositoryError::CorruptedRecord)
}
