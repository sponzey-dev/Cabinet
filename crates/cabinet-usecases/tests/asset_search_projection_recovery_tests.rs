use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_search_projection_work::{
    AssetMetadataDigest, AssetSearchProjectionRecovery, AssetSearchProjectionWork,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_search_projection_recovery::{
    AssetSearchProjectionRecoveryError, AssetSearchProjectionRecoveryRecordOutcome,
    AssetSearchProjectionRecoveryRepository,
};
use cabinet_ports::asset_search_projection_work::{
    AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepository,
    AssetSearchProjectionWorkRepositoryError,
};
use cabinet_usecases::asset_search_projection_recovery::ReplayAssetSearchProjectionRecoveryUsecase;

const ASSET: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const DIGEST: &str = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

#[test]
fn replay_marks_recovery_complete_when_queue_already_has_the_same_typed_work() {
    let item = AssetSearchProjectionRecovery::pending(AssetSearchProjectionWork::upsert(
        WorkspaceId::new("workspace-1").unwrap(),
        AssetId::from_sha256_hex(ASSET).unwrap(),
        AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap(),
    ));
    let mut recovery = Recovery { items: vec![item] };
    let mut queue = Queue {
        work: vec![recovery.items[0].work().clone()],
    };
    let output =
        ReplayAssetSearchProjectionRecoveryUsecase::new().execute(10, &mut recovery, &mut queue);
    assert_eq!(output.replayed(), 1);
    assert_eq!(output.deferred(), 0);
    assert_eq!(queue.work.len(), 1);
    assert!(recovery.items[0].is_completed());
}

struct Recovery {
    items: Vec<AssetSearchProjectionRecovery>,
}
impl AssetSearchProjectionRecoveryRepository for Recovery {
    fn record(
        &mut self,
        _: AssetSearchProjectionRecovery,
    ) -> Result<AssetSearchProjectionRecoveryRecordOutcome, AssetSearchProjectionRecoveryError>
    {
        unreachable!()
    }
    fn list_pending(
        &self,
        _: usize,
    ) -> Result<Vec<AssetSearchProjectionRecovery>, AssetSearchProjectionRecoveryError> {
        Ok(self
            .items
            .iter()
            .filter(|item| !item.is_completed())
            .cloned()
            .collect())
    }
    fn complete(
        &mut self,
        item: AssetSearchProjectionRecovery,
    ) -> Result<(), AssetSearchProjectionRecoveryError> {
        let current = self
            .items
            .iter_mut()
            .find(|current| current.idempotency_key() == item.idempotency_key())
            .unwrap();
        *current = item;
        Ok(())
    }
}
struct Queue {
    work: Vec<AssetSearchProjectionWork>,
}
impl AssetSearchProjectionWorkRepository for Queue {
    fn enqueue(
        &mut self,
        work: AssetSearchProjectionWork,
    ) -> Result<AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepositoryError> {
        if self
            .work
            .iter()
            .any(|current| current.idempotency_key() == work.idempotency_key())
        {
            Ok(AssetSearchProjectionEnqueueOutcome::AlreadyExists)
        } else {
            self.work.push(work);
            Ok(AssetSearchProjectionEnqueueOutcome::Enqueued)
        }
    }
    fn get(
        &self,
        _: &AssetSearchProjectionWork,
    ) -> Result<Option<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError> {
        unreachable!()
    }
    fn replace(
        &mut self,
        _: AssetSearchProjectionWork,
        _: cabinet_domain::asset_search_projection_work::AssetSearchProjectionWorkState,
    ) -> Result<(), AssetSearchProjectionWorkRepositoryError> {
        unreachable!()
    }
    fn list_resumable(
        &self,
        _: usize,
    ) -> Result<Vec<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError> {
        unreachable!()
    }
}
