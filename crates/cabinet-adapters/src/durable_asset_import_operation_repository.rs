use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cabinet_domain::asset_import_operation::{
    AssetImportOperation, AssetImportOperationId, AssetImportState,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_import_operation_repository::{
    AssetImportOperationCreateOutcome, AssetImportOperationRepository,
    AssetImportOperationRepositoryError,
};

use crate::local_atomic_file::write_text_atomically;

const SCHEMA_HEADER: &str = "schema\t2";
// Same storage-envelope budget as the original-deletion operation journal.
// This limits repository records, not domain IDs, document bodies or asset bytes.
const MAX_RECORD_BYTES: u64 = 16 * 1024;

#[derive(Debug, Clone)]
pub struct DurableAssetImportOperationRepository {
    root: PathBuf,
}

impl DurableAssetImportOperationRepository {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
    fn records_root(&self) -> PathBuf {
        self.root.join("operations").join("asset-import")
    }
    fn record_path(&self, id: &AssetImportOperationId) -> PathBuf {
        self.records_root()
            .join(format!("{}.import", hex_encode(id.as_str())))
    }

    fn validate_directory(&self, path: &Path) -> Result<(), AssetImportOperationRepositoryError> {
        use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError;
        if self.root.as_os_str().is_empty() {
            return Err(AssetImportOperationRepositoryError::StorageUnavailable);
        }
        crate::local_reference_snapshot_io::validate_directories(&self.root, path)
            .map_err(|error| match error {
                CurrentAssetReferenceReaderError::StorageUnavailable =>
                    AssetImportOperationRepositoryError::StorageUnavailable,
                _ => AssetImportOperationRepositoryError::CorruptedRecord,
            })
    }

    fn validate_record(&self, path: &Path) -> Result<bool, AssetImportOperationRepositoryError> {
        let parent = path.parent().ok_or(AssetImportOperationRepositoryError::CorruptedRecord)?;
        self.validate_directory(parent)?;
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(true),
            Ok(_) => Err(AssetImportOperationRepositoryError::CorruptedRecord),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(_) => Err(AssetImportOperationRepositoryError::StorageUnavailable),
        }
    }

    fn read_operation(&self, path: &Path) -> Result<AssetImportOperation, ReadError> {
        if !self.validate_record(path).map_err(ReadError::Repository)? {
            return Err(ReadError::NotFound);
        }
        let operation = read_operation(path)?;
        if self.record_path(operation.operation_id()) != path {
            return Err(ReadError::Repository(AssetImportOperationRepositoryError::CorruptedRecord));
        }
        Ok(operation)
    }

    fn write_operation(&self, path: &Path, operation: &AssetImportOperation)
        -> Result<(), AssetImportOperationRepositoryError> {
        self.write_operation_after_publish(path, operation, || {})
    }

    // Private, argument-owned boundary seam for deterministic publication drift
    // tests. Normal writes pass a no-op; there is no global/runtime hook.
    fn write_operation_after_publish(&self, path: &Path, operation: &AssetImportOperation,
        after_publish: impl FnOnce()) -> Result<(), AssetImportOperationRepositoryError> {
        self.validate_record(path)?;
        write_operation(path, operation)?;
        after_publish();
        self.finish_publication(path, operation)
    }

    fn finish_publication(&self, path: &Path, expected: &AssetImportOperation)
        -> Result<(), AssetImportOperationRepositoryError> {
        let mut directory = path.parent()
            .ok_or(AssetImportOperationRepositoryError::CorruptedRecord)?;
        if !directory.starts_with(&self.root) {
            return Err(AssetImportOperationRepositoryError::CorruptedRecord);
        }
        // Persist asset-import, operations, then the owned root, including
        // newly created directory entries. Never walk above that authority.
        loop {
            self.validate_directory(directory)?;
            fs::File::open(directory).and_then(|file| file.sync_all())
                .map_err(|_| AssetImportOperationRepositoryError::StorageUnavailable)?;
            if directory == self.root {
                break;
            }
            directory = directory.parent()
                .ok_or(AssetImportOperationRepositoryError::CorruptedRecord)?;
        }
        match self.read_operation(path) {
            Ok(published) if published == *expected => Ok(()),
            Ok(_) => Err(AssetImportOperationRepositoryError::CorruptedRecord),
            Err(ReadError::NotFound) => Err(AssetImportOperationRepositoryError::StorageUnavailable),
            Err(ReadError::Repository(error)) => Err(error),
        }
    }
}

