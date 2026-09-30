use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_search_projection_work::{
    AssetMetadataDigest, AssetSearchProjectionChange, AssetSearchProjectionWork,
    AssetSearchProjectionWorkState, AssetSearchTombstone,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_search_projection_work::{
    AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepository,
    AssetSearchProjectionWorkRepositoryError,
};

use crate::local_atomic_file::write_text_atomically;

const SCHEMA: &str = "schema\t1";

/// Filesystem-backed asset-search work queue; its record schema is separate from document work.
#[derive(Debug, Clone)]
pub struct DurableAssetSearchProjectionWorkRepository {
    root: PathBuf,
}

impl DurableAssetSearchProjectionWorkRepository {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn records_root(&self) -> PathBuf {
        self.root.join("operations").join("asset-search")
    }

    fn record_path(&self, work: &AssetSearchProjectionWork) -> PathBuf {
        self.records_root().join(format!(
            "v1-{:016x}.work",
            checksum(work.idempotency_key().as_bytes())
        ))
    }
}

impl AssetSearchProjectionWorkRepository for DurableAssetSearchProjectionWorkRepository {
    fn enqueue(
        &mut self,
        work: AssetSearchProjectionWork,
    ) -> Result<AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepositoryError> {
        if self.get(&work)?.is_some() {
            return Ok(AssetSearchProjectionEnqueueOutcome::AlreadyExists);
        }
        write_work(&self.record_path(&work), &work)?;
        Ok(AssetSearchProjectionEnqueueOutcome::Enqueued)
    }

    fn get(
        &self,
        identity: &AssetSearchProjectionWork,
    ) -> Result<Option<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError> {
        match read_work(&self.record_path(identity)) {
            Ok(work) if work.idempotency_key() == identity.idempotency_key() => Ok(Some(work)),
            Ok(_) => Err(AssetSearchProjectionWorkRepositoryError::Conflict),
            Err(ReadError::NotFound) => Ok(None),
            Err(ReadError::Repository(error)) => Err(error),
        }
    }

    fn replace(
        &mut self,
        work: AssetSearchProjectionWork,
        expected_state: AssetSearchProjectionWorkState,
    ) -> Result<(), AssetSearchProjectionWorkRepositoryError> {
        let path = self.record_path(&work);
        let current = match read_work(&path) {
            Ok(work) => work,
            Err(ReadError::NotFound) => {
                return Err(AssetSearchProjectionWorkRepositoryError::NotFound);
            }
            Err(ReadError::Repository(error)) => return Err(error),
        };
        if current.idempotency_key() != work.idempotency_key() || current.state() != expected_state
        {
            return Err(AssetSearchProjectionWorkRepositoryError::Conflict);
        }
        write_work(&path, &work)
    }

    fn list_resumable(
        &self,
        limit: usize,
    ) -> Result<Vec<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError> {
        if limit == 0 {
            return Err(AssetSearchProjectionWorkRepositoryError::InvalidLimit);
        }
        let entries = match fs::read_dir(self.records_root()) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(AssetSearchProjectionWorkRepositoryError::StorageUnavailable),
        };
        let mut paths = entries
            .map(|entry| {
                entry
                    .map(|entry| entry.path())
                    .map_err(|_| AssetSearchProjectionWorkRepositoryError::StorageUnavailable)
            })
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let mut result = Vec::new();
        for path in paths {
            if path.extension().and_then(|value| value.to_str()) != Some("work") {
                continue;
            }
            let work = match read_work(&path) {
                Ok(work) => work,
                Err(ReadError::NotFound) => continue,
                Err(ReadError::Repository(error)) => return Err(error),
            };
            if work.state().is_resumable() {
                result.push(work);
                if result.len() == limit {
                    break;
                }
            }
        }
        Ok(result)
    }
}

fn write_work(
    path: &Path,
    work: &AssetSearchProjectionWork,
) -> Result<(), AssetSearchProjectionWorkRepositoryError> {
    write_text_atomically(path, encode_work(work))
        .map(|_| ())
        .map_err(|_| AssetSearchProjectionWorkRepositoryError::StorageUnavailable)
}

enum ReadError {
    NotFound,
    Repository(AssetSearchProjectionWorkRepositoryError),
}

fn read_work(path: &Path) -> Result<AssetSearchProjectionWork, ReadError> {
    let text = fs::read_to_string(path).map_err(|error| {
        if error.kind() == ErrorKind::NotFound {
            ReadError::NotFound
        } else {
            ReadError::Repository(AssetSearchProjectionWorkRepositoryError::StorageUnavailable)
        }
    })?;
    decode_work(&text).map_err(ReadError::Repository)
}

