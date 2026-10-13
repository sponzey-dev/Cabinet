//! Canonical metadata persistence, not reference eligibility or original-byte deletion.
//! Production writers retain their common workspace lease through target admission,
//! catalog effects and handoff. Redirected paths and mismatched record identities fail closed.
//! Schema 4 binds import metadata to operation and a live epoch outside backup payloads.
//! Shared put never transfers ownership; lifecycle rewrites and workspace restore invalidate
//! cleanup authority. Schema 1/2/3 stay readable but cannot certify live cleanup ownership.
//! Maintenance snapshots are separately bounded and complete, never UI page prefixes.
use std::fs;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use crate::local_atomic_file::write_text_atomically;
use cabinet_domain::asset::{
    AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetLifecycleState,
    AssetMediaType, AssetMetadata, AssetPreviewCapability,
};
use cabinet_domain::asset_import_operation::AssetImportOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_metadata_catalog::{
    AssetMetadataArchiveOutcome, AssetMetadataCatalog, AssetMetadataCatalogError,
    AssetMetadataPage, AssetMetadataPutOutcome, AssetMetadataRemoveOutcome,
};

const SCHEMA: &str = "schema\t2";
const LEGACY_SCHEMA: &str = "schema\t1";

fn map_ownership_error(error: crate::local_asset_import_ownership::OwnershipError) -> AssetMetadataCatalogError {
    match error {
        crate::local_asset_import_ownership::OwnershipError::Corrupted => AssetMetadataCatalogError::CorruptedRecord,
        crate::local_asset_import_ownership::OwnershipError::Unavailable => AssetMetadataCatalogError::StorageUnavailable,
    }
}

