use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cabinet_domain::document::{DocumentId, DocumentPath, DocumentTitle};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::workspace_home::{
    WorkspaceHomeBackupStatus, WorkspaceHomeChangeProjection, WorkspaceHomeDocumentMutation,
    WorkspaceHomeDocumentMutationPort, WorkspaceHomeDocumentProjection, WorkspaceHomeHealthStatus,
    WorkspaceHomeProjection, WorkspaceHomeProjectionError, WorkspaceHomeProjectionLimits,
    WorkspaceHomeProjectionPort, WorkspaceHomeSummaryProjection, WorkspaceHomeTagProjection,
    WorkspaceHomeUnfinishedProjection,
};

use crate::local_atomic_file::write_text_atomically;

const SCHEMA_HEADER: &str = "schema\t1";
// Approved cache envelope only; document bodies, asset bytes and item counts
// are not restricted by this adapter's read/publication budget.
const MAX_HOME_CACHE_BYTES: u64 = 64 * 1024 * 1024;

#[cfg(test)]
mod cache_size_tests {
    use super::*;

    #[test]
    fn oversized_valid_home_cache_is_rejected_without_mutation_and_can_be_explicitly_replaced() {
        struct Profile(PathBuf);
        impl Drop for Profile { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let profile = Profile(std::env::temp_dir().join(format!("cabinet-home-size-{}", uuid::Uuid::new_v4())));
        let mut store = LocalWorkspaceHomeProjectionStore::new(profile.0.clone());
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let empty = WorkspaceHomeProjection::empty(WorkspaceHomeBackupStatus::NeverCreated,
            WorkspaceHomeHealthStatus::Healthy);
        store.replace_projection(&workspace, &empty).unwrap();
        let path = store.projection_path(&workspace);
        // Valid legacy numeric text with leading zeros; one metadata item, not
        // a fixture that allocates a directory-sized list of domain objects.
        let mut encoded = String::from("schema\t1\nbackup\tNeverCreated\nhealth\tHealthy\nsummary\t");
        let tail = "1\t0\t0\n";
        encoded.extend(std::iter::repeat_n('0', 64 * 1024 * 1024 + 1 - encoded.len() - tail.len()));
        encoded.push_str(tail);
        assert_eq!(encoded.len(), 67_108_865);
        assert_eq!(decode_projection(&encoded).unwrap().summary().document_count(), 1);
        fs::write(&path, &encoded).unwrap();
        let limits = WorkspaceHomeProjectionLimits::new(1, 1, 1, 1, 1).unwrap();
        let error = store.load_workspace_home(&workspace, limits).unwrap_err();
        assert_eq!(error.code(), "workspace_home_projection.cache_limit_exceeded");
        let error = store.apply_document_mutation(&workspace,
            WorkspaceHomeDocumentMutation::RemoveDocument { document_id: DocumentId::new("absent").unwrap() }, 1).unwrap_err();
        assert_eq!(error.code(), "workspace_home_projection.cache_limit_exceeded");
        assert_eq!(fs::read(&path).unwrap(), encoded.as_bytes());
        assert_eq!(store.write_projection_after_barrier(&path, &encoded,
            || panic!("over-budget publication must not reach its barrier")),
            Err(WorkspaceHomeProjectionError::CacheLimitExceeded));
        assert_eq!(fs::read(&path).unwrap(), encoded.as_bytes());
        // Remove only a redundant numeric leading zero, preserving the same
        // valid metadata and exercising exact physical byte boundaries.
        let zero = encoded.find("summary\t").unwrap() + "summary\t".len();
        for expected_size in [67_108_864, 67_108_863] {
            encoded.remove(zero);
            assert_eq!(encoded.len(), expected_size);
            fs::write(&path, &encoded).unwrap();
            assert_eq!(store.load_workspace_home(&workspace, limits).unwrap().summary().document_count(), 1);
            assert_eq!(fs::read(&path).unwrap(), encoded.as_bytes());
        }
        store.replace_projection(&workspace, &empty).unwrap();
        let reopened = LocalWorkspaceHomeProjectionStore::new(profile.0.clone());
        assert_eq!(reopened.load_workspace_home(&workspace, limits).unwrap(), empty);
    }
}

#[cfg(test)]
mod authoritative_mutation_tests {
    use super::*;

