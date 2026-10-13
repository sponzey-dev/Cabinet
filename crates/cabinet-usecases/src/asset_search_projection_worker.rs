//! Guarded queue execution retains per-asset admission across live reload and durable
//! terminal readback. Rejected admission performs no queue, metadata or index effects.
use cabinet_domain::asset::AssetLifecycleState;
use cabinet_domain::asset_search_projection_work::{
    AssetSearchProjectionWorkEvent, AssetSearchProjectionWorkState,
};
use cabinet_ports::asset_metadata_catalog::{AssetMetadataCatalog, AssetMetadataCatalogError};
use cabinet_ports::asset_search_index::{AssetSearchError, AssetSearchProjectionWriter};
use cabinet_ports::asset_search_projection_work::{
    AssetSearchProjectionWorkRepository, AssetSearchProjectionWorkRepositoryError,
};

#[derive(Debug, Clone, Copy)]
pub struct AssetSearchProjectionWorkerPolicy {
    batch_limit: usize,
    max_attempts: u32,
}

impl AssetSearchProjectionWorkerPolicy {
    pub fn new(
        batch_limit: usize,
        max_attempts: u32,
    ) -> Result<Self, AssetSearchProjectionWorkerError> {
        if batch_limit == 0 || max_attempts == 0 {
            return Err(AssetSearchProjectionWorkerError::InvalidPolicy);
        }
        Ok(Self {
            batch_limit,
            max_attempts,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetSearchProjectionWorkerError {
    InvalidPolicy,
    RepositoryFailure,
    InvalidTransition,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AssetSearchProjectionWorkerOutput {
    ready: usize,
    retry_scheduled: usize,
    failed: usize,
    deferred: usize,
}

impl AssetSearchProjectionWorkerOutput {
    /// No admission or no longer resumable: no attempt was consumed.
    pub const fn deferred_count(self) -> usize {
        self.deferred
    }
    pub const fn ready_count(self) -> usize {
        self.ready
    }
    pub const fn retry_scheduled_count(self) -> usize {
        self.retry_scheduled
    }
    pub const fn failed_count(self) -> usize {
        self.failed
    }
}

pub struct RunAssetSearchProjectionWorkerUsecase {
    policy: AssetSearchProjectionWorkerPolicy,
}

impl RunAssetSearchProjectionWorkerUsecase {
    pub const fn new(policy: AssetSearchProjectionWorkerPolicy) -> Self {
        Self { policy }
    }

    pub fn execute<R, M, W>(
        &self,
        repository: &mut R,
        metadata: &M,
        writer: &mut W,
    ) -> Result<AssetSearchProjectionWorkerOutput, AssetSearchProjectionWorkerError>
    where
        R: AssetSearchProjectionWorkRepository,
        M: AssetMetadataCatalog,
        W: AssetSearchProjectionWriter,
    {
        self.execute_guarded(repository, metadata, writer, |_| Some(()))
    }

    /// The composing boundary supplies an authority lease after complete target scope
    /// validation, or None for no-write deferral. Discovery is advisory; live work is
    /// reloaded under that lease, which remains held through index effects and queue
    /// readback. Unguarded execute requires independently retained authority.
    pub fn execute_guarded<R, M, W, L>(
        &self,
        repository: &mut R,
        metadata: &M,
        writer: &mut W,
        mut admit: impl FnMut(
            &cabinet_domain::asset_search_projection_work::AssetSearchProjectionWork,
        ) -> Option<L>,
    ) -> Result<AssetSearchProjectionWorkerOutput, AssetSearchProjectionWorkerError>
    where
        R: AssetSearchProjectionWorkRepository,
        M: AssetMetadataCatalog,
        W: AssetSearchProjectionWriter,
    {
        let works = repository
            .list_resumable(self.policy.batch_limit)
            .map_err(map_repository_error)?;
        let mut output = AssetSearchProjectionWorkerOutput::default();
        for discovered in works {
            let Some(_lease) = admit(&discovered) else {
                output.deferred += 1;
                continue;
            };
            let Some(mut work) = repository.get(&discovered).map_err(map_repository_error)? else {
                output.deferred += 1;
                continue;
            };
            if work.idempotency_key() != discovered.idempotency_key() {
                return Err(AssetSearchProjectionWorkerError::RepositoryFailure);
            }
            if !work.state().is_resumable() {
                output.deferred += 1;
                continue;
            }
            if work.state() == AssetSearchProjectionWorkState::Indexing {
                let recovered = work
                    .transition(AssetSearchProjectionWorkEvent::Interrupted)
                    .map_err(|_| AssetSearchProjectionWorkerError::InvalidTransition)?;
                repository
                    .replace(recovered.clone(), AssetSearchProjectionWorkState::Indexing)
                    .map_err(map_repository_error)?;
                work = recovered;
            }
            let expected = work.state();
            let indexing = work
                .transition(AssetSearchProjectionWorkEvent::Start)
                .map_err(|_| AssetSearchProjectionWorkerError::InvalidTransition)?;
            repository
                .replace(indexing.clone(), expected)
                .map_err(map_repository_error)?;

            let event = match process(&indexing, metadata, writer) {
                ProcessResult::Succeeded => {
                    output.ready += 1;
                    AssetSearchProjectionWorkEvent::Succeeded
                }
                ProcessResult::PermanentFailure => {
                    output.failed += 1;
                    AssetSearchProjectionWorkEvent::Failed
                }
                ProcessResult::RetryableFailure
                    if indexing.attempt() >= self.policy.max_attempts =>
                {
                    output.failed += 1;
                    AssetSearchProjectionWorkEvent::Failed
                }
                ProcessResult::RetryableFailure => {
                    output.retry_scheduled += 1;
                    AssetSearchProjectionWorkEvent::RetryScheduled
                }
            };
            let final_work = indexing
                .transition(event)
                .map_err(|_| AssetSearchProjectionWorkerError::InvalidTransition)?;
            repository
                .replace(final_work.clone(), AssetSearchProjectionWorkState::Indexing)
                .map_err(map_repository_error)?;
            if repository.get(&final_work).map_err(map_repository_error)? != Some(final_work) {
                return Err(AssetSearchProjectionWorkerError::RepositoryFailure);
            }
        }
        Ok(output)
    }
}

enum ProcessResult {
    Succeeded,
    RetryableFailure,
    PermanentFailure,
}

fn process<M: AssetMetadataCatalog, W: AssetSearchProjectionWriter>(
    work: &cabinet_domain::asset_search_projection_work::AssetSearchProjectionWork,
    metadata: &M,
    writer: &mut W,
) -> ProcessResult {
    // Queue changes are advisory invalidations, not deletion authority. A delayed
    // tombstone must not remove the projection of a newly reimported same-hash asset.
    let result = match metadata.get(work.workspace_id(), work.asset_id()) {
        Ok(Some(record))
            if record.lifecycle() != AssetLifecycleState::Archived
                && record.lifecycle() != AssetLifecycleState::Missing =>
        {
            writer.upsert_asset_projection(work.workspace_id(), record)
        }
        Ok(_) => writer.delete_asset_projection(work.workspace_id(), work.asset_id()),
        Err(error) => return map_metadata_error(error),
    };
    map_writer_error(result)
}

fn map_writer_error(result: Result<(), AssetSearchError>) -> ProcessResult {
    match result {
        Ok(()) => ProcessResult::Succeeded,
        Err(AssetSearchError::StorageUnavailable) => ProcessResult::RetryableFailure,
        Err(_) => ProcessResult::PermanentFailure,
    }
}

fn map_metadata_error(error: AssetMetadataCatalogError) -> ProcessResult {
    match error {
        AssetMetadataCatalogError::StorageUnavailable => ProcessResult::RetryableFailure,
        _ => ProcessResult::PermanentFailure,
    }
}

fn map_repository_error(
    _: AssetSearchProjectionWorkRepositoryError,
) -> AssetSearchProjectionWorkerError {
    AssetSearchProjectionWorkerError::RepositoryFailure
}