/// Complete maintenance snapshots never return partial pages or treat quota as absence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetMetadataSnapshotError {
    InvalidLimit,
    LimitExceeded,
    StorageUnavailable,
    CorruptedRecord,
}
#[derive(Debug, Clone)]
pub struct DurableAssetMetadataCatalog {
    root: PathBuf,
}
impl DurableAssetMetadataCatalog {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Read-only metadata workspace discovery; callers retain whole-store authority.
    /// Canonical hex namespaces, redirects and limit+1 must fail closed.
    pub fn list_workspaces_complete(
        &self,
        limit: usize,
    ) -> Result<Vec<WorkspaceId>, AssetMetadataSnapshotError> {
        use AssetMetadataSnapshotError as Error;
        if limit == 0 {
            return Err(Error::InvalidLimit);
        }
        let parent = self.root.join("assets/metadata");
        self.validate_snapshot_directories(&parent)?;
        let entries = match fs::read_dir(&parent) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(Error::StorageUnavailable),
        };
        let mut workspaces = Vec::new();
        for entry in entries {
            if workspaces.len() == limit {
                return Err(Error::LimitExceeded);
            }
            let entry = entry.map_err(|_| Error::StorageUnavailable)?;
            let metadata =
                fs::symlink_metadata(entry.path()).map_err(|_| Error::StorageUnavailable)?;
            if !metadata.is_dir() || metadata.file_type().is_symlink() {
                return Err(Error::CorruptedRecord);
            }
            let encoded = entry
                .file_name()
                .into_string()
                .map_err(|_| Error::CorruptedRecord)?;
            let decoded = unhex(&encoded).map_err(|_| Error::CorruptedRecord)?;
            let workspace = WorkspaceId::new(&decoded).map_err(|_| Error::CorruptedRecord)?;
            if hex(workspace.as_str()) != encoded {
                return Err(Error::CorruptedRecord);
            }
            workspaces.push(workspace);
        }
        workspaces.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        Ok(workspaces)
    }

    /// Complete sorted current metadata, including archived records. Never UI paging.
    /// Callers retain mutation exclusion through subsequent enqueue/readback.
    pub fn list_records_complete(
        &self,
        workspace: &WorkspaceId,
        limit: usize,
    ) -> Result<Vec<AssetCatalogRecord>, AssetMetadataSnapshotError> {
        use AssetMetadataSnapshotError as Error;
        if limit == 0 {
            return Err(Error::InvalidLimit);
        }
        let parent = self.workspace_root(workspace);
        self.validate_snapshot_directories(&parent)?;
        let entries = match fs::read_dir(&parent) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(Error::StorageUnavailable),
        };
        let mut records = Vec::new();
        for entry in entries {
            if records.len() == limit {
                return Err(Error::LimitExceeded);
            }
            let path = entry.map_err(|_| Error::StorageUnavailable)?.path();
            let metadata = fs::symlink_metadata(&path).map_err(|_| Error::StorageUnavailable)?;
            if !metadata.is_file()
                || metadata.file_type().is_symlink()
                || metadata.len() > 65_536
                || path.extension().and_then(|value| value.to_str()) != Some("asset")
            {
                return Err(Error::CorruptedRecord);
            }
            let mut bytes = Vec::new();
            fs::File::open(&path)
                .map_err(|_| Error::StorageUnavailable)?
                .take(65_537)
                .read_to_end(&mut bytes)
                .map_err(|_| Error::StorageUnavailable)?;
            if bytes.len() > 65_536 {
                return Err(Error::CorruptedRecord);
            }
            let text = String::from_utf8(bytes).map_err(|_| Error::CorruptedRecord)?;
            let record = decode(&text).map_err(|_| Error::CorruptedRecord)?;
            if path.file_stem().and_then(|value| value.to_str())
                != Some(record.metadata().id().as_str())
            {
                return Err(Error::CorruptedRecord);
            }
            records.push(record);
        }
        records.sort_by(|left, right| {
            left.metadata()
                .id()
                .as_str()
                .cmp(right.metadata().id().as_str())
        });
        Ok(records)
    }

    fn validate_snapshot_directories(&self, path: &Path) -> Result<(), AssetMetadataSnapshotError> {
        use AssetMetadataSnapshotError as Error;
        if self.root.as_os_str().is_empty() {
            return Err(Error::StorageUnavailable);
        }
        crate::local_reference_snapshot_io::validate_directories(&self.root, path)
            .map_err(|error| match error {
                cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable => Error::StorageUnavailable,
                _ => Error::CorruptedRecord,
            })
    }

    /// Read-only pre-publication proof for callers retaining the workspace lease.
    /// Missing owned directories/records are allowed, aliases and non-files are not.
    /// Does not authorize references, acquire a claim, or certify metadata absence.
    pub fn validate_target_namespace(
        &self,
        workspace: &WorkspaceId,
        id: &AssetId,
    ) -> Result<(), AssetMetadataCatalogError> {
        self.validate_workspace_namespace(workspace)?;
        match fs::symlink_metadata(self.path(workspace, id)) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(()),
            Ok(_) => Err(AssetMetadataCatalogError::CorruptedRecord),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(_) => Err(AssetMetadataCatalogError::StorageUnavailable),
        }
    }

    fn validate_workspace_namespace(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<(), AssetMetadataCatalogError> {
        if self.root.as_os_str().is_empty() {
            return Err(AssetMetadataCatalogError::CorruptedRecord);
        }
        crate::local_reference_snapshot_io::validate_directories(&self.root, &self.workspace_root(workspace))
            .map_err(|error| match error {
                cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable => AssetMetadataCatalogError::StorageUnavailable,
                _ => AssetMetadataCatalogError::CorruptedRecord,
            })
    }
    fn workspace_root(&self, workspace: &WorkspaceId) -> PathBuf {
        self.root
            .join("assets/metadata")
            .join(hex(workspace.as_str()))
    }
    fn path(&self, workspace: &WorkspaceId, id: &AssetId) -> PathBuf {
        self.workspace_root(workspace)
            .join(format!("{}.asset", id.as_str()))
    }
    fn remove_with_completion(&mut self, workspace: &WorkspaceId, id: &AssetId,
        complete: impl FnOnce(&Self, &Path) -> Result<(), AssetMetadataCatalogError>)
        -> Result<AssetMetadataRemoveOutcome, AssetMetadataCatalogError>
    {
        let path = self.path(workspace, id);
        let outcome = if self.get(workspace, id)?.is_none() {
            AssetMetadataRemoveOutcome::NotPresent
        } else { match fs::remove_file(&path) {
            Ok(()) => AssetMetadataRemoveOutcome::Removed,
            Err(error) if error.kind() == ErrorKind::NotFound => AssetMetadataRemoveOutcome::NotPresent,
            Err(_) => return Err(AssetMetadataCatalogError::StorageUnavailable),
        }};
        complete(self, &path)?;
        if self.get(workspace, id)?.is_some() { return Err(AssetMetadataCatalogError::Conflict); }
        Ok(outcome)
    }
}
impl AssetMetadataCatalog for DurableAssetMetadataCatalog {
    fn put_import_owned(
        &mut self,
        workspace: &WorkspaceId,
        record: AssetCatalogRecord,
        operation: &AssetImportOperationId,
    ) -> Result<AssetMetadataPutOutcome, AssetMetadataCatalogError> {
        if record.version() != 1 || record.lifecycle() != AssetLifecycleState::Registered {
            return Err(AssetMetadataCatalogError::Conflict);
        }
        if self.get(workspace, record.metadata().id())?.is_some() {
            // Exact shared content is idempotent, but never transfers ownership.
            return self.put(workspace, record);
        }
        let epoch = crate::local_asset_import_ownership::ensure_epoch(&self.root, workspace)
            .map_err(map_ownership_error)?;
        let text = encode(&record);
        let payload = text.lines().skip(2).collect::<Vec<_>>().join("\n");
        let payload = format!("{payload}\nimport_owner\t{}\nimport_epoch\t{epoch}\n", hex(operation.as_str()));
        let owned = format!(
            "schema\t4\nchecksum\t{:016x}\n{payload}",
            checksum(payload.as_bytes())
        );
        let path = self.path(workspace, record.metadata().id());
        write_text_atomically(&path, &owned)
            .map_err(|_| AssetMetadataCatalogError::StorageUnavailable)?;
        let mut directory = path.parent().ok_or(AssetMetadataCatalogError::CorruptedRecord)?;
        for depth in 0..4 {
            fs::File::open(directory).and_then(|file| file.sync_all())
                .map_err(|_| AssetMetadataCatalogError::StorageUnavailable)?;
            if depth < 3 { directory = directory.parent().ok_or(AssetMetadataCatalogError::CorruptedRecord)?; }
        }
        if fs::read_to_string(&path).map_err(|_| AssetMetadataCatalogError::StorageUnavailable)? != owned {
            return Err(AssetMetadataCatalogError::CorruptedRecord);
        }
        Ok(AssetMetadataPutOutcome::Created)
    }

