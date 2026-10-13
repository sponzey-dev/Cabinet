use std::fs;
use std::io::{ErrorKind, Read};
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
const MAX_WORK_BYTES: usize = 65_536;

/// Filesystem-backed asset-search work queue; its record schema is separate from document work.
/// Every entry validates plain root/namespace directories; record reads reject redirects
/// and are bounded to 64KiB. Caller retains mutation authority through queue effects/readback.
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

    fn validate_namespace(&self) -> Result<(), AssetSearchProjectionWorkRepositoryError> {
        match fs::symlink_metadata(&self.root) {
            Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => (),
            Ok(_) => return Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord),
            Err(_) => return Err(AssetSearchProjectionWorkRepositoryError::StorageUnavailable),
        }
        crate::local_reference_snapshot_io::validate_directories(&self.root, &self.records_root())
            .map_err(|error| match error {
                cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable =>
                    AssetSearchProjectionWorkRepositoryError::StorageUnavailable,
                _ => AssetSearchProjectionWorkRepositoryError::CorruptedRecord,
            })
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
        validate_work_size(&work)?;
        self.validate_namespace()?;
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
        self.validate_namespace()?;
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
        validate_work_size(&work)?;
        self.validate_namespace()?;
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
        self.validate_namespace()?;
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
    match fs::symlink_metadata(path) {
        Ok(metadata)
            if !metadata.is_file()
                || metadata.file_type().is_symlink()
                || metadata.len() > MAX_WORK_BYTES as u64 =>
        {
            return Err(ReadError::Repository(
                AssetSearchProjectionWorkRepositoryError::CorruptedRecord,
            ))
        }
        Ok(_) => (),
        Err(error) if error.kind() == ErrorKind::NotFound => return Err(ReadError::NotFound),
        Err(_) => {
            return Err(ReadError::Repository(
                AssetSearchProjectionWorkRepositoryError::StorageUnavailable,
            ))
        }
    }
    let file = fs::File::open(path).map_err(|error| {
        if error.kind() == ErrorKind::NotFound {
            ReadError::NotFound
        } else {
            ReadError::Repository(AssetSearchProjectionWorkRepositoryError::StorageUnavailable)
        }
    })?;
    let mut text = String::new();
    file.take(MAX_WORK_BYTES as u64 + 1).read_to_string(&mut text).map_err(|_| {
        ReadError::Repository(AssetSearchProjectionWorkRepositoryError::StorageUnavailable)
    })?;
    if text.len() > MAX_WORK_BYTES {
        return Err(ReadError::Repository(
            AssetSearchProjectionWorkRepositoryError::CorruptedRecord,
        ));
    }
    decode_work(&text).map_err(ReadError::Repository)
}

fn encode_work(work: &AssetSearchProjectionWork) -> String {
    encode_work_with_workspace(work, &hex_encode(work.workspace_id().as_str()))
}
fn encoded_work_size(work: &AssetSearchProjectionWork) -> Option<usize> {
    work.workspace_id().as_str().len().checked_mul(2)?
        .checked_add(encode_work_with_workspace(work, "").len())
}
fn validate_work_size(work: &AssetSearchProjectionWork) -> Result<(), AssetSearchProjectionWorkRepositoryError> {
    match encoded_work_size(work) {
        Some(size) if size <= MAX_WORK_BYTES => Ok(()),
        _ => Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord),
    }
}
fn encode_work_with_workspace(work: &AssetSearchProjectionWork, workspace: &str) -> String {
    let (change, revision) = match work.change() {
        AssetSearchProjectionChange::Upsert(value) => ("upsert", value.as_str()),
        AssetSearchProjectionChange::Delete(value) => ("delete", value.as_str()),
    };
    let payload = format!(
        "workspace\t{}\nasset\t{}\nchange\t{change}\nrevision\t{revision}\nstate\t{}\nattempt\t{}\n",
        workspace,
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

#[cfg(test)]
mod byte_budget_tests {
    use super::*;

    fn work(workspace: &str, state: AssetSearchProjectionWorkState, attempt: u32, deleted: bool) -> AssetSearchProjectionWork {
        let revision = "a".repeat(64);
        let change = if deleted {
            AssetSearchProjectionChange::Delete(AssetSearchTombstone::from_sha256_hex(&revision).unwrap())
        } else {
            AssetSearchProjectionChange::Upsert(AssetMetadataDigest::from_sha256_hex(&revision).unwrap())
        };
        AssetSearchProjectionWork::restore(WorkspaceId::new(workspace).unwrap(),
            AssetId::from_sha256_hex(&revision).unwrap(), change, state, attempt).unwrap()
    }

    #[test]
    fn asset_work_budget_matches_actual_codec_for_all_states_and_change_kinds() {
        for state in [AssetSearchProjectionWorkState::Pending, AssetSearchProjectionWorkState::Indexing,
            AssetSearchProjectionWorkState::Ready, AssetSearchProjectionWorkState::RetryScheduled, AssetSearchProjectionWorkState::Failed] {
            let attempts: &[u32] = if state == AssetSearchProjectionWorkState::Pending { &[0] } else { &[1, 10, u32::MAX] };
            for &attempt in attempts {
                for deleted in [false, true] {
                    let value = work("한글😀-workspace", state, attempt, deleted);
                    let encoded = encode_work(&value);
                    assert_eq!(encoded_work_size(&value), Some(encoded.len()));
                    assert_eq!(decode_work(&encoded).unwrap(), value);
                }
            }
        }
    }

    #[test]
    fn unicode_asset_work_budget_matches_exact_and_adjacent_codec_sizes() {
        let mut saw_exact = false;
        for attempt in [1, 10] {
            for deleted in [false, true] {
                let seed = work("한😀", AssetSearchProjectionWorkState::Indexing, attempt, deleted);
                let remaining = (MAX_WORK_BYTES - encoded_work_size(&seed).unwrap()) / 2;
                for extra in [0, 1] {
                    let workspace = "한😀".to_owned() + &"w".repeat(remaining + extra);
                    let value = work(&workspace, AssetSearchProjectionWorkState::Indexing, attempt, deleted);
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
