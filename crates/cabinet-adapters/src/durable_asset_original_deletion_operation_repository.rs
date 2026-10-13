//! Durable deletion journals also serve as asset reservations: nonterminal records reserve
//! their target, and an atomic Completed replacement resolves it without a second pointer write.
//! A separate journal OS claim protects complete scans and compare-and-replace across runtimes.
//! Whole-store migration additionally excludes all journal workspace writers and retains
//! bounded, complete no-active-reservation authority through the caller's effects.

use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionCheckpoint as Checkpoint, AssetOriginalDeletionEvent as Event,
    AssetOriginalDeletionOperation as Operation, AssetOriginalDeletionOperationId as OperationId,
    AssetOriginalDeletionState as State,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_original_deletion_operation_repository::{
    AssetOriginalDeletionOperationRepository,
    AssetOriginalDeletionOperationRepositoryError as Error,
    AssetOriginalDeletionReservationOutcome as Outcome,
};
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimPort,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::local_atomic_file::write_text_atomically;
use crate::local_workspace_mutation_claim::{LocalStoreMutationGuard, LocalWorkspaceMutationClaim};

const SCHEMA: u32 = 1;
const MAX_RECORD_BYTES: u64 = 16 * 1024;

/// Checksummed, schema-validated journals; errors never imply a free asset reservation.
#[derive(Debug, Clone)]
pub struct DurableAssetOriginalDeletionOperationRepository {
    app_data_root: PathBuf,
}

impl DurableAssetOriginalDeletionOperationRepository {
    /// Accepts the bootstrap-owned app root; no environment or filesystem access at construction.
    pub fn new(app_data_root: PathBuf) -> Self {
        Self { app_data_root }
    }

    /// Builds an unforgeable read-only reservation view only after complete store
    /// validation. The view owns journal exclusion; callers separately retain app-store
    /// exclusion across canonical effects. This does not certify zero asset references.
    pub fn acquire_no_active_store_snapshot(
        &self,
        root_guard: &LocalStoreMutationGuard,
        limit: usize,
    ) -> Result<NoActiveAssetDeletionSnapshot, Error> {
        let journal = self.acquire_store_snapshot_guard(root_guard, limit)?;
        Ok(NoActiveAssetDeletionSnapshot {
            repository: self.clone(),
            _journal: journal,
        })
    }

    /// Under the caller's exclusive app-store proof, excludes journal writers and
    /// verifies the complete bounded journal store contains no active reservation.
    /// Retain the returned gate through whole-store effects; corrupt, disappearing,
    /// redirected, over-limit or active records authorize no migration writes.
    /// This does not certify that any individual asset has zero current references.
    pub fn acquire_store_snapshot_guard(
        &self,
        root_guard: &LocalStoreMutationGuard,
        limit: usize,
    ) -> Result<LocalStoreMutationGuard, Error> {
        self.visit_store_records(root_guard, limit, |operation| {
            if !operation.state().is_terminal() {
                return Err(Error::AssetReserved);
            }
            Ok(())
        })
    }