    fn remove_import_owned(
        &mut self,
        workspace: &WorkspaceId,
        asset: &AssetId,
        operation: &AssetImportOperationId,
    ) -> Result<AssetMetadataRemoveOutcome, AssetMetadataCatalogError> {
        if self.get(workspace, asset)?.is_none() {
            return Ok(AssetMetadataRemoveOutcome::NotPresent);
        }
        // get validated namespace, checksum and identity. The retained outer lease
        // prevents another participating writer changing ownership before removal.
        let text = fs::read_to_string(self.path(workspace, asset))
            .map_err(|_| AssetMetadataCatalogError::StorageUnavailable)?;
        let owner = text
            .lines()
            .find_map(|line| line.strip_prefix("import_owner\t"));
        let epoch = text.lines().find_map(|line| line.strip_prefix("import_epoch\t"));
        if text.lines().next() != Some("schema\t4")
            || owner != Some(hex(operation.as_str()).as_str())
        {
            return Err(AssetMetadataCatalogError::Conflict);
        }
        let live = crate::local_asset_import_ownership::read_epoch(&self.root, workspace)
            .map_err(map_ownership_error)?;
        if live.as_deref() != epoch || live.is_none() {
            return Err(AssetMetadataCatalogError::Conflict);
        }
        self.remove(workspace, asset)
    }
    fn put(
        &mut self,
        workspace: &WorkspaceId,
        record: AssetCatalogRecord,
    ) -> Result<AssetMetadataPutOutcome, AssetMetadataCatalogError> {
        self.validate_target_namespace(workspace, record.metadata().id())?;
        let path = self.path(workspace, record.metadata().id());
        if path.exists() {
            let current = read(&path)?;
            if current != record {
                return Err(AssetMetadataCatalogError::Conflict);
            }
            return Ok(AssetMetadataPutOutcome::AlreadyPresent);
        }
        write_text_atomically(&path, encode(&record))
            .map_err(|_| AssetMetadataCatalogError::StorageUnavailable)?;
        Ok(AssetMetadataPutOutcome::Created)
    }
    fn get(
        &self,
        workspace: &WorkspaceId,
        id: &AssetId,
    ) -> Result<Option<AssetCatalogRecord>, AssetMetadataCatalogError> {
        self.validate_target_namespace(workspace, id)?;
        let path = self.path(workspace, id);
        match fs::symlink_metadata(&path) {
            Ok(_) => read(&path).map(Some),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(AssetMetadataCatalogError::StorageUnavailable),
        }
    }
    fn remove(
        &mut self,
        workspace: &WorkspaceId,
        id: &AssetId,
    ) -> Result<AssetMetadataRemoveOutcome, AssetMetadataCatalogError> {
        // A corrupt present record is not a known target eligible for cleanup.
        self.remove_with_completion(workspace, id, |catalog, path| {
            crate::local_asset_original_deletion_store::sync_owned_deletion_directories(
                &catalog.root, path.parent().ok_or(AssetMetadataCatalogError::CorruptedRecord)?,
            ).map_err(|_| AssetMetadataCatalogError::StorageUnavailable)
        })
    }
    fn archive(
        &mut self,
        workspace: &WorkspaceId,
        id: &AssetId,
    ) -> Result<AssetMetadataArchiveOutcome, AssetMetadataCatalogError> {
        let Some(record) = self.get(workspace, id)? else {
            return Ok(AssetMetadataArchiveOutcome::NotPresent);
        };
        if record.lifecycle() == AssetLifecycleState::Archived {
            return Ok(AssetMetadataArchiveOutcome::AlreadyArchived);
        }
        let archived = record
            .with_lifecycle(AssetLifecycleState::Archived)
            .map_err(|_| AssetMetadataCatalogError::Conflict)?;
        write_text_atomically(&self.path(workspace, id), encode(&archived))
            .map_err(|_| AssetMetadataCatalogError::StorageUnavailable)?;
        Ok(AssetMetadataArchiveOutcome::Archived)
    }
    fn list(
        &self,
        workspace: &WorkspaceId,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<AssetMetadataPage, AssetMetadataCatalogError> {
        if limit == 0 || limit > 500 {
            return Err(AssetMetadataCatalogError::InvalidLimit);
        }
        let cursor = cursor
            .map(|value| {
                AssetId::from_sha256_hex(value)
                    .map_err(|_| AssetMetadataCatalogError::InvalidCursor)
            })
            .transpose()?;
        self.validate_workspace_namespace(workspace)?;
        let entries = match fs::read_dir(self.workspace_root(workspace)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(AssetMetadataPage::new(Vec::new(), None));
            }
            Err(_) => return Err(AssetMetadataCatalogError::StorageUnavailable),
        };
        let mut paths = entries
            .map(|entry| {
                entry
                    .map(|value| value.path())
                    .map_err(|_| AssetMetadataCatalogError::StorageUnavailable)
            })
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let mut records = Vec::new();
        for path in paths {
            if path.extension().and_then(|value| value.to_str()) != Some("asset") {
                continue;
            }
            let record = read(&path)?;
            if cursor
                .as_ref()
                .is_some_and(|cursor| record.metadata().id().as_str() <= cursor.as_str())
            {
                continue;
            }
            records.push(record);
            if records.len() > limit {
                break;
            }
        }
        let has_more = records.len() > limit;
        records.truncate(limit);
        let next = has_more.then(|| {
            records
                .last()
                .expect("nonempty page")
                .metadata()
                .id()
                .as_str()
                .to_string()
        });
        Ok(AssetMetadataPage::new(records, next))
    }
}