fn encode_work(work: &AssetSearchProjectionWork) -> String {
    let (change, revision) = match work.change() {
        AssetSearchProjectionChange::Upsert(value) => ("upsert", value.as_str()),
        AssetSearchProjectionChange::Delete(value) => ("delete", value.as_str()),
    };
    let payload = format!(
        "workspace\t{}\nasset\t{}\nchange\t{change}\nrevision\t{revision}\nstate\t{}\nattempt\t{}\n",
        hex_encode(work.workspace_id().as_str()),
        work.asset_id().as_str(),
        encode_state(work.state()),
        work.attempt(),
    );
    format!(
        "{SCHEMA}\nchecksum\t{:016x}\n{payload}",
        checksum(payload.as_bytes())
    )
}

fn decode_work(
    text: &str,
) -> Result<AssetSearchProjectionWork, AssetSearchProjectionWorkRepositoryError> {
    let mut lines = text.lines();
    match lines.next() {
        Some(SCHEMA) => {}
        Some(line) if line.starts_with("schema\t") => {
            return Err(AssetSearchProjectionWorkRepositoryError::UnsupportedSchema);
        }
        _ => return Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord),
    }
    let expected = lines
        .next()
        .and_then(|line| line.strip_prefix("checksum\t"))
        .and_then(|value| u64::from_str_radix(value, 16).ok())
        .ok_or(AssetSearchProjectionWorkRepositoryError::CorruptedRecord)?;
    let payload = format!("{}\n", lines.collect::<Vec<_>>().join("\n"));
    if checksum(payload.as_bytes()) != expected {
        return Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord);
    }
    let fields = payload
        .lines()
        .map(|line| line.split_once('\t'))
        .collect::<Option<Vec<_>>>()
        .ok_or(AssetSearchProjectionWorkRepositoryError::CorruptedRecord)?;
    if fields.len() != 6 {
        return Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord);
    }
    let find = |name: &str| {
        fields
            .iter()
            .find_map(|(key, value)| (*key == name).then_some(*value))
            .ok_or(AssetSearchProjectionWorkRepositoryError::CorruptedRecord)
    };
    let workspace = WorkspaceId::new(&hex_decode(find("workspace")?)?)
        .map_err(|_| AssetSearchProjectionWorkRepositoryError::CorruptedRecord)?;
    let asset = AssetId::from_sha256_hex(find("asset")?)
        .map_err(|_| AssetSearchProjectionWorkRepositoryError::CorruptedRecord)?;
    let revision = find("revision")?;
    let change = match find("change")? {
        "upsert" => AssetSearchProjectionChange::Upsert(
            AssetMetadataDigest::from_sha256_hex(revision)
                .map_err(|_| AssetSearchProjectionWorkRepositoryError::CorruptedRecord)?,
        ),
        "delete" => AssetSearchProjectionChange::Delete(
            AssetSearchTombstone::from_sha256_hex(revision)
                .map_err(|_| AssetSearchProjectionWorkRepositoryError::CorruptedRecord)?,
        ),
        _ => return Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord),
    };
    let state = decode_state(find("state")?)?;
    let attempt = find("attempt")?
        .parse()
        .map_err(|_| AssetSearchProjectionWorkRepositoryError::CorruptedRecord)?;
    AssetSearchProjectionWork::restore(workspace, asset, change, state, attempt)
        .map_err(|_| AssetSearchProjectionWorkRepositoryError::CorruptedRecord)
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
) -> Result<AssetSearchProjectionWorkState, AssetSearchProjectionWorkRepositoryError> {
    match value {
        "pending" => Ok(AssetSearchProjectionWorkState::Pending),
        "indexing" => Ok(AssetSearchProjectionWorkState::Indexing),
        "ready" => Ok(AssetSearchProjectionWorkState::Ready),
        "retry_scheduled" => Ok(AssetSearchProjectionWorkState::RetryScheduled),
        "failed" => Ok(AssetSearchProjectionWorkState::Failed),
        _ => Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord),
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
fn hex_decode(value: &str) -> Result<String, AssetSearchProjectionWorkRepositoryError> {
    if value.len() % 2 != 0 {
        return Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let value = std::str::from_utf8(pair)
                .map_err(|_| AssetSearchProjectionWorkRepositoryError::CorruptedRecord)?;
            u8::from_str_radix(value, 16)
                .map_err(|_| AssetSearchProjectionWorkRepositoryError::CorruptedRecord)
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|_| AssetSearchProjectionWorkRepositoryError::CorruptedRecord)
}
