use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_search_projection_work::{
    AssetMetadataDigest, AssetSearchProjectionChange, AssetSearchProjectionRecovery,
    AssetSearchProjectionWork, AssetSearchProjectionWorkState, AssetSearchTombstone,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_search_projection_recovery::{
    AssetSearchProjectionRecoveryError, AssetSearchProjectionRecoveryRecordOutcome,
    AssetSearchProjectionRecoveryRepository,
};

use crate::local_atomic_file::write_text_atomically;
use crate::local_reference_snapshot_io::{read_bounded_text, validate_directories};

const SCHEMA: &str = "schema\t1";
const MAX_RECORD_BYTES: usize = 1_048_576;

/// Filesystem-backed post-commit recovery intent store for the asset projection queue.
#[derive(Debug, Clone)]
pub struct DurableAssetSearchProjectionRecoveryRepository {
    root: PathBuf,
}

impl DurableAssetSearchProjectionRecoveryRepository {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
    fn records_root(&self) -> PathBuf {
        self.root.join("operations").join("asset-search-recovery")
    }
    fn validate_records_root(&self) -> Result<(), AssetSearchProjectionRecoveryError> {
        validate_directories(&self.root, &self.records_root()).map_err(|error| match error {
            cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable => {
                AssetSearchProjectionRecoveryError::StorageUnavailable
            }
            _ => AssetSearchProjectionRecoveryError::CorruptedRecord,
        })
    }
    fn record_path(&self, recovery: &AssetSearchProjectionRecovery) -> PathBuf {
        self.records_root().join(format!(
            "v1-{:016x}.recovery",
            checksum(recovery.idempotency_key().as_bytes())
        ))
    }
}

impl AssetSearchProjectionRecoveryRepository for DurableAssetSearchProjectionRecoveryRepository {
    fn record(
        &mut self,
        recovery: AssetSearchProjectionRecovery,
    ) -> Result<AssetSearchProjectionRecoveryRecordOutcome, AssetSearchProjectionRecoveryError>
    {
        validate_record_size(&recovery)?;
        self.validate_records_root()?;
        match read_recovery(&self.record_path(&recovery)) {
            Ok(current) if current.idempotency_key() == recovery.idempotency_key() => {
                Ok(AssetSearchProjectionRecoveryRecordOutcome::AlreadyPresent)
            }
            Ok(_) => Err(AssetSearchProjectionRecoveryError::Conflict),
            Err(ReadError::NotFound) => {
                write_recovery(&self.record_path(&recovery), &recovery)?;
                Ok(AssetSearchProjectionRecoveryRecordOutcome::Recorded)
            }
            Err(ReadError::Repository(error)) => Err(error),
        }
    }

    fn list_pending(
        &self,
        limit: usize,
    ) -> Result<Vec<AssetSearchProjectionRecovery>, AssetSearchProjectionRecoveryError> {
        if limit == 0 {
            return Err(AssetSearchProjectionRecoveryError::InvalidLimit);
        }
        self.validate_records_root()?;
        let entries = match fs::read_dir(self.records_root()) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(AssetSearchProjectionRecoveryError::StorageUnavailable),
        };
        let mut paths = entries
            .map(|entry| {
                entry
                    .map(|entry| entry.path())
                    .map_err(|_| AssetSearchProjectionRecoveryError::StorageUnavailable)
            })
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let mut pending = Vec::new();
        for path in paths {
            if path.extension().and_then(|value| value.to_str()) != Some("recovery") {
                continue;
            }
            match read_recovery(&path) {
                Ok(recovery) if !recovery.is_completed() => {
                    pending.push(recovery);
                    if pending.len() == limit {
                        break;
                    }
                }
                Ok(_) | Err(ReadError::NotFound) => {}
                Err(ReadError::Repository(error)) => return Err(error),
            }
        }
        Ok(pending)
    }

    fn complete(
        &mut self,
        recovery: AssetSearchProjectionRecovery,
    ) -> Result<(), AssetSearchProjectionRecoveryError> {
        if !recovery.is_completed() {
            return Err(AssetSearchProjectionRecoveryError::Conflict);
        }
        validate_record_size(&recovery)?;
        self.validate_records_root()?;
        let path = self.record_path(&recovery);
        match read_recovery(&path) {
            Ok(current)
                if current.idempotency_key() != recovery.idempotency_key()
                    || current.is_completed() =>
            {
                Err(AssetSearchProjectionRecoveryError::Conflict)
            }
            Ok(_) => write_recovery(&path, &recovery),
            Err(ReadError::NotFound) => Err(AssetSearchProjectionRecoveryError::NotFound),
            Err(ReadError::Repository(error)) => Err(error),
        }
    }
}