fn read(path: &Path) -> Result<AssetCatalogRecord, AssetMetadataCatalogError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => (),
        Ok(_) => return Err(AssetMetadataCatalogError::CorruptedRecord),
        Err(_) => return Err(AssetMetadataCatalogError::StorageUnavailable),
    }
    let record = fs::read_to_string(path)
        .map_err(|_| AssetMetadataCatalogError::StorageUnavailable)
        .and_then(|text| decode(&text))?;
    if path.file_stem().and_then(|value| value.to_str()) != Some(record.metadata().id().as_str()) {
        return Err(AssetMetadataCatalogError::CorruptedRecord);
    }
    Ok(record)
}
fn encode(record: &AssetCatalogRecord) -> String {
    let m = record.metadata();
    let payload = format!(
        "id\t{}\nname\t{}\nmedia\t{}\nsize\t{}\nversion\t{}\npreview\t{}\nextraction\t{}\nlifecycle\t{}\n",
        m.id().as_str(),
        hex(m.file_name().as_str()),
        hex(m.media_type().as_str()),
        m.byte_size(),
        record.version(),
        preview(record.preview()),
        extraction(record.extraction()),
        lifecycle(record.lifecycle())
    );
    format!(
        "{SCHEMA}\nchecksum\t{:016x}\n{payload}",
        checksum(payload.as_bytes())
    )
}
fn decode(text: &str) -> Result<AssetCatalogRecord, AssetMetadataCatalogError> {
    let mut lines = text.lines();
    let schema = match lines.next() {
        Some("schema\t4") => 4,
        Some("schema\t3") => 3,
        Some(SCHEMA) => 2,
        Some(LEGACY_SCHEMA) => 1,
        Some(line) if line.starts_with("schema\t") => {
            return Err(AssetMetadataCatalogError::UnsupportedSchema);
        }
        _ => return Err(AssetMetadataCatalogError::CorruptedRecord),
    };
    let expected = lines
        .next()
        .and_then(|line| line.strip_prefix("checksum\t"))
        .and_then(|value| u64::from_str_radix(value, 16).ok())
        .ok_or(AssetMetadataCatalogError::CorruptedRecord)?;
    let payload = format!("{}\n", lines.collect::<Vec<_>>().join("\n"));
    if checksum(payload.as_bytes()) != expected {
        return Err(AssetMetadataCatalogError::CorruptedRecord);
    }
    let fields = payload
        .lines()
        .map(|line| line.split_once('\t'))
        .collect::<Option<Vec<_>>>()
        .ok_or(AssetMetadataCatalogError::CorruptedRecord)?;
    let find = |key: &str| {
        fields
            .iter()
            .find_map(|(name, value)| (*name == key).then_some(*value))
            .ok_or(AssetMetadataCatalogError::CorruptedRecord)
    };
    if schema >= 3 {
        // Ownership is compensation-only adapter metadata, not a UI/domain field.
        AssetImportOperationId::new(&unhex(find("import_owner")?)?)
            .map_err(|_| AssetMetadataCatalogError::CorruptedRecord)?;
        if fields
            .iter()
            .filter(|(key, _)| *key == "import_owner")
            .count()
            != 1
        {
            return Err(AssetMetadataCatalogError::CorruptedRecord);
        }
    }
    if schema == 4 {
        let epoch = find("import_epoch")?;
        if !crate::local_asset_import_ownership::valid_epoch(epoch)
            || fields.iter().filter(|(key, _)| *key == "import_epoch").count() != 1 {
            return Err(AssetMetadataCatalogError::CorruptedRecord);
        }
    }
    let metadata = AssetMetadata::new(
        AssetId::from_sha256_hex(find("id")?)
            .map_err(|_| AssetMetadataCatalogError::CorruptedRecord)?,
        AssetFileName::new(&unhex(find("name")?)?)
            .map_err(|_| AssetMetadataCatalogError::CorruptedRecord)?,
        AssetMediaType::new(&unhex(find("media")?)?)
            .map_err(|_| AssetMetadataCatalogError::CorruptedRecord)?,
        find("size")?
            .parse()
            .map_err(|_| AssetMetadataCatalogError::CorruptedRecord)?,
    )
    .map_err(|_| AssetMetadataCatalogError::CorruptedRecord)?;
    let record = AssetCatalogRecord::new(
        metadata,
        find("version")?
            .parse()
            .map_err(|_| AssetMetadataCatalogError::CorruptedRecord)?,
        parse_preview(find("preview")?)?,
        parse_extraction(find("extraction")?)?,
    )
    .map_err(|_| AssetMetadataCatalogError::CorruptedRecord)?;
    let lifecycle = if schema == 1 {
        AssetLifecycleState::Registered
    } else {
        parse_lifecycle(find("lifecycle")?)?
    };
    if schema >= 3 && (lifecycle != AssetLifecycleState::Registered || record.version() != 1) {
        return Err(AssetMetadataCatalogError::CorruptedRecord);
    }
    record
        .with_lifecycle(lifecycle)
        .map_err(|_| AssetMetadataCatalogError::CorruptedRecord)
}
const fn preview(value: AssetPreviewCapability) -> &'static str {
    match value {
        AssetPreviewCapability::Image => "image",
        AssetPreviewCapability::Pdf => "pdf",
        AssetPreviewCapability::Text => "text",
        AssetPreviewCapability::Unsupported => "unsupported",
    }
}
fn parse_preview(value: &str) -> Result<AssetPreviewCapability, AssetMetadataCatalogError> {
    match value {
        "image" => Ok(AssetPreviewCapability::Image),
        "pdf" => Ok(AssetPreviewCapability::Pdf),
        "text" => Ok(AssetPreviewCapability::Text),
        "unsupported" => Ok(AssetPreviewCapability::Unsupported),
        _ => Err(AssetMetadataCatalogError::CorruptedRecord),
    }
}
const fn extraction(value: AssetExtractionStatus) -> &'static str {
    match value {
        AssetExtractionStatus::NotRequested => "not_requested",
        AssetExtractionStatus::Pending => "pending",
        AssetExtractionStatus::Ready => "ready",
        AssetExtractionStatus::Unsupported => "unsupported",
        AssetExtractionStatus::Failed => "failed",
    }
}
fn parse_extraction(value: &str) -> Result<AssetExtractionStatus, AssetMetadataCatalogError> {
    match value {
        "not_requested" => Ok(AssetExtractionStatus::NotRequested),
        "pending" => Ok(AssetExtractionStatus::Pending),
        "ready" => Ok(AssetExtractionStatus::Ready),
        "unsupported" => Ok(AssetExtractionStatus::Unsupported),
        "failed" => Ok(AssetExtractionStatus::Failed),
        _ => Err(AssetMetadataCatalogError::CorruptedRecord),
    }
}

