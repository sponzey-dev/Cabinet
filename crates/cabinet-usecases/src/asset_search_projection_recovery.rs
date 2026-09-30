use cabinet_ports::asset_search_projection_recovery::AssetSearchProjectionRecoveryRepository;
use cabinet_ports::asset_search_projection_work::{
    AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepository,
};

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
