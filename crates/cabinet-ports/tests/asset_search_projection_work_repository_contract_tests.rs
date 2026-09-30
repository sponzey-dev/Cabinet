use std::collections::BTreeMap;

use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_search_projection_work::{
    AssetMetadataDigest, AssetSearchProjectionWork, AssetSearchProjectionWorkState,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_search_projection_work::{
    AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepository,
    AssetSearchProjectionWorkRepositoryError,
};

const ASSET_ID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const DIGEST: &str = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

#[test]
fn asset_projection_work_repository_contract_preserves_idempotency_and_expected_state() {
    let mut repository = FakeRepository::default();
    let pending = work();
    assert_eq!(
        repository.enqueue(pending.clone()).unwrap(),
        AssetSearchProjectionEnqueueOutcome::Enqueued
    );
    assert_eq!(
        repository.enqueue(pending.clone()).unwrap(),
        AssetSearchProjectionEnqueueOutcome::AlreadyExists
    );

    let indexing = pending
        .transition(
            cabinet_domain::asset_search_projection_work::AssetSearchProjectionWorkEvent::Start,
        )
        .unwrap();
    repository
        .replace(indexing.clone(), AssetSearchProjectionWorkState::Pending)
        .unwrap();
    assert_eq!(repository.get(&pending).unwrap(), Some(indexing));
    assert_eq!(
        repository
            .replace(pending, AssetSearchProjectionWorkState::Pending)
            .unwrap_err(),
        AssetSearchProjectionWorkRepositoryError::Conflict
    );
}

#[derive(Default)]
struct FakeRepository {
    work: BTreeMap<String, AssetSearchProjectionWork>,
}

impl AssetSearchProjectionWorkRepository for FakeRepository {
    fn enqueue(
        &mut self,
        work: AssetSearchProjectionWork,
    ) -> Result<AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepositoryError> {
        let key = work.idempotency_key();
        if self.work.contains_key(&key) {
            return Ok(AssetSearchProjectionEnqueueOutcome::AlreadyExists);
        }
        self.work.insert(key, work);
        Ok(AssetSearchProjectionEnqueueOutcome::Enqueued)
    }

    fn get(
        &self,
        identity: &AssetSearchProjectionWork,
    ) -> Result<Option<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError> {
        Ok(self.work.get(&identity.idempotency_key()).cloned())
    }

    fn replace(
        &mut self,
        work: AssetSearchProjectionWork,
        expected_state: AssetSearchProjectionWorkState,
    ) -> Result<(), AssetSearchProjectionWorkRepositoryError> {
        let key = work.idempotency_key();
        let existing = self
            .work
            .get(&key)
            .ok_or(AssetSearchProjectionWorkRepositoryError::NotFound)?;
        if existing.state() != expected_state {
            return Err(AssetSearchProjectionWorkRepositoryError::Conflict);
        }
        self.work.insert(key, work);
        Ok(())
    }

    fn list_resumable(
        &self,
        limit: usize,
    ) -> Result<Vec<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError> {
        if limit == 0 {
            return Err(AssetSearchProjectionWorkRepositoryError::InvalidLimit);
        }
        Ok(self
            .work
            .values()
            .filter(|work| work.state().is_resumable())
            .take(limit)
            .cloned()
            .collect())
    }
}

fn work() -> AssetSearchProjectionWork {
    AssetSearchProjectionWork::upsert(
        WorkspaceId::new("workspace-1").unwrap(),
        AssetId::from_sha256_hex(ASSET_ID).unwrap(),
        AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap(),
    )
}