const fn lifecycle(value: AssetLifecycleState) -> &'static str {
    match value {
        AssetLifecycleState::Registered => "registered",
        AssetLifecycleState::Linked => "linked",
        AssetLifecycleState::Unlinked => "unlinked",
        AssetLifecycleState::Archived => "archived",
        AssetLifecycleState::Restored => "restored",
        AssetLifecycleState::Missing => "missing",
    }
}

fn parse_lifecycle(value: &str) -> Result<AssetLifecycleState, AssetMetadataCatalogError> {
    match value {
        "registered" => Ok(AssetLifecycleState::Registered),
        "linked" => Ok(AssetLifecycleState::Linked),
        "unlinked" => Ok(AssetLifecycleState::Unlinked),
        "archived" => Ok(AssetLifecycleState::Archived),
        "restored" => Ok(AssetLifecycleState::Restored),
        "missing" => Ok(AssetLifecycleState::Missing),
        _ => Err(AssetMetadataCatalogError::CorruptedRecord),
    }
}
fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}
fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn unhex(value: &str) -> Result<String, AssetMetadataCatalogError> {
    if !value.len().is_multiple_of(2) {
        return Err(AssetMetadataCatalogError::CorruptedRecord);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let text = std::str::from_utf8(pair)
                .map_err(|_| AssetMetadataCatalogError::CorruptedRecord)?;
            u8::from_str_radix(text, 16).map_err(|_| AssetMetadataCatalogError::CorruptedRecord)
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|_| AssetMetadataCatalogError::CorruptedRecord)
}

