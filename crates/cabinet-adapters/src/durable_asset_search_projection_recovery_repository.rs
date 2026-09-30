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

const SCHEMA: &str = "schema\t1";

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
    let text = fs::read_to_string(path).map_err(|error| {
        if error.kind() == ErrorKind::NotFound {
            ReadError::NotFound
        } else {
            ReadError::Repository(AssetSearchProjectionRecoveryError::StorageUnavailable)
        }
    })?;
    decode_recovery(&text).map_err(ReadError::Repository)
}
fn encode_recovery(recovery: &AssetSearchProjectionRecovery) -> String {
    let work = recovery.work();
    let (change, revision) = match work.change() {
        AssetSearchProjectionChange::Upsert(value) => ("upsert", value.as_str()),
        AssetSearchProjectionChange::Delete(value) => ("delete", value.as_str()),
    };
    let payload = format!(
        "workspace\t{}\nasset\t{}\nchange\t{change}\nrevision\t{revision}\nstate\t{}\nattempt\t{}\ncompleted\t{}\n",
        hex_encode(work.workspace_id().as_str()),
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