    struct Profile(PathBuf);
    impl Drop for Profile { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

    fn seeded() -> (Profile, LocalWorkspaceHomeProjectionStore, WorkspaceId, WorkspaceHomeProjection) {
        let profile = Profile(std::env::temp_dir().join(format!("cabinet-home-authority-{}", uuid::Uuid::new_v4())));
        let store = LocalWorkspaceHomeProjectionStore::new(profile.0.clone());
        let workspace = WorkspaceId::new("workspace").unwrap();
        let documents: Vec<_> = (0..101).map(|index| WorkspaceHomeDocumentProjection::new(
            DocumentId::new(&format!("doc-{index}")).unwrap(), DocumentTitle::new("Title").unwrap(),
            DocumentPath::new(&format!("notes/{index}.md")).unwrap(),
        )).collect();
        let projection = WorkspaceHomeProjection::new(documents.clone(), documents,
            (0..101).map(|index| WorkspaceHomeTagProjection::new(&format!("tag-{index}"), 1).unwrap()).collect(),
            (0..101).map(|index| WorkspaceHomeChangeProjection::new(DocumentId::new(&format!("doc-{index}")).unwrap(), "Changed").unwrap()).collect(),
            (0..101).map(|index| WorkspaceHomeUnfinishedProjection::new(DocumentId::new(&format!("doc-{index}")).unwrap(), "Review").unwrap()).collect(),
            WorkspaceHomeBackupStatus::Fresh, WorkspaceHomeHealthStatus::Degraded,
        ).with_summary(WorkspaceHomeSummaryProjection::new(101, 12, 3));
        store.replace_projection(&workspace, &projection).unwrap();
        (profile, store, workspace, projection)
    }

    #[test]
    fn home_authoritative_upsert_preserves_lists_beyond_query_limit() {
        let (_profile, mut store, workspace, before) = seeded();
        let limits = WorkspaceHomeProjectionLimits::new(1, 1, 1, 1, 1).unwrap();
        assert_eq!(store.load_workspace_home(&workspace, limits).unwrap().favorites().len(), 1);
        store.apply_document_mutation(&workspace, WorkspaceHomeDocumentMutation::UpsertRecent {
            document: WorkspaceHomeDocumentProjection::new(DocumentId::new("new-doc").unwrap(),
                DocumentTitle::new("New").unwrap(), DocumentPath::new("notes/new.md").unwrap()),
            change_summary: "Created".to_string(),
        }, 1).unwrap();
        let persisted = decode_projection(&fs::read_to_string(store.projection_path(&workspace)).unwrap()).unwrap();
        assert_eq!(persisted.favorites(), before.favorites());
        assert_eq!(persisted.tags(), before.tags());
        assert_eq!(persisted.unfinished_items(), before.unfinished_items());
        assert_eq!(persisted.summary(), before.summary());
        assert_eq!(persisted.recent_documents().len(), 1);
        assert_eq!(persisted.recent_changes().len(), 1);
    }

    #[test]
    fn home_authoritative_remove_only_removes_target_without_truncating_other_entries() {
        let (_profile, mut store, workspace, before) = seeded();
        store.apply_document_mutation(&workspace, WorkspaceHomeDocumentMutation::RemoveDocument {
            document_id: DocumentId::new("doc-0").unwrap(),
        }, 100).unwrap();
        let persisted = decode_projection(&fs::read_to_string(store.projection_path(&workspace)).unwrap()).unwrap();
        assert_eq!(persisted.recent_documents(), &before.recent_documents()[1..]);
        assert_eq!(persisted.favorites(), &before.favorites()[1..]);
        assert_eq!(persisted.recent_changes(), &before.recent_changes()[1..]);
        assert_eq!(persisted.unfinished_items(), &before.unfinished_items()[1..]);
        assert_eq!(persisted.tags(), before.tags());
        assert_eq!(persisted.summary(), before.summary());
    }
}

#[cfg(target_os = "macos")]
fn sync_home_directory_devices(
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
fn sync_home_directory_metadata(file: &fs::File) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    loop {
        // SAFETY: File owns a live descriptor throughout this synchronous call;
        // fsync does not retain or close it.
        if unsafe { libc::fsync(file.as_raw_fd()) } == 0 { return Ok(()); }
        let error = std::io::Error::last_os_error();
        if error.kind() != ErrorKind::Interrupted { return Err(error); }
    }
}

#[cfg(test)]
mod namespace_latency_tests {
    use super::*;
    use std::time::Instant;

