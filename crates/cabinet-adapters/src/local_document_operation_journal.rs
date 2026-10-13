use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::{
    DocumentExpectedCurrentVersion, DocumentMutationFingerprint, DocumentMutationKind,
    DocumentOperationId, DocumentOperationIdentity,
};
use cabinet_domain::projection_work::ProjectionChangeKind;
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::document_revision_commit::{
    DocumentOperationJournalClaim, DocumentOperationJournalError, DocumentOperationJournalPort,
    DocumentOperationJournalRecord, DocumentOperationJournalState,
    DocumentOperationTerminalFailure, DocumentRevisionCommitResult,
};
use serde::{Deserialize, Serialize};

use crate::local_atomic_file::write_text_atomically;

pub const DOCUMENT_OPERATION_JOURNAL_DIR: &str = "document-operation-journal";
const DOCUMENT_OPERATION_JOURNAL_SCHEMA_VERSION: u32 = 1;
// Repository envelope budget shared in policy with deletion/import journals;
// document bodies and asset bytes are stored elsewhere and are not limited here.
const MAX_RECORD_BYTES: u64 = 16 * 1024;

#[cfg(target_os = "macos")]
fn sync_journal_directory_devices(
    devices: &[u64],
    mut sync: impl FnMut(usize, bool) -> std::io::Result<()>,
) -> std::io::Result<()> {
    // Flush every directory's namespace before the final hardware flush on
    // each actual descriptor device. No credit crosses a device boundary.
    for index in 0..devices.len() {
        sync(index, false)?;
    }
    for (index, device) in devices.iter().enumerate() {
        if !devices[index + 1..].contains(device) {
            sync(index, true)?;
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn sync_journal_directory_metadata(file: &File) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    loop {
        // SAFETY: File retains its live descriptor throughout this call;
        // fsync neither retains nor closes it.
        if unsafe { libc::fsync(file.as_raw_fd()) } == 0 { return Ok(()); }
        let error = std::io::Error::last_os_error();
        if error.kind() != ErrorKind::Interrupted { return Err(error); }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod directory_device_policy_tests {
    use super::*;

    #[test]
    fn journal_directory_metadata_precedes_last_full_flush_on_each_actual_device() {
        for (devices, expected) in [
            (vec![7, 7], vec![(0, false), (1, false), (1, true)]),
            (vec![7, 8], vec![(0, false), (1, false), (0, true), (1, true)]),
            (vec![7, 8, 7], vec![(0, false), (1, false), (2, false), (1, true), (2, true)]),
        ] {
            let mut actual = Vec::new();
            sync_journal_directory_devices(&devices, |index, full| {
                actual.push((index, full));
                Ok(())
            }).unwrap();
            assert_eq!(actual, expected, "metadata is never skipped and different devices are never credited");
        }
    }

    #[test]
    fn journal_directory_metadata_or_full_flush_failure_stops_before_readback() {
        let expected = [(0, false), (1, false), (0, true), (1, true)];
        for fail_at in 0..expected.len() {
            let mut actual = Vec::new();
            let result = sync_journal_directory_devices(&[7, 8], |index, full| {
                actual.push((index, full));
                if actual.len() == fail_at + 1 {
                    Err(std::io::Error::other("synthetic sync failure"))
                } else { Ok(()) }
            });
            assert!(result.is_err());
            assert_eq!(actual, expected[..=fail_at]);
        }
    }
}

#[cfg(test)]
mod admission_lock_tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn live_operation_lock_waits_for_release_instead_of_exhausting_poll_budget() {
        let temp = Temp(std::env::temp_dir().join(format!(
            "cabinet-journal-live-lock-{}", uuid::Uuid::new_v4(),
        )));
        let operation = DocumentOperationId::new("held-operation").unwrap();
        let journal = LocalDocumentOperationJournal::new(temp.0.clone());
        let held = journal.acquire_lock(&operation).unwrap();
        let root = temp.0.clone();
        let (started_tx, started_rx) = mpsc::channel();
        let (finished_tx, finished_rx) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            let journal = LocalDocumentOperationJournal::new(root);
            started_tx.send(()).unwrap();
            let result = journal.acquire_lock(&operation).map(drop);
            finished_tx.send(result).unwrap();
        });
        started_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(matches!(finished_rx.recv_timeout(Duration::from_millis(500)),
            Err(mpsc::RecvTimeoutError::Timeout)),
            "a live owner must serialize the contender, not produce a spurious storage failure");
        drop(held);
        finished_rx.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
        worker.join().unwrap();
    }

    #[test]
    fn stable_lock_reuses_empty_marker_and_rejects_nonempty_or_redirected_files() {
        let temp = Temp(std::env::temp_dir().join(format!(
            "cabinet-journal-stable-lock-{}", uuid::Uuid::new_v4(),
        )));
        let operation = DocumentOperationId::new("stable-operation").unwrap();
        let journal = LocalDocumentOperationJournal::new(temp.0.clone());
        let held = journal.acquire_lock(&operation).unwrap();
        let path = journal.lock_path(&operation);
        drop(held);
        assert_eq!(fs::metadata(&path).unwrap().len(), 0,
            "lock inode must remain stable after release");
        drop(journal.acquire_lock(&operation).unwrap());
        fs::write(&path, b"invalid lock evidence").unwrap();
        assert!(matches!(journal.acquire_lock(&operation),
            Err(DocumentOperationJournalError::CorruptedJournal)));
        assert_eq!(fs::read(&path).unwrap(), b"invalid lock evidence");
        #[cfg(unix)] {
            let foreign = temp.0.join("foreign-lock");
            fs::write(&foreign, b"").unwrap();
            fs::remove_file(&path).unwrap();
            std::os::unix::fs::symlink(&foreign, &path).unwrap();
            assert!(matches!(journal.acquire_lock(&operation),
                Err(DocumentOperationJournalError::CorruptedJournal)));
            assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
            assert_eq!(fs::metadata(foreign).unwrap().len(), 0);
        }
        assert!(matches!(LocalDocumentOperationJournal::new(PathBuf::new()).acquire_lock(&operation),
            Err(DocumentOperationJournalError::StorageUnavailable)),
            "empty app root must fail before filesystem effects");
    }
}