#[cfg(test)]
mod original_deletion_completion_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    struct Root(PathBuf);
    impl Drop for Root { fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); } }
    fn fixture() -> (Root, WorkspaceId, AssetId, AssetCatalogRecord) {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = Root(std::env::temp_dir().join(format!("cabinet-metadata-barrier-{}-{nonce}", std::process::id())));
        fs::create_dir_all(&root.0).unwrap();
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
        let metadata = AssetMetadata::new(asset.clone(), AssetFileName::new("fixture.txt").unwrap(),
            AssetMediaType::new("text/plain").unwrap(), 5).unwrap();
        let record = AssetCatalogRecord::new(metadata, 1, AssetPreviewCapability::Text,
            AssetExtractionStatus::NotRequested).unwrap();
        DurableAssetMetadataCatalog::new(root.0.clone()).put(&workspace, record.clone()).unwrap();
        (root, workspace, asset, record)
    }
    #[test]
    fn metadata_completion_error_rejects_success_and_reopened_absence_retry_finishes() {
        let (root, workspace, asset, _) = fixture();
        let mut catalog = DurableAssetMetadataCatalog::new(root.0.clone());
        assert_eq!(catalog.remove_with_completion(&workspace, &asset,
            |_, _| Err(AssetMetadataCatalogError::StorageUnavailable)), Err(AssetMetadataCatalogError::StorageUnavailable));
        assert!(catalog.get(&workspace, &asset).unwrap().is_none());
        let mut reopened = DurableAssetMetadataCatalog::new(root.0.clone());
        assert_eq!(reopened.remove(&workspace, &asset).unwrap(), AssetMetadataRemoveOutcome::NotPresent);
        assert!(reopened.get(&workspace, &asset).unwrap().is_none());
    }
    #[test]
    fn replacement_during_metadata_completion_is_preserved_and_not_reported_absent() {
        let (root, workspace, asset, record) = fixture();
        let mut catalog = DurableAssetMetadataCatalog::new(root.0.clone());
        let replacement = AssetCatalogRecord::new(record.metadata().clone(), 2,
            record.preview(), record.extraction()).unwrap();
        assert_eq!(catalog.remove_with_completion(&workspace, &asset, |current, _| {
            DurableAssetMetadataCatalog::new(current.root.clone()).put(&workspace, replacement.clone()).unwrap();
            Ok(())
        }), Err(AssetMetadataCatalogError::Conflict));
        assert_eq!(catalog.get(&workspace, &asset).unwrap(), Some(replacement));
    }
}
