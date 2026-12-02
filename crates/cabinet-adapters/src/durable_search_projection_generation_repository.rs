//! Bounded generation-state codec and non-redirected local namespace persistence.
//! Mutating callers must retain whole-store/journal authority; path checks and CAS
//! do not acquire that authority or certify a rebuilt index.
use std::fs;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use cabinet_ports::search_projection_generation::SearchProjectionGeneration;
use cabinet_ports::search_projection_generation_repository::{
    SearchProjectionGenerationCreateOutcome, SearchProjectionGenerationRepository,
    SearchProjectionGenerationRepositoryError,
};

use crate::local_atomic_file::write_text_atomically;

const SCHEMA: &str = "schema\t1";
const MAX_RECORD_BYTES: usize = 8192;

#[derive(Debug, Clone)]
pub struct DurableSearchProjectionGenerationRepository {
    root: PathBuf,
}

impl DurableSearchProjectionGenerationRepository {
    /// Receives the bootstrap-owned root without I/O; record payloads are capped at 8KiB.
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn record_path(&self) -> PathBuf {
        self.root.join("search-projection-generation/state.record")
    }

    fn validate_namespace(&self) -> Result<(), SearchProjectionGenerationRepositoryError> {
        use SearchProjectionGenerationRepositoryError as Error;
        if self.root.as_os_str().is_empty() {
            return Err(Error::StorageUnavailable);
        }
        for path in [&self.root, &self.root.join("search-projection-generation")] {
            match fs::symlink_metadata(path) {
                Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => (),
                Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
                Ok(_) => return Err(Error::CorruptedRecord),
                Err(_) => return Err(Error::StorageUnavailable),
            }
        }
        match fs::symlink_metadata(self.record_path()) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Ok(_) => Err(Error::CorruptedRecord),
            Err(_) => Err(Error::StorageUnavailable),
        }
    }
}

impl SearchProjectionGenerationRepository for DurableSearchProjectionGenerationRepository {
    /// Missing plain records are None; redirect, malformed and over-8KiB records
    /// remain errors. Performs no initialization or recovery writes.
    fn get(
        &self,
    ) -> Result<Option<SearchProjectionGeneration>, SearchProjectionGenerationRepositoryError> {
        self.validate_namespace()?;
        match read_generation(&self.record_path()) {
            Ok(value) => Ok(Some(value)),
            Err(ReadError::NotFound) => Ok(None),
            Err(ReadError::Repository(error)) => Err(error),
        }
    }

    /// The caller owns whole-store/journal exclusion. New records must round-trip
    /// under schema1 within 8KiB; invalid payloads authorize no publication.
    fn create(
        &mut self,
        generation: SearchProjectionGeneration,
    ) -> Result<SearchProjectionGenerationCreateOutcome, SearchProjectionGenerationRepositoryError>
    {
        match self.get()? {
            Some(_) => Ok(SearchProjectionGenerationCreateOutcome::AlreadyExists),
            None => {
                write_generation(&self.record_path(), &generation)?;
                Ok(SearchProjectionGenerationCreateOutcome::Created)
            }
        }
    }

    /// Exact expected-state replacement under caller-held authority; namespace,
    /// payload and stale-state failures preserve the record. CAS is not a lease.
    fn replace(
        &mut self,
        generation: SearchProjectionGeneration,
        expected: SearchProjectionGeneration,
    ) -> Result<(), SearchProjectionGenerationRepositoryError> {
        match self.get()? {
            Some(current) if current == expected => {
                write_generation(&self.record_path(), &generation)
            }
            _ => Err(SearchProjectionGenerationRepositoryError::Conflict),
        }
    }
}