fn write_recovery(
    path: &Path,
    recovery: &AssetSearchProjectionRecovery,
) -> Result<(), AssetSearchProjectionRecoveryError> {
    write_text_atomically(path, encode_recovery(recovery))
        .map(|_| ())
        .map_err(|_| AssetSearchProjectionRecoveryError::StorageUnavailable)
}
enum ReadError {
    NotFound,
    Repository(AssetSearchProjectionRecoveryError),
}
fn read_recovery(path: &Path) -> Result<AssetSearchProjectionRecovery, ReadError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => (),
        Ok(_) => return Err(ReadError::Repository(AssetSearchProjectionRecoveryError::CorruptedRecord)),
        Err(error) if error.kind() == ErrorKind::NotFound => return Err(ReadError::NotFound),
        Err(_) => return Err(ReadError::Repository(AssetSearchProjectionRecoveryError::StorageUnavailable)),
    }
    use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
    let text = read_bounded_text(path, MAX_RECORD_BYTES as u64, Error::StorageUnavailable).map_err(|error| {
        ReadError::Repository(match error {
            Error::StorageUnavailable => AssetSearchProjectionRecoveryError::StorageUnavailable,
            _ => AssetSearchProjectionRecoveryError::CorruptedRecord,
        })
    })?;
    decode_recovery(&text).map_err(ReadError::Repository)
}
fn encode_recovery(recovery: &AssetSearchProjectionRecovery) -> String {
    encode_recovery_with_workspace(recovery, &hex_encode(recovery.work().workspace_id().as_str()))
}
fn encoded_record_size(recovery: &AssetSearchProjectionRecovery) -> Option<usize> {
    // All other codec fields are bounded domain values; the checksum has fixed width.
    recovery.work().workspace_id().as_str().len().checked_mul(2)?
        .checked_add(encode_recovery_with_workspace(recovery, "").len())
}
fn validate_record_size(recovery: &AssetSearchProjectionRecovery) -> Result<(), AssetSearchProjectionRecoveryError> {
    match encoded_record_size(recovery) {
        Some(size) if size <= MAX_RECORD_BYTES => Ok(()),
        _ => Err(AssetSearchProjectionRecoveryError::CorruptedRecord),
    }
}
fn encode_recovery_with_workspace(recovery: &AssetSearchProjectionRecovery, workspace: &str) -> String {
    let work = recovery.work();
    let (change, revision) = match work.change() {
        AssetSearchProjectionChange::Upsert(value) => ("upsert", value.as_str()),
        AssetSearchProjectionChange::Delete(value) => ("delete", value.as_str()),
    };
    let payload = format!(
        "workspace\t{}\nasset\t{}\nchange\t{change}\nrevision\t{revision}\nstate\t{}\nattempt\t{}\ncompleted\t{}\n",
        workspace,
        work.asset_id().as_str(),
        encode_state(work.state()),
        work.attempt(),
        u8::from(recovery.is_completed())
    );
    format!(
        "{SCHEMA}\nchecksum\t{:016x}\n{payload}",
        checksum(payload.as_bytes())
    )
}
fn decode_recovery(
    text: &str,
) -> Result<AssetSearchProjectionRecovery, AssetSearchProjectionRecoveryError> {
    let mut lines = text.lines();
    match lines.next() {
        Some(SCHEMA) => {}
        Some(line) if line.starts_with("schema\t") => {
            return Err(AssetSearchProjectionRecoveryError::UnsupportedSchema);
        }
        _ => return Err(AssetSearchProjectionRecoveryError::CorruptedRecord),
    }
    let expected = lines
        .next()
        .and_then(|line| line.strip_prefix("checksum\t"))
        .and_then(|value| u64::from_str_radix(value, 16).ok())
        .ok_or(AssetSearchProjectionRecoveryError::CorruptedRecord)?;
    let payload = format!("{}\n", lines.collect::<Vec<_>>().join("\n"));
    if checksum(payload.as_bytes()) != expected {
        return Err(AssetSearchProjectionRecoveryError::CorruptedRecord);
    }
    let fields = payload
        .lines()
        .map(|line| line.split_once('\t'))
        .collect::<Option<Vec<_>>>()
        .ok_or(AssetSearchProjectionRecoveryError::CorruptedRecord)?;
    if fields.len() != 7 {
        return Err(AssetSearchProjectionRecoveryError::CorruptedRecord);
    }
    let find = |name: &str| {
        fields
            .iter()
            .find_map(|(key, value)| (*key == name).then_some(*value))
            .ok_or(AssetSearchProjectionRecoveryError::CorruptedRecord)
    };
    let workspace = WorkspaceId::new(&hex_decode(find("workspace")?)?)
        .map_err(|_| AssetSearchProjectionRecoveryError::CorruptedRecord)?;
    let asset = AssetId::from_sha256_hex(find("asset")?)
        .map_err(|_| AssetSearchProjectionRecoveryError::CorruptedRecord)?;
    let revision = find("revision")?;
    let change = match find("change")? {
        "upsert" => AssetSearchProjectionChange::Upsert(
            AssetMetadataDigest::from_sha256_hex(revision)
                .map_err(|_| AssetSearchProjectionRecoveryError::CorruptedRecord)?,
        ),
        "delete" => AssetSearchProjectionChange::Delete(
            AssetSearchTombstone::from_sha256_hex(revision)
                .map_err(|_| AssetSearchProjectionRecoveryError::CorruptedRecord)?,
        ),
        _ => return Err(AssetSearchProjectionRecoveryError::CorruptedRecord),
    };
    let state = decode_state(find("state")?)?;
    let attempt = find("attempt")?
        .parse()
        .map_err(|_| AssetSearchProjectionRecoveryError::CorruptedRecord)?;
    let completed = match find("completed")? {
        "0" => false,
        "1" => true,
        _ => return Err(AssetSearchProjectionRecoveryError::CorruptedRecord),
    };
    Ok(AssetSearchProjectionRecovery::restore(
        AssetSearchProjectionWork::restore(workspace, asset, change, state, attempt)
            .map_err(|_| AssetSearchProjectionRecoveryError::CorruptedRecord)?,
        completed,
    ))
}
const fn encode_state(state: AssetSearchProjectionWorkState) -> &'static str {
    match state {
        AssetSearchProjectionWorkState::Pending => "pending",
        AssetSearchProjectionWorkState::Indexing => "indexing",
        AssetSearchProjectionWorkState::Ready => "ready",
        AssetSearchProjectionWorkState::RetryScheduled => "retry_scheduled",
        AssetSearchProjectionWorkState::Failed => "failed",
    }
}
fn decode_state(
    value: &str,
) -> Result<AssetSearchProjectionWorkState, AssetSearchProjectionRecoveryError> {
    match value {
        "pending" => Ok(AssetSearchProjectionWorkState::Pending),
        "indexing" => Ok(AssetSearchProjectionWorkState::Indexing),
        "ready" => Ok(AssetSearchProjectionWorkState::Ready),
        "retry_scheduled" => Ok(AssetSearchProjectionWorkState::RetryScheduled),
        "failed" => Ok(AssetSearchProjectionWorkState::Failed),
        _ => Err(AssetSearchProjectionRecoveryError::CorruptedRecord),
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
fn hex_decode(value: &str) -> Result<String, AssetSearchProjectionRecoveryError> {
    if value.len() % 2 != 0 {
        return Err(AssetSearchProjectionRecoveryError::CorruptedRecord);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let value = std::str::from_utf8(pair)
                .map_err(|_| AssetSearchProjectionRecoveryError::CorruptedRecord)?;
            u8::from_str_radix(value, 16)
                .map_err(|_| AssetSearchProjectionRecoveryError::CorruptedRecord)
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|_| AssetSearchProjectionRecoveryError::CorruptedRecord)
}

#[cfg(test)]
mod byte_budget_tests {
    use super::*;

    fn recovery(workspace: &str, state: AssetSearchProjectionWorkState, attempt: u32, deleted: bool, completed: bool) -> AssetSearchProjectionRecovery {
        let revision = "a".repeat(64);
        let change = if deleted {
            AssetSearchProjectionChange::Delete(AssetSearchTombstone::from_sha256_hex(&revision).unwrap())
        } else {
            AssetSearchProjectionChange::Upsert(AssetMetadataDigest::from_sha256_hex(&revision).unwrap())
        };
        AssetSearchProjectionRecovery::restore(AssetSearchProjectionWork::restore(
            WorkspaceId::new(workspace).unwrap(), AssetId::from_sha256_hex(&revision).unwrap(), change, state, attempt,
        ).unwrap(), completed)
    }

    #[test]
    fn checked_budget_matches_actual_codec_for_every_state_and_revision_kind() {
        for state in [AssetSearchProjectionWorkState::Pending, AssetSearchProjectionWorkState::Indexing,
            AssetSearchProjectionWorkState::Ready, AssetSearchProjectionWorkState::RetryScheduled, AssetSearchProjectionWorkState::Failed] {
            let attempts: &[u32] = if state == AssetSearchProjectionWorkState::Pending { &[0] } else { &[1, 10, u32::MAX] };
            for &attempt in attempts {
                for deleted in [false, true] {
                    for completed in [false, true] {
                        let value = recovery("한글😀-workspace", state, attempt, deleted, completed);
                        let encoded = encode_recovery(&value);
                        assert_eq!(encoded_record_size(&value), Some(encoded.len()));
                        assert_eq!(decode_recovery(&encoded).unwrap(), value);
                    }
                }
            }
        }
    }

    #[test]
    fn unicode_producer_budget_matches_codec_at_and_around_the_byte_limit() {
        let mut saw_exact = false;
        for attempt in [1, 10] {
            let seed = recovery("한😀", AssetSearchProjectionWorkState::Indexing, attempt, false, false);
            let overhead = encode_recovery_with_workspace(&seed, "").len();
            let workspace_bytes = (MAX_RECORD_BYTES - overhead) / 2;
            for extra in [0, 1] {
                let workspace = format!("한😀{}", "w".repeat(workspace_bytes - "한😀".len() + extra));
                for completed in [false, true] {
                    let value = recovery(&workspace, AssetSearchProjectionWorkState::Indexing, attempt, false, completed);
                    let encoded = encode_recovery(&value);
                    assert_eq!(encoded_record_size(&value), Some(encoded.len()));
                    saw_exact |= encoded.len() == MAX_RECORD_BYTES;
                    assert_eq!(validate_record_size(&value).is_ok(), encoded.len() <= MAX_RECORD_BYTES);
                    assert_eq!(decode_recovery(&encoded).unwrap(), value);
                }
            }
        }
        assert!(saw_exact, "matrix must exercise exact producer boundary");
    }
}