impl AssetImportOperationRepository for DurableAssetImportOperationRepository {
    fn create(
        &mut self,
        operation: AssetImportOperation,
    ) -> Result<AssetImportOperationCreateOutcome, AssetImportOperationRepositoryError> {
        let path = self.record_path(operation.operation_id());
        match self.read_operation(&path) {
            Ok(existing) => {
                // An earlier rename may have succeeded without acknowledging
                // its directory barrier. Re-establish it without rewriting or
                // replacing the existing record with the new caller's facts.
                self.finish_publication(&path, &existing)?;
                return Ok(AssetImportOperationCreateOutcome::AlreadyExists);
            }
            Err(ReadError::NotFound) => (),
            Err(ReadError::Repository(error)) => return Err(error),
        }
        self.write_operation(&path, &operation)?;
        Ok(AssetImportOperationCreateOutcome::Created)
    }

    fn get(
        &self,
        id: &AssetImportOperationId,
    ) -> Result<Option<AssetImportOperation>, AssetImportOperationRepositoryError> {
        match self.read_operation(&self.record_path(id)) {
            Ok(operation) => Ok(Some(operation)),
            Err(ReadError::NotFound) => Ok(None),
            Err(ReadError::Repository(error)) => Err(error),
        }
    }

    fn replace(
        &mut self,
        operation: AssetImportOperation,
        expected_state: AssetImportState,
    ) -> Result<(), AssetImportOperationRepositoryError> {
        let path = self.record_path(operation.operation_id());
        let current = match self.read_operation(&path) {
            Ok(operation) => operation,
            Err(ReadError::NotFound) => return Err(AssetImportOperationRepositoryError::NotFound),
            Err(ReadError::Repository(error)) => return Err(error),
        };
        if current.state() != expected_state {
            return Err(AssetImportOperationRepositoryError::Conflict);
        }
        self.write_operation(&path, &operation)
    }

    fn list_active(
        &self,
        workspace_id: &WorkspaceId,
        limit: usize,
    ) -> Result<Vec<AssetImportOperation>, AssetImportOperationRepositoryError> {
        if limit == 0 {
            return Err(AssetImportOperationRepositoryError::InvalidLimit);
        }
        self.validate_directory(&self.records_root())?;
        let entries = match fs::read_dir(self.records_root()) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(AssetImportOperationRepositoryError::StorageUnavailable),
        };
        let mut paths = entries
            .map(|entry| {
                entry
                    .map(|value| value.path())
                    .map_err(|_| AssetImportOperationRepositoryError::StorageUnavailable)
            })
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let mut result = Vec::new();
        for path in paths {
            if path.extension().and_then(|value| value.to_str()) != Some("import") {
                continue;
            }
            let operation = match self.read_operation(&path) {
                Ok(operation) => operation,
                Err(ReadError::NotFound) => continue,
                Err(ReadError::Repository(error)) => return Err(error),
            };
            if operation.workspace_id() == workspace_id && !operation.state().is_terminal() {
                result.push(operation);
                if result.len() == limit {
                    break;
                }
            }
        }
        Ok(result)
    }
}

fn write_operation(
    path: &Path,
    operation: &AssetImportOperation,
) -> Result<(), AssetImportOperationRepositoryError> {
    let identity_bytes = [
        operation.operation_id().as_str(),
        operation.workspace_id().as_str(),
        operation.document_id().as_str(),
    ].into_iter().try_fold(0usize, |total, value| total.checked_add(value.len()))
        .ok_or(AssetImportOperationRepositoryError::CorruptedRecord)?;
    // Hex encoding doubles identity bytes. Check before allocating the envelope.
    if identity_bytes > MAX_RECORD_BYTES as usize / 2 {
        return Err(AssetImportOperationRepositoryError::CorruptedRecord);
    }
    let content = encode(operation);
    if content.len() as u64 > MAX_RECORD_BYTES {
        return Err(AssetImportOperationRepositoryError::CorruptedRecord);
    }
    write_text_atomically(path, content)
        .map(|_| ())
        .map_err(|_| AssetImportOperationRepositoryError::StorageUnavailable)
}

enum ReadError {
    NotFound,
    Repository(AssetImportOperationRepositoryError),
}

fn read_operation(path: &Path) -> Result<AssetImportOperation, ReadError> {
    use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
    let text = crate::local_reference_snapshot_io::read_bounded_text(
        path, MAX_RECORD_BYTES, Error::ProjectionNotReady,
    ).map_err(|error| match error {
        // The helper only emits this supplied sentinel for a missing regular file.
        Error::ProjectionNotReady => ReadError::NotFound,
        Error::StorageUnavailable => ReadError::Repository(AssetImportOperationRepositoryError::StorageUnavailable),
        _ => ReadError::Repository(AssetImportOperationRepositoryError::CorruptedRecord),
    })?;
    decode(&text).map_err(ReadError::Repository)
}