    fn visit_store_records(
        &self,
        root_guard: &LocalStoreMutationGuard,
        limit: usize,
        mut visit: impl FnMut(Operation) -> Result<(), Error>,
    ) -> Result<LocalStoreMutationGuard, Error> {
        if limit == 0 {
            return Err(Error::InvalidLimit);
        }
        if !root_guard.matches(&LocalWorkspaceMutationClaim::new(
            self.app_data_root.clone(),
        )) {
            return Err(Error::Conflict);
        }
        for path in [
            self.app_data_root.join("operations"),
            self.root(),
            self.root().join("records"),
        ] {
            match fs::symlink_metadata(path) {
                Ok(metadata) if !metadata.is_dir() || metadata.file_type().is_symlink() => {
                    return Err(Error::CorruptedRecord);
                }
                Ok(_) => (),
                Err(error) if error.kind() == ErrorKind::NotFound => (),
                Err(_) => return Err(Error::StorageUnavailable),
            }
        }
        let guard = self
            .claim()
            .acquire_store_exclusive()
            .map_err(map_claim_error)?;
        let directories = match fs::read_dir(self.root().join("records")) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(guard),
            Err(_) => return Err(Error::StorageUnavailable),
        };
        let mut members = 0usize;
        for directory in directories {
            members += 1;
            if members > limit {
                return Err(Error::LimitExceeded);
            }
            let directory = directory.map_err(|_| Error::StorageUnavailable)?;
            let metadata =
                fs::symlink_metadata(directory.path()).map_err(|_| Error::StorageUnavailable)?;
            let name = directory.file_name();
            let name = name.to_str().ok_or(Error::CorruptedRecord)?;
            if !metadata.is_dir()
                || metadata.file_type().is_symlink()
                || name.len() != 64
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return Err(Error::CorruptedRecord);
            }
            for entry in fs::read_dir(directory.path()).map_err(|_| Error::StorageUnavailable)? {
                members += 1;
                if members > limit {
                    return Err(Error::LimitExceeded);
                }
                let path = entry.map_err(|_| Error::StorageUnavailable)?.path();
                let name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .ok_or(Error::CorruptedRecord)?;
                if name.contains(".delete.tmp.") {
                    let metadata =
                        fs::symlink_metadata(&path).map_err(|_| Error::StorageUnavailable)?;
                    if !metadata.is_file() || metadata.file_type().is_symlink() {
                        return Err(Error::CorruptedRecord);
                    }
                    continue;
                }
                if path.extension().and_then(|extension| extension.to_str()) != Some("delete") {
                    return Err(Error::CorruptedRecord);
                }
                let operation = read_record(&path)?.ok_or(Error::StorageUnavailable)?;
                if self.record_path(operation.workspace_id(), operation.operation_id()) != path {
                    return Err(Error::CorruptedRecord);
                }
                visit(operation)?;
            }
        }
        Ok(guard)
    }

    /// Discovers journal-only workspaces under the caller's exact, retained app-root
    /// exclusion. Validates every committed record before returning any candidates.
    /// The journal scan gate is released before workspace recovery reacquires it.
    pub fn discover_active_workspaces_complete(
        &self,
        root_guard: &LocalStoreMutationGuard,
        limit: usize,
    ) -> Result<Vec<WorkspaceId>, Error> {
        let mut workspaces = std::collections::BTreeMap::new();
        let mut reservations = std::collections::HashSet::new();
        let _journal = self.visit_store_records(root_guard, limit, |operation| {
            if !operation.state().is_terminal() {
                let key = (operation.workspace_id().as_str().to_owned(),
                    operation.asset_id().as_str().to_owned());
                if !reservations.insert(key) {
                    return Err(Error::CorruptedRecord);
                }
                workspaces.insert(operation.workspace_id().as_str().to_owned(),
                    operation.workspace_id().clone());
            }
            Ok(())
        })?;
        Ok(workspaces.into_values().collect())
    }

    fn root(&self) -> PathBuf {
        self.app_data_root
            .join("operations")
            .join("asset-original-deletion")
    }
    fn records_root(&self, workspace: &WorkspaceId) -> PathBuf {
        self.root()
            .join("records")
            .join(digest(workspace.as_str().as_bytes()))
    }
    fn record_path(&self, workspace: &WorkspaceId, operation: &OperationId) -> PathBuf {
        self.records_root(workspace)
            .join(format!("{}.delete", digest(operation.as_str().as_bytes())))
    }
    fn claim(&self) -> LocalWorkspaceMutationClaim {
        LocalWorkspaceMutationClaim::serialization_only(self.root())
    }

    fn check_namespace(&self, workspace: &WorkspaceId) -> Result<(), Error> {
        for path in [
            self.root(),
            self.root().join("records"),
            self.records_root(workspace),
        ] {
            match fs::symlink_metadata(path) {
                Ok(metadata) if !metadata.is_dir() || metadata.file_type().is_symlink() => {
                    return Err(Error::CorruptedRecord);
                }
                Ok(_) => (),
                Err(error) if error.kind() == ErrorKind::NotFound => (),
                Err(_) => return Err(Error::StorageUnavailable),
            }
        }
        Ok(())
    }

    fn read_scoped(
        &self,
        workspace: &WorkspaceId,
        id: &OperationId,
    ) -> Result<Option<Operation>, Error> {
        let path = self.record_path(workspace, id);
        let operation = read_record(&path)?;
        if let Some(value) = &operation {
            if value.workspace_id() != workspace || value.operation_id() != id {
                return Err(Error::CorruptedRecord);
            }
        }
        Ok(operation)
    }

    // Caller owns the journal claim; no missing, malformed, or disappearing member is skipped.
    fn read_all(&self, workspace: &WorkspaceId) -> Result<Vec<Operation>, Error> {
        let entries = match fs::read_dir(self.records_root(workspace)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(Error::StorageUnavailable),
        };
        let mut paths = entries
            .map(|entry| {
                entry
                    .map(|entry| entry.path())
                    .map_err(|_| Error::StorageUnavailable)
            })
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let mut records = Vec::new();
        for path in paths {
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or(Error::CorruptedRecord)?;
            if name.contains(".delete.tmp.") {
                let metadata =
                    fs::symlink_metadata(&path).map_err(|_| Error::StorageUnavailable)?;
                if !metadata.is_file() || metadata.file_type().is_symlink() {
                    return Err(Error::CorruptedRecord);
                }
                continue;
            } // uncommitted atomic staging files
            if path.extension().and_then(|value| value.to_str()) != Some("delete") {
                return Err(Error::CorruptedRecord);
            }
            let operation = read_record(&path)?.ok_or(Error::StorageUnavailable)?;
            if operation.workspace_id() != workspace
                || self.record_path(workspace, operation.operation_id()) != path
            {
                return Err(Error::CorruptedRecord);
            }
            records.push(operation);
        }
        Ok(records)
    }

    fn write_record(&self, operation: &Operation) -> Result<(), Error> {
        let content = encode(operation)?;
        if content.len() as u64 > MAX_RECORD_BYTES {
            return Err(Error::CorruptedRecord);
        }
        let path = self.record_path(operation.workspace_id(), operation.operation_id());
        let parent = path.parent().ok_or(Error::StorageUnavailable)?;
        fs::create_dir_all(parent).map_err(|_| Error::StorageUnavailable)?;
        self.check_namespace(operation.workspace_id())?;
        write_text_atomically(&path, content).map_err(|_| Error::StorageUnavailable)?;
        // Atomic rename alone does not durably publish its directory entry. Sync every newly
        // created namespace ancestor through the already-owned app-data root before success.
        for directory in parent.ancestors() {
            File::open(directory)
                .and_then(|file| file.sync_all())
                .map_err(|_| Error::StorageUnavailable)?;
            if directory == self.app_data_root {
                break;
            }
        }
        Ok(())
    }
}

