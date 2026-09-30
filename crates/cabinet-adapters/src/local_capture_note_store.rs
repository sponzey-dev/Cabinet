use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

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

#[derive(Debug, Clone)]
pub struct LocalCaptureNoteStore {
    root: PathBuf,
}

impl LocalCaptureNoteStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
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
            )?;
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
        )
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
            .read::<InboxIndexFile>(self.inbox_index_path(workspace))
            .map_err(map_query_read_error)?;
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
            .map_err(|_| CaptureInboxMetadataRepositoryError::StorageUnavailable)
    }

    fn invalidate_inbox_index(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<(), CaptureInboxMetadataRepositoryError> {
        match fs::remove_file(self.inbox_index_path(workspace)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(_) => Err(CaptureInboxMetadataRepositoryError::StorageUnavailable),
        }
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

    fn scan_inbox_metadata(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<Vec<CaptureInboxMetadata>, CaptureInboxQueryError> {
        let directory = self.inbox_directory(workspace);
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(CaptureInboxQueryError::StorageUnavailable),
        };
        let mut records = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|_| CaptureInboxQueryError::StorageUnavailable)?;
            if !entry
                .file_type()
                .map_err(|_| CaptureInboxQueryError::StorageUnavailable)?
                .is_file()
            {
                return Err(CaptureInboxQueryError::CorruptedRecord);
            }
            let path = entry.path();
            let Some(file) = self
                .read::<MetadataFile>(path.clone())
                .map_err(map_query_read_error)?
            else {
                return Err(CaptureInboxQueryError::CorruptedRecord);
            };
            let document = DocumentId::new(&file.facts.document_id)
                .map_err(|_| CaptureInboxQueryError::CorruptedRecord)?;
            if path.file_name().and_then(|name| name.to_str())
                != Some(&format!("{}.json", encode(document.as_str())))
            {
                return Err(CaptureInboxQueryError::CorruptedRecord);
            }
            records.push(
                file.into_domain(&document)
                    .map_err(|_| CaptureInboxQueryError::CorruptedRecord)?,
            );
        }
        Ok(records)
    }

    fn load_or_rebuild_inbox_index(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<InboxIndexFile, CaptureInboxQueryError> {
        if let Some(index) = self.read_inbox_index(workspace)? {
            return Ok(index);
        }
        let index = Self::inbox_index_from_metadata(&self.scan_inbox_metadata(workspace)?);
        self.write(self.inbox_index_path(workspace), &index)
            .map_err(|_| CaptureInboxQueryError::StorageUnavailable)?;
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
        let mut index = self
            .load_or_rebuild_inbox_index(workspace)
            .map_err(Self::map_index_to_metadata_error)?;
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
        self.write_inbox_index(workspace, &index)
    }

    fn remove_from_inbox_index(
        &self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<(), CaptureInboxMetadataDeletionError> {
        let mut index = self
            .load_or_rebuild_inbox_index(workspace)
            .map_err(|_| CaptureInboxMetadataDeletionError::CorruptedRecord)?;
        index
            .entries
            .retain(|entry| entry.document_id != document.as_str());
        self.write(self.inbox_index_path(workspace), &index)
            .map_err(|_| CaptureInboxMetadataDeletionError::StorageUnavailable)
    }

    fn read<T: DeserializeOwned>(&self, path: PathBuf) -> Result<Option<T>, LocalReadError> {
        match fs::read_to_string(path) {
            Ok(content) => serde_json::from_str(&content)
                .map(Some)
                .map_err(|_| LocalReadError::Corrupted),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(LocalReadError::StorageUnavailable),
        }
    }
    fn write<T: Serialize>(&self, path: PathBuf, value: &T) -> Result<(), ()> {
        let encoded = serde_json::to_string(value).map_err(|_| ())?;
        write_text_atomically(&path, encoded)
            .map(|_| ())
            .map_err(|_| ())
    }

    fn read_journal(
        &self,
        operation: &DocumentOperationId,
    ) -> Result<Option<CaptureNoteJournalRecord>, CaptureNoteJournalError> {
        self.read::<JournalFile>(self.journal_path(operation))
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
        self.read::<StateFile>(self.state_path(workspace, operation))
            .map_err(map_state_read_error)?
            .map(|file| file.into_domain(workspace, operation))
            .transpose()
    }
    fn read_metadata(
        &self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<Option<CaptureInboxMetadata>, CaptureInboxMetadataRepositoryError> {
        self.read::<MetadataFile>(self.metadata_path(workspace, document))
            .map_err(map_metadata_read_error)?
            .map(|file| file.into_domain(document))
            .transpose()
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
        self.write(self.draft_path(workspace), &DraftFile::from_domain(&draft))
            .map_err(|_| CaptureNoteDraftError::StorageUnavailable)
    }

    fn load_draft(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<Option<CaptureNoteDraft>, CaptureNoteDraftError> {
        self.read::<DraftFile>(self.draft_path(workspace))
            .map_err(map_draft_read_error)?
            .map(|file| file.into_domain())
            .transpose()
    }

    fn discard_draft(&mut self, workspace: &WorkspaceId) -> Result<(), CaptureNoteDraftError> {
        match fs::remove_file(self.draft_path(workspace)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(_) => Err(CaptureNoteDraftError::StorageUnavailable),
        }
    }
}

impl CaptureNoteJournalPort for LocalCaptureNoteStore {
    fn claim(
        &mut self,
        record: CaptureNoteJournalRecord,
    ) -> Result<CaptureNoteJournalClaim, CaptureNoteJournalError> {
        let operation = record.facts().operation_id();
        if let Some(existing) = self.read_journal(operation)? {
            return Ok(CaptureNoteJournalClaim::Existing(existing));
        }
        self.write(
            self.journal_path(operation),
            &JournalFile::from_domain(&record),
        )
        .map_err(|_| CaptureNoteJournalError::StorageUnavailable)?;
        Ok(CaptureNoteJournalClaim::Claimed)
    }
}

impl CaptureNoteOperationStatePort for LocalCaptureNoteStore {
    fn create(
        &mut self,
        record: CaptureNoteOperationStateRecord,
    ) -> Result<CaptureNoteOperationStateUpsert, CaptureNoteOperationStateRepositoryError> {
        if let Some(existing) =
            self.read_state(record.workspace_id(), record.facts().operation_id())?
        {
            return Ok(CaptureNoteOperationStateUpsert::Existing(existing));
        }
        self.write(
            self.state_path(record.workspace_id(), record.facts().operation_id()),
            &StateFile::from_domain(&record),
        )
        .map_err(|_| CaptureNoteOperationStateRepositoryError::StorageUnavailable)?;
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
        self.write(
            self.state_path(workspace, operation),
            &StateFile::from_domain(&replacement),
        )
        .map_err(|_| CaptureNoteOperationStateRepositoryError::StorageUnavailable)?;
        Ok(CaptureNoteOperationStateCompareAndReplace::Applied)
    }
}

impl CaptureInboxMetadataRepositoryPort for LocalCaptureNoteStore {
    fn create_pending(
        &mut self,
        workspace: &WorkspaceId,
        metadata: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryError> {
        if let Some(existing) = self.read_metadata(workspace, metadata.facts().document_id())? {
            self.upsert_inbox_index(workspace, &existing)?;
            return Ok(CaptureInboxMetadataCreate::Existing(existing));
        }
        self.invalidate_inbox_index(workspace)?;
        self.write(
            self.metadata_path(workspace, metadata.facts().document_id()),
            &MetadataFile::from_domain(&metadata),
        )
        .map_err(|_| CaptureInboxMetadataRepositoryError::StorageUnavailable)?;
        self.upsert_inbox_index(workspace, &metadata)?;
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
        self.invalidate_inbox_index(workspace)?;
        self.write(
            self.metadata_path(workspace, document),
            &MetadataFile::from_domain(&replacement),
        )
        .map_err(|_| CaptureInboxMetadataRepositoryError::StorageUnavailable)?;
        self.upsert_inbox_index(workspace, &replacement)?;
        Ok(CaptureInboxMetadataCompareAndReplace::Applied)
    }
}

impl CaptureInboxMetadataDeletionPort for LocalCaptureNoteStore {
    fn delete_capture_inbox_metadata(
        &mut self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<CaptureInboxMetadataDelete, CaptureInboxMetadataDeletionError> {
        match self.read_metadata(workspace, document) {
            Ok(None) => Ok(CaptureInboxMetadataDelete::Missing),
            Ok(Some(_)) => {
                self.invalidate_inbox_index(workspace)
                    .map_err(|error| match error {
                        CaptureInboxMetadataRepositoryError::StorageUnavailable => {
                            CaptureInboxMetadataDeletionError::StorageUnavailable
                        }
                        CaptureInboxMetadataRepositoryError::CorruptedRecord => {
                            CaptureInboxMetadataDeletionError::CorruptedRecord
                        }
                    })?;
                fs::remove_file(self.metadata_path(workspace, document))
                    .map_err(|_| CaptureInboxMetadataDeletionError::StorageUnavailable)?;
                self.remove_from_inbox_index(workspace, document)?;
                Ok(CaptureInboxMetadataDelete::Deleted)
            }
            Err(CaptureInboxMetadataRepositoryError::StorageUnavailable) => {
                Err(CaptureInboxMetadataDeletionError::StorageUnavailable)
            }
            Err(CaptureInboxMetadataRepositoryError::CorruptedRecord) => {
                Err(CaptureInboxMetadataDeletionError::CorruptedRecord)
            }
        }
    }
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
    fn from_domain(value: &CaptureNoteDraft) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            facts: FactsFile::from_domain(value.facts()),
            body: value.body().as_str().to_string(),
        }
    }
    fn into_domain(self) -> Result<CaptureNoteDraft, CaptureNoteDraftError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(CaptureNoteDraftError::CorruptedRecord);
        }
        let facts = self
            .facts
            .into_domain()
            .map_err(|_| CaptureNoteDraftError::CorruptedRecord)?;
        let body = DocumentBody::new(
            &self.body,
            DocumentBodyPolicy::new(65_536).expect("constant body policy"),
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

fn map_query_read_error(error: LocalReadError) -> CaptureInboxQueryError {
    match error {
        LocalReadError::Corrupted => CaptureInboxQueryError::CorruptedRecord,
        LocalReadError::StorageUnavailable => CaptureInboxQueryError::StorageUnavailable,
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