fn write_generation(
    path: &Path,
    generation: &SearchProjectionGeneration,
) -> Result<(), SearchProjectionGenerationRepositoryError> {
    use SearchProjectionGeneration as State;
    let values: Vec<&str> = match generation {
        State::Absent => vec![],
        State::Active(active) | State::Degraded { active } => vec![active.as_str()],
        State::Building { active, shadow }
        | State::ShadowReady { active, shadow }
        | State::Validating { active, shadow } => active
            .as_deref()
            .into_iter()
            .chain([shadow.as_str()])
            .collect(),
        State::Rebuilding { active, shadow } => vec![active.as_str(), shadow.as_str()],
        State::RecoveryRequired {
            active,
            failed_shadow,
        } => active
            .as_deref()
            .into_iter()
            .chain([failed_shadow.as_str()])
            .collect(),
    };
    if values
        .iter()
        .any(|value| value.len() > MAX_RECORD_BYTES / 2)
    {
        return Err(SearchProjectionGenerationRepositoryError::CorruptedRecord);
    }
    let text = encode(generation);
    if text.len() > MAX_RECORD_BYTES || decode(&text)? != *generation {
        return Err(SearchProjectionGenerationRepositoryError::CorruptedRecord);
    }
    write_text_atomically(path, text)
        .map(|_| ())
        .map_err(|_| SearchProjectionGenerationRepositoryError::StorageUnavailable)
}

enum ReadError {
    NotFound,
    Repository(SearchProjectionGenerationRepositoryError),
}

fn read_generation(path: &Path) -> Result<SearchProjectionGeneration, ReadError> {
    let metadata = fs::symlink_metadata(path).map_err(|error| {
        if error.kind() == ErrorKind::NotFound {
            ReadError::NotFound
        } else {
            ReadError::Repository(SearchProjectionGenerationRepositoryError::StorageUnavailable)
        }
    })?;
    if !metadata.is_file()
        || metadata.file_type().is_symlink()
        || metadata.len() > MAX_RECORD_BYTES as u64
    {
        return Err(ReadError::Repository(
            SearchProjectionGenerationRepositoryError::CorruptedRecord,
        ));
    }
    let file = fs::File::open(path).map_err(|_| {
        ReadError::Repository(SearchProjectionGenerationRepositoryError::StorageUnavailable)
    })?;
    let mut bytes = Vec::new();
    file.take(MAX_RECORD_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| {
            ReadError::Repository(SearchProjectionGenerationRepositoryError::StorageUnavailable)
        })?;
    if bytes.len() > MAX_RECORD_BYTES {
        return Err(ReadError::Repository(
            SearchProjectionGenerationRepositoryError::CorruptedRecord,
        ));
    }
    let text = String::from_utf8(bytes).map_err(|_| {
        ReadError::Repository(SearchProjectionGenerationRepositoryError::CorruptedRecord)
    })?;
    decode(&text).map_err(ReadError::Repository)
}

fn encode(generation: &SearchProjectionGeneration) -> String {
    let payload = match generation {
        SearchProjectionGeneration::Absent => "kind\tabsent\n".to_string(),
        SearchProjectionGeneration::Building { active, shadow } => {
            encode_pair("building", active, shadow)
        }
        SearchProjectionGeneration::ShadowReady { active, shadow } => {
            encode_pair("shadow_ready", active, shadow)
        }
        SearchProjectionGeneration::Validating { active, shadow } => {
            encode_pair("validating", active, shadow)
        }
        SearchProjectionGeneration::Active(active) => encode_single("active", active),
        SearchProjectionGeneration::Degraded { active } => encode_single("degraded", active),
        SearchProjectionGeneration::Rebuilding { active, shadow } => {
            encode_pair("rebuilding", &Some(active.clone()), shadow)
        }
        SearchProjectionGeneration::RecoveryRequired {
            active,
            failed_shadow,
        } => encode_pair("recovery_required", active, failed_shadow),
    };
    format!(
        "{SCHEMA}\nchecksum\t{:016x}\n{payload}",
        checksum(payload.as_bytes())
    )
}

fn encode_single(kind: &str, active: &str) -> String {
    format!("kind\t{kind}\nactive\t{}\n", hex_encode(active))
}

fn encode_pair(kind: &str, active: &Option<String>, shadow: &str) -> String {
    let active = active
        .as_deref()
        .map(hex_encode)
        .unwrap_or_else(|| "-".to_string());
    format!(
        "kind\t{kind}\nactive\t{active}\nshadow\t{}\n",
        hex_encode(shadow)
    )
}