#[derive(Debug, Clone)]
pub struct LocalDocumentOperationJournal {
    root: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalCommittedRestoreCandidate {
    operation_id: DocumentOperationId,
    workspace_id: WorkspaceId,
    document_id: DocumentId,
    version_id: VersionId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalRecoverableRestoreCandidate {
    operation_id: DocumentOperationId,
    workspace_id: WorkspaceId,
    document_id: DocumentId,
    previous_version_id: VersionId,
    version_id: VersionId,
    revision_number: DocumentRevisionNumber,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalClaimedRestoreCandidate {
    operation_id: DocumentOperationId,
    workspace_id: WorkspaceId,
    document_id: DocumentId,
    previous_version_id: VersionId,
}

impl LocalClaimedRestoreCandidate {
    pub const fn operation_id(&self) -> &DocumentOperationId {
        &self.operation_id
    }

    pub const fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    pub const fn document_id(&self) -> &DocumentId {
        &self.document_id
    }

    pub const fn previous_version_id(&self) -> &VersionId {
        &self.previous_version_id
    }
}

impl LocalRecoverableRestoreCandidate {
    pub const fn operation_id(&self) -> &DocumentOperationId {
        &self.operation_id
    }

    pub const fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    pub const fn document_id(&self) -> &DocumentId {
        &self.document_id
    }

    pub const fn previous_version_id(&self) -> &VersionId {
        &self.previous_version_id
    }

    pub const fn version_id(&self) -> &VersionId {
        &self.version_id
    }

    pub const fn revision_number(&self) -> DocumentRevisionNumber {
        self.revision_number
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalCommittedAttachmentMutationCandidate {
    operation_id: DocumentOperationId,
    workspace_id: WorkspaceId,
    document_id: DocumentId,
    version_id: VersionId,
    change_kind: ProjectionChangeKind,
}

impl LocalCommittedAttachmentMutationCandidate {
    /// Reload this exact journal under Root→Doc before authorizing recovery effects.
    pub const fn operation_id(&self) -> &DocumentOperationId {
        &self.operation_id
    }

    pub const fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    pub const fn document_id(&self) -> &DocumentId {
        &self.document_id
    }

    pub const fn version_id(&self) -> &VersionId {
        &self.version_id
    }

    pub const fn change_kind(&self) -> ProjectionChangeKind {
        self.change_kind
    }
}

impl LocalCommittedRestoreCandidate {
    /// Identifies the exact journal to reload under the mutation authority before replay.
    pub const fn operation_id(&self) -> &DocumentOperationId {
        &self.operation_id
    }
    pub const fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    pub const fn document_id(&self) -> &DocumentId {
        &self.document_id
    }

    pub const fn version_id(&self) -> &VersionId {
        &self.version_id
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalRestoreCandidateScanError {
    InvalidLimit,
    StorageUnavailable,
    CorruptedJournal,
}

impl LocalDocumentOperationJournal {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Persists a restore's published version as nonterminal before current projections begin.
    pub fn record_restore_recovery_required(
        &mut self,
        operation_id: &DocumentOperationId,
        result: DocumentRevisionCommitResult,
    ) -> Result<(), DocumentOperationJournalError> {
        let _lock = self.acquire_lock(operation_id)?;
        let record = self
            .read_record(operation_id)?
            .ok_or(DocumentOperationJournalError::NotClaimed)?;
        if record.identity().kind() != DocumentMutationKind::Restore {
            return Err(DocumentOperationJournalError::IdentityConflict);
        }
        self.write_record(&record.record_recovery_required(result)?)
    }

    /// Marks a published restore revision as nonterminal when a later current projection fails.
    pub fn mark_restore_recovery_required(
        &mut self,
        operation_id: &DocumentOperationId,
    ) -> Result<(), DocumentOperationJournalError> {
        let _lock = self.acquire_lock(operation_id)?;
        let record = self
            .read_record(operation_id)?
            .ok_or(DocumentOperationJournalError::NotClaimed)?;
        if record.identity().kind() != DocumentMutationKind::Restore {
            return Err(DocumentOperationJournalError::IdentityConflict);
        }
        self.write_record(&record.require_recovery()?)
    }

    /// Restores terminal success only after the same restore operation has fully converged.
    pub fn finish_restore_recovery(
        &mut self,
        operation_id: &DocumentOperationId,
    ) -> Result<(), DocumentOperationJournalError> {
        let _lock = self.acquire_lock(operation_id)?;
        let record = self
            .read_record(operation_id)?
            .ok_or(DocumentOperationJournalError::NotClaimed)?;
        if record.identity().kind() != DocumentMutationKind::Restore {
            return Err(DocumentOperationJournalError::IdentityConflict);
        }
        self.write_record(&record.finish_recovery()?)
    }

    pub fn list_committed_restore_candidates(
        &self,
        limit: usize,
    ) -> Result<Vec<LocalCommittedRestoreCandidate>, LocalRestoreCandidateScanError> {
        self.list_committed_restore_candidates_in_page(limit, None, JournalPageMode::PublicPrefix)
    }

    // Advisory pages only; recovery reloads exact identities under Root→Doc.
    // Public discovery keeps its prefix contract and no cursor is persisted.
    pub(crate) fn list_committed_restore_candidates_after(
        &self,
        limit: usize,
        after: Option<&DocumentOperationId>,
    ) -> Result<Vec<LocalCommittedRestoreCandidate>, LocalRestoreCandidateScanError> {
        self.list_committed_restore_candidates_in_page(limit, after, JournalPageMode::BoundedRecovery)
    }

    fn list_committed_restore_candidates_in_page(
        &self,
        limit: usize,
        after: Option<&DocumentOperationId>,
        mode: JournalPageMode,
    ) -> Result<Vec<LocalCommittedRestoreCandidate>, LocalRestoreCandidateScanError> {
        self.scan_restore_records(limit, DocumentOperationJournalState::Committed, after, mode)?
            .into_iter()
            .map(|record| {
                let result = record
                    .result()
                    .ok_or(LocalRestoreCandidateScanError::CorruptedJournal)?;
                Ok(LocalCommittedRestoreCandidate {
                    operation_id: record.identity().operation_id().clone(),
                    workspace_id: record.identity().workspace_id().clone(),
                    document_id: record.identity().document_id().clone(),
                    version_id: result.version_id().clone(),
                })
            })
            .collect()
    }

    /// Lists only nonterminal restores whose exact previous/candidate identities survived restart.
    pub fn list_recoverable_restore_candidates(
        &self,
        limit: usize,
    ) -> Result<Vec<LocalRecoverableRestoreCandidate>, LocalRestoreCandidateScanError> {
        self.list_recoverable_restore_candidates_in_page(limit, None, JournalPageMode::PublicPrefix)
    }

    // Private recovery may progress past leased-authoritative stale records.
    pub(crate) fn list_recoverable_restore_candidates_after(
        &self,
        limit: usize,
        after: Option<&DocumentOperationId>,
    ) -> Result<Vec<LocalRecoverableRestoreCandidate>, LocalRestoreCandidateScanError> {
        self.list_recoverable_restore_candidates_in_page(limit, after, JournalPageMode::BoundedRecovery)
    }

    fn list_recoverable_restore_candidates_in_page(
        &self,
        limit: usize,
        after: Option<&DocumentOperationId>,
        mode: JournalPageMode,
    ) -> Result<Vec<LocalRecoverableRestoreCandidate>, LocalRestoreCandidateScanError> {
        self.scan_restore_records(limit, DocumentOperationJournalState::RecoveryRequired, after, mode)?
            .into_iter()
            .map(|record| {
                let identity = record.identity();
                let DocumentExpectedCurrentVersion::MustMatch(previous_version_id) =
                    identity.expected_current()
                else {
                    return Err(LocalRestoreCandidateScanError::CorruptedJournal);
                };
                let result = record
                    .result()
                    .ok_or(LocalRestoreCandidateScanError::CorruptedJournal)?;
                Ok(LocalRecoverableRestoreCandidate {
                    operation_id: identity.operation_id().clone(),
                    workspace_id: identity.workspace_id().clone(),
                    document_id: identity.document_id().clone(),
                    previous_version_id: previous_version_id.clone(),
                    version_id: result.version_id().clone(),
                    revision_number: result.revision_number(),
                })
            })
            .collect()
    }

    /// Lists claimed restores without inventing a version result before publication is verified.
    pub fn list_claimed_restore_candidates(
        &self,
        limit: usize,
    ) -> Result<Vec<LocalClaimedRestoreCandidate>, LocalRestoreCandidateScanError> {
        self.list_claimed_restore_candidates_in_page(limit, None, JournalPageMode::PublicPrefix)
    }

    // Same exact typed scan, with an advisory private recovery cursor only.
    pub(crate) fn list_claimed_restore_candidates_after(
        &self,
        limit: usize,
        after: Option<&DocumentOperationId>,
    ) -> Result<Vec<LocalClaimedRestoreCandidate>, LocalRestoreCandidateScanError> {
        self.list_claimed_restore_candidates_in_page(limit, after, JournalPageMode::BoundedRecovery)
    }

    fn list_claimed_restore_candidates_in_page(
        &self,
        limit: usize,
        after: Option<&DocumentOperationId>,
        mode: JournalPageMode,
    ) -> Result<Vec<LocalClaimedRestoreCandidate>, LocalRestoreCandidateScanError> {
        self.scan_restore_records(limit, DocumentOperationJournalState::Claimed, after, mode)?
            .into_iter()
            .map(|record| {
                let identity = record.identity();
                let DocumentExpectedCurrentVersion::MustMatch(previous_version_id) =
                    identity.expected_current()
                else {
                    return Err(LocalRestoreCandidateScanError::CorruptedJournal);
                };
                if record.result().is_some() {
                    return Err(LocalRestoreCandidateScanError::CorruptedJournal);
                }
                Ok(LocalClaimedRestoreCandidate {
                    operation_id: identity.operation_id().clone(),
                    workspace_id: identity.workspace_id().clone(),
                    document_id: identity.document_id().clone(),
                    previous_version_id: previous_version_id.clone(),
                })
            })
            .collect()
    }

    fn scan_restore_records(
        &self,
        limit: usize,
        state: DocumentOperationJournalState,
        after: Option<&DocumentOperationId>,
        mode: JournalPageMode,
    ) -> Result<Vec<DocumentOperationJournalRecord>, LocalRestoreCandidateScanError> {
        self.scan_record_page(limit, after, mode, |record| {
            Ok((record.state() == state && record.identity().kind() == DocumentMutationKind::Restore)
                .then_some(record))
        })
    }

    pub fn list_committed_attachment_mutation_candidates(
        &self,
        limit: usize,
    ) -> Result<Vec<LocalCommittedAttachmentMutationCandidate>, LocalRestoreCandidateScanError> {
        self.list_attachment_candidates_in_page(limit, None, JournalPageMode::PublicPrefix)
    }

    // Advisory discovery only; exact identities are reloaded under Root→Doc.
    pub(crate) fn list_committed_attachment_mutation_candidates_after(
        &self,
        limit: usize,
        after: Option<&DocumentOperationId>,
    ) -> Result<Vec<LocalCommittedAttachmentMutationCandidate>, LocalRestoreCandidateScanError> {
        self.list_attachment_candidates_in_page(limit, after, JournalPageMode::BoundedRecovery)
    }

    fn list_attachment_candidates_in_page(
        &self,
        limit: usize,
        after: Option<&DocumentOperationId>,
        mode: JournalPageMode,
    ) -> Result<Vec<LocalCommittedAttachmentMutationCandidate>, LocalRestoreCandidateScanError> {
        self.scan_record_page(limit, after, mode, |record| {
            let change_kind = match record.identity().kind() {
                DocumentMutationKind::AttachAsset | DocumentMutationKind::LinkAsset => ProjectionChangeKind::AssetAttached,
                DocumentMutationKind::UnlinkAsset => ProjectionChangeKind::AssetDetached,
                _ => return Ok(None),
            };
            if record.state() != DocumentOperationJournalState::Committed {
                return Ok(None);
            }
            let result = record.result().ok_or(LocalRestoreCandidateScanError::CorruptedJournal)?;
            Ok(Some(LocalCommittedAttachmentMutationCandidate {
                operation_id: record.identity().operation_id().clone(),
                workspace_id: record.identity().workspace_id().clone(),
                document_id: record.identity().document_id().clone(),
                version_id: result.version_id().clone(),
                change_kind,
            }))
        })
    }

    fn read_discovery_record(&self, path: &Path) -> Result<DocumentOperationJournalRecord, LocalRestoreCandidateScanError> {
        let content = self.read_record_text(path).map_err(map_scan_storage_error)?
            .ok_or(LocalRestoreCandidateScanError::StorageUnavailable)?;
        let file: JournalRecordFile = serde_json::from_str(&content)
            .map_err(|_| LocalRestoreCandidateScanError::CorruptedJournal)?;
        let operation_id = DocumentOperationId::new(&file.operation_id)
            .map_err(|_| LocalRestoreCandidateScanError::CorruptedJournal)?;
        if self.record_path(&operation_id).as_path() != path {
            return Err(LocalRestoreCandidateScanError::CorruptedJournal);
        }
        file.into_domain(&operation_id).map_err(|_| LocalRestoreCandidateScanError::CorruptedJournal)
    }

    fn scan_record_page<T>(
        &self,
        limit: usize,
        after: Option<&DocumentOperationId>,
        mode: JournalPageMode,
        mut project: impl FnMut(DocumentOperationJournalRecord) -> Result<Option<T>, LocalRestoreCandidateScanError>,
    ) -> Result<Vec<T>, LocalRestoreCandidateScanError> {
        if !(1..=1000).contains(&limit) {
            return Err(LocalRestoreCandidateScanError::InvalidLimit);
        }
        self.validate_journal_directory().map_err(map_scan_storage_error)?;
        let entries = match fs::read_dir(self.journal_dir()) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(LocalRestoreCandidateScanError::StorageUnavailable),
        };
        let entries = entries.map(|entry| entry.map(|value| value.path())
            .map_err(|_| LocalRestoreCandidateScanError::StorageUnavailable));
        let after_path = after.map(|operation| self.record_path(operation));
        if matches!(mode, JournalPageMode::BoundedRecovery) {
            return collect_bounded_journal_page(entries, limit, after_path.as_deref(),
                |path| project(self.read_discovery_record(path)?), |_| {});
        }
        // Keep the public legacy sorted prefix and its early-stop semantics.
        let paths = collect_sorted_journal_paths(entries, |_| {})?;
        let mut candidates = Vec::new();
        for path in paths {
            let record = self.read_discovery_record(&path)?;
            if after_path.as_ref().is_some_and(|after| path <= *after) {
                continue;
            }
            if let Some(candidate) = project(record)? {
                candidates.push(candidate);
                if candidates.len() == limit { break; }
            }
        }
        Ok(candidates)
    }

    fn journal_dir(&self) -> PathBuf {
        self.root.join(DOCUMENT_OPERATION_JOURNAL_DIR)
    }

    fn record_path(&self, operation_id: &DocumentOperationId) -> PathBuf {
        self.journal_dir().join(format!(
            "{}.json",
            encode_path_segment(operation_id.as_str())
        ))
    }

    fn lock_path(&self, operation_id: &DocumentOperationId) -> PathBuf {
        self.journal_dir().join(format!(
            "{}.lock",
            encode_path_segment(operation_id.as_str())
        ))
    }

    fn read_record(
        &self,
        operation_id: &DocumentOperationId,
    ) -> Result<Option<DocumentOperationJournalRecord>, DocumentOperationJournalError> {
        let content = match self.read_record_text(&self.record_path(operation_id))? {
            Some(content) => content,
            None => return Ok(None),
        };
        let record: JournalRecordFile = serde_json::from_str(&content)
            .map_err(|_| DocumentOperationJournalError::CorruptedJournal)?;
        record.into_domain(operation_id).map(Some)
    }

    fn write_record(
        &self,
        record: &DocumentOperationJournalRecord,
    ) -> Result<(), DocumentOperationJournalError> {
        self.write_record_after_publish(record, || {})
    }

    // Private argument-owned seam for controlled post-publication failures.
    // Normal writers use no-op; caller authority and OS lock remain retained.
    fn write_record_after_publish(&self, record: &DocumentOperationJournalRecord,
        after_publish: impl FnOnce()) -> Result<(), DocumentOperationJournalError> {
        let path = self.record_path(record.identity().operation_id());
        self.validate_record_path(&path)?;
        let identity = record.identity();
        let expected_version = match identity.expected_current() {
            DocumentExpectedCurrentVersion::MustNotExist => None,
            DocumentExpectedCurrentVersion::MustMatch(version) => Some(version.as_str()),
        };
        let identity_bytes = [
            Some(identity.operation_id().as_str()), Some(identity.workspace_id().as_str()),
            Some(identity.document_id().as_str()), expected_version,
            identity.request_fingerprint().map(|value| value.as_str()),
            record.result().map(|value| value.version_id().as_str()),
        ].into_iter().flatten().try_fold(0usize, |total, value| total.checked_add(value.len()))
            .ok_or(DocumentOperationJournalError::CorruptedJournal)?;
        // Bound clones and JSON escaping allocation before building the file DTO.
        if identity_bytes > MAX_RECORD_BYTES as usize {
            return Err(DocumentOperationJournalError::CorruptedJournal);
        }
        let file = JournalRecordFile::from_domain(record);
        let content = serde_json::to_string(&file)
            .map_err(|_| DocumentOperationJournalError::StorageUnavailable)?;
        if content.len() as u64 > MAX_RECORD_BYTES {
            return Err(DocumentOperationJournalError::CorruptedJournal);
        }
        write_text_atomically(&path, content)
            .map_err(|_| DocumentOperationJournalError::StorageUnavailable)?;
        after_publish();
        self.finish_publication(record)
    }

    fn finish_publication(&self, expected: &DocumentOperationJournalRecord)
        -> Result<(), DocumentOperationJournalError> {
        // Only the owned journal directory and app root participate. Caller
        // authority and the stable operation lock outlive this entire barrier.
        #[cfg(target_os = "macos")]
        let mut chain = Vec::new();
        for directory in [self.journal_dir(), self.root.clone()] {
            self.validate_journal_directory()?;
            let file = File::open(directory)
                .map_err(|_| DocumentOperationJournalError::StorageUnavailable)?;
            #[cfg(target_os = "macos")]
            {
                use std::os::unix::fs::MetadataExt;
                let device = file.metadata()
                    .map_err(|_| DocumentOperationJournalError::StorageUnavailable)?.dev();
                chain.push((file, device));
            }
            #[cfg(not(target_os = "macos"))]
            file.sync_all().map_err(|_| DocumentOperationJournalError::StorageUnavailable)?;
        }
        #[cfg(target_os = "macos")]
        {
            let devices: Vec<_> = chain.iter().map(|(_, device)| *device).collect();
            sync_journal_directory_devices(&devices, |index, full| {
                let file = &chain[index].0;
                if full { file.sync_all() } else { sync_journal_directory_metadata(file) }
            })
                .map_err(|_| DocumentOperationJournalError::StorageUnavailable)?;
        }
        match self.read_record(expected.identity().operation_id())? {
            Some(published) if published == *expected => Ok(()),
            Some(_) => Err(DocumentOperationJournalError::CorruptedJournal),
            None => Err(DocumentOperationJournalError::StorageUnavailable),
        }
    }

    fn validate_journal_directory(&self) -> Result<(), DocumentOperationJournalError> {
        if self.root.as_os_str().is_empty() {
            return Err(DocumentOperationJournalError::StorageUnavailable);
        }
        crate::local_reference_snapshot_io::validate_directories(&self.root, &self.journal_dir())
            .map_err(|error| match error {
                cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable =>
                    DocumentOperationJournalError::StorageUnavailable,
                _ => DocumentOperationJournalError::CorruptedJournal,
            })
    }

    fn validate_record_path(&self, path: &Path) -> Result<bool, DocumentOperationJournalError> {
        self.validate_journal_directory()?;
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(true),
            Ok(_) => Err(DocumentOperationJournalError::CorruptedJournal),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(_) => Err(DocumentOperationJournalError::StorageUnavailable),
        }
    }

    fn read_record_text(&self, path: &Path) -> Result<Option<String>, DocumentOperationJournalError> {
        if !self.validate_record_path(path)? {
            return Ok(None);
        }
        use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
        match crate::local_reference_snapshot_io::read_bounded_text(path, MAX_RECORD_BYTES, Error::ProjectionNotReady) {
            Ok(content) => Ok(Some(content)),
            Err(Error::ProjectionNotReady) => Ok(None),
            Err(Error::StorageUnavailable) => Err(DocumentOperationJournalError::StorageUnavailable),
            Err(_) => Err(DocumentOperationJournalError::CorruptedJournal),
        }
    }

    fn acquire_lock(
        &self,
        operation_id: &DocumentOperationId,
    ) -> Result<OperationLock, DocumentOperationJournalError> {
        if self.root.as_os_str().is_empty() {
            return Err(DocumentOperationJournalError::StorageUnavailable);
        }
        let lock_path = self.lock_path(operation_id);
        let parent = lock_path
            .parent()
            .ok_or(DocumentOperationJournalError::StorageUnavailable)?;
        let validate_parent = || crate::local_reference_snapshot_io::validate_directories(
            &self.root, parent,
        ).map_err(|error| match error {
            cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable =>
                DocumentOperationJournalError::StorageUnavailable,
            _ => DocumentOperationJournalError::CorruptedJournal,
        });
        validate_parent()?;
        fs::create_dir_all(parent)
            .map_err(|_| DocumentOperationJournalError::StorageUnavailable)?;
        validate_parent()?;
        match fs::symlink_metadata(&lock_path) {
            Ok(metadata) if !metadata.is_file() || metadata.file_type().is_symlink()
                || metadata.len() != 0 => return Err(DocumentOperationJournalError::CorruptedJournal),
            Ok(_) => (),
            Err(error) if error.kind() == ErrorKind::NotFound => (),
            Err(_) => return Err(DocumentOperationJournalError::StorageUnavailable),
        }
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(false)
            .open(&lock_path).map_err(|_| DocumentOperationJournalError::StorageUnavailable)?;
        let metadata = file.metadata().map_err(|_| DocumentOperationJournalError::StorageUnavailable)?;
        if !metadata.is_file() || metadata.len() != 0 {
            return Err(DocumentOperationJournalError::CorruptedJournal);
        }
        // A stable OS-owned lock serializes live contenders regardless of fsync latency
        // and is released on process exit. Never unlink it: replacing the inode would
        // let later contenders lock a different file while an existing owner is live.
        file.lock().map_err(|_| DocumentOperationJournalError::StorageUnavailable)?;
        validate_parent()?;
        let current = fs::symlink_metadata(&lock_path)
            .map_err(|_| DocumentOperationJournalError::StorageUnavailable)?;
        if !current.is_file() || current.file_type().is_symlink() || current.len() != 0 {
            return Err(DocumentOperationJournalError::CorruptedJournal);
        }
        #[cfg(unix)] {
            use std::os::unix::fs::MetadataExt;
            if current.dev() != metadata.dev() || current.ino() != metadata.ino() {
                return Err(DocumentOperationJournalError::CorruptedJournal);
            }
        }
        Ok(OperationLock { _file: file })
    }
}

impl DocumentOperationJournalPort for LocalDocumentOperationJournal {
    fn load_operation(
        &self,
        operation_id: &DocumentOperationId,
    ) -> Result<Option<DocumentOperationJournalRecord>, DocumentOperationJournalError> {
        self.read_record(operation_id)
    }

    fn claim_operation(
        &mut self,
        identity: DocumentOperationIdentity,
    ) -> Result<DocumentOperationJournalClaim, DocumentOperationJournalError> {
        let _lock = self.acquire_lock(identity.operation_id())?;
        if let Some(existing) = self.read_record(identity.operation_id())? {
            if existing.identity() != &identity {
                return Err(DocumentOperationJournalError::IdentityConflict);
            }
            // A prior rename may exist without an acknowledged directory
            // barrier. Complete it without rewriting outcome or caller facts.
            self.finish_publication(&existing)?;
            return Ok(DocumentOperationJournalClaim::Existing(existing));
        }
        self.write_record(&DocumentOperationJournalRecord::claimed(identity))?;
        Ok(DocumentOperationJournalClaim::Claimed)
    }

    fn complete_operation(
        &mut self,
        operation_id: &DocumentOperationId,
        result: DocumentRevisionCommitResult,
    ) -> Result<(), DocumentOperationJournalError> {
        let _lock = self.acquire_lock(operation_id)?;
        let record = self
            .read_record(operation_id)?
            .ok_or(DocumentOperationJournalError::NotClaimed)?;
        let completed = record.complete(result)?;
        self.write_record(&completed)
    }

    fn fail_operation(
        &mut self,
        operation_id: &DocumentOperationId,
        failure: DocumentOperationTerminalFailure,
    ) -> Result<(), DocumentOperationJournalError> {
        let _lock = self.acquire_lock(operation_id)?;
        let record = self
            .read_record(operation_id)?
            .ok_or(DocumentOperationJournalError::NotClaimed)?;
        let failed = record.fail(failure)?;
        self.write_record(&failed)
    }
}

struct OperationLock {
    _file: File,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct JournalRecordFile {
    schema_version: u32,
    state: String,
    operation_id: String,
    workspace_id: String,
    document_id: String,
    mutation_kind: String,
    expected_current_kind: String,
    expected_current_version: Option<String>,
    request_fingerprint: Option<String>,
    result_version_id: Option<String>,
    result_revision_number: Option<u64>,
    failure_code: Option<String>,
}

impl JournalRecordFile {
    fn from_domain(record: &DocumentOperationJournalRecord) -> Self {
        let (expected_current_kind, expected_current_version) =
            match record.identity().expected_current() {
                DocumentExpectedCurrentVersion::MustNotExist => ("must_not_exist", None),
                DocumentExpectedCurrentVersion::MustMatch(version_id) => {
                    ("must_match", Some(version_id.as_str().to_string()))
                }
            };
        let (result_version_id, result_revision_number) = record
            .result()
            .map(|result| {
                (
                    Some(result.version_id().as_str().to_string()),
                    Some(result.revision_number().value()),
                )
            })
            .unwrap_or((None, None));
        Self {
            schema_version: DOCUMENT_OPERATION_JOURNAL_SCHEMA_VERSION,
            state: match record.state() {
                DocumentOperationJournalState::Claimed => "claimed",
                DocumentOperationJournalState::Committed => "committed",
                DocumentOperationJournalState::RecoveryRequired => "recovery_required",
                DocumentOperationJournalState::Failed => "failed",
            }
            .to_string(),
            operation_id: record.identity().operation_id().as_str().to_string(),
            workspace_id: record.identity().workspace_id().as_str().to_string(),
            document_id: record.identity().document_id().as_str().to_string(),
            mutation_kind: mutation_kind_name(record.identity().kind()).to_string(),
            expected_current_kind: expected_current_kind.to_string(),
            expected_current_version,
            request_fingerprint: record
                .identity()
                .request_fingerprint()
                .map(|fingerprint| fingerprint.as_str().to_string()),
            result_version_id,
            result_revision_number,
            failure_code: record
                .failure()
                .map(|failure| failure_name(failure).to_string()),
        }
    }

    fn into_domain(
        self,
        requested_operation_id: &DocumentOperationId,
    ) -> Result<DocumentOperationJournalRecord, DocumentOperationJournalError> {
        if self.schema_version != DOCUMENT_OPERATION_JOURNAL_SCHEMA_VERSION {
            return Err(DocumentOperationJournalError::CorruptedJournal);
        }
        let operation_id = DocumentOperationId::new(&self.operation_id)
            .map_err(|_| DocumentOperationJournalError::CorruptedJournal)?;
        if &operation_id != requested_operation_id {
            return Err(DocumentOperationJournalError::CorruptedJournal);
        }
        let kind = parse_mutation_kind(&self.mutation_kind)?;
        let expected_current = match (
            self.expected_current_kind.as_str(),
            self.expected_current_version,
        ) {
            ("must_not_exist", None) => DocumentExpectedCurrentVersion::MustNotExist,
            ("must_match", Some(version_id)) => DocumentExpectedCurrentVersion::MustMatch(
                VersionId::new(&version_id)
                    .map_err(|_| DocumentOperationJournalError::CorruptedJournal)?,
            ),
            _ => return Err(DocumentOperationJournalError::CorruptedJournal),
        };
        let mut identity = DocumentOperationIdentity::new(
            operation_id,
            WorkspaceId::new(&self.workspace_id)
                .map_err(|_| DocumentOperationJournalError::CorruptedJournal)?,
            DocumentId::new(&self.document_id)
                .map_err(|_| DocumentOperationJournalError::CorruptedJournal)?,
            kind,
            expected_current,
        )
        .map_err(|_| DocumentOperationJournalError::CorruptedJournal)?;
        if let Some(fingerprint) = self.request_fingerprint {
            identity = identity.with_request_fingerprint(
                DocumentMutationFingerprint::new(&fingerprint)
                    .map_err(|_| DocumentOperationJournalError::CorruptedJournal)?,
            );
        }
        let record = DocumentOperationJournalRecord::claimed(identity);
        match (
            self.state.as_str(),
            self.result_version_id,
            self.result_revision_number,
            self.failure_code,
        ) {
            ("claimed", None, None, None) => Ok(record),
            ("committed", Some(version_id), Some(revision_number), None) => {
                record.complete(DocumentRevisionCommitResult::new(
                    VersionId::new(&version_id)
                        .map_err(|_| DocumentOperationJournalError::CorruptedJournal)?,
                    DocumentRevisionNumber::new(revision_number)
                        .map_err(|_| DocumentOperationJournalError::CorruptedJournal)?,
                ))
            }
            ("recovery_required", Some(version_id), Some(revision_number), None)
                if kind == DocumentMutationKind::Restore =>
            {
                record
                    .complete(DocumentRevisionCommitResult::new(
                        VersionId::new(&version_id)
                            .map_err(|_| DocumentOperationJournalError::CorruptedJournal)?,
                        DocumentRevisionNumber::new(revision_number)
                            .map_err(|_| DocumentOperationJournalError::CorruptedJournal)?,
                    ))?
                    .require_recovery()
            }
            ("failed", None, None, Some(failure)) => record.fail(parse_failure(&failure)?),
            _ => Err(DocumentOperationJournalError::CorruptedJournal),
        }
    }
}

const fn failure_name(failure: DocumentOperationTerminalFailure) -> &'static str {
    match failure {
        DocumentOperationTerminalFailure::Conflict => "conflict",
        DocumentOperationTerminalFailure::InvalidRequest => "invalid_request",
    }
}

#[derive(Clone, Copy)]
enum JournalPageMode {
    PublicPrefix,
    BoundedRecovery,
}

// Only the selection buffer is retained. Each incoming record is validated even
// before the cursor or outside the selected page; errors never return a partial page.
fn collect_bounded_journal_page<T>(
    entries: impl IntoIterator<Item = Result<PathBuf, LocalRestoreCandidateScanError>>,
    limit: usize,
    after: Option<&Path>,
    mut read_candidate: impl FnMut(&Path) -> Result<Option<T>, LocalRestoreCandidateScanError>,
    mut on_retained: impl FnMut(usize),
) -> Result<Vec<T>, LocalRestoreCandidateScanError> {
    if !(1..=1000).contains(&limit) {
        return Err(LocalRestoreCandidateScanError::InvalidLimit);
    }
    let mut selected: Vec<(PathBuf, T)> = Vec::with_capacity(limit);
    for entry in entries {
        let path = entry?;
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        let candidate = read_candidate(&path)?;
        if after.is_some_and(|after| path.as_path() <= after) { continue; }
        let Some(candidate) = candidate else { continue; };
        let position = match selected.binary_search_by(|(old, _)| old.cmp(&path)) {
            Ok(_) => continue,
            Err(position) => position,
        };
        if position >= limit { continue; }
        if selected.len() == limit { selected.pop(); }
        selected.insert(position, (path, candidate));
        on_retained(selected.len());
    }
    Ok(selected.into_iter().map(|(_, candidate)| candidate).collect())
}

// Preserve legacy ordered discovery while exposing actual retained-path count
// for deterministic boundary tests, without production logging or global state.
fn collect_sorted_journal_paths(
    entries: impl IntoIterator<Item = Result<PathBuf, LocalRestoreCandidateScanError>>,
    mut on_retained: impl FnMut(usize),
) -> Result<Vec<PathBuf>, LocalRestoreCandidateScanError> {
    let mut paths = Vec::new();
    for entry in entries {
        paths.push(entry?);
        on_retained(paths.len());
    }
    paths.retain(|path| path.extension().and_then(|value| value.to_str()) == Some("json"));
    paths.sort();
    Ok(paths)
}

#[cfg(test)]
mod directory_selection_tests {
    use super::*;

    #[test]
    fn real_private_pages_preserve_typed_order_and_reject_corruption_beyond_public_prefix() {
        struct Fixture(PathBuf);
        impl Drop for Fixture {
            fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
        }
        let fixture = Fixture(std::env::temp_dir().join(format!(
            "cabinet-journal-page-{}", uuid::Uuid::new_v4())));
        let journal = LocalDocumentOperationJournal::new(fixture.0.clone());
        let operation = |name: &str| DocumentOperationId::new(name).unwrap();
        let mut originals = Vec::new();
        // Persist out of order, interleaving states and nonmatching kinds.
        for suffix in ["z", "a"] {
            for (prefix, kind, state) in [
                ("committed", DocumentMutationKind::Restore, DocumentOperationJournalState::Committed),
                ("pending", DocumentMutationKind::Restore, DocumentOperationJournalState::RecoveryRequired),
                ("claimed", DocumentMutationKind::Restore, DocumentOperationJournalState::Claimed),
                ("attachment", DocumentMutationKind::LinkAsset, DocumentOperationJournalState::Committed),
                ("update", DocumentMutationKind::Update, DocumentOperationJournalState::Claimed),
            ] {
                let identity = DocumentOperationIdentity::new(operation(&format!("{prefix}-{suffix}")),
                    WorkspaceId::new("workspace-1").unwrap(), DocumentId::new("document-1").unwrap(),
                    kind, DocumentExpectedCurrentVersion::MustMatch(VersionId::new("previous-1").unwrap())).unwrap();
                let mut record = DocumentOperationJournalRecord::claimed(identity);
                let result = DocumentRevisionCommitResult::new(VersionId::new("version-2").unwrap(),
                    DocumentRevisionNumber::new(2).unwrap());
                record = match state {
                    DocumentOperationJournalState::Committed => record.complete(result).unwrap(),
                    DocumentOperationJournalState::RecoveryRequired => record.record_recovery_required(result).unwrap(),
                    _ => record,
                };
                journal.write_record(&record).unwrap();
                let path = journal.record_path(record.identity().operation_id());
                originals.push((path.clone(), fs::read(path).unwrap()));
            }
        }
        let reopened = LocalDocumentOperationJournal::new(fixture.0.clone());
        macro_rules! check_page {
            ($public:ident, $private:ident, $prefix:literal) => {{
                let first = reopened.$public(1).unwrap();
                assert_eq!(first[0].operation_id(), &operation(concat!($prefix, "-a")));
                let page = reopened.$private(1, Some(first[0].operation_id())).unwrap();
                assert_eq!(page.len(), 1);
                assert_eq!(page[0].operation_id(), &operation(concat!($prefix, "-z")));
                assert!(reopened.$private(1, Some(page[0].operation_id())).unwrap().is_empty());
            }};
        }
        check_page!(list_committed_restore_candidates, list_committed_restore_candidates_after, "committed");
        check_page!(list_recoverable_restore_candidates, list_recoverable_restore_candidates_after, "pending");
        check_page!(list_claimed_restore_candidates, list_claimed_restore_candidates_after, "claimed");
        check_page!(list_committed_attachment_mutation_candidates, list_committed_attachment_mutation_candidates_after, "attachment");
        // The legacy public prefix still stops early. Private recovery must not
        // silently return a page when a later JSON entry cannot be validated.
        let late = journal.journal_dir().join("zzzz.json");
        fs::write(&late, b"corrupt").unwrap();
        macro_rules! check_corrupt {
            ($public:ident, $private:ident) => {{
                assert_eq!(reopened.$public(1).unwrap().len(), 1);
                for cursor in [None, Some(operation("zzzzz"))] {
                    assert_eq!(reopened.$private(1, cursor.as_ref()).unwrap_err(),
                        LocalRestoreCandidateScanError::CorruptedJournal);
                }
            }};
        }
        check_corrupt!(list_committed_restore_candidates, list_committed_restore_candidates_after);
        check_corrupt!(list_recoverable_restore_candidates, list_recoverable_restore_candidates_after);
        check_corrupt!(list_claimed_restore_candidates, list_claimed_restore_candidates_after);
        check_corrupt!(list_committed_attachment_mutation_candidates, list_committed_attachment_mutation_candidates_after);
        for (path, bytes) in originals { assert_eq!(fs::read(path).unwrap(), bytes); }
        assert_eq!(fs::read(late).unwrap(), b"corrupt");
    }

    #[test]
    fn private_page_directory_buffer_is_bounded_by_requested_limit() {
        let requested_page_limit = 2;
        let mut peak = 0;
        // Stream the synthetic directory entries rather than preallocating the
        // fixture. The observed buffer is the production private-page collector.
        let paths = collect_bounded_journal_page(
            (0..5000).rev().map(|index| Ok(PathBuf::from(format!("entry-{index:05}.json")))),
            requested_page_limit,
            None,
            |path| Ok(Some(path.to_path_buf())),
            |retained| peak = peak.max(retained),
        ).unwrap();
        assert!(peak <= requested_page_limit,
            "private page limit {requested_page_limit} retained {peak} directory paths");
        assert_eq!(&paths[..2], &[PathBuf::from("entry-00000.json"), PathBuf::from("entry-00001.json")]);
    }

    #[test]
    fn bounded_page_filters_before_selection_but_validates_before_cursor_and_after_full_page() {
        let mut peak = 0;
        let mut reads = 0;
        let page = collect_bounded_journal_page(
            ["z.json", "skip.json", "d.json", "a.json", "owner.lock", "b.json"]
                .map(|name| Ok(PathBuf::from(name))),
            2, Some(Path::new("b.json")),
            |path| {
                reads += 1;
                Ok((path != Path::new("skip.json")).then(|| path.to_path_buf()))
            },
            |count| peak = peak.max(count),
        ).unwrap();
        assert_eq!(page, vec![PathBuf::from("d.json"), PathBuf::from("z.json")]);
        assert_eq!(reads, 5);
        assert!(peak <= 2);
        for corrupt in ["a.json", "zz.json"] {
            assert_eq!(collect_bounded_journal_page(
                ["b.json", "c.json", corrupt].map(|name| Ok(PathBuf::from(name))),
                1, Some(Path::new("a.json")),
                |path| if path == Path::new(corrupt) {
                    Err(LocalRestoreCandidateScanError::CorruptedJournal)
                } else { Ok(Some(path.to_path_buf())) }, |_| {},
            ), Err(LocalRestoreCandidateScanError::CorruptedJournal));
        }
        for limit in [0, 1001] {
            assert_eq!(collect_bounded_journal_page::<PathBuf>(
                [Ok(PathBuf::from("a.json"))], limit, None,
                |_| panic!("invalid limit must not read"), |_| {},
            ), Err(LocalRestoreCandidateScanError::InvalidLimit));
        }
        assert_eq!(collect_bounded_journal_page(
            [Ok(PathBuf::from("a.json")), Err(LocalRestoreCandidateScanError::StorageUnavailable)],
            1, None, |path| Ok(Some(path.to_path_buf())), |_| {},
        ), Err(LocalRestoreCandidateScanError::StorageUnavailable));
    }

    #[test]
    fn ordered_discovery_keeps_stable_json_paths_and_propagates_directory_errors() {
        let mut peak = 0;
        let paths = collect_sorted_journal_paths(
            ["z.json", "owner.lock", "a.json"].map(|name| Ok(PathBuf::from(name))),
            |retained| peak = peak.max(retained),
        ).unwrap();
        assert_eq!(paths, vec![PathBuf::from("a.json"), PathBuf::from("z.json")]);
        assert_eq!(peak, 3);
        assert_eq!(
            collect_sorted_journal_paths(
                [Ok(PathBuf::from("a.json")), Err(LocalRestoreCandidateScanError::StorageUnavailable)],
                |_| {},
            ),
            Err(LocalRestoreCandidateScanError::StorageUnavailable),
        );
    }
}

fn map_scan_storage_error(error: DocumentOperationJournalError) -> LocalRestoreCandidateScanError {
    match error {
        DocumentOperationJournalError::StorageUnavailable => LocalRestoreCandidateScanError::StorageUnavailable,
        _ => LocalRestoreCandidateScanError::CorruptedJournal,
    }
}

fn parse_failure(
    value: &str,
) -> Result<DocumentOperationTerminalFailure, DocumentOperationJournalError> {
    match value {
        "conflict" => Ok(DocumentOperationTerminalFailure::Conflict),
        "invalid_request" => Ok(DocumentOperationTerminalFailure::InvalidRequest),
        _ => Err(DocumentOperationJournalError::CorruptedJournal),
    }
}

const fn mutation_kind_name(kind: DocumentMutationKind) -> &'static str {
    match kind {
        DocumentMutationKind::Create => "create",
        DocumentMutationKind::Update => "update",
        DocumentMutationKind::AttachAsset => "attach_asset",
        DocumentMutationKind::LinkAsset => "link_asset",
        DocumentMutationKind::UnlinkAsset => "unlink_asset",
        DocumentMutationKind::Restore => "restore",
    }
}

fn parse_mutation_kind(value: &str) -> Result<DocumentMutationKind, DocumentOperationJournalError> {
    match value {
        "create" => Ok(DocumentMutationKind::Create),
        "update" => Ok(DocumentMutationKind::Update),
        "attach_asset" => Ok(DocumentMutationKind::AttachAsset),
        "link_asset" => Ok(DocumentMutationKind::LinkAsset),
        "unlink_asset" => Ok(DocumentMutationKind::UnlinkAsset),
        "restore" => Ok(DocumentMutationKind::Restore),
        _ => Err(DocumentOperationJournalError::CorruptedJournal),
    }
}

fn encode_path_segment(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' {
            encoded.push(byte as char);
        } else {
            encoded.push('~');
            encoded.push_str(&format!("{byte:02x}"));
        }
    }
    encoded
}

#[cfg(test)]
mod publication_readback_tests {
    use super::*;

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    fn fixture() -> (Fixture, LocalDocumentOperationJournal, DocumentOperationJournalRecord) {
        let fixture = Fixture(std::env::temp_dir().join(format!(
            "cabinet-document-readback-{}", uuid::Uuid::new_v4())));
        let journal = LocalDocumentOperationJournal::new(fixture.0.clone());
        let identity = DocumentOperationIdentity::new(DocumentOperationId::new("readback-1").unwrap(),
            WorkspaceId::new("workspace-1").unwrap(), DocumentId::new("document-1").unwrap(),
            DocumentMutationKind::Create, DocumentExpectedCurrentVersion::MustNotExist).unwrap();
        (fixture, journal, DocumentOperationJournalRecord::claimed(identity))
    }