    #[cfg(target_os = "macos")]
    #[test]
    fn home_directory_device_policy_syncs_all_metadata_before_last_full_per_device() {
        for (devices, expected) in [
            (vec![7, 7], vec![(0, false), (1, false), (1, true)]),
            (vec![7, 8, 7], vec![(0, false), (1, false), (2, false), (1, true), (2, true)]),
            (vec![7, 8], vec![(0, false), (1, false), (0, true), (1, true)]),
        ] {
            let mut calls = Vec::new();
            sync_home_directory_devices(&devices, |index, full| { calls.push((index, full)); Ok(()) }).unwrap();
            assert_eq!(calls, expected);
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn home_directory_device_policy_stops_at_every_failed_barrier() {
        let expected = [(0, false), (1, false), (0, true), (1, true)];
        for failure in 0..expected.len() {
            let mut calls = Vec::new();
            let result = sync_home_directory_devices(&[7, 8], |index, full| {
                calls.push((index, full));
                if calls.len() == failure + 1 { Err(std::io::Error::from(ErrorKind::PermissionDenied)) }
                else { Ok(()) }
            });
            assert_eq!(result.unwrap_err().kind(), ErrorKind::PermissionDenied);
            assert_eq!(calls, expected[..=failure]);
        }
    }

    #[test]
    fn home_publication_after_barrier_readback_failures_preserve_drift() {
        struct Fixture(PathBuf);
        impl Drop for Fixture { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        for mode in ["corrupt", "drift", "extra", "missing"] {
            let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-home-readback-{}", uuid::Uuid::new_v4())));
            let store = LocalWorkspaceHomeProjectionStore::new(fixture.0.clone());
            let workspace = WorkspaceId::new("workspace").unwrap();
            let path = store.projection_path(&workspace);
            let encoded = encode_projection(&WorkspaceHomeProjection::empty(WorkspaceHomeBackupStatus::NeverCreated, WorkspaceHomeHealthStatus::Healthy));
            let changed = match mode {
                "corrupt" => b"{broken".to_vec(),
                "drift" => encode_projection(&WorkspaceHomeProjection::empty(WorkspaceHomeBackupStatus::Fresh, WorkspaceHomeHealthStatus::Healthy)).into_bytes(),
                "extra" => format!("{encoded}\n").into_bytes(),
                "missing" => Vec::new(),
                _ => unreachable!(),
            };
            let result = store.write_projection_after_barrier(&path, &encoded, || {
                if mode == "missing" { fs::remove_file(&path).unwrap(); }
                else { fs::write(&path, &changed).unwrap(); }
            });
            if mode == "missing" {
                assert_eq!(result, Err(WorkspaceHomeProjectionError::StorageUnavailable));
                assert!(!path.exists());
            } else {
                assert_eq!(result, Err(WorkspaceHomeProjectionError::CorruptedProjection));
                assert_eq!(fs::read(path).unwrap(), changed, "no rollback or cleanup of replacement bytes");
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn home_publication_readback_redirect_preserves_foreign_bytes() {
        struct Fixture(PathBuf);
        impl Drop for Fixture { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-home-readback-redirect-{}", uuid::Uuid::new_v4())));
        fs::create_dir_all(&fixture.0).unwrap();
        let store = LocalWorkspaceHomeProjectionStore::new(fixture.0.join("app"));
        let path = store.projection_path(&WorkspaceId::new("workspace").unwrap());
        let foreign = fixture.0.join("foreign");
        fs::write(&foreign, b"foreign sentinel").unwrap();
        let encoded = encode_projection(&WorkspaceHomeProjection::empty(WorkspaceHomeBackupStatus::NeverCreated, WorkspaceHomeHealthStatus::Healthy));
        let result = store.write_projection_after_barrier(&path, &encoded, || {
            fs::remove_file(&path).unwrap();
            std::os::unix::fs::symlink(&foreign, &path).unwrap();
        });
        assert_eq!(result, Err(WorkspaceHomeProjectionError::InvalidProjectionText));
        assert!(fs::symlink_metadata(path).unwrap().file_type().is_symlink());
        assert_eq!(fs::read(foreign).unwrap(), b"foreign sentinel");
    }

    #[test]
    fn home_namespace_guard_and_query_latency_are_measured_separately() {
        struct Fixture(PathBuf);
        impl Drop for Fixture {
            fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
        }
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-home-latency-{}", uuid::Uuid::new_v4())));
        let store = LocalWorkspaceHomeProjectionStore::new(fixture.0.clone());
        let workspace = WorkspaceId::new("workspace").unwrap();
        let projection = WorkspaceHomeProjection::empty(WorkspaceHomeBackupStatus::NeverCreated, WorkspaceHomeHealthStatus::Healthy);
        store.replace_projection(&workspace, &projection).unwrap();
        let path = store.projection_path(&workspace);
        let limits = WorkspaceHomeProjectionLimits::new(100,100,100,100,100).unwrap();
        let mut guard = Vec::with_capacity(200);
        let mut query = Vec::with_capacity(200);
        for iteration in 0..220 {
            let started = Instant::now();
            assert_eq!(store.validate_projection_path(&path), Ok(true));
            let guard_ns = started.elapsed().as_nanos();
            let started = Instant::now();
            assert_eq!(store.load_workspace_home(&workspace, limits), Ok(projection.clone()));
            let query_ns = started.elapsed().as_nanos();
            if iteration >= 20 { guard.push(guard_ns); query.push(query_ns); }
        }
        guard.sort_unstable(); query.sort_unstable();
        // Diagnostic Development Log only; no product data or acceptance exemption.
        eprintln!("home.namespace.guard_p95_us={} query_p95_us={} guard_max_us={} query_max_us={} warmup=20 samples=200 build=debug",
            guard[189] / 1000, query[189] / 1000, guard[199] / 1000, query[199] / 1000);
    }
}

#[derive(Debug, Clone)]
pub struct LocalWorkspaceHomeProjectionStore {
    root: PathBuf,
}

impl LocalWorkspaceHomeProjectionStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn replace_projection(
        &self,
        workspace_id: &WorkspaceId,
        projection: &WorkspaceHomeProjection,
    ) -> Result<(), WorkspaceHomeProjectionError> {
        let path = self.projection_path(workspace_id);
        self.write_projection_after_barrier(&path, &encode_projection(projection), || {})
    }

    fn write_projection_after_barrier(&self, path: &Path, encoded: &str,
        after_barrier: impl FnOnce()) -> Result<(), WorkspaceHomeProjectionError> {
        self.validate_projection_path(&path)?;
        if encoded.len() as u64 > MAX_HOME_CACHE_BYTES {
            return Err(WorkspaceHomeProjectionError::CacheLimitExceeded);
        }
        write_text_atomically(path, encoded)
            .map_err(|_| WorkspaceHomeProjectionError::StorageUnavailable)?;
        let mut directory = path.parent().ok_or(WorkspaceHomeProjectionError::InvalidProjectionText)?;
        #[cfg(target_os = "macos")]
        let mut chain = Vec::new();
        loop {
            crate::local_reference_snapshot_io::validate_directories(&self.root, directory)
                .map_err(|error| {
                    if error == cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable {
                        WorkspaceHomeProjectionError::StorageUnavailable
                    } else { WorkspaceHomeProjectionError::InvalidProjectionText }
                })?;
            let file = fs::File::open(directory)
                .map_err(|_| WorkspaceHomeProjectionError::StorageUnavailable)?;
            #[cfg(target_os = "macos")]
            {
                use std::os::unix::fs::MetadataExt;
                let device = file.metadata().map_err(|_| WorkspaceHomeProjectionError::StorageUnavailable)?.dev();
                chain.push((file, device));
            }
            #[cfg(not(target_os = "macos"))]
            file.sync_all().map_err(|_| WorkspaceHomeProjectionError::StorageUnavailable)?;
            if directory == self.root { break; }
            directory = directory.parent().ok_or(WorkspaceHomeProjectionError::InvalidProjectionText)?;
        }
        #[cfg(target_os = "macos")]
        {
            let devices: Vec<_> = chain.iter().map(|(_, device)| *device).collect();
            sync_home_directory_devices(&devices, |index, full| {
                let file = &chain[index].0;
                if full { file.sync_all() } else { sync_home_directory_metadata(file) }
            }).map_err(|_| WorkspaceHomeProjectionError::StorageUnavailable)?;
        }
        after_barrier();
        self.validate_projection_path(path)?;
        use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
        let actual = crate::local_reference_snapshot_io::read_bounded_text(path, encoded.len() as u64, Error::ProjectionNotReady)
            .map_err(|error| match error {
                Error::ProjectionNotReady | Error::StorageUnavailable => WorkspaceHomeProjectionError::StorageUnavailable,
                _ => WorkspaceHomeProjectionError::CorruptedProjection,
            })?;
        if actual != encoded { return Err(WorkspaceHomeProjectionError::CorruptedProjection); }
        Ok(())
    }

    fn validate_projection_path(&self, path: &Path) -> Result<bool, WorkspaceHomeProjectionError> {
        if self.root.as_os_str().is_empty() {
            return Err(WorkspaceHomeProjectionError::StorageUnavailable);
        }
        let parent = path.parent().ok_or(WorkspaceHomeProjectionError::InvalidProjectionText)?;
        crate::local_reference_snapshot_io::validate_directories(&self.root, parent)
            .map_err(|error| {
                if error == cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable {
                    WorkspaceHomeProjectionError::StorageUnavailable
                } else {
                    // The shared validator already checked root on the normal
                    // path. Inspect it again only to classify a rejected plain
                    // file root without following a redirect.
                    match fs::symlink_metadata(&self.root) {
                        Ok(metadata) if !metadata.is_dir() && !metadata.file_type().is_symlink() => WorkspaceHomeProjectionError::StorageUnavailable,
                        _ => WorkspaceHomeProjectionError::InvalidProjectionText,
                    }
                }
            })?;
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(true),
            Ok(_) => Err(WorkspaceHomeProjectionError::InvalidProjectionText),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(_) => Err(WorkspaceHomeProjectionError::StorageUnavailable),
        }
    }

    fn projection_path(&self, workspace_id: &WorkspaceId) -> PathBuf {
        self.root
            .join("home-projections")
            .join(format!("{}.snapshot", hex_encode(workspace_id.as_str())))
    }

    fn load_projection(
        &self,
        workspace_id: &WorkspaceId,
    ) -> Result<WorkspaceHomeProjection, WorkspaceHomeProjectionError> {
        let path = self.projection_path(workspace_id);
        self.validate_projection_path(&path)?;
        use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
        let text = match crate::local_reference_snapshot_io::read_bounded_text(
            &path, MAX_HOME_CACHE_BYTES, Error::ProjectionNotReady,
        ) {
            Ok(text) => text,
            Err(Error::ProjectionNotReady) => {
                return Ok(WorkspaceHomeProjection::empty(
                    WorkspaceHomeBackupStatus::NeverCreated,
                    WorkspaceHomeHealthStatus::Healthy,
                ));
            }
            Err(Error::LimitExceeded) => return Err(WorkspaceHomeProjectionError::CacheLimitExceeded),
            Err(Error::StorageUnavailable) => return Err(WorkspaceHomeProjectionError::StorageUnavailable),
            Err(_) => return Err(WorkspaceHomeProjectionError::CorruptedProjection),
        };
        decode_projection(&text)
    }
}

impl WorkspaceHomeProjectionPort for LocalWorkspaceHomeProjectionStore {
    fn load_workspace_home(
        &self,
        workspace_id: &WorkspaceId,
        limits: WorkspaceHomeProjectionLimits,
    ) -> Result<WorkspaceHomeProjection, WorkspaceHomeProjectionError> {
        self.load_projection(workspace_id).map(|projection| apply_limits(projection, limits))
    }
}

impl WorkspaceHomeDocumentMutationPort for LocalWorkspaceHomeProjectionStore {
    fn apply_document_mutation(
        &mut self,
        workspace_id: &WorkspaceId,
        mutation: WorkspaceHomeDocumentMutation,
        capacity: u16,
    ) -> Result<(), WorkspaceHomeProjectionError> {
        if capacity == 0 || capacity > 100 {
            return Err(WorkspaceHomeProjectionError::InvalidLimit);
        }
        // Query limits are presentation bounds, not storage authority. Preserve
        // every valid stored item before applying this mutation's own policy.
        let current = self.load_projection(workspace_id)?;
        let updated = apply_document_mutation(current, mutation, capacity)?;
        self.replace_projection(workspace_id, &updated)
    }
}

fn apply_document_mutation(
    current: WorkspaceHomeProjection,
    mutation: WorkspaceHomeDocumentMutation,
    capacity: u16,
) -> Result<WorkspaceHomeProjection, WorkspaceHomeProjectionError> {
    match mutation {
        WorkspaceHomeDocumentMutation::UpsertRecent {
            document,
            change_summary,
        } => {
            let document_id = document.document_id().to_string();
            let mut recent_documents = vec![document];
            recent_documents.extend(
                current
                    .recent_documents()
                    .iter()
                    .filter(|item| item.document_id() != document_id)
                    .cloned(),
            );
            recent_documents.truncate(capacity as usize);

            let mut recent_changes = vec![WorkspaceHomeChangeProjection::new(
                DocumentId::new(&document_id)
                    .map_err(|_| WorkspaceHomeProjectionError::InvalidProjectionText)?,
                &change_summary,
            )?];
            recent_changes.extend(
                current
                    .recent_changes()
                    .iter()
                    .filter(|item| item.document_id() != document_id)
                    .cloned(),
            );
            recent_changes.truncate(capacity as usize);

            Ok(WorkspaceHomeProjection::new(
                recent_documents,
                current.favorites().to_vec(),
                current.tags().to_vec(),
                recent_changes,
                current.unfinished_items().to_vec(),
                current.backup_status(),
                current.health_status(),
            )
            .with_summary(current.summary()))
        }
        WorkspaceHomeDocumentMutation::RemoveDocument { document_id } => {
            let document_id = document_id.as_str();
            Ok(WorkspaceHomeProjection::new(
                current
                    .recent_documents()
                    .iter()
                    .filter(|item| item.document_id() != document_id)
                    .cloned()
                    .collect(),
                current
                    .favorites()
                    .iter()
                    .filter(|item| item.document_id() != document_id)
                    .cloned()
                    .collect(),
                current.tags().to_vec(),
                current
                    .recent_changes()
                    .iter()
                    .filter(|item| item.document_id() != document_id)
                    .cloned()
                    .collect(),
                current
                    .unfinished_items()
                    .iter()
                    .filter(|item| item.document_id() != document_id)
                    .cloned()
                    .collect(),
                current.backup_status(),
                current.health_status(),
            )
            .with_summary(current.summary()))
        }
    }
}

fn encode_projection(projection: &WorkspaceHomeProjection) -> String {
    let mut lines = vec![
        SCHEMA_HEADER.to_string(),
        format!(
            "backup\t{}",
            encode_backup_status(projection.backup_status())
        ),
        format!(
            "health\t{}",
            encode_health_status(projection.health_status())
        ),
        format!(
            "summary\t{}\t{}\t{}",
            projection.summary().document_count(),
            projection.summary().asset_count(),
            projection.summary().canvas_count()
        ),
    ];
    lines.extend(
        projection
            .recent_documents()
            .iter()
            .map(|item| encode_document("recent", item)),
    );
    lines.extend(
        projection
            .favorites()
            .iter()
            .map(|item| encode_document("favorite", item)),
    );
    lines.extend(projection.tags().iter().map(|item| {
        format!(
            "tag\t{}\t{}",
            hex_encode(item.label()),
            item.document_count()
        )
    }));
    lines.extend(projection.recent_changes().iter().map(|item| {
        format!(
            "change\t{}\t{}",
            hex_encode(item.document_id()),
            hex_encode(item.summary())
        )
    }));
    lines.extend(projection.unfinished_items().iter().map(|item| {
        format!(
            "unfinished\t{}\t{}",
            hex_encode(item.document_id()),
            hex_encode(item.label())
        )
    }));
    format!("{}\n", lines.join("\n"))
}

fn decode_projection(text: &str) -> Result<WorkspaceHomeProjection, WorkspaceHomeProjectionError> {
    let mut lines = text.lines();
    if lines.next() != Some(SCHEMA_HEADER) {
        return Err(WorkspaceHomeProjectionError::CorruptedProjection);
    }

    let mut backup_status = None;
    let mut health_status = None;
    let mut summary = None;
    let mut recent_documents = Vec::new();
    let mut favorites = Vec::new();
    let mut tags = Vec::new();
    let mut recent_changes = Vec::new();
    let mut unfinished_items = Vec::new();

    for line in lines {
        let fields = line.split('\t').collect::<Vec<_>>();
        match fields.as_slice() {
            ["backup", value] if backup_status.is_none() => {
                backup_status = Some(decode_backup_status(value)?);
            }
            ["health", value] if health_status.is_none() => {
                health_status = Some(decode_health_status(value)?);
            }
            ["summary", document_count, asset_count, canvas_count] if summary.is_none() => {
                summary = Some(WorkspaceHomeSummaryProjection::new(
                    decode_count(document_count)?,
                    decode_count(asset_count)?,
                    decode_count(canvas_count)?,
                ));
            }
            ["recent", id, title, path] => {
                recent_documents.push(decode_document(id, title, path)?);
            }
            ["favorite", id, title, path] => {
                favorites.push(decode_document(id, title, path)?);
            }
            ["tag", label, count] => {
                let count = count
                    .parse::<u32>()
                    .map_err(|_| WorkspaceHomeProjectionError::CorruptedProjection)?;
                tags.push(
                    WorkspaceHomeTagProjection::new(&hex_decode(label)?, count)
                        .map_err(|_| WorkspaceHomeProjectionError::CorruptedProjection)?,
                );
            }
            ["change", id, summary] => {
                recent_changes.push(
                    WorkspaceHomeChangeProjection::new(
                        decode_document_id(id)?,
                        &hex_decode(summary)?,
                    )
                    .map_err(|_| WorkspaceHomeProjectionError::CorruptedProjection)?,
                );
            }
            ["unfinished", id, label] => {
                unfinished_items.push(
                    WorkspaceHomeUnfinishedProjection::new(
                        decode_document_id(id)?,
                        &hex_decode(label)?,
                    )
                    .map_err(|_| WorkspaceHomeProjectionError::CorruptedProjection)?,
                );
            }
            _ => return Err(WorkspaceHomeProjectionError::CorruptedProjection),
        }
    }

    Ok(WorkspaceHomeProjection::new(
        recent_documents,
        favorites,
        tags,
        recent_changes,
        unfinished_items,
        backup_status.ok_or(WorkspaceHomeProjectionError::CorruptedProjection)?,
        health_status.ok_or(WorkspaceHomeProjectionError::CorruptedProjection)?,
    )
    .with_summary(summary.unwrap_or_default()))
}

fn apply_limits(
    projection: WorkspaceHomeProjection,
    limits: WorkspaceHomeProjectionLimits,
) -> WorkspaceHomeProjection {
    let summary = projection.summary();
    WorkspaceHomeProjection::new(
        projection
            .recent_documents()
            .iter()
            .take(limits.recent_documents() as usize)
            .cloned()
            .collect(),
        projection
            .favorites()
            .iter()
            .take(limits.favorites() as usize)
            .cloned()
            .collect(),
        projection
            .tags()
            .iter()
            .take(limits.tags() as usize)
            .cloned()
            .collect(),
        projection
            .recent_changes()
            .iter()
            .take(limits.recent_changes() as usize)
            .cloned()
            .collect(),
        projection
            .unfinished_items()
            .iter()
            .take(limits.unfinished_items() as usize)
            .cloned()
            .collect(),
        projection.backup_status(),
        projection.health_status(),
    )
    .with_summary(summary)
}

fn decode_count(value: &str) -> Result<u32, WorkspaceHomeProjectionError> {
    value
        .parse::<u32>()
        .map_err(|_| WorkspaceHomeProjectionError::CorruptedProjection)
}

fn encode_document(kind: &str, item: &WorkspaceHomeDocumentProjection) -> String {
    format!(
        "{kind}\t{}\t{}\t{}",
        hex_encode(item.document_id()),
        hex_encode(item.title()),
        hex_encode(item.path())
    )
}

fn decode_document(
    id: &str,
    title: &str,
    path: &str,
) -> Result<WorkspaceHomeDocumentProjection, WorkspaceHomeProjectionError> {
    Ok(WorkspaceHomeDocumentProjection::new(
        decode_document_id(id)?,
        DocumentTitle::new(&hex_decode(title)?)
            .map_err(|_| WorkspaceHomeProjectionError::CorruptedProjection)?,
        DocumentPath::new(&hex_decode(path)?)
            .map_err(|_| WorkspaceHomeProjectionError::CorruptedProjection)?,
    ))
}

fn decode_document_id(value: &str) -> Result<DocumentId, WorkspaceHomeProjectionError> {
    DocumentId::new(&hex_decode(value)?)
        .map_err(|_| WorkspaceHomeProjectionError::CorruptedProjection)
}

fn encode_backup_status(status: WorkspaceHomeBackupStatus) -> &'static str {
    match status {
        WorkspaceHomeBackupStatus::NeverCreated => "NeverCreated",
        WorkspaceHomeBackupStatus::Available => "Available",
        WorkspaceHomeBackupStatus::Fresh => "Fresh",
        WorkspaceHomeBackupStatus::Stale => "Stale",
        WorkspaceHomeBackupStatus::Failed => "Failed",
    }
}

fn decode_backup_status(
    value: &str,
) -> Result<WorkspaceHomeBackupStatus, WorkspaceHomeProjectionError> {
    match value {
        "NeverCreated" => Ok(WorkspaceHomeBackupStatus::NeverCreated),
        "Available" => Ok(WorkspaceHomeBackupStatus::Available),
        "Fresh" => Ok(WorkspaceHomeBackupStatus::Fresh),
        "Stale" => Ok(WorkspaceHomeBackupStatus::Stale),
        "Failed" => Ok(WorkspaceHomeBackupStatus::Failed),
        _ => Err(WorkspaceHomeProjectionError::CorruptedProjection),
    }
}

fn encode_health_status(status: WorkspaceHomeHealthStatus) -> &'static str {
    match status {
        WorkspaceHomeHealthStatus::Healthy => "Healthy",
        WorkspaceHomeHealthStatus::Degraded => "Degraded",
        WorkspaceHomeHealthStatus::ReadOnlyRecovery => "ReadOnlyRecovery",
    }
}

fn decode_health_status(
    value: &str,
) -> Result<WorkspaceHomeHealthStatus, WorkspaceHomeProjectionError> {
    match value {
        "Healthy" => Ok(WorkspaceHomeHealthStatus::Healthy),
        "Degraded" => Ok(WorkspaceHomeHealthStatus::Degraded),
        "ReadOnlyRecovery" => Ok(WorkspaceHomeHealthStatus::ReadOnlyRecovery),
        _ => Err(WorkspaceHomeProjectionError::CorruptedProjection),
    }
}

fn hex_encode(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn hex_decode(value: &str) -> Result<String, WorkspaceHomeProjectionError> {
    if value.len() % 2 != 0 {
        return Err(WorkspaceHomeProjectionError::CorruptedProjection);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let text = std::str::from_utf8(pair)
                .map_err(|_| WorkspaceHomeProjectionError::CorruptedProjection)?;
            u8::from_str_radix(text, 16)
                .map_err(|_| WorkspaceHomeProjectionError::CorruptedProjection)
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|_| WorkspaceHomeProjectionError::CorruptedProjection)
}
