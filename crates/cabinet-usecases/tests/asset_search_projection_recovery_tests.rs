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

fn rebuild_input(
    attempt: &str,
) -> cabinet_usecases::asset_search_projection_recovery::EnqueueAssetSearchRebuildInput {
    cabinet_usecases::asset_search_projection_recovery::EnqueueAssetSearchRebuildInput::new(
        WorkspaceId::new("workspace-1").unwrap(),
        vec![rebuild_record(ASSET)],
        attempt.into(),
        10,
    )
}

fn rebuild_record(id: &str) -> cabinet_domain::asset::AssetCatalogRecord {
    use cabinet_domain::asset::*;
    AssetCatalogRecord::new(
        AssetMetadata::new(
            AssetId::from_sha256_hex(id).unwrap(),
            AssetFileName::new("fixture.pdf").unwrap(),
            AssetMediaType::new("application/pdf").unwrap(),
            42,
        )
        .unwrap(),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap()
}

#[test]
fn rebuild_invalid_limit_quota_and_duplicate_ids_have_no_effects() {
    use cabinet_usecases::asset_search_projection_recovery::{
        EnqueueAssetSearchRebuildError, EnqueueAssetSearchRebuildInput,
        EnqueueAssetSearchRebuildUsecase,
    };
    for (records, limit) in [
        (vec![rebuild_record(ASSET)], 0),
        (
            vec![rebuild_record(ASSET), rebuild_record(&"a".repeat(64))],
            1,
        ),
        (vec![rebuild_record(ASSET), rebuild_record(ASSET)], 10),
    ] {
        let mut queue = FaultQueue::new(Some(ASSET.into()), None);
        assert_eq!(
            EnqueueAssetSearchRebuildUsecase.execute(
                EnqueueAssetSearchRebuildInput::new(
                    WorkspaceId::new("workspace-1").unwrap(),
                    records,
                    "attempt".into(),
                    limit
                ),
                &mut queue
            ),
            Err(EnqueueAssetSearchRebuildError::InvalidInput)
        );
        assert!(queue.inner.work.is_empty());
        assert_eq!(queue.enqueues, 0);
    }
}

#[test]
fn rebuild_late_preflight_failure_has_no_earlier_enqueue() {
    use cabinet_usecases::asset_search_projection_recovery::{
        EnqueueAssetSearchRebuildError, EnqueueAssetSearchRebuildInput,
        EnqueueAssetSearchRebuildUsecase,
    };
    let late = "a".repeat(64);
    let mut queue = FaultQueue::new(Some(late.clone()), None);
    assert_eq!(
        EnqueueAssetSearchRebuildUsecase.execute(
            EnqueueAssetSearchRebuildInput::new(
                WorkspaceId::new("workspace-1").unwrap(),
                vec![rebuild_record(ASSET), rebuild_record(&late)],
                "attempt".into(),
                10
            ),
            &mut queue
        ),
        Err(EnqueueAssetSearchRebuildError::QueueUnavailable)
    );
    assert!(queue.inner.work.is_empty());
    assert_eq!(queue.enqueues, 0);
}

#[test]
fn rebuild_partial_enqueue_failure_is_not_success_and_retry_is_nonduplicating() {
    use cabinet_usecases::asset_search_projection_recovery::{
        EnqueueAssetSearchRebuildError, EnqueueAssetSearchRebuildInput,
        EnqueueAssetSearchRebuildUsecase,
    };
    let input = || {
        EnqueueAssetSearchRebuildInput::new(
            WorkspaceId::new("workspace-1").unwrap(),
            vec![rebuild_record(ASSET), rebuild_record(&"a".repeat(64))],
            "attempt".into(),
            10,
        )
    };
    let mut queue = FaultQueue::new(None, Some(2));
    assert_eq!(
        EnqueueAssetSearchRebuildUsecase.execute(input(), &mut queue),
        Err(EnqueueAssetSearchRebuildError::QueueUnavailable)
    );
    assert_eq!(queue.inner.work.len(), 1);
    queue.fail_enqueue = None;
    assert_eq!(
        EnqueueAssetSearchRebuildUsecase
            .execute(input(), &mut queue)
            .unwrap()
            .len(),
        2
    );
    assert_eq!(queue.inner.work.len(), 2);
}

struct FaultQueue {
    inner: Queue,
    fail_read_asset: Option<String>,
    fail_enqueue: Option<usize>,
    enqueues: usize,
}
impl FaultQueue {
    fn new(fail_read_asset: Option<String>, fail_enqueue: Option<usize>) -> Self {
        Self {
            inner: Queue {
                work: vec![],
                suppress_write: false,
            },
            fail_read_asset,
            fail_enqueue,
            enqueues: 0,
        }
    }
}
impl AssetSearchProjectionWorkRepository for FaultQueue {
    fn enqueue(
        &mut self,
        work: AssetSearchProjectionWork,
    ) -> Result<AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepositoryError> {
        self.enqueues += 1;
        if self.fail_enqueue == Some(self.enqueues) {
            return Err(AssetSearchProjectionWorkRepositoryError::StorageUnavailable);
        }
        self.inner.enqueue(work)
    }
    fn get(
        &self,
        identity: &AssetSearchProjectionWork,
    ) -> Result<Option<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError> {
        if self.fail_read_asset.as_deref() == Some(identity.asset_id().as_str()) {
            return Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord);
        }
        self.inner.get(identity)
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

#[test]
fn rebuild_enqueue_is_attempt_scoped_and_retries_do_not_duplicate_work() {
    use cabinet_usecases::asset_search_projection_recovery::EnqueueAssetSearchRebuildUsecase;
    let mut queue = Queue {
        work: vec![],
        suppress_write: false,
    };
    let first = EnqueueAssetSearchRebuildUsecase
        .execute(rebuild_input("attempt-one"), &mut queue)
        .unwrap();
    assert_eq!(first.len(), 1);
    let retry = EnqueueAssetSearchRebuildUsecase
        .execute(rebuild_input("attempt-one"), &mut queue)
        .unwrap();
    assert_eq!(retry, first);
    assert_eq!(queue.work.len(), 1);
    let next = EnqueueAssetSearchRebuildUsecase
        .execute(rebuild_input("attempt-two"), &mut queue)
        .unwrap();
    assert_ne!(next[0].idempotency_key(), first[0].idempotency_key());
}

#[test]
fn rebuild_enqueue_rejects_acknowledged_missing_readback() {
    use cabinet_usecases::asset_search_projection_recovery::{
        EnqueueAssetSearchRebuildError, EnqueueAssetSearchRebuildUsecase,
    };
    let mut queue = Queue {
        work: vec![],
        suppress_write: true,
    };
    assert_eq!(
        EnqueueAssetSearchRebuildUsecase.execute(rebuild_input("attempt"), &mut queue),
        Err(EnqueueAssetSearchRebuildError::Conflict)
    );
}

#[test]
fn rebuild_retry_preserves_ready_checkpoint_but_new_attempt_gets_pending_work() {
    use cabinet_domain::asset_search_projection_work::{
        AssetSearchProjectionWorkEvent, AssetSearchProjectionWorkState,
    };
    use cabinet_usecases::asset_search_projection_recovery::EnqueueAssetSearchRebuildUsecase;
    let mut queue = Queue {
        work: vec![],
        suppress_write: false,
    };
    EnqueueAssetSearchRebuildUsecase
        .execute(rebuild_input("one"), &mut queue)
        .unwrap();
    queue.work[0] = queue.work[0]
        .transition(AssetSearchProjectionWorkEvent::Start)
        .unwrap()
        .transition(AssetSearchProjectionWorkEvent::Succeeded)
        .unwrap();
    let retry = EnqueueAssetSearchRebuildUsecase
        .execute(rebuild_input("one"), &mut queue)
        .unwrap();
    assert_eq!(retry[0].state(), AssetSearchProjectionWorkState::Ready);
    let next = EnqueueAssetSearchRebuildUsecase
        .execute(rebuild_input("two"), &mut queue)
        .unwrap();
    assert_eq!(next[0].state(), AssetSearchProjectionWorkState::Pending);
    assert_eq!(queue.work.len(), 2);
}

#[test]
fn rebuild_invalid_attempt_is_rejected_without_queue_writes() {
    use cabinet_usecases::asset_search_projection_recovery::{
        EnqueueAssetSearchRebuildError, EnqueueAssetSearchRebuildUsecase,
    };
    for attempt in [String::new(), " ".into(), "x".repeat(257)] {
        let mut queue = Queue {
            work: vec![],
            suppress_write: false,
        };
        assert_eq!(
            EnqueueAssetSearchRebuildUsecase.execute(rebuild_input(&attempt), &mut queue),
            Err(EnqueueAssetSearchRebuildError::InvalidInput)
        );
        assert!(queue.work.is_empty());
    }
}

#[test]
fn replay_marks_recovery_complete_when_queue_already_has_the_same_typed_work() {
    let item = AssetSearchProjectionRecovery::pending(AssetSearchProjectionWork::upsert(
        WorkspaceId::new("workspace-1").unwrap(),
        AssetId::from_sha256_hex(ASSET).unwrap(),
        AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap(),
    ));
    let mut recovery = Recovery { items: vec![item] };
    let mut queue = Queue {
        suppress_write: false,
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
    suppress_write: bool,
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
            if !self.suppress_write {
                self.work.push(work);
            }
            Ok(AssetSearchProjectionEnqueueOutcome::Enqueued)
        }
    }
    fn get(
        &self,
        identity: &AssetSearchProjectionWork,
    ) -> Result<Option<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError> {
        Ok(self
            .work
            .iter()
            .find(|work| work.idempotency_key() == identity.idempotency_key())
            .cloned())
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