/// Complete no-active reservation evidence retaining its exclusive journal lease.
/// Private fields prevent constructing this from namespace equality or a generic lock.
/// Mutation methods fail closed; this view is only for guarded maintenance admission.
pub struct NoActiveAssetDeletionSnapshot {
    repository: DurableAssetOriginalDeletionOperationRepository,
    _journal: LocalStoreMutationGuard,
}

impl NoActiveAssetDeletionSnapshot {
    /// Checks the exact bootstrap namespace without I/O or path normalization.
    pub fn matches(&self, claims: &LocalWorkspaceMutationClaim) -> bool {
        LocalWorkspaceMutationClaim::new(self.repository.app_data_root.clone())
            .shares_authority_with(claims)
    }
}

impl AssetOriginalDeletionOperationRepository for NoActiveAssetDeletionSnapshot {
    fn reserve(&mut self, _: Operation) -> Result<Outcome, Error> {
        Err(Error::Conflict)
    }
    fn get(&self, workspace: &WorkspaceId, id: &OperationId) -> Result<Option<Operation>, Error> {
        self.repository.check_namespace(workspace)?;
        self.repository.read_scoped(workspace, id)
    }
    fn active_for_asset(&self, _: &WorkspaceId, _: &AssetId) -> Result<Option<Operation>, Error> {
        Ok(None)
    }
    fn replace(
        &mut self,
        _: &WorkspaceId,
        _: &OperationId,
        _: Operation,
        _: State,
    ) -> Result<(), Error> {
        Err(Error::Conflict)
    }
    fn list_active(&self, _: &WorkspaceId, limit: usize) -> Result<Vec<Operation>, Error> {
        if limit == 0 {
            return Err(Error::InvalidLimit);
        }
        // The complete store scan succeeded before construction, and the owned
        // exclusive journal gate prevents every participating reservation writer.
        // No nested claim or partial per-workspace scan can weaken that evidence.
        Ok(Vec::new())
    }
}