fn decode(
    text: &str,
) -> Result<SearchProjectionGeneration, SearchProjectionGenerationRepositoryError> {
    let mut lines = text.lines();
    match lines.next() {
        Some(SCHEMA) => {}
        Some(line) if line.starts_with("schema\t") => {
            return Err(SearchProjectionGenerationRepositoryError::UnsupportedSchema);
        }
        _ => return Err(SearchProjectionGenerationRepositoryError::CorruptedRecord),
    }
    let expected = lines
        .next()
        .and_then(|line| line.strip_prefix("checksum\t"))
        .and_then(|value| u64::from_str_radix(value, 16).ok())
        .ok_or(SearchProjectionGenerationRepositoryError::CorruptedRecord)?;
    let payload = format!("{}\n", lines.collect::<Vec<_>>().join("\n"));
    if checksum(payload.as_bytes()) != expected {
        return Err(SearchProjectionGenerationRepositoryError::CorruptedRecord);
    }
    let fields = payload
        .lines()
        .map(|line| line.split_once('\t'))
        .collect::<Option<Vec<_>>>()
        .ok_or(SearchProjectionGenerationRepositoryError::CorruptedRecord)?;
    let get = |name| {
        fields
            .iter()
            .find_map(|(key, value)| (*key == name).then_some(*value))
            .ok_or(SearchProjectionGenerationRepositoryError::CorruptedRecord)
    };
    match get("kind")? {
        "absent" if fields.len() == 1 => Ok(SearchProjectionGeneration::Absent),
        "active" if fields.len() == 2 => {
            SearchProjectionGeneration::active(&decode_value(get("active")?)?)
                .map_err(|_| SearchProjectionGenerationRepositoryError::CorruptedRecord)
        }
        "degraded" if fields.len() == 2 => Ok(SearchProjectionGeneration::Degraded {
            active: decode_value(get("active")?)?,
        }),
        "building" => decode_pair(&fields, get("active")?, get("shadow")?, |active, shadow| {
            SearchProjectionGeneration::Building { active, shadow }
        }),
        "shadow_ready" => decode_pair(&fields, get("active")?, get("shadow")?, |active, shadow| {
            SearchProjectionGeneration::ShadowReady { active, shadow }
        }),
        "validating" => decode_pair(&fields, get("active")?, get("shadow")?, |active, shadow| {
            SearchProjectionGeneration::Validating { active, shadow }
        }),
        "rebuilding" if fields.len() == 3 => {
            let active = decode_optional(get("active")?)?
                .ok_or(SearchProjectionGenerationRepositoryError::CorruptedRecord)?;
            Ok(SearchProjectionGeneration::Rebuilding {
                active,
                shadow: decode_value(get("shadow")?)?,
            })
        }
        "recovery_required" => decode_pair(
            &fields,
            get("active")?,
            get("shadow")?,
            |active, failed_shadow| SearchProjectionGeneration::RecoveryRequired {
                active,
                failed_shadow,
            },
        ),
        _ => Err(SearchProjectionGenerationRepositoryError::CorruptedRecord),
    }
}

fn decode_pair(
    fields: &[(&str, &str)],
    active: &str,
    shadow: &str,
    make: impl FnOnce(Option<String>, String) -> SearchProjectionGeneration,
) -> Result<SearchProjectionGeneration, SearchProjectionGenerationRepositoryError> {
    if fields.len() != 3 {
        return Err(SearchProjectionGenerationRepositoryError::CorruptedRecord);
    }
    Ok(make(decode_optional(active)?, decode_value(shadow)?))
}

fn decode_optional(
    value: &str,
) -> Result<Option<String>, SearchProjectionGenerationRepositoryError> {
    if value == "-" {
        Ok(None)
    } else {
        decode_value(value).map(Some)
    }
}

fn decode_value(value: &str) -> Result<String, SearchProjectionGenerationRepositoryError> {
    let bytes = if value.len() % 2 == 0 {
        value
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| {
                let text = std::str::from_utf8(pair)
                    .map_err(|_| SearchProjectionGenerationRepositoryError::CorruptedRecord)?;
                u8::from_str_radix(text, 16)
                    .map_err(|_| SearchProjectionGenerationRepositoryError::CorruptedRecord)
            })
            .collect::<Result<Vec<_>, _>>()?
    } else {
        return Err(SearchProjectionGenerationRepositoryError::CorruptedRecord);
    };
    let value = String::from_utf8(bytes)
        .map_err(|_| SearchProjectionGenerationRepositoryError::CorruptedRecord)?;
    SearchProjectionGeneration::active(&value)
        .map_err(|_| SearchProjectionGenerationRepositoryError::CorruptedRecord)?;
    Ok(value)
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