fn encode(operation: &AssetImportOperation) -> String {
    let payload = format!(
        "operation\t{}\nworkspace\t{}\ndocument\t{}\nstate\t{}\nattempt\t{}\ncompleted\t{}\ntotal\t{}\nasset\t{}\n",
        hex_encode(operation.operation_id().as_str()),
        hex_encode(operation.workspace_id().as_str()),
        hex_encode(operation.document_id().as_str()),
        encode_state(operation.state()),
        operation.attempt(),
        operation.completed_bytes(),
        operation.total_bytes(),
        operation
            .asset_id()
            .map_or_else(String::new, |asset| hex_encode(asset.as_str()))
    );
    format!(
        "{SCHEMA_HEADER}\nchecksum\t{:016x}\n{payload}",
        checksum(payload.as_bytes())
    )
}

fn decode(text: &str) -> Result<AssetImportOperation, AssetImportOperationRepositoryError> {
    let mut lines = text.lines();
    let schema = match lines.next() {
        Some("schema\t1") => 1,
        Some(SCHEMA_HEADER) => 2,
        Some(line) if line.starts_with("schema\t") => {
            return Err(AssetImportOperationRepositoryError::UnsupportedSchema);
        }
        _ => return Err(AssetImportOperationRepositoryError::CorruptedRecord),
    };
    let expected = lines
        .next()
        .and_then(|line| line.strip_prefix("checksum\t"))
        .and_then(|value| u64::from_str_radix(value, 16).ok())
        .ok_or(AssetImportOperationRepositoryError::CorruptedRecord)?;
    let payload = format!("{}\n", lines.collect::<Vec<_>>().join("\n"));
    if checksum(payload.as_bytes()) != expected {
        return Err(AssetImportOperationRepositoryError::CorruptedRecord);
    }
    let fields = payload
        .lines()
        .map(|line| line.split_once('\t'))
        .collect::<Option<Vec<_>>>()
        .ok_or(AssetImportOperationRepositoryError::CorruptedRecord)?;
    if fields.len() != if schema == 1 { 7 } else { 8 } {
        return Err(AssetImportOperationRepositoryError::CorruptedRecord);
    }
    let find = |name: &str| {
        fields
            .iter()
            .find_map(|(key, value)| (*key == name).then_some(*value))
            .ok_or(AssetImportOperationRepositoryError::CorruptedRecord)
    };
    let asset_id = if schema == 1 {
        None
    } else {
        let value = find("asset")?;
        if value.is_empty() {
            None
        } else {
            Some(
                cabinet_domain::asset::AssetId::from_sha256_hex(&hex_decode(value)?)
                    .map_err(|_| AssetImportOperationRepositoryError::CorruptedRecord)?,
            )
        }
    };
    AssetImportOperation::restore_with_asset_id(
        AssetImportOperationId::new(&hex_decode(find("operation")?)?)
            .map_err(|_| AssetImportOperationRepositoryError::CorruptedRecord)?,
        WorkspaceId::new(&hex_decode(find("workspace")?)?)
            .map_err(|_| AssetImportOperationRepositoryError::CorruptedRecord)?,
        DocumentId::new(&hex_decode(find("document")?)?)
            .map_err(|_| AssetImportOperationRepositoryError::CorruptedRecord)?,
        decode_state(find("state")?)?,
        find("attempt")?
            .parse()
            .map_err(|_| AssetImportOperationRepositoryError::CorruptedRecord)?,
        find("completed")?
            .parse()
            .map_err(|_| AssetImportOperationRepositoryError::CorruptedRecord)?,
        find("total")?
            .parse()
            .map_err(|_| AssetImportOperationRepositoryError::CorruptedRecord)?,
        asset_id,
    )
    .map_err(|_| AssetImportOperationRepositoryError::CorruptedRecord)
}

const fn encode_state(state: AssetImportState) -> &'static str {
    match state {
        AssetImportState::Selected => "selected",
        AssetImportState::Validating => "validating",
        AssetImportState::Staging => "staging",
        AssetImportState::Hashing => "hashing",
        AssetImportState::PublishingObject => "publishing_object",
        AssetImportState::PersistingMetadata => "persisting_metadata",
        AssetImportState::Linking => "linking",
        AssetImportState::Completed => "completed",
        AssetImportState::RecoveryRequired => "recovery_required",
        AssetImportState::MetadataCleanupRequired => "metadata_cleanup_required",
        AssetImportState::ValidationFailed => "validation_failed",
        AssetImportState::StagingFailed => "staging_failed",
        AssetImportState::ObjectPublishFailed => "object_publish_failed",
        AssetImportState::MetadataPersistFailed => "metadata_persist_failed",
        AssetImportState::LinkFailed => "link_failed",
        AssetImportState::Cancelling => "cancelling",
        AssetImportState::Cancelled => "cancelled",
        AssetImportState::CleanupRequired => "cleanup_required",
    }
}