impl AssetOriginalDeletionOperationRepository for DurableAssetOriginalDeletionOperationRepository {
    fn reserve(&mut self, operation: Operation) -> Result<Outcome, Error> {
        if operation.state() != State::Reserving {
            return Err(Error::Conflict);
        }
        self.check_namespace(operation.workspace_id())?;
        let claim = self.claim();
        let _lease = claim
            .acquire(operation.workspace_id())
            .map_err(map_claim_error)?;
        self.check_namespace(operation.workspace_id())?;
        let records = self.read_all(operation.workspace_id())?;
        if let Some(current) = records
            .iter()
            .find(|current| current.operation_id() == operation.operation_id())
        {
            return if same_facts(current, &operation) {
                Ok(Outcome::AlreadyReserved)
            } else {
                Err(Error::Conflict)
            };
        }
        if records.iter().any(|current| {
            current.asset_id() == operation.asset_id() && !current.state().is_terminal()
        }) {
            return Err(Error::AssetReserved);
        }
        self.write_record(&operation)?;
        Ok(Outcome::Reserved)
    }

    fn get(&self, workspace: &WorkspaceId, id: &OperationId) -> Result<Option<Operation>, Error> {
        self.check_namespace(workspace)?;
        let claim = self.claim();
        let _lease = claim.acquire(workspace).map_err(map_claim_error)?;
        self.check_namespace(workspace)?;
        self.read_scoped(workspace, id)
    }

