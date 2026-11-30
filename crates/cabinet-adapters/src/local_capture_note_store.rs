use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cabinet_domain::capture_note::{
    CaptureCommitReceipt, CaptureFacts, CaptureInboxMetadata, CaptureInboxStatus,
    CaptureMetadataRevision, CaptureNoteOperationState, CaptureOrigin, CaptureTimestamp,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document::{DocumentBody, DocumentBodyPolicy};
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata::{
    CaptureInboxMetadataCompareAndReplace, CaptureInboxMetadataCreate,
    CaptureInboxMetadataRepositoryError, CaptureInboxMetadataRepositoryPort,
};
use cabinet_ports::capture_inbox_metadata_deletion::{
    CaptureInboxMetadataDelete, CaptureInboxMetadataDeletionError, CaptureInboxMetadataDeletionPort,
};
use cabinet_ports::capture_inbox_query::{
    CaptureInboxMetadataPage, CaptureInboxMetadataPageReader, CaptureInboxQueryError,
};
use cabinet_ports::capture_note_draft::{
    CaptureNoteDraft, CaptureNoteDraftError, CaptureNoteDraftPort,
};
use cabinet_ports::capture_note_journal::{
    CaptureNoteJournalClaim, CaptureNoteJournalError, CaptureNoteJournalPort,
    CaptureNoteJournalRecord,
};
use cabinet_ports::capture_note_operation_state::{
    CaptureNoteOperationStateCompareAndReplace, CaptureNoteOperationStatePort,
    CaptureNoteOperationStateRecord, CaptureNoteOperationStateRepositoryError,
    CaptureNoteOperationStateUpsert,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::local_atomic_file::write_text_atomically;

pub const CAPTURE_NOTE_STORE_DIR: &str = "capture-note";
const SCHEMA_VERSION: u32 = 1;
const INBOX_PAGE_LIMIT: usize = 100;
const INBOX_INDEX_SCHEMA_VERSION: u32 = 1;
// Approved cache envelope, not a metadata/source size or document-count cap.
const MAX_INBOX_CACHE_BYTES: u64 = 64 * 1024 * 1024;
// Small control records only: draft bodies and workspace-wide indexes have
// different envelopes and must not inherit this private storage budget.
const MAX_SMALL_RECORD_BYTES: u64 = 16 * 1024;
const MAX_DRAFT_BODY_BYTES: usize = 65_536;
// JSON control-character escaping uses at most six bytes per raw byte. Keep
// the existing body policy plus a separately bounded empty-body envelope.
const MAX_DRAFT_RECORD_BYTES: u64 = MAX_SMALL_RECORD_BYTES + MAX_DRAFT_BODY_BYTES as u64 * 6;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct InboxIndexFile {
    schema_version: u32,
    entries: Vec<InboxIndexEntry>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct InboxIndexEntry {
    document_id: String,
    captured_at: i64,
    status: String,
    revision: u64,
}

enum LocalReadError {
    Corrupted,
    StorageUnavailable,
}

#[cfg(target_os = "macos")]
struct PreparedMetadataPublication {
    chain: Vec<(fs::File, u64)>,
    path: PathBuf,
    encoded: String,
}

#[derive(Debug, Clone)]
pub struct LocalCaptureNoteStore {
    root: PathBuf,
    #[cfg(test)]
    index_publications: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    #[cfg(test)]
    metadata_scans: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl LocalCaptureNoteStore {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            #[cfg(test)]
            index_publications: Default::default(),
            #[cfg(test)]
            metadata_scans: Default::default(),
        }
    }

    #[doc(hidden)]
    pub fn journal_record_path_for_test(&self, operation_id: &DocumentOperationId) -> PathBuf {
        self.journal_path(operation_id)
    }

    #[doc(hidden)]
    pub fn inbox_metadata_path_for_test(
        &self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> PathBuf {
        self.metadata_path(workspace, document)
    }

    #[doc(hidden)]
    pub fn inbox_index_path_for_test(&self, workspace: &WorkspaceId) -> PathBuf {
        self.inbox_index_path(workspace)
    }

    #[doc(hidden)]
    pub fn seed_inbox_metadata_and_index_for_test(
        &self,
        workspace: &WorkspaceId,
        metadata: &[CaptureInboxMetadata],
    ) -> Result<(), ()> {
        for record in metadata {
            self.write(
                self.metadata_path(workspace, record.facts().document_id()),
                &MetadataFile::from_domain(record),
            ).map_err(|_| ())?;
        }
        self.seed_inbox_index_for_test(workspace, metadata)
    }

    #[doc(hidden)]
    pub fn seed_inbox_index_for_test(
        &self,
        workspace: &WorkspaceId,
        metadata: &[CaptureInboxMetadata],
    ) -> Result<(), ()> {
        self.write(
            self.inbox_index_path(workspace),
            &Self::inbox_index_from_metadata(metadata),
        ).map_err(|_| ())
    }

    fn journal_path(&self, operation_id: &DocumentOperationId) -> PathBuf {
        self.root
            .join(CAPTURE_NOTE_STORE_DIR)
            .join("journal")
            .join(format!("{}.json", encode(operation_id.as_str())))
    }
    fn state_path(&self, workspace: &WorkspaceId, operation: &DocumentOperationId) -> PathBuf {
        self.root
            .join(CAPTURE_NOTE_STORE_DIR)
            .join("state")
            .join(encode(workspace.as_str()))
            .join(format!("{}.json", encode(operation.as_str())))
    }
    fn metadata_path(&self, workspace: &WorkspaceId, document: &DocumentId) -> PathBuf {
        self.root
            .join(CAPTURE_NOTE_STORE_DIR)
            .join("inbox")
            .join(encode(workspace.as_str()))
            .join(format!("{}.json", encode(document.as_str())))
    }
    fn draft_path(&self, workspace: &WorkspaceId) -> PathBuf {
        self.root
            .join(CAPTURE_NOTE_STORE_DIR)
            .join("draft")
            .join(format!("{}.json", encode(workspace.as_str())))
    }
    fn inbox_directory(&self, workspace: &WorkspaceId) -> PathBuf {
        self.root
            .join(CAPTURE_NOTE_STORE_DIR)
            .join("inbox")
            .join(encode(workspace.as_str()))
    }
    fn inbox_index_path(&self, workspace: &WorkspaceId) -> PathBuf {
        self.root
            .join(CAPTURE_NOTE_STORE_DIR)
            .join("inbox-index")
            .join(format!("{}.json", encode(workspace.as_str())))
    }

    fn read_inbox_index(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<Option<InboxIndexFile>, CaptureInboxQueryError> {
        let index = self
            .read_cache::<InboxIndexFile>(self.inbox_index_path(workspace))?;
        match index {
            Some(index) if index.schema_version == INBOX_INDEX_SCHEMA_VERSION => Ok(Some(index)),
            Some(_) => Err(CaptureInboxQueryError::CorruptedRecord),
            None => Ok(None),
        }
    }
    fn write_inbox_index(
        &self,
        workspace: &WorkspaceId,
        index: &InboxIndexFile,
    ) -> Result<(), CaptureInboxMetadataRepositoryError> {
        self.write(self.inbox_index_path(workspace), index)
            .map_err(map_metadata_read_error)
    }

    pub(crate) fn invalidate_inbox_index(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<(), CaptureInboxMetadataRepositoryError> {
        self.invalidate_index_after_barrier(self.inbox_index_path(workspace), || {})
            .map_err(map_metadata_read_error)
    }

    // Absence on a retry is not proof that the prior unlink was durable.
    // Callers retain Root→Doc; never recreate an index on a failed barrier.
    fn invalidate_index_after_barrier(&self, path: PathBuf,
        after_barrier: impl FnOnce()) -> Result<(), LocalReadError> {
        // First mutation can precede creation of this owned cache namespace.
        let parent = path.parent().ok_or(LocalReadError::Corrupted)?;
        self.validate_directory(parent)?;
        fs::create_dir_all(parent).map_err(|_| LocalReadError::StorageUnavailable)?;
        self.validate_directory(parent)?;
        self.remove_plain_file(path.clone())?;
        self.sync_control_directories(&path)?;
        after_barrier();
        if self.validate_plain_file(&path)? { return Err(LocalReadError::Corrupted); }
        Ok(())
    }

    fn remove_metadata_after_barrier(&self, path: PathBuf,
        after_barrier: impl FnOnce()) -> Result<(), LocalReadError> {
        // Missing leaf after restart still needs the unlink's directory barrier.
        let parent = path.parent().ok_or(LocalReadError::Corrupted)?;
        self.validate_directory(parent)?;
        fs::create_dir_all(parent).map_err(|_| LocalReadError::StorageUnavailable)?;
        self.validate_directory(parent)?;
        self.remove_plain_file(path.clone())?;
        self.sync_control_directories(&path)?;
        after_barrier();
        if self.validate_plain_file(&path)? { return Err(LocalReadError::Corrupted); }
        Ok(())
    }

    fn inbox_index_from_metadata(records: &[CaptureInboxMetadata]) -> InboxIndexFile {
        InboxIndexFile {
            schema_version: INBOX_INDEX_SCHEMA_VERSION,
            entries: records
                .iter()
                .map(|metadata| InboxIndexEntry {
                    document_id: metadata.facts().document_id().as_str().to_string(),
                    captured_at: metadata.facts().captured_at().as_unix_millis(),
                    status: match metadata.status() {
                        CaptureInboxStatus::Pending => "pending",
                        CaptureInboxStatus::Processed => "processed",
                    }
                    .to_string(),
                    revision: metadata.revision().as_u64(),
                })
                .collect(),
        }
    }

    #[cfg(test)]
    fn scan_inbox_metadata(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<Vec<CaptureInboxMetadata>, CaptureInboxQueryError> {
        self.read_inbox_metadata_paths(self.inbox_metadata_paths(workspace)?)
    }

    #[cfg(test)]
    fn inbox_metadata_paths(&self, workspace: &WorkspaceId) -> Result<Vec<PathBuf>, CaptureInboxQueryError> {
        collect_inbox_metadata_paths(self.inbox_metadata_entries(workspace)?, |_| {})
    }

    fn inbox_metadata_entries(&self, workspace: &WorkspaceId)
        -> Result<impl Iterator<Item = Result<PathBuf, CaptureInboxQueryError>>, CaptureInboxQueryError> {
        let directory = self.inbox_directory(workspace);
        self.validate_directory(&directory).map_err(map_query_read_error)?;
        let entries = match fs::read_dir(directory) {
            Ok(entries) => Some(entries),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(_) => return Err(CaptureInboxQueryError::StorageUnavailable),
        };
        Ok(entries.into_iter().flatten().map(|entry| {
            let entry = entry.map_err(|_| CaptureInboxQueryError::StorageUnavailable)?;
            if !entry.file_type().map_err(|_| CaptureInboxQueryError::StorageUnavailable)?.is_file() {
                return Err(CaptureInboxQueryError::CorruptedRecord);
            }
            Ok(entry.path())
        }))
    }

    #[cfg(test)]
    fn read_inbox_metadata_paths(&self, paths: Vec<PathBuf>) -> Result<Vec<CaptureInboxMetadata>, CaptureInboxQueryError> {
        #[cfg(test)]
        self.metadata_scans.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut records = Vec::new();
        for path in paths {
            records.push(self.read_inbox_metadata_path(&path)?);
        }
        Ok(records)
    }

    fn read_inbox_metadata_path(&self, path: &Path) -> Result<CaptureInboxMetadata, CaptureInboxQueryError> {
        let file = self.read_small::<MetadataFile>(path.to_path_buf()).map_err(map_query_read_error)?
            .ok_or(CaptureInboxQueryError::CorruptedRecord)?;
        let document = DocumentId::new(&file.facts.document_id).map_err(|_| CaptureInboxQueryError::CorruptedRecord)?;
        if path.file_name().and_then(|name| name.to_str()) != Some(&format!("{}.json", encode(document.as_str()))) {
            return Err(CaptureInboxQueryError::CorruptedRecord);
        }
        file.into_domain(&document).map_err(|_| CaptureInboxQueryError::CorruptedRecord)
    }

    fn scan_inbox_index_with_budget(&self, workspace: &WorkspaceId, max_bytes: u64) -> Result<InboxIndexFile, InboxIndexBuildError> {
        let entries = self.inbox_metadata_entries(workspace).map_err(InboxIndexBuildError::Discovery)?;
        #[cfg(test)]
        self.metadata_scans.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        collect_bounded_inbox_index(entries, max_bytes, |path| {
            let metadata = self.read_inbox_metadata_path(path)?;
            Ok(Self::inbox_index_from_metadata(&[metadata]).entries.remove(0))
        })
    }

    fn load_or_rebuild_inbox_index(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<InboxIndexFile, CaptureInboxQueryError> {
        self.load_or_rebuild_inbox_index_with_budget(workspace, MAX_INBOX_CACHE_BYTES)
    }

    fn load_or_rebuild_inbox_index_with_budget(&self, workspace: &WorkspaceId, max_bytes: u64)
        -> Result<InboxIndexFile, CaptureInboxQueryError> {
        if let Some(index) = self.read_inbox_index(workspace)? {
            return Ok(index);
        }
        let index = self.scan_inbox_index_with_budget(workspace, max_bytes).map_err(InboxIndexBuildError::into_query_error)?;
        self.write(self.inbox_index_path(workspace), &index)
            .map_err(map_query_read_error)?;
        Ok(index)
    }

    fn map_index_to_metadata_error(
        error: CaptureInboxQueryError,
    ) -> CaptureInboxMetadataRepositoryError {
        match error {
            CaptureInboxQueryError::StorageUnavailable => {
                CaptureInboxMetadataRepositoryError::StorageUnavailable
            }
            CaptureInboxQueryError::InvalidCursor
            | CaptureInboxQueryError::InvalidLimit
            | CaptureInboxQueryError::LimitExceeded
            | CaptureInboxQueryError::CorruptedRecord => {
                CaptureInboxMetadataRepositoryError::CorruptedRecord
            }
        }
    }

    fn upsert_inbox_index(
        &self,
        workspace: &WorkspaceId,
        metadata: &CaptureInboxMetadata,
    ) -> Result<(), CaptureInboxMetadataRepositoryError> {
        let index = self.read_inbox_index(workspace)
            .map_err(Self::map_index_to_metadata_error)?;
        self.upsert_inbox_index_from_snapshot(workspace, metadata, index)
    }

    fn upsert_inbox_index_from_snapshot(
        &self,
        workspace: &WorkspaceId,
        metadata: &CaptureInboxMetadata,
        index: Option<InboxIndexFile>,
    ) -> Result<(), CaptureInboxMetadataRepositoryError> {
        let Some(mut index) = index else {
            // Metadata is already current. Rebuilding publishes that exact state;
            // publishing the same mutation again adds no durability or information.
            self.load_or_rebuild_inbox_index(workspace)
                .map_err(Self::map_index_to_metadata_error)?;
            return Ok(());
        };
        Self::update_inbox_index_entry(&mut index, metadata);
        self.write_inbox_index(workspace, &index)
    }

    fn update_inbox_index_entry(index: &mut InboxIndexFile, metadata: &CaptureInboxMetadata) {
        index
            .entries
            .retain(|entry| entry.document_id != metadata.facts().document_id().as_str());
        index.entries.push(InboxIndexEntry {
            document_id: metadata.facts().document_id().as_str().to_string(),
            captured_at: metadata.facts().captured_at().as_unix_millis(),
            status: match metadata.status() {
                CaptureInboxStatus::Pending => "pending",
                CaptureInboxStatus::Processed => "processed",
            }
            .to_string(),
            revision: metadata.revision().as_u64(),
        });
    }

    fn write_metadata_and_rebuild_index(
        &self,
        workspace: &WorkspaceId,
        metadata: &CaptureInboxMetadata,
        encoded: String,
    ) -> Result<(), CaptureInboxMetadataRepositoryError> {
        self.write_metadata_and_rebuild_index_with_budget(workspace, metadata, encoded, MAX_INBOX_CACHE_BYTES)
    }

    fn write_metadata_and_rebuild_index_with_budget(&self, workspace: &WorkspaceId,
        metadata: &CaptureInboxMetadata, encoded: String, max_bytes: u64)
        -> Result<(), CaptureInboxMetadataRepositoryError> {
        let path = self.metadata_path(workspace, metadata.facts().document_id());
        let parent = path.parent().ok_or(CaptureInboxMetadataRepositoryError::CorruptedRecord)?;
        self.validate_directory(parent).map_err(map_metadata_read_error)?;
        fs::create_dir_all(parent).map_err(|_| CaptureInboxMetadataRepositoryError::StorageUnavailable)?;
        self.validate_directory(parent).map_err(map_metadata_read_error)?;
        // Freeze validated bounded metadata before creating this attempt's
        // atomic temporary leaf. A lazy directory iterator cannot overlap that
        // publication without admitting our own transient leaf into the scan.
        let frozen_index = match self.scan_inbox_index_with_budget(workspace, max_bytes) {
            Ok(mut index) => {
                Self::update_inbox_index_entry(&mut index, metadata);
                if serde_json::to_string(&index).map_err(|_| CaptureInboxMetadataRepositoryError::CorruptedRecord)?.len() as u64
                    > max_bytes { return Err(CaptureInboxMetadataRepositoryError::CorruptedRecord); }
                Ok(index)
            }
            // Legacy record-read failure occurs after this attempt's metadata
            // publication; preserve its durable retry intent but never publish
            // an incomplete index. Discovery/budget failures stay pre-effect.
            Err(InboxIndexBuildError::Record(error)) => Err(Self::map_index_to_metadata_error(error)),
            Err(error) => return Err(Self::map_index_to_metadata_error(error.into_query_error())),
        };
        #[cfg(target_os = "macos")]
        let (index, pending) = {
            let mut pending = None;
            let index = run_metadata_publication_and_scan(
                || {
                    pending = Some(self.prepare_metadata_publication(path, encoded).map_err(map_metadata_read_error)?);
                    Ok(())
                },
                || frozen_index,
            )?;
            (index, pending.ok_or(CaptureInboxMetadataRepositoryError::StorageUnavailable)?)
        };
        #[cfg(not(target_os = "macos"))]
        let index = run_metadata_publication_and_scan(
            || self.write_control(path, encoded).map_err(map_metadata_read_error),
            || frozen_index,
        )?;
        #[cfg(target_os = "macos")]
        { self.write_index_finishing_metadata(workspace, &index, pending, || {}) }
        #[cfg(not(target_os = "macos"))]
        { self.write_inbox_index(workspace, &index) }
    }

    #[cfg(target_os = "macos")]
    fn prepare_metadata_publication(&self, path: PathBuf, encoded: String) -> Result<PreparedMetadataPublication, LocalReadError> {
        if encoded.len() as u64 > MAX_SMALL_RECORD_BYTES { return Err(LocalReadError::Corrupted); }
        self.validate_plain_file(&path)?;
        write_text_atomically(&path, &encoded).map_err(|_| LocalReadError::StorageUnavailable)?;
        let chain = self.open_control_directory_chain(&path)?;
        for (file, _) in &chain {
            sync_control_directory_metadata(file).map_err(|_| LocalReadError::StorageUnavailable)?;
        }
        // Not an acknowledgment: final device flush and another exact readback
        // are mandatory inside the index's synced-descriptor callback.
        self.verify_small_publication(&path, &encoded)?;
        Ok(PreparedMetadataPublication { chain, path, encoded })
    }

    #[cfg(target_os = "macos")]
    fn write_index_finishing_metadata(&self, workspace: &WorkspaceId, index: &InboxIndexFile,
        pending: PreparedMetadataPublication, after_sync: impl FnOnce()) -> Result<(), CaptureInboxMetadataRepositoryError> {
        use std::os::unix::fs::MetadataExt;
        use crate::local_atomic_file::{write_bytes_atomically_with_synced_file, AtomicWriteError};
        let path = self.inbox_index_path(workspace);
        self.validate_plain_file(&path).map_err(map_metadata_read_error)?;
        let encoded = serde_json::to_string(index).map_err(|_| CaptureInboxMetadataRepositoryError::CorruptedRecord)?;
        if encoded.len() as u64 > MAX_INBOX_CACHE_BYTES {
            return Err(CaptureInboxMetadataRepositoryError::CorruptedRecord);
        }
        let mut barrier_error = None;
        let result = write_bytes_atomically_with_synced_file(&path, encoded.as_bytes(), |synced_file| {
            after_sync();
            let finish = (|| {
                let device = synced_file.metadata().map_err(|_| LocalReadError::StorageUnavailable)?.dev();
                // All directory metadata fsyncs precede this actual file's full
                // sync. Credit only its device, never the root/path's device.
                sync_control_directory_remaining_flushes(&pending.chain, Some(device), |file, _| file.sync_all())
                    .map_err(|_| LocalReadError::StorageUnavailable)?;
                self.verify_small_publication(&pending.path, &pending.encoded)
            })();
            if let Err(error) = finish {
                barrier_error = Some(error);
                return Err(AtomicWriteError::SyncFailed);
            }
            Ok(())
        });
        if result.is_err() {
            return Err(map_metadata_read_error(barrier_error.unwrap_or(LocalReadError::StorageUnavailable)));
        }
        self.finish_index_publication(&path, &encoded, || {}).map_err(map_metadata_read_error)?;
        #[cfg(test)]
        self.index_publications.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(())
    }

    fn remove_from_inbox_index(
        &self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<(), CaptureInboxMetadataDeletionError> {
        let Some(mut index) = self.read_inbox_index(workspace)
            .map_err(|_| CaptureInboxMetadataDeletionError::CorruptedRecord)? else {
            // The deleted metadata is absent from the rebuilt index already.
            self.load_or_rebuild_inbox_index(workspace)
                .map_err(|_| CaptureInboxMetadataDeletionError::CorruptedRecord)?;
            return Ok(());
        };
        index
            .entries
            .retain(|entry| entry.document_id != document.as_str());
        self.write(self.inbox_index_path(workspace), &index)
            .map_err(map_deletion_read_error)
    }

    fn validate_directory(&self, directory: &Path) -> Result<(), LocalReadError> {
        if self.root.as_os_str().is_empty() {
            return Err(LocalReadError::StorageUnavailable);
        }
        crate::local_reference_snapshot_io::validate_directories(&self.root, directory)
            .map_err(|error| match error {
                cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable =>
                    LocalReadError::StorageUnavailable,
                _ => LocalReadError::Corrupted,
            })
    }

    // Native callers retain their Root/Doc admission. This validation additionally
    // prevents missing/redirected storage paths from becoming foreign I/O.
    fn validate_plain_file(&self, path: &Path) -> Result<bool, LocalReadError> {
        let parent = path.parent().ok_or(LocalReadError::Corrupted)?;
        self.validate_directory(parent)?;
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(true),
            Ok(_) => Err(LocalReadError::Corrupted),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(_) => Err(LocalReadError::StorageUnavailable),
        }
    }

    fn remove_plain_file(&self, path: PathBuf) -> Result<(), LocalReadError> {
        if !self.validate_plain_file(&path)? {
            return Ok(());
        }
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(_) => Err(LocalReadError::StorageUnavailable),
        }
    }

    fn read_cache<T: DeserializeOwned>(&self, path: PathBuf) -> Result<Option<T>, CaptureInboxQueryError> {
        if !self.validate_plain_file(&path).map_err(map_query_read_error)? {
            return Ok(None);
        }
        use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
        match crate::local_reference_snapshot_io::read_bounded_text(
            &path, MAX_INBOX_CACHE_BYTES, Error::ProjectionNotReady,
        ) {
            Ok(content) => serde_json::from_str(&content)
                .map(Some)
                .map_err(|_| CaptureInboxQueryError::CorruptedRecord),
            Err(Error::ProjectionNotReady) => Ok(None),
            Err(Error::LimitExceeded) => Err(CaptureInboxQueryError::LimitExceeded),
            Err(Error::StorageUnavailable) => Err(CaptureInboxQueryError::StorageUnavailable),
            Err(_) => Err(CaptureInboxQueryError::CorruptedRecord),
        }
    }
    fn read_small<T: DeserializeOwned>(&self, path: PathBuf) -> Result<Option<T>, LocalReadError> {
        self.read_bounded(path, MAX_SMALL_RECORD_BYTES)
    }

    fn read_bounded<T: DeserializeOwned>(&self, path: PathBuf, max_bytes: u64) -> Result<Option<T>, LocalReadError> {
        if !self.validate_plain_file(&path)? {
            return Ok(None);
        }
        use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
        match crate::local_reference_snapshot_io::read_bounded_text(
            &path, max_bytes, Error::ProjectionNotReady,
        ) {
            Ok(content) => serde_json::from_str(&content)
                .map(Some).map_err(|_| LocalReadError::Corrupted),
            Err(Error::ProjectionNotReady) => Ok(None),
            Err(Error::StorageUnavailable) => Err(LocalReadError::StorageUnavailable),
            Err(_) => Err(LocalReadError::Corrupted),
        }
    }

    fn encode_small<T: Serialize>(value: &T) -> Result<String, LocalReadError> {
        let encoded = serde_json::to_string(value).map_err(|_| LocalReadError::Corrupted)?;
        if encoded.len() as u64 > MAX_SMALL_RECORD_BYTES {
            return Err(LocalReadError::Corrupted);
        }
        Ok(encoded)
    }

    fn write_control(&self, path: PathBuf, encoded: String) -> Result<(), LocalReadError> {
        self.write_control_after_publish(path, encoded, || {})
    }

    fn write_draft_after_publish(&self, path: PathBuf, encoded: String,
        after_publish: impl FnOnce()) -> Result<(), LocalReadError> {
        if encoded.len() as u64 > MAX_DRAFT_RECORD_BYTES { return Err(LocalReadError::Corrupted); }
        self.validate_plain_file(&path)?;
        write_text_atomically(&path, &encoded).map_err(|_| LocalReadError::StorageUnavailable)?;
        after_publish();
        self.sync_control_directories(&path)?;
        self.validate_plain_file(&path)?;
        use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
        let actual = crate::local_reference_snapshot_io::read_bounded_text(
            &path, MAX_DRAFT_RECORD_BYTES, Error::ProjectionNotReady,
        ).map_err(|error| match error {
            Error::ProjectionNotReady | Error::StorageUnavailable => LocalReadError::StorageUnavailable,
            _ => LocalReadError::Corrupted,
        })?;
        if actual != encoded { return Err(LocalReadError::Corrupted); }
        Ok(())
    }

    fn discard_draft_after_remove(&self, path: PathBuf,
        after_remove: impl FnOnce()) -> Result<(), LocalReadError> {
        // A fresh workspace may have no draft namespace yet. Initialize only
        // this validated owned directory so absence can be durably acknowledged.
        let parent = path.parent().ok_or(LocalReadError::Corrupted)?;
        self.validate_directory(parent)?;
        fs::create_dir_all(parent).map_err(|_| LocalReadError::StorageUnavailable)?;
        self.validate_directory(parent)?;
        self.remove_plain_file(path.clone())?;
        after_remove();
        self.sync_control_directories(&path)?;
        if self.validate_plain_file(&path)? { return Err(LocalReadError::Corrupted); }
        Ok(())
    }

    // Argument-owned failure seam only; production callers retain Root→Doc.
    fn write_control_after_publish(&self, path: PathBuf, encoded: String,
        after_publish: impl FnOnce()) -> Result<(), LocalReadError> {
        #[cfg(target_os = "macos")]
        {
            return self.write_control_with_sync(path, encoded, after_publish, |file, action| {
                match action {
                    ControlDirectorySync::Metadata => sync_control_directory_metadata(file),
                    ControlDirectorySync::Full => file.sync_all(),
                }
            });
        }
        #[cfg(not(target_os = "macos"))]
        {
        if encoded.len() as u64 > MAX_SMALL_RECORD_BYTES { return Err(LocalReadError::Corrupted); }
        self.validate_plain_file(&path)?;
        write_text_atomically(&path, &encoded).map_err(|_| LocalReadError::StorageUnavailable)?;
        after_publish();
        self.sync_control_directories(&path)?;
        self.verify_small_publication(&path, &encoded)
        }
    }

    #[cfg(target_os = "macos")]
    fn write_control_with_sync(&self, path: PathBuf, encoded: String,
        after_publish: impl FnOnce(),
        sync: impl FnMut(&fs::File, ControlDirectorySync) -> std::io::Result<()>,
    ) -> Result<(), LocalReadError> {
        use crate::local_atomic_file::{write_bytes_atomically_with_publication, AtomicWriteError};
        if encoded.len() as u64 > MAX_SMALL_RECORD_BYTES { return Err(LocalReadError::Corrupted); }
        self.validate_plain_file(&path)?;
        let sync = std::cell::RefCell::new(sync);
        let publication_file = std::cell::RefCell::new(None);
        let mut completion_error = None;
        let result = write_bytes_atomically_with_publication(&path, encoded.as_bytes(),
            |file| {
                (sync.borrow_mut())(file, ControlDirectorySync::Metadata)
                    .map_err(|_| AtomicWriteError::SyncFailed)?;
                *publication_file.borrow_mut() = Some(file.try_clone().map_err(|_| AtomicWriteError::SyncFailed)?);
                Ok(())
            },
            || {
                after_publish();
                let completion = (|| {
                    use std::os::unix::fs::MetadataExt;
                    let chain = self.open_control_directory_chain(&path)?;
                    self.validate_plain_file(&path)?;
                    let publication_file = publication_file.borrow();
                    let file = publication_file.as_ref().ok_or(LocalReadError::StorageUnavailable)?;
                    let expected = file.metadata().map_err(|_| LocalReadError::StorageUnavailable)?;
                    let actual = fs::symlink_metadata(&path).map_err(|_| LocalReadError::StorageUnavailable)?;
                    if !expected.is_file() || !actual.is_file()
                        || (expected.dev(), expected.ino()) != (actual.dev(), actual.ino()) {
                        return Err(LocalReadError::Corrupted);
                    }
                    for (directory, _) in &chain {
                        (sync.borrow_mut())(directory, ControlDirectorySync::Metadata)
                            .map_err(|_| LocalReadError::StorageUnavailable)?;
                    }
                    // Every directory metadata fsync follows rename and precedes
                    // the actual publication descriptor's final device flush.
                    // Credit only its device; other mounted devices still flush.
                    (sync.borrow_mut())(file, ControlDirectorySync::Full)
                        .map_err(|_| LocalReadError::StorageUnavailable)?;
                    sync_control_directory_remaining_flushes(&chain, Some(expected.dev()),
                        |directory, action| (sync.borrow_mut())(directory, action))
                        .map_err(|_| LocalReadError::StorageUnavailable)?;
                    self.verify_small_publication(&path, &encoded)?;
                    let actual = fs::symlink_metadata(&path).map_err(|_| LocalReadError::StorageUnavailable)?;
                    if !actual.is_file() || (expected.dev(), expected.ino()) != (actual.dev(), actual.ino()) {
                        return Err(LocalReadError::Corrupted);
                    }
                    Ok(())
                })();
                if let Err(error) = completion {
                    completion_error = Some(error);
                    return Err(AtomicWriteError::SyncFailed);
                }
                Ok(())
            },
        );
        result.map(|_| ()).map_err(|_| completion_error.unwrap_or(LocalReadError::StorageUnavailable))
    }

    fn verify_small_publication(&self, path: &Path, encoded: &str) -> Result<(), LocalReadError> {
        self.validate_plain_file(&path)?;
        use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
        let actual = crate::local_reference_snapshot_io::read_bounded_text(
            &path, MAX_SMALL_RECORD_BYTES, Error::ProjectionNotReady,
        ).map_err(|error| match error {
            Error::ProjectionNotReady | Error::StorageUnavailable => LocalReadError::StorageUnavailable,
            _ => LocalReadError::Corrupted,
        })?;
        if actual != encoded { return Err(LocalReadError::Corrupted); }
        Ok(())
    }

    fn sync_control_directories(&self, path: &Path) -> Result<(), LocalReadError> {
        #[cfg(target_os = "macos")]
        {
            let chain = self.open_control_directory_chain(path)?;
            return sync_control_directory_chain(&chain, |file, action| match action {
                ControlDirectorySync::Metadata => sync_control_directory_metadata(file),
                ControlDirectorySync::Full => file.sync_all(),
            }).map_err(|_| LocalReadError::StorageUnavailable);
        }
        #[cfg(not(target_os = "macos"))]
        {
            let mut directory = path.parent().ok_or(LocalReadError::Corrupted)?;
            self.validate_directory(directory)?;
            loop {
                self.validate_directory(directory)?;
                fs::File::open(directory).and_then(|file| file.sync_all()).map_err(|_| LocalReadError::StorageUnavailable)?;
                if directory == self.root { break; }
                directory = directory.parent().ok_or(LocalReadError::Corrupted)?;
            }
            Ok(())
        }
    }

    #[cfg(target_os = "macos")]
    fn open_control_directory_chain(&self, path: &Path) -> Result<Vec<(fs::File, u64)>, LocalReadError> {
        let mut directory = path.parent().ok_or(LocalReadError::Corrupted)?;
        // Validate the complete owned chain before opening any directory, then
        // revalidate each step. Never sync ancestors above the supplied root.
        self.validate_directory(directory)?;
        #[cfg(target_os = "macos")]
        let mut chain = Vec::new();
        loop {
            self.validate_directory(directory)?;
            let file = fs::File::open(directory).map_err(|_| LocalReadError::StorageUnavailable)?;
            #[cfg(target_os = "macos")]
            {
                use std::os::unix::fs::MetadataExt;
                let device = file.metadata().map_err(|_| LocalReadError::StorageUnavailable)?.dev();
                chain.push((file, device));
            }
            if directory == self.root { break; }
            directory = directory.parent().ok_or(LocalReadError::Corrupted)?;
        }
        Ok(chain)
    }
    fn write<T: Serialize>(&self, path: PathBuf, value: &T) -> Result<(), LocalReadError> {
        self.validate_plain_file(&path)?;
        let encoded = serde_json::to_string(value).map_err(|_| LocalReadError::Corrupted)?;
        if path.parent() == Some(self.root.join(CAPTURE_NOTE_STORE_DIR).join("inbox-index").as_path())
            && encoded.len() as u64 > MAX_INBOX_CACHE_BYTES {
            return Err(LocalReadError::Corrupted);
        }
        write_text_atomically(&path, &encoded)
            .map_err(|_| LocalReadError::StorageUnavailable)?;
        if path.parent() == Some(self.root.join(CAPTURE_NOTE_STORE_DIR).join("inbox-index").as_path()) {
            self.finish_index_publication(&path, &encoded, || {})?;
        }
        #[cfg(test)]
        if path.parent() == Some(self.root.join(CAPTURE_NOTE_STORE_DIR).join("inbox-index").as_path()) {
            self.index_publications.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        Ok(())
    }

    fn finish_index_publication(&self, path: &Path, encoded: &str,
        after_barrier: impl FnOnce()) -> Result<(), LocalReadError> {
        self.sync_control_directories(path)?;
        after_barrier();
        self.validate_plain_file(path)?;
        use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
        // Readback is bounded by this operation's exact encoded output, not an
        // arbitrary new Inbox capacity policy. Fixed index budgets are separate.
        let actual = crate::local_reference_snapshot_io::read_bounded_text(
            path, encoded.len() as u64, Error::ProjectionNotReady,
        ).map_err(|error| match error {
            Error::ProjectionNotReady | Error::StorageUnavailable => LocalReadError::StorageUnavailable,
            _ => LocalReadError::Corrupted,
        })?;
        if actual != encoded { return Err(LocalReadError::Corrupted); }
        Ok(())
    }

    fn read_journal(
        &self,
        operation: &DocumentOperationId,
    ) -> Result<Option<CaptureNoteJournalRecord>, CaptureNoteJournalError> {
        self.read_small::<JournalFile>(self.journal_path(operation))
            .map_err(map_journal_read_error)?
            .map(|file| file.into_domain(operation))
            .transpose()
    }
    fn read_state(
        &self,
        workspace: &WorkspaceId,
        operation: &DocumentOperationId,
    ) -> Result<Option<CaptureNoteOperationStateRecord>, CaptureNoteOperationStateRepositoryError>
    {
        check_small_fields(&[workspace.as_str(), operation.as_str()]).map_err(map_state_read_error)?;
        self.read_small::<StateFile>(self.state_path(workspace, operation))
            .map_err(map_state_read_error)?
            .map(|file| file.into_domain(workspace, operation))
            .transpose()
    }
    fn read_metadata(
        &self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<Option<CaptureInboxMetadata>, CaptureInboxMetadataRepositoryError> {
        check_small_fields(&[workspace.as_str(), document.as_str()]).map_err(map_metadata_read_error)?;
        self.read_small::<MetadataFile>(self.metadata_path(workspace, document))
            .map_err(map_metadata_read_error)?
            .map(|file| file.into_domain(document))
            .transpose()
    }

    fn secure_existing_metadata_after_barrier(&self, workspace: &WorkspaceId,
        document: &DocumentId, expected: &CaptureInboxMetadata,
        after_barrier: impl FnOnce()) -> Result<(), CaptureInboxMetadataRepositoryError> {
        self.sync_control_directories(&self.metadata_path(workspace, document))
            .map_err(map_metadata_read_error)?;
        after_barrier();
        let actual = self.read_metadata(workspace, document)?
            .ok_or(CaptureInboxMetadataRepositoryError::StorageUnavailable)?;
        if &actual != expected { return Err(CaptureInboxMetadataRepositoryError::CorruptedRecord); }
        Ok(())
    }
}

impl CaptureInboxMetadataPageReader for LocalCaptureNoteStore {
    fn list_inbox_metadata(
        &self,
        workspace: &WorkspaceId,
        cursor: Option<&str>,
        status: Option<CaptureInboxStatus>,
        limit: usize,
    ) -> Result<CaptureInboxMetadataPage, CaptureInboxQueryError> {
        if limit == 0 || limit > INBOX_PAGE_LIMIT {
            return Err(CaptureInboxQueryError::InvalidLimit);
        }
        let offset = cursor.map(parse_inbox_cursor).transpose()?.unwrap_or(0);
        // Even a cached empty index is not evidence that a redirected source is empty.
        self.validate_directory(&self.inbox_directory(workspace)).map_err(map_query_read_error)?;
        {
            let mut index = self.load_or_rebuild_inbox_index(workspace)?;
            index.entries.retain(|entry| {
                status.is_none_or(|expected| {
                    matches!(
                        (expected, entry.status.as_str()),
                        (CaptureInboxStatus::Pending, "pending")
                            | (CaptureInboxStatus::Processed, "processed")
                    )
                })
            });
            index.entries.sort_by(|left, right| {
                right
                    .captured_at
                    .cmp(&left.captured_at)
                    .then_with(|| left.document_id.cmp(&right.document_id))
            });
            if offset > index.entries.len() {
                return Err(CaptureInboxQueryError::InvalidCursor);
            }
            let end = (offset + limit).min(index.entries.len());
            let mut records = Vec::with_capacity(end - offset);
            for entry in &index.entries[offset..end] {
                let document = DocumentId::new(&entry.document_id)
                    .map_err(|_| CaptureInboxQueryError::CorruptedRecord)?;
                let metadata = self
                    .read_metadata(workspace, &document)
                    .map_err(|_| CaptureInboxQueryError::CorruptedRecord)?
                    .ok_or(CaptureInboxQueryError::CorruptedRecord)?;
                if metadata.facts().captured_at().as_unix_millis() != entry.captured_at
                    || metadata.revision().as_u64() != entry.revision
                    || !matches!(
                        (metadata.status(), entry.status.as_str()),
                        (CaptureInboxStatus::Pending, "pending")
                            | (CaptureInboxStatus::Processed, "processed")
                    )
                {
                    return Err(CaptureInboxQueryError::CorruptedRecord);
                }
                records.push(metadata);
            }
            return Ok(CaptureInboxMetadataPage::new(
                records,
                (end < index.entries.len()).then(|| format_inbox_cursor(end)),
            ));
        }
    }
}

impl CaptureNoteDraftPort for LocalCaptureNoteStore {
    fn save_draft(
        &mut self,
        workspace: &WorkspaceId,
        draft: CaptureNoteDraft,
    ) -> Result<(), CaptureNoteDraftError> {
        check_small_fields(&[workspace.as_str()]).map_err(map_draft_read_error)?;
        let file = DraftFile::from_domain(&draft).map_err(map_draft_read_error)?;
        let encoded = serde_json::to_string(&file).map_err(|_| CaptureNoteDraftError::CorruptedRecord)?;
        if encoded.len() as u64 > MAX_DRAFT_RECORD_BYTES {
            return Err(CaptureNoteDraftError::CorruptedRecord);
        }
        let path = self.draft_path(workspace);
        self.write_draft_after_publish(path, encoded, || {}).map_err(map_draft_read_error)
    }

    fn load_draft(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<Option<CaptureNoteDraft>, CaptureNoteDraftError> {
        check_small_fields(&[workspace.as_str()]).map_err(map_draft_read_error)?;
        self.read_bounded::<DraftFile>(self.draft_path(workspace), MAX_DRAFT_RECORD_BYTES)
            .map_err(map_draft_read_error)?
            .map(|file| file.into_domain())
            .transpose()
    }

    fn discard_draft(&mut self, workspace: &WorkspaceId) -> Result<(), CaptureNoteDraftError> {
        self.discard_draft_after_remove(self.draft_path(workspace), || {}).map_err(map_draft_read_error)
    }
}

impl CaptureNoteJournalPort for LocalCaptureNoteStore {
    fn claim(
        &mut self,
        record: CaptureNoteJournalRecord,
    ) -> Result<CaptureNoteJournalClaim, CaptureNoteJournalError> {
        let operation = record.facts().operation_id();
        check_small_facts(record.facts(), &[record.workspace_id().as_str()])
            .map_err(map_journal_read_error)?;
        if let Some(existing) = self.read_journal(operation)? {
            self.sync_control_directories(&self.journal_path(operation)).map_err(map_journal_read_error)?;
            if self.read_journal(operation)?.as_ref() != Some(&existing) {
                return Err(CaptureNoteJournalError::CorruptedRecord);
            }
            return Ok(CaptureNoteJournalClaim::Existing(existing));
        }
        self.write_control(
            self.journal_path(operation),
            Self::encode_small(&JournalFile::from_domain(&record)).map_err(map_journal_read_error)?,
        )
        .map_err(map_journal_read_error)?;
        Ok(CaptureNoteJournalClaim::Claimed)
    }
}

impl CaptureNoteOperationStatePort for LocalCaptureNoteStore {
    fn create(
        &mut self,
        record: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateUpsert, CaptureNoteOperationStateRepositoryError> {
        check_small_state(&record).map_err(map_state_read_error)?;
        if let Some(existing) =
            self.read_state(record.workspace_id(), record.facts().operation_id())?
        {
            self.sync_control_directories(&self.state_path(record.workspace_id(), record.facts().operation_id()))
                .map_err(map_state_read_error)?;
            if self.read_state(record.workspace_id(), record.facts().operation_id())?.as_ref() != Some(&existing) {
                return Err(CaptureNoteOperationStateRepositoryError::CorruptedRecord);
            }
            return Ok(CaptureNoteOperationStateUpsert::Existing(existing));
        }
        self.write_control(
            self.state_path(record.workspace_id(), record.facts().operation_id()),
            Self::encode_small(&StateFile::from_domain(&record)).map_err(map_state_read_error)?,
        )
        .map_err(map_state_read_error)?;
        Ok(CaptureNoteOperationStateUpsert::Created)
    }
    fn load(
        &self,
        workspace: &WorkspaceId,
        operation: &DocumentOperationId,
    ) -> Result<Option<CaptureNoteOperationStateRecord>, CaptureNoteOperationStateRepositoryError>
    {
        self.read_state(workspace, operation)
    }
    fn compare_and_replace(
        &mut self,
        workspace: &WorkspaceId,
        operation: &DocumentOperationId,
        expected: CaptureNoteOperationState,
        replacement: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateCompareAndReplace, CaptureNoteOperationStateRepositoryError>
    {
        let Some(current) = self.read_state(workspace, operation)? else {
            return Ok(CaptureNoteOperationStateCompareAndReplace::Missing);
        };
        if current.state() != expected {
            return Ok(CaptureNoteOperationStateCompareAndReplace::StaleState);
        }
        // A state transition cannot retarget immutable capture facts or erase
        // an already committed receipt. Check before any publication effects.
        if replacement.workspace_id() != workspace || replacement.facts() != current.facts()
            || (current.commit_receipt().is_some() && replacement.commit_receipt() != current.commit_receipt()) {
            return Err(CaptureNoteOperationStateRepositoryError::CorruptedRecord);
        }
        check_small_state(&replacement).map_err(map_state_read_error)?;
        self.write_control(
            self.state_path(workspace, operation),
            Self::encode_small(&StateFile::from_domain(&replacement)).map_err(map_state_read_error)?,
        )
        .map_err(map_state_read_error)?;
        Ok(CaptureNoteOperationStateCompareAndReplace::Applied)
    }
}

impl CaptureInboxMetadataRepositoryPort for LocalCaptureNoteStore {
    fn create_pending(
        &mut self,
        workspace: &WorkspaceId,
        metadata: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryError> {
        check_small_facts(metadata.facts(), &[workspace.as_str()]).map_err(map_metadata_read_error)?;
        // Reject escaping growth before touching paths or invalidating the index.
        let encoded = Self::encode_small(&MetadataFile::from_domain(&metadata))
            .map_err(map_metadata_read_error)?;
        if let Some(existing) = self.read_metadata(workspace, metadata.facts().document_id())? {
            self.secure_existing_metadata_after_barrier(workspace, metadata.facts().document_id(), &existing, || {})?;
            self.upsert_inbox_index(workspace, &existing)?;
            return Ok(CaptureInboxMetadataCreate::Existing(existing));
        }
        self.invalidate_inbox_index(workspace)?;
        self.write_metadata_and_rebuild_index(workspace, &metadata, encoded)?;
        Ok(CaptureInboxMetadataCreate::Created)
    }
    fn load_current(
        &self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<Option<CaptureInboxMetadata>, CaptureInboxMetadataRepositoryError> {
        self.read_metadata(workspace, document)
    }
    fn compare_and_replace(
        &mut self,
        workspace: &WorkspaceId,
        document: &DocumentId,
        expected: CaptureMetadataRevision,
        replacement: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCompareAndReplace, CaptureInboxMetadataRepositoryError> {
        let Some(current) = self.read_metadata(workspace, document)? else {
            return Ok(CaptureInboxMetadataCompareAndReplace::Missing);
        };
        if current.revision() != expected {
            return Ok(CaptureInboxMetadataCompareAndReplace::StaleRevision);
        }
        if replacement.facts() != current.facts() {
            return Err(CaptureInboxMetadataRepositoryError::CorruptedRecord);
        }
        check_small_facts(replacement.facts(), &[workspace.as_str()]).map_err(map_metadata_read_error)?;
        let encoded = Self::encode_small(&MetadataFile::from_domain(&replacement))
            .map_err(map_metadata_read_error)?;
        self.invalidate_inbox_index(workspace)?;
        self.write_metadata_and_rebuild_index(workspace, &replacement, encoded)?;
        Ok(CaptureInboxMetadataCompareAndReplace::Applied)
    }
}

impl CaptureInboxMetadataDeletionPort for LocalCaptureNoteStore {
    fn delete_capture_inbox_metadata(
        &mut self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<CaptureInboxMetadataDelete, CaptureInboxMetadataDeletionError> {
        let existed = match self.read_metadata(workspace, document) {
            Ok(metadata) => metadata.is_some(),
            Err(CaptureInboxMetadataRepositoryError::StorageUnavailable) => {
                return Err(CaptureInboxMetadataDeletionError::StorageUnavailable);
            }
            Err(CaptureInboxMetadataRepositoryError::CorruptedRecord) => {
                return Err(CaptureInboxMetadataDeletionError::CorruptedRecord);
            }
        };
        // An absent metadata leaf may be an interrupted deletion whose index
        // still includes it. Finish the same durable cleanup on either path.
        self.invalidate_inbox_index(workspace)
            .map_err(|error| match error {
                CaptureInboxMetadataRepositoryError::StorageUnavailable => {
                    CaptureInboxMetadataDeletionError::StorageUnavailable
                }
                CaptureInboxMetadataRepositoryError::CorruptedRecord => {
                    CaptureInboxMetadataDeletionError::CorruptedRecord
                }
            })?;
        self.remove_metadata_after_barrier(self.metadata_path(workspace, document), || {})
            .map_err(map_deletion_read_error)?;
        self.remove_from_inbox_index(workspace, document)?;
        Ok(if existed { CaptureInboxMetadataDelete::Deleted } else { CaptureInboxMetadataDelete::Missing })
    }
}

fn check_small_fields(fields: &[&str]) -> Result<(), LocalReadError> {
    let total = fields.iter().try_fold(0usize, |total, value| total.checked_add(value.len()))
        .ok_or(LocalReadError::Corrupted)?;
    if total as u64 > MAX_SMALL_RECORD_BYTES {
        return Err(LocalReadError::Corrupted);
    }
    Ok(())
}

fn check_small_facts(facts: &CaptureFacts, extra: &[&str]) -> Result<(), LocalReadError> {
    // Bound variable strings before serializer DTOs clone them. The final
    // encoded check additionally accounts for field names and JSON escaping.
    check_small_fields(extra)?;
    let extra_bytes = extra.iter().map(|value| value.len()).sum::<usize>();
    let total = facts.operation_id().as_str().len()
        .checked_add(facts.document_id().as_str().len())
        .and_then(|value| value.checked_add(extra_bytes)).ok_or(LocalReadError::Corrupted)?;
    if total as u64 > MAX_SMALL_RECORD_BYTES {
        return Err(LocalReadError::Corrupted);
    }
    Ok(())
}

fn check_small_state(record: &CaptureNoteOperationStateRecord) -> Result<(), LocalReadError> {
    check_small_facts(record.facts(), &[
        record.workspace_id().as_str(),
        record.commit_receipt().map(|receipt| receipt.version_id().as_str()).unwrap_or(""),
    ])
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct JournalFile {
    schema_version: u32,
    workspace_id: String,
    facts: FactsFile,
}
impl JournalFile {
    fn from_domain(value: &CaptureNoteJournalRecord) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            workspace_id: value.workspace_id().as_str().to_string(),
            facts: FactsFile::from_domain(value.facts()),
        }
    }
    fn into_domain(
        self,
        operation: &DocumentOperationId,
    ) -> Result<CaptureNoteJournalRecord, CaptureNoteJournalError> {
        if self.schema_version != SCHEMA_VERSION || self.facts.operation_id != operation.as_str() {
            return Err(CaptureNoteJournalError::CorruptedRecord);
        }
        Ok(CaptureNoteJournalRecord::new(
            WorkspaceId::new(&self.workspace_id)
                .map_err(|_| CaptureNoteJournalError::CorruptedRecord)?,
            self.facts
                .into_domain()
                .map_err(|_| CaptureNoteJournalError::CorruptedRecord)?,
        ))
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StateFile {
    schema_version: u32,
    facts: FactsFile,
    state: String,
    receipt: Option<ReceiptFile>,
}
impl StateFile {
    fn from_domain(value: &CaptureNoteOperationStateRecord) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            facts: FactsFile::from_domain(value.facts()),
            state: state_name(value.state()).to_string(),
            receipt: value.commit_receipt().map(ReceiptFile::from_domain),
        }
    }
    fn into_domain(
        self,
        workspace: &WorkspaceId,
        operation: &DocumentOperationId,
    ) -> Result<CaptureNoteOperationStateRecord, CaptureNoteOperationStateRepositoryError> {
        if self.schema_version != SCHEMA_VERSION || self.facts.operation_id != operation.as_str() {
            return Err(CaptureNoteOperationStateRepositoryError::CorruptedRecord);
        }
        let mut result = CaptureNoteOperationStateRecord::new(
            workspace.clone(),
            self.facts
                .into_domain()
                .map_err(|_| CaptureNoteOperationStateRepositoryError::CorruptedRecord)?,
            parse_state(&self.state)
                .ok_or(CaptureNoteOperationStateRepositoryError::CorruptedRecord)?,
        );
        if let Some(receipt) = self.receipt {
            result = result.with_commit_receipt(
                receipt
                    .into_domain()
                    .map_err(|_| CaptureNoteOperationStateRepositoryError::CorruptedRecord)?,
            );
        }
        Ok(result)
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MetadataFile {
    schema_version: u32,
    facts: FactsFile,
    status: String,
    revision: u64,
}
impl MetadataFile {
    fn from_domain(value: &CaptureInboxMetadata) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            facts: FactsFile::from_domain(value.facts()),
            status: match value.status() {
                CaptureInboxStatus::Pending => "pending",
                CaptureInboxStatus::Processed => "processed",
            }
            .to_string(),
            revision: value.revision().as_u64(),
        }
    }
    fn into_domain(
        self,
        document: &DocumentId,
    ) -> Result<CaptureInboxMetadata, CaptureInboxMetadataRepositoryError> {
        if self.schema_version != SCHEMA_VERSION || self.facts.document_id != document.as_str() {
            return Err(CaptureInboxMetadataRepositoryError::CorruptedRecord);
        }
        let facts = self
            .facts
            .into_domain()
            .map_err(|_| CaptureInboxMetadataRepositoryError::CorruptedRecord)?;
        let revision = CaptureMetadataRevision::new(self.revision)
            .map_err(|_| CaptureInboxMetadataRepositoryError::CorruptedRecord)?;
        let mut metadata = CaptureInboxMetadata::pending(facts);
        if self.status == "processed" {
            let completed = metadata
                .complete(CaptureMetadataRevision::initial())
                .map_err(|_| CaptureInboxMetadataRepositoryError::CorruptedRecord)?;
            metadata = completed.metadata().clone();
        }
        if metadata.revision() != revision {
            return Err(CaptureInboxMetadataRepositoryError::CorruptedRecord);
        }
        Ok(metadata)
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FactsFile {
    operation_id: String,
    document_id: String,
    captured_at: i64,
    origin: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DraftFile {
    schema_version: u32,
    facts: FactsFile,
    body: String,
}
impl DraftFile {
    fn from_domain(value: &CaptureNoteDraft) -> Result<Self, LocalReadError> {
        if value.body().as_str().len() > MAX_DRAFT_BODY_BYTES {
            return Err(LocalReadError::Corrupted);
        }
        check_small_facts(value.facts(), &[])?;
        let mut file = Self {
            schema_version: SCHEMA_VERSION,
            facts: FactsFile::from_domain(value.facts()),
            body: String::new(),
        };
        LocalCaptureNoteStore::encode_small(&file)?;
        file.body = value.body().as_str().to_string();
        Ok(file)
    }
    fn into_domain(mut self) -> Result<CaptureNoteDraft, CaptureNoteDraftError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(CaptureNoteDraftError::CorruptedRecord);
        }
        check_small_fields(&[&self.facts.operation_id, &self.facts.document_id])
            .map_err(map_draft_read_error)?;
        // Move, rather than clone or trim, source while validating its envelope.
        let body_source = std::mem::take(&mut self.body);
        LocalCaptureNoteStore::encode_small(&self).map_err(map_draft_read_error)?;
        let facts = self
            .facts
            .into_domain()
            .map_err(|_| CaptureNoteDraftError::CorruptedRecord)?;
        let body = DocumentBody::new(
            &body_source,
            DocumentBodyPolicy::new(MAX_DRAFT_BODY_BYTES).expect("constant body policy"),
        )
        .map_err(|_| CaptureNoteDraftError::CorruptedRecord)?;
        Ok(CaptureNoteDraft::new(facts, body))
    }
}
impl FactsFile {
    fn from_domain(value: &CaptureFacts) -> Self {
        Self {
            operation_id: value.operation_id().as_str().to_string(),
            document_id: value.document_id().as_str().to_string(),
            captured_at: value.captured_at().as_unix_millis(),
            origin: match value.origin() {
                CaptureOrigin::GlobalShortcut => "global_shortcut",
                CaptureOrigin::StatusBar => "status_bar",
            }
            .to_string(),
        }
    }
    fn into_domain(self) -> Result<CaptureFacts, ()> {
        Ok(CaptureFacts::new(
            DocumentOperationId::new(&self.operation_id).map_err(|_| ())?,
            DocumentId::new(&self.document_id).map_err(|_| ())?,
            CaptureTimestamp::new(self.captured_at).map_err(|_| ())?,
            match self.origin.as_str() {
                "global_shortcut" => CaptureOrigin::GlobalShortcut,
                "status_bar" => CaptureOrigin::StatusBar,
                _ => return Err(()),
            },
        ))
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReceiptFile {
    version_id: String,
    revision_number: u64,
}
impl ReceiptFile {
    fn from_domain(value: &CaptureCommitReceipt) -> Self {
        Self {
            version_id: value.version_id().as_str().to_string(),
            revision_number: value.revision_number().value(),
        }
    }
    fn into_domain(self) -> Result<CaptureCommitReceipt, ()> {
        Ok(CaptureCommitReceipt::new(
            VersionId::new(&self.version_id).map_err(|_| ())?,
            DocumentRevisionNumber::new(self.revision_number).map_err(|_| ())?,
        ))
    }
}
fn state_name(value: CaptureNoteOperationState) -> &'static str {
    match value {
        CaptureNoteOperationState::Draft => "draft",
        CaptureNoteOperationState::Validating => "validating",
        CaptureNoteOperationState::Claiming => "claiming",
        CaptureNoteOperationState::CommittingDocument => "committing_document",
        CaptureNoteOperationState::RecordingMetadata => "recording_metadata",
        CaptureNoteOperationState::SecuringProjectionHandoff => "securing_projection_handoff",
        CaptureNoteOperationState::VerifyingCanonicalReadback => "verifying_canonical_readback",
        CaptureNoteOperationState::Completed => "completed",
        CaptureNoteOperationState::Cancelled => "cancelled",
        CaptureNoteOperationState::Failed => "failed",
        CaptureNoteOperationState::RecoveryRequired => "recovery_required",
    }
}
fn parse_state(value: &str) -> Option<CaptureNoteOperationState> {
    Some(match value {
        "draft" => CaptureNoteOperationState::Draft,
        "validating" => CaptureNoteOperationState::Validating,
        "claiming" => CaptureNoteOperationState::Claiming,
        "committing_document" => CaptureNoteOperationState::CommittingDocument,
        "recording_metadata" => CaptureNoteOperationState::RecordingMetadata,
        "securing_projection_handoff" => CaptureNoteOperationState::SecuringProjectionHandoff,
        "verifying_canonical_readback" => CaptureNoteOperationState::VerifyingCanonicalReadback,
        "completed" => CaptureNoteOperationState::Completed,
        "cancelled" => CaptureNoteOperationState::Cancelled,
        "failed" => CaptureNoteOperationState::Failed,
        "recovery_required" => CaptureNoteOperationState::RecoveryRequired,
        _ => return None,
    })
}
fn run_metadata_publication_and_scan<T: Send>(
    publish: impl FnOnce() -> Result<(), CaptureInboxMetadataRepositoryError>,
    scan: impl FnOnce() -> Result<T, CaptureInboxMetadataRepositoryError> + Send,
) -> Result<T, CaptureInboxMetadataRepositoryError> {
    std::thread::scope(|scope| {
        let worker = std::thread::Builder::new().spawn_scoped(scope, scan)
            .map_err(|_| CaptureInboxMetadataRepositoryError::StorageUnavailable)?;
        let published = publish();
        // Join even when publication fails: no detached reader outlives the
        // caller's authority, and no partial success may publish an index.
        let scanned = worker.join()
            .map_err(|_| CaptureInboxMetadataRepositoryError::StorageUnavailable);
        published?;
        scanned?
    })
}

fn encode(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn map_journal_read_error(error: LocalReadError) -> CaptureNoteJournalError {
    match error {
        LocalReadError::Corrupted => CaptureNoteJournalError::CorruptedRecord,
        LocalReadError::StorageUnavailable => CaptureNoteJournalError::StorageUnavailable,
    }
}
fn map_draft_read_error(error: LocalReadError) -> CaptureNoteDraftError {
    match error {
        LocalReadError::Corrupted => CaptureNoteDraftError::CorruptedRecord,
        LocalReadError::StorageUnavailable => CaptureNoteDraftError::StorageUnavailable,
    }
}

fn map_state_read_error(error: LocalReadError) -> CaptureNoteOperationStateRepositoryError {
    match error {
        LocalReadError::Corrupted => CaptureNoteOperationStateRepositoryError::CorruptedRecord,
        LocalReadError::StorageUnavailable => {
            CaptureNoteOperationStateRepositoryError::StorageUnavailable
        }
    }
}

fn map_metadata_read_error(error: LocalReadError) -> CaptureInboxMetadataRepositoryError {
    match error {
        LocalReadError::Corrupted => CaptureInboxMetadataRepositoryError::CorruptedRecord,
        LocalReadError::StorageUnavailable => {
            CaptureInboxMetadataRepositoryError::StorageUnavailable
        }
    }
}

// Legacy directory collection seam: preserve input order and error behavior
// while tests observe the actual retained-path buffer without global state.
#[cfg(test)]
fn collect_inbox_metadata_paths(
    entries: impl IntoIterator<Item = Result<PathBuf, CaptureInboxQueryError>>,
    mut on_retained: impl FnMut(usize),
) -> Result<Vec<PathBuf>, CaptureInboxQueryError> {
    let mut paths = Vec::new();
    for entry in entries {
        paths.push(entry?);
        on_retained(paths.len());
    }
    Ok(paths)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InboxIndexBuildError {
    Discovery(CaptureInboxQueryError),
    Record(CaptureInboxQueryError),
    LimitExceeded,
}

impl InboxIndexBuildError {
    fn into_query_error(self) -> CaptureInboxQueryError {
        match self {
            Self::Discovery(error) | Self::Record(error) => error,
            Self::LimitExceeded => CaptureInboxQueryError::LimitExceeded,
        }
    }
}

fn collect_bounded_inbox_index(
    entries: impl IntoIterator<Item = Result<PathBuf, CaptureInboxQueryError>>,
    max_bytes: u64,
    mut read_entry: impl FnMut(&Path) -> Result<InboxIndexEntry, CaptureInboxQueryError>,
) -> Result<InboxIndexFile, InboxIndexBuildError> {
    let mut index = InboxIndexFile { schema_version: INBOX_INDEX_SCHEMA_VERSION, entries: Vec::new() };
    let mut encoded_bytes = serde_json::to_vec(&index).map_err(|_| InboxIndexBuildError::Record(CaptureInboxQueryError::CorruptedRecord))?.len() as u64;
    if encoded_bytes > max_bytes { return Err(InboxIndexBuildError::LimitExceeded); }
    for entry in entries {
        let path = entry.map_err(InboxIndexBuildError::Discovery)?;
        let candidate = read_entry(&path).map_err(InboxIndexBuildError::Record)?;
        let size = serde_json::to_vec(&candidate).map_err(|_| InboxIndexBuildError::Record(CaptureInboxQueryError::CorruptedRecord))?.len() as u64;
        let next = encoded_bytes.checked_add(size).and_then(|bytes| bytes.checked_add(u64::from(!index.entries.is_empty())))
            .ok_or(InboxIndexBuildError::LimitExceeded)?;
        if next > max_bytes { return Err(InboxIndexBuildError::LimitExceeded); }
        index.entries.push(candidate);
        encoded_bytes = next;
    }
    Ok(index)
}

fn map_query_read_error(error: LocalReadError) -> CaptureInboxQueryError {
    match error {
        LocalReadError::Corrupted => CaptureInboxQueryError::CorruptedRecord,
        LocalReadError::StorageUnavailable => CaptureInboxQueryError::StorageUnavailable,
    }
}

fn map_deletion_read_error(error: LocalReadError) -> CaptureInboxMetadataDeletionError {
    match error {
        LocalReadError::Corrupted => CaptureInboxMetadataDeletionError::CorruptedRecord,
        LocalReadError::StorageUnavailable => CaptureInboxMetadataDeletionError::StorageUnavailable,
    }
}

fn parse_inbox_cursor(cursor: &str) -> Result<usize, CaptureInboxQueryError> {
    cursor
        .strip_prefix("capture-inbox-v1.")
        .and_then(|value| value.parse().ok())
        .ok_or(CaptureInboxQueryError::InvalidCursor)
}

fn format_inbox_cursor(offset: usize) -> String {
    format!("capture-inbox-v1.{offset}")
}

#[cfg(target_os = "macos")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlDirectorySync { Metadata, Full }

#[cfg(target_os = "macos")]
fn sync_control_directory_chain(
    chain: &[(fs::File, u64)],
    mut sync: impl FnMut(&fs::File, ControlDirectorySync) -> std::io::Result<()>,
) -> std::io::Result<()> {
    // Every directory's metadata reaches its device before the final device
    // cache flush. No caller can acknowledge between these two stages.
    for (file, _) in chain { sync(file, ControlDirectorySync::Metadata)?; }
    sync_control_directory_remaining_flushes(chain, None, sync)
}

#[cfg(target_os = "macos")]
fn sync_control_directory_remaining_flushes(
    chain: &[(fs::File, u64)],
    synced_device: Option<u64>,
    mut sync: impl FnMut(&fs::File, ControlDirectorySync) -> std::io::Result<()>,
) -> std::io::Result<()> {
    for (index, (file, device)) in chain.iter().enumerate() {
        // Use the last owned directory on each device; do not assume the whole
        // namespace is on the root's device (plain directories may be mounts).
        if synced_device != Some(*device) && !chain[index + 1..].iter().any(|(_, later)| later == device) {
            sync(file, ControlDirectorySync::Full)?;
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn sync_control_directory_metadata(file: &fs::File) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    loop {
        // SAFETY: the borrowed File owns a live descriptor throughout this
        // synchronous call. fsync neither retains nor closes the descriptor.
        if unsafe { libc::fsync(file.as_raw_fd()) } == 0 { return Ok(()); }
        let error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::Interrupted { return Err(error); }
    }
}

#[cfg(test)]
mod publication_tests {
    use super::*;
    use std::sync::atomic::Ordering;

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn capture_control_final_device_flush_follows_publication_and_all_directory_metadata() {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-control-order-{}", uuid::Uuid::new_v4())));
        let store = LocalCaptureNoteStore::new(fixture.0.clone());
        let path = store.journal_path(&DocumentOperationId::new("operation").unwrap());
        let published = std::cell::Cell::new(false);
        let mut events = Vec::new();
        store.write_control_with_sync(path.clone(), "{}".to_string(), || {
            assert_eq!(fs::read(&path).unwrap(), b"{}");
            published.set(true);
        }, |file, action| {
            let directory = file.metadata()?.is_dir();
            events.push((directory, action));
            if directory { assert!(published.get()); }
            else if action == ControlDirectorySync::Full {
                assert!(published.get(), "final file device flush must follow rename and directory metadata");
                use std::os::unix::fs::MetadataExt;
                let expected = file.metadata()?;
                let actual = fs::metadata(&path)?;
                assert_eq!((expected.dev(), expected.ino()), (actual.dev(), actual.ino()));
            } else { assert!(!published.get()); }
            match action {
                ControlDirectorySync::Metadata => sync_control_directory_metadata(file),
                ControlDirectorySync::Full => file.sync_all(),
            }
        }).unwrap_or_else(|_| panic!("control publication failed"));
        assert_eq!(events.first(), Some(&(false, ControlDirectorySync::Metadata)));
        assert!(events[1..events.len() - 1].iter().all(|event| *event == (true, ControlDirectorySync::Metadata)));
        assert_eq!(events.last(), Some(&(false, ControlDirectorySync::Full)));
        assert_eq!(events.iter().filter(|(_, action)| *action == ControlDirectorySync::Full).count(), 1);
        assert_eq!(fs::read(path).unwrap(), b"{}");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn capture_control_every_sync_failure_preserves_bytes_and_reopens_for_retry() {
        // Temp metadata, each owned directory's metadata, then actual file flush.
        let probe = Fixture(std::env::temp_dir().join(format!("cabinet-control-fail-probe-{}", uuid::Uuid::new_v4())));
        let store = LocalCaptureNoteStore::new(probe.0.clone());
        let path = store.journal_path(&DocumentOperationId::new("operation").unwrap());
        let mut stages = 0;
        store.write_control_with_sync(path, "{}".to_string(), || {}, |file, action| {
            stages += 1;
            match action {
                ControlDirectorySync::Metadata => sync_control_directory_metadata(file),
                ControlDirectorySync::Full => file.sync_all(),
            }
        }).unwrap_or_else(|_| panic!("probe publication failed"));
        assert!(stages >= 3, "temp, directory metadata and final file flush must all execute");
        for fail_at in 0..stages {
            let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-control-fail-{}", uuid::Uuid::new_v4())));
            let store = LocalCaptureNoteStore::new(fixture.0.clone());
            let path = store.journal_path(&DocumentOperationId::new("operation").unwrap());
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"{\"before\":true}").unwrap();
            let foreign = fixture.0.join("foreign-sentinel");
            fs::write(&foreign, b"foreign bytes").unwrap();
            let mut visited = 0;
            let result = store.write_control_with_sync(path.clone(), "{}".to_string(), || {}, |file, action| {
                let index = visited;
                visited += 1;
                if index == fail_at { return Err(std::io::Error::other("synthetic sync failure")); }
                match action {
                    ControlDirectorySync::Metadata => sync_control_directory_metadata(file),
                    ControlDirectorySync::Full => file.sync_all(),
                }
            });
            assert!(matches!(result, Err(LocalReadError::StorageUnavailable)));
            assert_eq!(visited, fail_at + 1);
            assert_eq!(fs::read(&path).unwrap(), if fail_at == 0 { &b"{\"before\":true}"[..] } else { &b"{}"[..] });
            assert_eq!(fs::read(&foreign).unwrap(), b"foreign bytes");
            let reopened = LocalCaptureNoteStore::new(fixture.0.clone());
            reopened.write_control(path.clone(), "{}".to_string()).unwrap_or_else(|_| panic!("same request retry failed"));
            assert_eq!(fs::read(path).unwrap(), b"{}");
            assert_eq!(fs::read(foreign).unwrap(), b"foreign bytes");
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn capture_control_final_flush_cannot_acknowledge_a_same_bytes_replacement() {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-control-inode-drift-{}", uuid::Uuid::new_v4())));
        let store = LocalCaptureNoteStore::new(fixture.0.clone());
        let path = store.journal_path(&DocumentOperationId::new("operation").unwrap());
        let preserved = fixture.0.join("preserved-publication");
        let result = store.write_control_with_sync(path.clone(), "{}".to_string(), || {}, |file, action| {
            match action {
                ControlDirectorySync::Metadata => sync_control_directory_metadata(file)?,
                ControlDirectorySync::Full => file.sync_all()?,
            }
            if !file.metadata()?.is_dir() && action == ControlDirectorySync::Full {
                fs::rename(&path, &preserved)?;
                fs::write(&path, b"{}")?;
            }
            Ok(())
        });
        assert!(matches!(result, Err(LocalReadError::Corrupted)), "readback must reject an inode that was not actually flushed");
        assert_eq!(fs::read(path).unwrap(), b"{}");
        assert_eq!(fs::read(preserved).unwrap(), b"{}");
    }

    #[test]
    fn legacy_inbox_directory_selection_preserves_unsorted_order_and_errors() {
        let mut peak = 0;
        let paths = collect_inbox_metadata_paths(
            ["z.json", "a.json"].map(|name| Ok(PathBuf::from(name))),
            |retained| peak = peak.max(retained),
        ).unwrap();
        assert_eq!(paths, vec![PathBuf::from("z.json"), PathBuf::from("a.json")]);
        assert_eq!(peak, 2);
        assert_eq!(collect_inbox_metadata_paths(
            [Ok(PathBuf::from("first.json")), Err(CaptureInboxQueryError::CorruptedRecord)], |_| {},
        ), Err(CaptureInboxQueryError::CorruptedRecord));
    }

    #[test]
    fn inbox_rebuild_does_not_retain_a_directory_sized_path_queue() {
        use std::cell::Cell;
        let generated = Cell::new(0usize);
        let parsed = Cell::new(0usize);
        let peak = Cell::new(0usize);
        // Inputs are streamed. The observer measures the actual collector used
        // by missing-index and metadata publication discovery, not fixture size.
        let index = collect_bounded_inbox_index(
            (0..5000).rev().map(|index| {
                generated.set(generated.get() + 1);
                peak.set(peak.get().max(generated.get() - parsed.get()));
                Ok(PathBuf::from(format!("entry-{index:05}.json")))
            }), MAX_INBOX_CACHE_BYTES,
            |path| {
                parsed.set(parsed.get() + 1);
                Ok(InboxIndexEntry { document_id: path.to_string_lossy().into_owned(),
                    captured_at: 42, status: "pending".to_string(), revision: 1 })
            },
        ).unwrap();
        assert!(peak.get() <= 1, "streaming rebuild retained {} queued paths", peak.get());
        assert_eq!(index.entries.len(), 5000, "bounded discovery must not discard valid inputs");
    }

    #[test]
    fn streamed_inbox_budget_accounts_for_envelope_commas_escape_and_unicode_exactly() {
        let candidate = |id: &str| InboxIndexEntry { document_id: format!("{id}-한글-\"\\\n"),
            captured_at: i64::MIN, status: "processed".to_string(), revision: u64::MAX };
        let expected = InboxIndexFile { schema_version: INBOX_INDEX_SCHEMA_VERSION,
            entries: vec![candidate("z"), candidate("a")] };
        let size = serde_json::to_vec(&expected).unwrap().len() as u64;
        let build = |budget| collect_bounded_inbox_index(
            ["z", "a"].map(|id| Ok(PathBuf::from(id))), budget,
            |path| Ok(candidate(path.to_str().unwrap())),
        );
        assert_eq!(serde_json::to_vec(&build(size).unwrap()).unwrap(), serde_json::to_vec(&expected).unwrap());
        assert!(matches!(build(size - 1), Err(InboxIndexBuildError::LimitExceeded)));
        let empty = InboxIndexFile { schema_version: INBOX_INDEX_SCHEMA_VERSION, entries: vec![] };
        let empty_size = serde_json::to_vec(&empty).unwrap().len() as u64;
        assert!(collect_bounded_inbox_index([], empty_size, |_| panic!("empty must not read")).is_ok());
        assert!(matches!(collect_bounded_inbox_index([], empty_size - 1, |_| panic!("invalid envelope must not read")),
            Err(InboxIndexBuildError::LimitExceeded)));
        assert!(matches!(collect_bounded_inbox_index(
            [Ok(PathBuf::from("z")), Err(CaptureInboxQueryError::StorageUnavailable)], size,
            |path| Ok(candidate(path.to_str().unwrap())),
        ), Err(InboxIndexBuildError::Discovery(CaptureInboxQueryError::StorageUnavailable))));
        assert!(matches!(collect_bounded_inbox_index([Ok(PathBuf::from("a"))], size,
            |_| Err(CaptureInboxQueryError::CorruptedRecord)),
            Err(InboxIndexBuildError::Record(CaptureInboxQueryError::CorruptedRecord))));
    }

    #[test]
    fn real_inbox_rebuild_budget_failure_does_not_publish_index_or_mutate_metadata() {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-inbox-build-budget-{}", uuid::Uuid::new_v4())));
        let mut store = LocalCaptureNoteStore::new(fixture.0.clone());
        let workspace = WorkspaceId::new("workspace").unwrap();
        let metadata = CaptureInboxMetadata::pending(CaptureFacts::new(
            DocumentOperationId::new("first").unwrap(), DocumentId::new("first").unwrap(),
            CaptureTimestamp::new(42).unwrap(), CaptureOrigin::StatusBar));
        store.create_pending(&workspace, metadata.clone()).unwrap();
        let path = store.metadata_path(&workspace, metadata.facts().document_id());
        let before = fs::read(&path).unwrap();
        store.invalidate_inbox_index(&workspace).unwrap();
        let empty_budget = serde_json::to_vec(&InboxIndexFile {
            schema_version: INBOX_INDEX_SCHEMA_VERSION, entries: vec![],
        }).unwrap().len() as u64;
        assert!(matches!(store.load_or_rebuild_inbox_index_with_budget(&workspace, empty_budget),
            Err(CaptureInboxQueryError::LimitExceeded)));
        assert!(!store.inbox_index_path(&workspace).exists());
        assert_eq!(fs::read(&path).unwrap(), before);
        let second = CaptureInboxMetadata::pending(CaptureFacts::new(
            DocumentOperationId::new("second").unwrap(), DocumentId::new("second").unwrap(),
            CaptureTimestamp::new(43).unwrap(), CaptureOrigin::StatusBar));
        let encoded = LocalCaptureNoteStore::encode_small(&MetadataFile::from_domain(&second))
            .unwrap_or_else(|_| panic!("valid fixture must encode"));
        assert_eq!(store.write_metadata_and_rebuild_index_with_budget(&workspace, &second, encoded, empty_budget),
            Err(CaptureInboxMetadataRepositoryError::CorruptedRecord));
        assert!(!store.metadata_path(&workspace, second.facts().document_id()).exists());
        assert!(!store.inbox_index_path(&workspace).exists());
        assert_eq!(fs::read(&path).unwrap(), before);
        let reopened = LocalCaptureNoteStore::new(fixture.0.clone());
        assert_eq!(reopened.list_inbox_metadata(&workspace, None, None, 1).unwrap().records(), &[metadata]);
        assert_eq!(fs::read(path).unwrap(), before);
    }

    #[test]
    fn oversized_valid_inbox_cache_returns_limit_error_without_rebuilding_or_losing_metadata() {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-inbox-size-{}", uuid::Uuid::new_v4())));
        let mut store = LocalCaptureNoteStore::new(fixture.0.clone());
        let workspace = WorkspaceId::new("workspace").unwrap();
        let facts = CaptureFacts::new(DocumentOperationId::new("capture").unwrap(),
            DocumentId::new("document").unwrap(), CaptureTimestamp::new(42).unwrap(), CaptureOrigin::StatusBar);
        let metadata = CaptureInboxMetadata::pending(facts.clone());
        store.create_pending(&workspace, metadata.clone()).unwrap();
        let metadata_path = store.metadata_path(&workspace, facts.document_id());
        let original_metadata = fs::read(&metadata_path).unwrap();
        let path = store.inbox_index_path(&workspace);
        let mut encoded = fs::read_to_string(&path).unwrap();
        // Legal JSON whitespace grows the cache envelope without allocating a
        // million fixture metadata records or changing canonical source bytes.
        encoded.extend(std::iter::repeat_n(' ', 67_108_865 - encoded.len()));
        let decoded: InboxIndexFile = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.entries.len(), 1);
        fs::write(&path, &encoded).unwrap();
        let error = store.list_inbox_metadata(&workspace, None, None, 1).unwrap_err();
        assert_eq!(error, CaptureInboxQueryError::LimitExceeded);
        assert_eq!(fs::read(&path).unwrap(), encoded.as_bytes());
        assert_eq!(fs::read(&metadata_path).unwrap(), original_metadata);
        assert_eq!(store.load_current(&workspace, facts.document_id()).unwrap(), Some(metadata.clone()));
        for expected_size in [67_108_864, 67_108_863] {
            encoded.pop();
            assert_eq!(encoded.len(), expected_size);
            fs::write(&path, &encoded).unwrap();
            let page = store.list_inbox_metadata(&workspace, None, None, 1).unwrap();
            assert_eq!(page.records(), &[metadata.clone()]);
            assert_eq!(fs::read(&path).unwrap(), encoded.as_bytes());
            assert_eq!(fs::read(&metadata_path).unwrap(), original_metadata);
        }
        // Recovery is explicit cache invalidation, then authoritative metadata
        // rebuild. No metadata/source deletion or silent query repair on error.
        store.invalidate_inbox_index(&workspace).unwrap();
        let reopened = LocalCaptureNoteStore::new(fixture.0.clone());
        let page = reopened.list_inbox_metadata(&workspace, None, None, 1).unwrap();
        assert_eq!(page.records(), &[metadata]);
        assert_eq!(fs::read(metadata_path).unwrap(), original_metadata);
    }

    #[test]
    fn oversized_inbox_publication_preserves_existing_index_and_metadata() {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-inbox-write-size-{}", uuid::Uuid::new_v4())));
        let mut store = LocalCaptureNoteStore::new(fixture.0.clone());
        let workspace = WorkspaceId::new("workspace").unwrap();
        let facts = CaptureFacts::new(DocumentOperationId::new("capture").unwrap(),
            DocumentId::new("document").unwrap(), CaptureTimestamp::new(42).unwrap(), CaptureOrigin::StatusBar);
        let metadata = CaptureInboxMetadata::pending(facts.clone());
        store.create_pending(&workspace, metadata).unwrap();
        let path = store.inbox_index_path(&workspace);
        let before = fs::read(&path).unwrap();
        let metadata_path = store.metadata_path(&workspace, facts.document_id());
        let metadata_before = fs::read(&metadata_path).unwrap();
        let oversized = InboxIndexFile { schema_version: INBOX_INDEX_SCHEMA_VERSION,
            entries: vec![InboxIndexEntry { document_id: "x".repeat(67_108_864),
                captured_at: 42, status: "pending".to_string(), revision: 1 }] };
        assert_eq!(store.write_inbox_index(&workspace, &oversized),
            Err(CaptureInboxMetadataRepositoryError::CorruptedRecord));
        assert_eq!(fs::read(&path).unwrap(), before);
        #[cfg(target_os = "macos")]
        {
            let pending = store.prepare_metadata_publication(metadata_path.clone(),
                String::from_utf8(metadata_before.clone()).unwrap())
                .unwrap_or_else(|_| panic!("valid existing metadata preparation must succeed"));
            assert_eq!(store.write_index_finishing_metadata(&workspace, &oversized, pending,
                || panic!("over-budget index must not reach publication callback")),
                Err(CaptureInboxMetadataRepositoryError::CorruptedRecord));
            assert_eq!(fs::read(&path).unwrap(), before);
        }
        assert_eq!(fs::read(metadata_path).unwrap(), metadata_before);
    }

    #[test]
    fn capture_index_invalidation_recreated_leaf_is_not_rolled_back() {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-index-unlink-{}", uuid::Uuid::new_v4())));
        let store = LocalCaptureNoteStore::new(fixture.0.clone());
        let path = store.inbox_index_path(&WorkspaceId::new("workspace").unwrap());
        assert!(store.invalidate_index_after_barrier(path.clone(), || {}).is_ok());
        let replacement = b"synthetic replacement";
        let result = store.invalidate_index_after_barrier(path.clone(), || {
            fs::write(&path, replacement).unwrap();
        });
        assert!(matches!(result, Err(LocalReadError::Corrupted)));
        assert_eq!(fs::read(&path).unwrap(), replacement);
        assert!(store.invalidate_index_after_barrier(path.clone(), || {}).is_ok());
        assert!(!path.exists());
    }

    #[test]
    fn capture_metadata_removal_recreated_leaf_is_not_rolled_back() {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-metadata-unlink-{}", uuid::Uuid::new_v4())));
        let store = LocalCaptureNoteStore::new(fixture.0.clone());
        let path = store.metadata_path(&WorkspaceId::new("workspace").unwrap(), &DocumentId::new("document").unwrap());
        assert!(store.remove_metadata_after_barrier(path.clone(), || {}).is_ok());
        let replacement = b"synthetic replacement";
        let result = store.remove_metadata_after_barrier(path.clone(), || {
            fs::write(&path, replacement).unwrap();
        });
        assert!(matches!(result, Err(LocalReadError::Corrupted)));
        assert_eq!(fs::read(path).unwrap(), replacement);
    }

    #[cfg(unix)]
    #[test]
    fn capture_metadata_removal_redirect_preserves_foreign_bytes() {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-metadata-unlink-redirect-{}", uuid::Uuid::new_v4())));
        let store = LocalCaptureNoteStore::new(fixture.0.join("app"));
        let path = store.metadata_path(&WorkspaceId::new("workspace").unwrap(), &DocumentId::new("document").unwrap());
        assert!(store.remove_metadata_after_barrier(path.clone(), || {}).is_ok());
        let foreign = fixture.0.join("foreign");
        fs::write(&foreign, b"foreign sentinel").unwrap();
        let result = store.remove_metadata_after_barrier(path.clone(), || {
            std::os::unix::fs::symlink(&foreign, &path).unwrap();
        });
        assert!(matches!(result, Err(LocalReadError::Corrupted)));
        assert!(fs::symlink_metadata(path).unwrap().file_type().is_symlink());
        assert_eq!(fs::read(foreign).unwrap(), b"foreign sentinel");
    }

    #[cfg(unix)]
    #[test]
    fn capture_index_invalidation_redirect_preserves_foreign_bytes() {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-index-unlink-redirect-{}", uuid::Uuid::new_v4())));
        let store = LocalCaptureNoteStore::new(fixture.0.join("app"));
        let path = store.inbox_index_path(&WorkspaceId::new("workspace").unwrap());
        assert!(store.invalidate_index_after_barrier(path.clone(), || {}).is_ok());
        let foreign = fixture.0.join("foreign");
        fs::write(&foreign, b"foreign sentinel").unwrap();
        let result = store.invalidate_index_after_barrier(path.clone(), || {
            std::os::unix::fs::symlink(&foreign, &path).unwrap();
        });
        assert!(matches!(result, Err(LocalReadError::Corrupted)));
        assert!(fs::symlink_metadata(path).unwrap().file_type().is_symlink());
        assert_eq!(fs::read(foreign).unwrap(), b"foreign sentinel");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn capture_index_publication_late_barrier_failure_retains_metadata_revision() {
        use std::os::unix::fs::PermissionsExt;
        struct Restore(PathBuf, fs::Permissions);
        impl Drop for Restore {
            fn drop(&mut self) { let _ = fs::set_permissions(&self.0, self.1.clone()); }
        }
        let (_fixture, mut store, workspace, metadata) = metadata_publication_fixture();
        let processed = metadata.complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
        store.invalidate_inbox_index(&workspace).unwrap();
        let path = store.metadata_path(&workspace, processed.facts().document_id());
        let encoded = LocalCaptureNoteStore::encode_small(&MetadataFile::from_domain(&processed)).unwrap_or_else(|_| panic!("fixture encode"));
        let pending = store.prepare_metadata_publication(path, encoded).unwrap_or_else(|_| panic!("fixture prepare"));
        let index = LocalCaptureNoteStore::inbox_index_from_metadata(&[processed.clone()]);
        let directory = store.inbox_index_path(&workspace).parent().unwrap().to_path_buf();
        let restore = Restore(directory.clone(), fs::metadata(&directory).unwrap().permissions());
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o300)).unwrap();
        assert_eq!(fs::File::open(&directory).unwrap_err().kind(), ErrorKind::PermissionDenied);
        let result = store.write_index_finishing_metadata(&workspace, &index, pending, || {});
        drop(restore);
        assert_eq!(result, Err(CaptureInboxMetadataRepositoryError::StorageUnavailable));
        assert_eq!(store.read_metadata(&workspace, processed.facts().document_id()), Ok(Some(processed.clone())));
        let bytes = fs::read(store.inbox_index_path(&workspace)).unwrap();
        assert_eq!(CaptureInboxMetadataRepositoryPort::compare_and_replace(&mut store, &workspace,
            processed.facts().document_id(), CaptureMetadataRevision::initial(), processed.clone()),
            Ok(CaptureInboxMetadataCompareAndReplace::StaleRevision));
        assert_eq!(fs::read(store.inbox_index_path(&workspace)).unwrap(), bytes);
        assert_eq!(store.create_pending(&workspace, metadata), Ok(CaptureInboxMetadataCreate::Existing(processed)));
    }

    #[cfg(target_os = "macos")]
    fn directory_sync_events(devices: &[u64], fail_at: Option<usize>) -> (bool, Vec<(usize, ControlDirectorySync)>) {
        use std::os::fd::AsRawFd;
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-control-sync-{}", uuid::Uuid::new_v4())));
        fs::create_dir(&fixture.0).unwrap();
        let chain: Vec<_> = devices.iter().map(|device| (fs::File::open(&fixture.0).unwrap(), *device)).collect();
        let mut events = Vec::new();
        let result = sync_control_directory_chain(&chain, |file, action| {
            let index = chain.iter().position(|(entry, _)| entry.as_raw_fd() == file.as_raw_fd()).unwrap();
            events.push((index, action));
            if fail_at == Some(events.len() - 1) { return Err(std::io::Error::other("injected sync failure")); }
            Ok(())
        });
        (result.is_ok(), events)
    }

    #[cfg(target_os = "macos")]
    fn remaining_flush_events(devices: &[u64], synced: Option<u64>, fail_at: Option<usize>) -> (bool, Vec<usize>) {
        use std::os::fd::AsRawFd;
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-credit-sync-{}", uuid::Uuid::new_v4())));
        fs::create_dir(&fixture.0).unwrap();
        let chain: Vec<_> = devices.iter().map(|device| (fs::File::open(&fixture.0).unwrap(), *device)).collect();
        let mut events = Vec::new();
        let result = sync_control_directory_remaining_flushes(&chain, synced, |file, action| {
            assert_eq!(action, ControlDirectorySync::Full);
            events.push(chain.iter().position(|(entry, _)| entry.as_raw_fd() == file.as_raw_fd()).unwrap());
            if fail_at == Some(events.len() - 1) { return Err(std::io::Error::other("synthetic remaining flush failure")); }
            Ok(())
        });
        (result.is_ok(), events)
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn capture_directory_credit_skips_only_the_actual_synced_device() {
        assert_eq!(remaining_flush_events(&[7, 7, 7], Some(7), None), (true, vec![]));
        assert_eq!(remaining_flush_events(&[7, 8, 7, 9], Some(7), None), (true, vec![1, 3]));
        assert_eq!(remaining_flush_events(&[7, 8, 7, 9], Some(10), None), (true, vec![1, 2, 3]));
        assert_eq!(remaining_flush_events(&[7, 8, 7, 9], None, None), (true, vec![1, 2, 3]));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn capture_directory_credit_does_not_hide_another_device_failure() {
        assert_eq!(remaining_flush_events(&[7, 8, 7, 9], Some(7), Some(1)), (false, vec![1, 3]));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn capture_directory_chain_syncs_all_metadata_before_one_full_flush_per_device() {
        use ControlDirectorySync::{Metadata, Full};
        assert_eq!(directory_sync_events(&[7, 7, 7, 7], None),
            (true, vec![(0, Metadata), (1, Metadata), (2, Metadata), (3, Metadata), (3, Full)]));
        assert_eq!(directory_sync_events(&[7, 8, 7, 9], None),
            (true, vec![(0, Metadata), (1, Metadata), (2, Metadata), (3, Metadata), (1, Full), (2, Full), (3, Full)]));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn capture_directory_chain_failure_never_acknowledges_or_skips_a_device() {
        use ControlDirectorySync::{Metadata, Full};
        assert_eq!(directory_sync_events(&[7, 8, 7], Some(1)),
            (false, vec![(0, Metadata), (1, Metadata)]));
        assert_eq!(directory_sync_events(&[7, 8, 7], Some(3)),
            (false, vec![(0, Metadata), (1, Metadata), (2, Metadata), (1, Full)]));
        assert_eq!(directory_sync_events(&[7, 8, 7], Some(4)),
            (false, vec![(0, Metadata), (1, Metadata), (2, Metadata), (1, Full), (2, Full)]));
    }

    fn assert_control_readback_failure(mode: &str) {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-control-readback-{}", uuid::Uuid::new_v4())));
        let store = LocalCaptureNoteStore::new(fixture.0.clone());
        let record = CaptureNoteJournalRecord::new(WorkspaceId::new("workspace").unwrap(), CaptureFacts::new(
            DocumentOperationId::new("operation").unwrap(), DocumentId::new("document").unwrap(),
            CaptureTimestamp::new(42).unwrap(), CaptureOrigin::StatusBar,
        ));
        let path = store.journal_path(record.facts().operation_id());
        let encoded = LocalCaptureNoteStore::encode_small(&JournalFile::from_domain(&record)).unwrap_or_else(|_| panic!("fixture encode"));
        let result = store.write_control_after_publish(path.clone(), encoded.clone(), || {
            match mode {
                "corrupt" => fs::write(&path, b"{broken").unwrap(),
                "drift" => {
                    let mut changed: serde_json::Value = serde_json::from_str(&encoded).unwrap();
                    changed["workspace_id"] = serde_json::json!("other-workspace");
                    fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
                }
                "missing" => fs::remove_file(&path).unwrap(),
                _ => panic!("invalid fixture mode"),
            }
        });
        if mode == "missing" {
            assert!(matches!(result, Err(LocalReadError::StorageUnavailable)));
            assert!(!path.exists());
        } else {
            assert!(matches!(result, Err(LocalReadError::Corrupted)));
            assert_ne!(fs::read_to_string(path).unwrap(), encoded, "do not roll back a published record");
        }
    }

    #[test]
    fn capture_control_readback_corrupt_bytes_are_not_success() { assert_control_readback_failure("corrupt"); }
    #[test]
    fn capture_control_readback_valid_drift_is_not_success() { assert_control_readback_failure("drift"); }
    #[test]
    fn capture_control_readback_missing_leaf_is_not_success() { assert_control_readback_failure("missing"); }

    fn draft_publication_fixture() -> (Fixture, LocalCaptureNoteStore, WorkspaceId, String) {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-draft-readback-{}", uuid::Uuid::new_v4())));
        let store = LocalCaptureNoteStore::new(fixture.0.clone());
        let workspace = WorkspaceId::new("workspace").unwrap();
        let draft = CaptureNoteDraft::new(CaptureFacts::new(
            DocumentOperationId::new("operation").unwrap(), DocumentId::new("document").unwrap(),
            CaptureTimestamp::new(42).unwrap(), CaptureOrigin::StatusBar,
        ), DocumentBody::new("retained body", DocumentBodyPolicy::new(65_536).unwrap()).unwrap());
        let encoded = serde_json::to_string(&DraftFile::from_domain(&draft).map_err(|_| "draft encoding").unwrap()).unwrap();
        (fixture, store, workspace, encoded)
    }

    fn assert_draft_readback_failure(mode: &str) {
        let (_fixture, store, workspace, encoded) = draft_publication_fixture();
        let path = store.draft_path(&workspace);
        let result = store.write_draft_after_publish(path.clone(), encoded.clone(), || {
            match mode {
                "corrupt" => fs::write(&path, b"{broken").unwrap(),
                "drift" => {
                    let mut changed: serde_json::Value = serde_json::from_str(&encoded).unwrap();
                    changed["body"] = serde_json::json!("different valid body");
                    fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
                }
                "oversized" => fs::write(&path, vec![b' '; MAX_DRAFT_RECORD_BYTES as usize + 1]).unwrap(),
                "missing" => fs::remove_file(&path).unwrap(),
                _ => panic!("invalid fixture mode"),
            }
        });
        if mode == "missing" {
            assert!(matches!(result, Err(LocalReadError::StorageUnavailable)));
            assert!(!path.exists());
        } else {
            assert!(matches!(result, Err(LocalReadError::Corrupted)));
            assert_ne!(fs::read_to_string(path).unwrap(), encoded, "no rollback of published drift");
        }
    }

    #[test]
    fn capture_draft_readback_corrupt_is_not_success() { assert_draft_readback_failure("corrupt"); }
    #[test]
    fn capture_draft_readback_valid_bytes_drift_is_not_success() { assert_draft_readback_failure("drift"); }
    #[test]
    fn capture_draft_readback_oversized_is_not_success() { assert_draft_readback_failure("oversized"); }
    #[test]
    fn capture_draft_readback_missing_is_not_success() { assert_draft_readback_failure("missing"); }

    #[test]
    fn capture_draft_discard_recreated_leaf_is_not_success_or_removed_again() {
        let (_fixture, store, workspace, encoded) = draft_publication_fixture();
        let path = store.draft_path(&workspace);
        assert!(store.write_draft_after_publish(path.clone(), encoded.clone(), || {}).is_ok());
        let result = store.discard_draft_after_remove(path.clone(), || { fs::write(&path, &encoded).unwrap(); });
        assert!(matches!(result, Err(LocalReadError::Corrupted)));
        assert_eq!(fs::read_to_string(path).unwrap(), encoded);
    }

    #[cfg(unix)]
    #[test]
    fn capture_draft_discard_redirected_leaf_preserves_foreign_bytes() {
        use std::os::unix::fs::symlink;
        let (fixture, store, workspace, encoded) = draft_publication_fixture();
        let path = store.draft_path(&workspace);
        assert!(store.write_draft_after_publish(path.clone(), encoded, || {}).is_ok());
        let foreign = fixture.0.join("foreign-sentinel");
        fs::write(&foreign, b"foreign bytes").unwrap();
        let result = store.discard_draft_after_remove(path.clone(), || { symlink(&foreign, &path).unwrap(); });
        assert!(matches!(result, Err(LocalReadError::Corrupted)));
        assert!(fs::symlink_metadata(path).unwrap().file_type().is_symlink());
        assert_eq!(fs::read(foreign).unwrap(), b"foreign bytes");
    }

    #[test]
    fn capture_metadata_mutations_publish_one_index_each() {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-index-publication-{}", uuid::Uuid::new_v4())));
        let mut store = LocalCaptureNoteStore::new(fixture.0.clone());
        let workspace = WorkspaceId::new("workspace").unwrap();
        let facts = CaptureFacts::new(
            DocumentOperationId::new("capture").unwrap(),
            DocumentId::new("document").unwrap(),
            CaptureTimestamp::new(42).unwrap(), CaptureOrigin::StatusBar,
        );
        let pending = CaptureInboxMetadata::pending(facts.clone());
        assert_eq!(store.create_pending(&workspace, pending.clone()).unwrap(), CaptureInboxMetadataCreate::Created);
        assert_eq!(store.index_publications.load(Ordering::Relaxed), 1, "create must not re-publish the already rebuilt index");
        assert_eq!(store.load_current(&workspace, facts.document_id()).unwrap(), Some(pending.clone()));
        assert_eq!(store.create_pending(&workspace, pending.clone()).unwrap(), CaptureInboxMetadataCreate::Existing(pending.clone()));
        assert_eq!(store.index_publications.load(Ordering::Relaxed), 2, "existing replay updates the cached index once");
        let processed = pending.complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
        assert_eq!(CaptureInboxMetadataRepositoryPort::compare_and_replace(
            &mut store, &workspace, facts.document_id(), CaptureMetadataRevision::initial(), processed.clone(),
        ).unwrap(), CaptureInboxMetadataCompareAndReplace::Applied);
        assert_eq!(store.index_publications.load(Ordering::Relaxed), 3, "CAS must not re-publish the already rebuilt index");
        let reopened = LocalCaptureNoteStore::new(fixture.0.clone());
        assert_eq!(reopened.load_current(&workspace, facts.document_id()).unwrap(), Some(processed));
        let index = reopened.read_inbox_index(&workspace).unwrap().unwrap();
        assert_eq!(index.entries.len(), 1);
        assert_eq!(index.entries[0].status, "processed");
        assert_eq!(store.delete_capture_inbox_metadata(&workspace, facts.document_id()).unwrap(), CaptureInboxMetadataDelete::Deleted);
        assert_eq!(store.index_publications.load(Ordering::Relaxed), 4, "delete must not re-publish the already rebuilt index");
        assert!(store.read_inbox_index(&workspace).unwrap().unwrap().entries.is_empty());
    }

    #[test]
    fn capture_metadata_create_rebuilds_exact_authoritative_entries() {
        let (_fixture, mut store, workspace, first) = metadata_publication_fixture();
        let scans = store.metadata_scans.load(Ordering::Relaxed);
        let second = CaptureInboxMetadata::pending(CaptureFacts::new(
            DocumentOperationId::new("second-operation").unwrap(), DocumentId::new("second-document").unwrap(),
            CaptureTimestamp::new(43).unwrap(), CaptureOrigin::StatusBar,
        ));
        assert_eq!(store.create_pending(&workspace, second.clone()).unwrap(), CaptureInboxMetadataCreate::Created);
        assert_eq!(store.metadata_scans.load(Ordering::Relaxed), scans + 1);
        let reopened = LocalCaptureNoteStore::new(store.root.clone());
        let index = reopened.read_inbox_index(&workspace).unwrap().unwrap();
        assert_eq!(index.entries.len(), 2);
        for metadata in [first, second] {
            let entry = index.entries.iter().find(|entry| entry.document_id == metadata.facts().document_id().as_str()).unwrap();
            assert_eq!(entry.captured_at, metadata.facts().captured_at().as_unix_millis());
            assert_eq!(entry.status, "pending");
            assert_eq!(entry.revision, metadata.revision().as_u64());
            assert_eq!(reopened.load_current(&workspace, metadata.facts().document_id()).unwrap(), Some(metadata.clone()));
        }
    }

    #[test]
    fn capture_metadata_cas_rebuilds_exact_authoritative_entries() {
        let (_fixture, mut store, workspace, pending) = metadata_publication_fixture();
        let scans = store.metadata_scans.load(Ordering::Relaxed);
        let processed = pending.complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
        assert_eq!(CaptureInboxMetadataRepositoryPort::compare_and_replace(
            &mut store, &workspace, pending.facts().document_id(), CaptureMetadataRevision::initial(), processed.clone(),
        ).unwrap(), CaptureInboxMetadataCompareAndReplace::Applied);
        assert_eq!(store.metadata_scans.load(Ordering::Relaxed), scans + 1);
        let reopened = LocalCaptureNoteStore::new(store.root.clone());
        let index = reopened.read_inbox_index(&workspace).unwrap().unwrap();
        assert_eq!(index.entries.len(), 1);
        assert_eq!(index.entries[0].document_id, pending.facts().document_id().as_str());
        assert_eq!(index.entries[0].status, "processed");
        assert_eq!(index.entries[0].revision, processed.revision().as_u64());
        assert_eq!(reopened.load_current(&workspace, pending.facts().document_id()).unwrap(), Some(processed));
    }

    #[test]
    fn capture_metadata_uncached_mutations_rebuild_authoritative_index() {
        for corrupt in [false, true] {
            for cas in [false, true] {
                let (_fixture, mut store, workspace, pending) = metadata_publication_fixture();
                let path = store.inbox_index_path(&workspace);
                if corrupt { fs::write(&path, b"{broken-cache").unwrap(); }
                else { fs::remove_file(&path).unwrap(); }
                let scans = store.metadata_scans.load(Ordering::Relaxed);
                if cas {
                    let processed = pending.complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
                    assert_eq!(CaptureInboxMetadataRepositoryPort::compare_and_replace(
                        &mut store, &workspace, pending.facts().document_id(), CaptureMetadataRevision::initial(), processed,
                    ).unwrap(), CaptureInboxMetadataCompareAndReplace::Applied);
                } else {
                    let second = CaptureInboxMetadata::pending(CaptureFacts::new(
                        DocumentOperationId::new("second-operation").unwrap(), DocumentId::new("second-document").unwrap(),
                        CaptureTimestamp::new(43).unwrap(), CaptureOrigin::StatusBar,
                    ));
                    assert_eq!(store.create_pending(&workspace, second).unwrap(), CaptureInboxMetadataCreate::Created);
                }
                assert_eq!(store.metadata_scans.load(Ordering::Relaxed), scans + 1);
                let index = store.read_inbox_index(&workspace).unwrap().unwrap();
                let authoritative = store.scan_inbox_metadata(&workspace).unwrap();
                assert_eq!(index.entries.len(), authoritative.len());
                for metadata in authoritative {
                    let entry = index.entries.iter().find(|entry| entry.document_id == metadata.facts().document_id().as_str()).unwrap();
                    assert_eq!(entry.captured_at, metadata.facts().captured_at().as_unix_millis());
                    assert_eq!(entry.status, if cas { "processed" } else { "pending" });
                    assert_eq!(entry.revision, metadata.revision().as_u64());
                }
            }
        }
    }

    #[test]
    fn capture_metadata_scan_overlaps_publication_and_joins_before_acknowledgment() {
        let (started_tx, started_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let finished = std::sync::atomic::AtomicBool::new(false);
        let finished_scan = &finished;
        let result = run_metadata_publication_and_scan(
            || {
                let started = started_rx.recv_timeout(std::time::Duration::from_secs(1)).is_ok();
                let _ = release_tx.send(());
                if started { Ok(()) } else { Err(CaptureInboxMetadataRepositoryError::StorageUnavailable) }
            },
            move || {
                let _ = started_tx.send(());
                release_rx.recv_timeout(std::time::Duration::from_secs(1))
                    .map_err(|_| CaptureInboxMetadataRepositoryError::StorageUnavailable)?;
                finished_scan.store(true, Ordering::SeqCst);
                Ok(Vec::<CaptureInboxMetadata>::new())
            },
        );
        assert!(result.is_ok(), "metadata scan must run while publication waits, without skipping either effect");
        assert!(finished.load(Ordering::SeqCst), "worker must be joined before acknowledgment");
    }

    #[test]
    fn capture_metadata_publication_failure_still_joins_scan() {
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let finished = std::sync::atomic::AtomicBool::new(false);
        let finished_scan = &finished;
        let result = run_metadata_publication_and_scan(
            || {
                release_tx.send(()).unwrap();
                Err(CaptureInboxMetadataRepositoryError::CorruptedRecord)
            },
            move || {
                release_rx.recv().unwrap();
                finished_scan.store(true, Ordering::SeqCst);
                Ok(Vec::<CaptureInboxMetadata>::new())
            },
        );
        assert!(matches!(result, Err(CaptureInboxMetadataRepositoryError::CorruptedRecord)));
        assert!(finished.load(Ordering::SeqCst));
    }

    #[test]
    fn capture_metadata_scan_failure_never_acknowledges_publication() {
        let published = std::sync::atomic::AtomicBool::new(false);
        let result = run_metadata_publication_and_scan::<Vec<CaptureInboxMetadata>>(
            || { published.store(true, Ordering::SeqCst); Ok(()) },
            || Err(CaptureInboxMetadataRepositoryError::CorruptedRecord),
        );
        assert!(published.load(Ordering::SeqCst));
        assert!(matches!(result, Err(CaptureInboxMetadataRepositoryError::CorruptedRecord)));
    }

    #[test]
    fn capture_metadata_scan_panic_is_typed_failure() {
        let result = run_metadata_publication_and_scan::<Vec<CaptureInboxMetadata>>(|| Ok(()), || panic!("synthetic scanner failure"));
        assert!(matches!(result, Err(CaptureInboxMetadataRepositoryError::StorageUnavailable)));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn capture_shared_barrier_rechecks_metadata_before_index_rename() {
        for mode in ["corrupt", "drift", "oversized", "missing"] {
            let (_fixture, store, workspace, metadata) = metadata_publication_fixture();
            let path = store.metadata_path(&workspace, metadata.facts().document_id());
            let encoded = LocalCaptureNoteStore::encode_small(&MetadataFile::from_domain(&metadata)).unwrap_or_else(|_| panic!("fixture encode"));
            let pending = store.prepare_metadata_publication(path.clone(), encoded.clone()).unwrap_or_else(|_| panic!("fixture prepare"));
            fs::remove_file(store.inbox_index_path(&workspace)).unwrap();
            let index = LocalCaptureNoteStore::inbox_index_from_metadata(&[metadata]);
            let result = store.write_index_finishing_metadata(&workspace, &index, pending, || {
                match mode {
                    "corrupt" => fs::write(&path, b"{broken").unwrap(),
                    "oversized" => fs::write(&path, vec![b' '; MAX_SMALL_RECORD_BYTES as usize + 1]).unwrap(),
                    "missing" => fs::remove_file(&path).unwrap(),
                    "drift" => {
                        let mut changed: serde_json::Value = serde_json::from_str(&encoded).unwrap();
                        changed["status"] = serde_json::json!("processed");
                        changed["revision"] = serde_json::json!(2);
                        fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
                    }
                    _ => unreachable!(),
                }
            });
            assert_eq!(result, Err(if mode == "missing" {
                CaptureInboxMetadataRepositoryError::StorageUnavailable
            } else { CaptureInboxMetadataRepositoryError::CorruptedRecord }));
            assert!(!store.inbox_index_path(&workspace).exists(), "failed barrier must not rename or publish the index");
            assert_eq!(store.index_publications.load(Ordering::Relaxed), 1);
            if mode == "missing" { assert!(!path.exists()); }
            else { assert_ne!(fs::read(path).unwrap(), encoded.as_bytes(), "no metadata rollback after readback failure"); }
        }
    }

    #[test]
    fn capture_index_publication_readback_rejects_corrupt_drift_extra_and_missing_without_rollback() {
        for mode in ["corrupt", "drift", "extra", "missing"] {
            let (_fixture, store, workspace, _metadata) = metadata_publication_fixture();
            let path = store.inbox_index_path(&workspace);
            let encoded = fs::read_to_string(&path).unwrap();
            let result = store.finish_index_publication(&path, &encoded, || {
                match mode {
                    "corrupt" => fs::write(&path, b"{broken").unwrap(),
                    "extra" => fs::write(&path, format!("{encoded} ")).unwrap(),
                    "missing" => fs::remove_file(&path).unwrap(),
                    "drift" => {
                        let mut changed: serde_json::Value = serde_json::from_str(&encoded).unwrap();
                        changed["entries"][0]["captured_at"] = serde_json::json!(43);
                        fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
                    }
                    _ => unreachable!(),
                }
            });
            if mode == "missing" { assert!(matches!(result, Err(LocalReadError::StorageUnavailable))); }
            else { assert!(matches!(result, Err(LocalReadError::Corrupted))); }
            if mode == "missing" { assert!(!path.exists()); }
            else { assert_ne!(fs::read(path).unwrap(), encoded.as_bytes(), "never roll back an already published/changed index"); }
        }
    }

    #[cfg(unix)]
    #[test]
    fn capture_index_publication_readback_redirect_preserves_foreign_bytes() {
        use std::os::unix::fs::symlink;
        let (fixture, store, workspace, _metadata) = metadata_publication_fixture();
        let path = store.inbox_index_path(&workspace);
        let encoded = fs::read_to_string(&path).unwrap();
        let foreign = fixture.0.join("foreign-index-sentinel");
        fs::write(&foreign, b"foreign bytes").unwrap();
        let result = store.finish_index_publication(&path, &encoded, || {
            fs::remove_file(&path).unwrap();
            symlink(&foreign, &path).unwrap();
        });
        assert!(matches!(result, Err(LocalReadError::Corrupted)));
        assert!(fs::symlink_metadata(path).unwrap().file_type().is_symlink());
        assert_eq!(fs::read(foreign).unwrap(), b"foreign bytes");
    }

    fn metadata_publication_fixture() -> (Fixture, LocalCaptureNoteStore, WorkspaceId, CaptureInboxMetadata) {
        let fixture = Fixture(std::env::temp_dir().join(format!("cabinet-metadata-readback-{}", uuid::Uuid::new_v4())));
        let mut store = LocalCaptureNoteStore::new(fixture.0.clone());
        let workspace = WorkspaceId::new("workspace").unwrap();
        let metadata = CaptureInboxMetadata::pending(CaptureFacts::new(
            DocumentOperationId::new("operation").unwrap(), DocumentId::new("document").unwrap(),
            CaptureTimestamp::new(42).unwrap(), CaptureOrigin::StatusBar,
        ));
        store.create_pending(&workspace, metadata.clone()).unwrap();
        (fixture, store, workspace, metadata)
    }

    fn assert_metadata_publication_readback_failure(mode: &str) {
        let (_fixture, store, workspace, metadata) = metadata_publication_fixture();
        let path = store.metadata_path(&workspace, metadata.facts().document_id());
        let encoded = serde_json::to_string(&MetadataFile::from_domain(&metadata)).unwrap();
        let processed = metadata.complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
        let result = store.write_control_after_publish(path.clone(), encoded.clone(), || {
            match mode {
                "corrupt" => fs::write(&path, b"{broken").unwrap(),
                "drift" => fs::write(&path, serde_json::to_string(&MetadataFile::from_domain(&processed)).unwrap()).unwrap(),
                "oversized" => fs::write(&path, vec![b' '; MAX_SMALL_RECORD_BYTES as usize + 1]).unwrap(),
                "missing" => fs::remove_file(&path).unwrap(),
                _ => panic!("invalid fixture mode"),
            }
        });
        if mode == "missing" {
            assert!(matches!(result, Err(LocalReadError::StorageUnavailable)));
            assert!(!path.exists());
        } else {
            assert!(matches!(result, Err(LocalReadError::Corrupted)));
            assert_ne!(fs::read_to_string(path).unwrap(), encoded, "no rollback of published metadata");
        }
    }

    #[test]
    fn capture_metadata_publication_readback_corrupt_is_not_success() { assert_metadata_publication_readback_failure("corrupt"); }
    #[test]
    fn capture_metadata_publication_readback_valid_drift_is_not_success() { assert_metadata_publication_readback_failure("drift"); }
    #[test]
    fn capture_metadata_publication_readback_oversized_is_not_success() { assert_metadata_publication_readback_failure("oversized"); }
    #[test]
    fn capture_metadata_publication_readback_missing_is_not_success() { assert_metadata_publication_readback_failure("missing"); }

    fn assert_metadata_replay_readback_failure(mode: &str) {
        let (fixture, store, workspace, metadata) = metadata_publication_fixture();
        let path = store.metadata_path(&workspace, metadata.facts().document_id());
        let index_path = store.inbox_index_path(&workspace);
        let index_bytes = fs::read(&index_path).unwrap();
        let processed = metadata.complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
        let foreign = fixture.0.join("foreign-sentinel");
        fs::write(&foreign, b"foreign bytes").unwrap();
        let result = store.secure_existing_metadata_after_barrier(&workspace, metadata.facts().document_id(), &metadata, || {
            match mode {
                "corrupt" => fs::write(&path, b"{broken").unwrap(),
                "drift" => fs::write(&path, serde_json::to_string(&MetadataFile::from_domain(&processed)).unwrap()).unwrap(),
                "missing" => fs::remove_file(&path).unwrap(),
                #[cfg(unix)]
                "redirect" => { fs::remove_file(&path).unwrap(); std::os::unix::fs::symlink(&foreign, &path).unwrap(); }
                _ => panic!("invalid fixture mode"),
            }
        });
        let expected = if mode == "missing" { CaptureInboxMetadataRepositoryError::StorageUnavailable }
            else { CaptureInboxMetadataRepositoryError::CorruptedRecord };
        assert_eq!(result, Err(expected));
        assert_eq!(fs::read(index_path).unwrap(), index_bytes, "readback failure precedes index effects");
        assert_eq!(fs::read(foreign).unwrap(), b"foreign bytes");
        if mode == "drift" { assert_eq!(store.read_metadata(&workspace, metadata.facts().document_id()), Ok(Some(processed))); }
        if mode == "missing" { assert!(!path.exists()); }
        if mode == "redirect" { assert!(fs::symlink_metadata(path).unwrap().file_type().is_symlink()); }
    }

    #[test]
    fn capture_metadata_replay_readback_corrupt_is_not_success() { assert_metadata_replay_readback_failure("corrupt"); }
    #[test]
    fn capture_metadata_replay_readback_valid_drift_is_not_success() { assert_metadata_replay_readback_failure("drift"); }
    #[test]
    fn capture_metadata_replay_readback_missing_is_not_success() { assert_metadata_replay_readback_failure("missing"); }
    #[cfg(unix)]
    #[test]
    fn capture_metadata_replay_readback_redirect_does_not_touch_foreign_bytes() { assert_metadata_replay_readback_failure("redirect"); }

    #[test]
    fn capture_metadata_replay_preserves_legacy_bytes_and_processed_revision() {
        let (_fixture, mut store, workspace, metadata) = metadata_publication_fixture();
        let processed = metadata.complete(CaptureMetadataRevision::initial()).unwrap().metadata().clone();
        let path = store.metadata_path(&workspace, metadata.facts().document_id());
        let legacy = format!("  {}\n", serde_json::to_string(&MetadataFile::from_domain(&processed)).unwrap());
        fs::write(&path, &legacy).unwrap();
        assert_eq!(store.create_pending(&workspace, metadata), Ok(CaptureInboxMetadataCreate::Existing(processed)));
        assert_eq!(fs::read_to_string(path).unwrap(), legacy);
    }
}