fn decode_state(value: &str) -> Result<AssetImportState, AssetImportOperationRepositoryError> {
    match value {
        "selected" => Ok(AssetImportState::Selected),
        "validating" => Ok(AssetImportState::Validating),
        "staging" => Ok(AssetImportState::Staging),
        "hashing" => Ok(AssetImportState::Hashing),
        "publishing_object" => Ok(AssetImportState::PublishingObject),
        "persisting_metadata" => Ok(AssetImportState::PersistingMetadata),
        "linking" => Ok(AssetImportState::Linking),
        "completed" => Ok(AssetImportState::Completed),
        "recovery_required" => Ok(AssetImportState::RecoveryRequired),
        "metadata_cleanup_required" => Ok(AssetImportState::MetadataCleanupRequired),
        "validation_failed" => Ok(AssetImportState::ValidationFailed),
        "staging_failed" => Ok(AssetImportState::StagingFailed),
        "object_publish_failed" => Ok(AssetImportState::ObjectPublishFailed),
        "metadata_persist_failed" => Ok(AssetImportState::MetadataPersistFailed),
        "link_failed" => Ok(AssetImportState::LinkFailed),
        "cancelling" => Ok(AssetImportState::Cancelling),
        "cancelled" => Ok(AssetImportState::Cancelled),
        "cleanup_required" => Ok(AssetImportState::CleanupRequired),
        _ => Err(AssetImportOperationRepositoryError::CorruptedRecord),
    }
}

fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325_u64, |hash, byte| {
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
fn hex_decode(value: &str) -> Result<String, AssetImportOperationRepositoryError> {
    if !value.len().is_multiple_of(2) {
        return Err(AssetImportOperationRepositoryError::CorruptedRecord);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let text = std::str::from_utf8(pair)
                .map_err(|_| AssetImportOperationRepositoryError::CorruptedRecord)?;
            u8::from_str_radix(text, 16)
                .map_err(|_| AssetImportOperationRepositoryError::CorruptedRecord)
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|_| AssetImportOperationRepositoryError::CorruptedRecord)
}

#[cfg(test)]
mod publication_readback_tests {
    use super::*;
    use cabinet_domain::asset_import_operation::AssetImportEvent;

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    fn fixture() -> (Fixture, DurableAssetImportOperationRepository, AssetImportOperation) {
        let fixture = Fixture(std::env::temp_dir().join(format!(
            "cabinet-import-readback-{}", uuid::Uuid::new_v4())));
        let repository = DurableAssetImportOperationRepository::new(fixture.0.clone());
        let operation = AssetImportOperation::new(AssetImportOperationId::new("readback-1").unwrap(),
            WorkspaceId::new("workspace-1").unwrap(), DocumentId::new("document-1").unwrap(), 8).unwrap();
        (fixture, repository, operation)
    }

    #[test]
    fn publication_readback_corrupt_bytes_are_not_success_or_rolled_back() {
        let (_fixture, repository, operation) = fixture();
        let path = repository.record_path(operation.operation_id());
        let result = repository.write_operation_after_publish(&path, &operation,
            || fs::write(&path, b"invalid publication").unwrap());
        assert_eq!(result, Err(AssetImportOperationRepositoryError::CorruptedRecord));
        assert_eq!(fs::read(path).unwrap(), b"invalid publication");
    }

    #[test]
    fn publication_readback_valid_state_drift_is_not_success_or_rolled_back() {
        let (_fixture, repository, operation) = fixture();
        let path = repository.record_path(operation.operation_id());
        let mut changed = operation.clone();
        changed.apply(AssetImportEvent::Begin, 0).unwrap();
        let changed_bytes = encode(&changed);
        let result = repository.write_operation_after_publish(&path, &operation,
            || fs::write(&path, &changed_bytes).unwrap());
        assert_eq!(result, Err(AssetImportOperationRepositoryError::CorruptedRecord));
        assert_eq!(fs::read(path).unwrap(), changed_bytes.as_bytes());
    }

    #[test]
    fn publication_readback_missing_record_is_not_success() {
        let (_fixture, repository, operation) = fixture();
        let path = repository.record_path(operation.operation_id());
        let result = repository.write_operation_after_publish(&path, &operation,
            || fs::remove_file(&path).unwrap());
        assert_eq!(result, Err(AssetImportOperationRepositoryError::StorageUnavailable));
        assert!(!path.exists());
    }
}