    #[test]
    fn document_publication_readback_corrupt_bytes_are_not_success_or_rolled_back() {
        let (_fixture, journal, record) = fixture();
        let path = journal.record_path(record.identity().operation_id());
        let result = journal.write_record_after_publish(&record,
            || fs::write(&path, b"invalid publication").unwrap());
        assert_eq!(result, Err(DocumentOperationJournalError::CorruptedJournal));
        assert_eq!(fs::read(path).unwrap(), b"invalid publication");
    }

    #[test]
    fn document_publication_readback_valid_state_drift_is_not_success_or_rolled_back() {
        let (_fixture, journal, record) = fixture();
        let path = journal.record_path(record.identity().operation_id());
        let committed = record.clone().complete(DocumentRevisionCommitResult::new(
            VersionId::new("version-1").unwrap(), DocumentRevisionNumber::new(1).unwrap())).unwrap();
        let changed = serde_json::to_string(&JournalRecordFile::from_domain(&committed)).unwrap();
        let result = journal.write_record_after_publish(&record,
            || fs::write(&path, &changed).unwrap());
        assert_eq!(result, Err(DocumentOperationJournalError::CorruptedJournal));
        assert_eq!(fs::read(path).unwrap(), changed.as_bytes());
    }

    #[test]
    fn document_publication_readback_missing_record_is_not_success() {
        let (_fixture, journal, record) = fixture();
        let path = journal.record_path(record.identity().operation_id());
        let result = journal.write_record_after_publish(&record,
            || fs::remove_file(&path).unwrap());
        assert_eq!(result, Err(DocumentOperationJournalError::StorageUnavailable));
        assert!(!path.exists());
    }
}
