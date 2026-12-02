use cabinet_ports::asset_search_projection_recovery::AssetSearchProjectionRecoveryRepository;
use cabinet_ports::asset_search_projection_work::{
    AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepository,
};

/// Bounded canonical metadata snapshot and explicit rebuild-attempt identity.
pub struct EnqueueAssetSearchRebuildInput {
    workspace: cabinet_domain::workspace::WorkspaceId,
    records: Vec<cabinet_domain::asset::AssetCatalogRecord>,
    attempt: String,
    limit: usize,
}
impl EnqueueAssetSearchRebuildInput {
    pub fn new(
        workspace: cabinet_domain::workspace::WorkspaceId,
        records: Vec<cabinet_domain::asset::AssetCatalogRecord>,
        attempt: String,
        limit: usize,
    ) -> Self {
        Self {
            workspace,
            records,
            attempt,
            limit,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnqueueAssetSearchRebuildError {
    InvalidInput,
    QueueUnavailable,
    Conflict,
}

/// Caller retains workspace/store and validated reservation authority through enqueue/readback.
/// Returned identities are queue handoff evidence, not successful index rebuild certification.
pub struct EnqueueAssetSearchRebuildUsecase;
impl EnqueueAssetSearchRebuildUsecase {
    pub fn execute(
        &self,
        input: EnqueueAssetSearchRebuildInput,
        queue: &mut impl AssetSearchProjectionWorkRepository,
    ) -> Result<
        Vec<cabinet_domain::asset_search_projection_work::AssetSearchProjectionWork>,
        EnqueueAssetSearchRebuildError,
    > {
        use cabinet_domain::asset_search_projection_work::{
            AssetMetadataDigest, AssetSearchProjectionWork,
        };
        use sha2::{Digest, Sha256};
        use EnqueueAssetSearchRebuildError::{Conflict, InvalidInput, QueueUnavailable};
        if input.limit == 0
            || input.records.len() > input.limit
            || input.attempt.trim().is_empty()
            || input.attempt.len() > 256
        {
            return Err(InvalidInput);
        }
        let mut ids = std::collections::BTreeSet::new();
        let mut pending = Vec::with_capacity(input.records.len());
        for record in input.records {
            let metadata = record.metadata();
            if !ids.insert(metadata.id().as_str().to_owned()) {
                return Err(InvalidInput);
            }
            let mut hash = Sha256::new();
            // Length framing prevents arbitrary names/attempts from aliasing identities.
            for field in [
                "asset-search-rebuild-v1",
                input.attempt.as_str(),
                input.workspace.as_str(),
                metadata.id().as_str(),
                metadata.file_name().as_str(),
                metadata.media_type().as_str(),
            ] {
                hash.update((field.len() as u64).to_be_bytes());
                hash.update(field.as_bytes());
            }
            hash.update(metadata.byte_size().to_be_bytes());
            hash.update(record.version().to_be_bytes());
            hash.update(
                format!(
                    "{:?}/{:?}/{:?}",
                    record.lifecycle(),
                    record.preview(),
                    record.extraction()
                )
                .as_bytes(),
            );
            let digest = AssetMetadataDigest::from_sha256_hex(&format!("{:x}", hash.finalize()))
                .map_err(|_| InvalidInput)?;
            pending.push(AssetSearchProjectionWork::upsert(
                input.workspace.clone(),
                metadata.id().clone(),
                digest,
            ));
        }
        // Finish validation/read-only preflight before any enqueue effect.
        let mut expected = Vec::with_capacity(pending.len());
        for work in &pending {
            let current = queue.get(work).map_err(|_| QueueUnavailable)?;
            if let Some(current) = &current {
                if current.workspace_id() != work.workspace_id()
                    || current.asset_id() != work.asset_id()
                    || current.change() != work.change()
                {
                    return Err(Conflict);
                }
            }
            expected.push(current.unwrap_or_else(|| work.clone()));
        }
        for (work, expected) in pending.into_iter().zip(&expected) {
            queue.enqueue(work.clone()).map_err(|_| QueueUnavailable)?;
            if queue.get(&work).map_err(|_| QueueUnavailable)?.as_ref() != Some(expected) {
                return Err(Conflict);
            }
        }
        Ok(expected)
    }
}

/// Replays durable post-commit intents after the primary projection queue becomes available.
pub struct ReplayAssetSearchProjectionRecoveryUsecase;

impl ReplayAssetSearchProjectionRecoveryUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute<R, Q>(
        &self,
        limit: usize,
        recovery: &mut R,
        queue: &mut Q,
    ) -> ReplayAssetSearchProjectionRecoveryOutput
    where
        R: AssetSearchProjectionRecoveryRepository,
        Q: AssetSearchProjectionWorkRepository,
    {
        let pending = match recovery.list_pending(limit) {
            Ok(value) => value,
            Err(_) => return ReplayAssetSearchProjectionRecoveryOutput::queue_unavailable(),
        };
        let mut replayed = 0;
        let mut deferred = 0;
        for item in pending {
            match queue.enqueue(item.work().clone()) {
                Ok(AssetSearchProjectionEnqueueOutcome::Enqueued | AssetSearchProjectionEnqueueOutcome::AlreadyExists) => match item.complete().and_then(|completed| recovery.complete(completed).map_err(|_| cabinet_domain::asset_search_projection_work::AssetSearchProjectionWorkError::TerminalState)) {
                    Ok(()) => replayed += 1,
                    Err(_) => deferred += 1,
                },
                Err(_) => deferred += 1,
            }
        }
        ReplayAssetSearchProjectionRecoveryOutput {
            replayed,
            deferred,
            unavailable: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplayAssetSearchProjectionRecoveryOutput {
    replayed: usize,
    deferred: usize,
    unavailable: bool,
}
impl ReplayAssetSearchProjectionRecoveryOutput {
    const fn queue_unavailable() -> Self {
        Self {
            replayed: 0,
            deferred: 0,
            unavailable: true,
        }
    }
    pub const fn replayed(self) -> usize {
        self.replayed
    }
    pub const fn deferred(self) -> usize {
        self.deferred
    }
    pub const fn unavailable(self) -> bool {
        self.unavailable
    }
}