    fn active_for_asset(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<Option<Operation>, Error> {
        self.check_namespace(workspace)?;
        let claim = self.claim();
        let _lease = claim.acquire(workspace).map_err(map_claim_error)?;
        self.check_namespace(workspace)?;
        let active = self
            .read_all(workspace)?
            .into_iter()
            .filter(|operation| operation.asset_id() == asset && !operation.state().is_terminal())
            .collect::<Vec<_>>();
        if active.len() > 1 {
            return Err(Error::CorruptedRecord);
        }
        Ok(active.into_iter().next())
    }

    fn replace(
        &mut self,
        workspace: &WorkspaceId,
        id: &OperationId,
        operation: Operation,
        expected_state: State,
    ) -> Result<(), Error> {
        if operation.workspace_id() != workspace || operation.operation_id() != id {
            return Err(Error::Conflict);
        }
        self.check_namespace(workspace)?;
        let claim = self.claim();
        let _lease = claim.acquire(workspace).map_err(map_claim_error)?;
        self.check_namespace(workspace)?;
        let current = self.read_scoped(workspace, id)?.ok_or(Error::NotFound)?;
        if current.state() != expected_state
            || !same_facts(&current, &operation)
            || !valid_replacement(&current, &operation)
        {
            return Err(Error::Conflict);
        }
        self.write_record(&operation)
    }

    fn list_active(&self, workspace: &WorkspaceId, limit: usize) -> Result<Vec<Operation>, Error> {
        if limit == 0 {
            return Err(Error::InvalidLimit);
        }
        self.check_namespace(workspace)?;
        let claim = self.claim();
        let _lease = claim.acquire(workspace).map_err(map_claim_error)?;
        self.check_namespace(workspace)?;
        let records = self.read_all(workspace)?;
        let active = records
            .into_iter()
            .filter(|operation| !operation.state().is_terminal())
            .collect::<Vec<_>>();
        if active.len() > limit {
            return Err(Error::LimitExceeded);
        }
        // A duplicated active target is corruption, not a partial/ambiguous recovery list.
        let mut targets = std::collections::HashSet::new();
        if active
            .iter()
            .any(|operation| !targets.insert(operation.asset_id().as_str()))
        {
            return Err(Error::CorruptedRecord);
        }
        Ok(active)
    }
}

fn map_claim_error(error: WorkspaceMutationClaimError) -> Error {
    match error {
        WorkspaceMutationClaimError::Conflict => Error::Conflict,
        WorkspaceMutationClaimError::CorruptedLock => Error::CorruptedRecord,
        WorkspaceMutationClaimError::StorageUnavailable => Error::StorageUnavailable,
    }
}
fn same_facts(first: &Operation, second: &Operation) -> bool {
    first.operation_id() == second.operation_id()
        && first.workspace_id() == second.workspace_id()
        && first.asset_id() == second.asset_id()
        && first.expected_asset_version() == second.expected_asset_version()
}
fn valid_replacement(current: &Operation, replacement: &Operation) -> bool {
    if current == replacement {
        return true;
    }
    [
        Event::ReservationPersisted,
        Event::ObjectDeleted,
        Event::MetadataRemoved,
        Event::SearchTombstoneEnqueued,
        Event::ReadbackMatched,
        Event::ReservationCleared,
        Event::SideEffectUncertain,
        Event::RetryRequested,
        Event::ResumeAtReservation,
        Event::ResumeAtObjectDeletion,
        Event::ResumeAtMetadataRemoval,
        Event::ResumeAtSearchReconciliation,
        Event::ResumeAtReadback,
        Event::ResumeAtFinalization,
        Event::ResumeReferencesFound,
        Event::ResumeValidationFailed,
    ]
    .into_iter()
    .any(|event| {
        let mut candidate = current.clone();
        candidate.apply(event).is_ok() && &candidate == replacement
    })
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    schema: u32,
    checksum: String,
    payload: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    operation: String,
    workspace: String,
    asset: String,
    version: u32,
    state: String,
    checkpoint: Option<String>,
}

fn encode(operation: &Operation) -> Result<String, Error> {
    let payload = serde_json::to_string(&Record {
        operation: operation.operation_id().as_str().to_string(),
        workspace: operation.workspace_id().as_str().to_string(),
        asset: operation.asset_id().as_str().to_string(),
        version: operation.expected_asset_version(),
        state: state_name(operation.state()).to_string(),
        checkpoint: operation
            .resume_checkpoint()
            .map(|value| checkpoint_name(value).to_string()),
    })
    .map_err(|_| Error::CorruptedRecord)?;
    serde_json::to_string(&Envelope {
        schema: SCHEMA,
        checksum: digest(payload.as_bytes()),
        payload,
    })
    .map_err(|_| Error::CorruptedRecord)
}
fn read_record(path: &Path) -> Result<Option<Operation>, Error> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(Error::StorageUnavailable),
    };
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > MAX_RECORD_BYTES
    {
        return Err(Error::CorruptedRecord);
    }
    let mut content = Vec::new();
    File::open(path)
        .map_err(|_| Error::StorageUnavailable)?
        .take(MAX_RECORD_BYTES + 1)
        .read_to_end(&mut content)
        .map_err(|_| Error::StorageUnavailable)?;
    if content.len() as u64 > MAX_RECORD_BYTES {
        return Err(Error::CorruptedRecord);
    }
    let envelope: Envelope =
        serde_json::from_slice(&content).map_err(|_| Error::CorruptedRecord)?;
    if envelope.schema != SCHEMA {
        return Err(Error::UnsupportedSchema);
    }
    if envelope.checksum != digest(envelope.payload.as_bytes()) {
        return Err(Error::CorruptedRecord);
    }
    let record: Record =
        serde_json::from_str(&envelope.payload).map_err(|_| Error::CorruptedRecord)?;
    let id = OperationId::new(&record.operation).map_err(|_| Error::CorruptedRecord)?;
    let workspace = WorkspaceId::new(&record.workspace).map_err(|_| Error::CorruptedRecord)?;
    let asset = AssetId::from_sha256_hex(&record.asset).map_err(|_| Error::CorruptedRecord)?;
    if id.as_str() != record.operation
        || workspace.as_str() != record.workspace
        || asset.as_str() != record.asset
    {
        return Err(Error::CorruptedRecord);
    }
    let state = decode_state(&record.state)?;
    let checkpoint = record
        .checkpoint
        .as_deref()
        .map(decode_checkpoint)
        .transpose()?;
    Operation::restore(id, workspace, asset, record.version, state, checkpoint)
        .map(Some)
        .map_err(|_| Error::CorruptedRecord)
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn state_name(state: State) -> &'static str {
    match state {
        State::Requested => "requested",
        State::Validating => "validating",
        State::Reserving => "reserving",
        State::DeletingObject => "deleting_object",
        State::RemovingMetadata => "removing_metadata",
        State::ReconcilingSearch => "reconciling_search",
        State::Verifying => "verifying",
        State::Finalizing => "finalizing",
        State::RecoveryRequired => "recovery_required",
        State::Resuming => "resuming",
        State::Completed => "completed",
        State::BlockedReferenced => "blocked_referenced",
        State::Conflict => "conflict",
        State::Failed => "failed",
    }
}
fn decode_state(value: &str) -> Result<State, Error> {
    match value {
        "reserving" => Ok(State::Reserving),
        "deleting_object" => Ok(State::DeletingObject),
        "removing_metadata" => Ok(State::RemovingMetadata),
        "reconciling_search" => Ok(State::ReconcilingSearch),
        "verifying" => Ok(State::Verifying),
        "finalizing" => Ok(State::Finalizing),
        "recovery_required" => Ok(State::RecoveryRequired),
        "resuming" => Ok(State::Resuming),
        "completed" => Ok(State::Completed),
        _ => Err(Error::CorruptedRecord),
    }
}
fn checkpoint_name(value: Checkpoint) -> &'static str {
    match value {
        Checkpoint::Reserving => "reserving",
        Checkpoint::DeletingObject => "deleting_object",
        Checkpoint::RemovingMetadata => "removing_metadata",
        Checkpoint::ReconcilingSearch => "reconciling_search",
        Checkpoint::Verifying => "verifying",
        Checkpoint::Finalizing => "finalizing",
    }
}
fn decode_checkpoint(value: &str) -> Result<Checkpoint, Error> {
    match value {
        "reserving" => Ok(Checkpoint::Reserving),
        "deleting_object" => Ok(Checkpoint::DeletingObject),
        "removing_metadata" => Ok(Checkpoint::RemovingMetadata),
        "reconciling_search" => Ok(Checkpoint::ReconcilingSearch),
        "verifying" => Ok(Checkpoint::Verifying),
        "finalizing" => Ok(Checkpoint::Finalizing),
        _ => Err(Error::CorruptedRecord),
    }
}
