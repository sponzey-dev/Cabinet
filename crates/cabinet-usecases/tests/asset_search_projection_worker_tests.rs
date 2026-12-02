use cabinet_domain::asset::{
    AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
    AssetMetadata, AssetPreviewCapability,
};
use cabinet_domain::asset_search_projection_work::{
    AssetMetadataDigest, AssetSearchProjectionWork, AssetSearchProjectionWorkState,
    AssetSearchTombstone,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_metadata_catalog::{
    AssetMetadataCatalog, AssetMetadataCatalogError, AssetMetadataPage, AssetMetadataPutOutcome,
};
use cabinet_ports::asset_search_index::{AssetSearchError, AssetSearchProjectionWriter};
use cabinet_ports::asset_search_projection_work::{
    AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepository,
    AssetSearchProjectionWorkRepositoryError,
};
use cabinet_usecases::asset_search_projection_worker::{
    AssetSearchProjectionWorkerPolicy, RunAssetSearchProjectionWorkerUsecase,
};

#[test]
fn asset_projection_worker_requires_a_typed_worker_contract() {
    let policy = AssetSearchProjectionWorkerPolicy::new(10, 3).expect("policy");
    let _worker = RunAssetSearchProjectionWorkerUsecase::new(policy);
}

#[test]
fn deferred_asset_admission_does_not_consume_work_or_write_projection() {
    let record = record();
    let pending = AssetSearchProjectionWork::upsert(
        WorkspaceId::new("workspace").unwrap(),
        record.metadata().id().clone(),
        AssetMetadataDigest::from_sha256_hex(&"a".repeat(64)).unwrap(),
    );
    let mut queue = Queue::new(vec![pending.clone()]);
    let mut writer = Writer::default();
    let output = RunAssetSearchProjectionWorkerUsecase::new(
        AssetSearchProjectionWorkerPolicy::new(10, 3).unwrap(),
    )
    .execute_guarded(&mut queue, &Metadata(Some(record)), &mut writer, |_| {
        None::<()>
    })
    .unwrap();
    assert_eq!(output.deferred_count(), 1);
    assert_eq!(queue.work, vec![pending]);
    assert_eq!((writer.upserts, writer.deletes), (0, 0));
}

#[test]
fn stale_tombstone_preserves_reimported_current_metadata() {
    let record = record();
    let mut queue = Queue::new(vec![AssetSearchProjectionWork::delete(
        WorkspaceId::new("workspace").unwrap(),
        record.metadata().id().clone(),
        AssetSearchTombstone::from_sha256_hex(&"b".repeat(64)).unwrap(),
    )]);
    let mut writer = Writer::default();
    let output = RunAssetSearchProjectionWorkerUsecase::new(
        AssetSearchProjectionWorkerPolicy::new(10, 3).unwrap(),
    )
    .execute_guarded(&mut queue, &Metadata(Some(record)), &mut writer, |_| {
        Some(())
    })
    .unwrap();
    assert_eq!(output.ready_count(), 1);
    assert_eq!((writer.upserts, writer.deletes), (1, 0));
}

#[test]
fn worker_reconciles_upsert_and_tombstone_from_current_metadata_without_catalog_scan() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let record = record();
    let asset = record.metadata().id().clone();
    let mut repository = Queue::new(vec![
        AssetSearchProjectionWork::upsert(
            workspace.clone(),
            asset.clone(),
            AssetMetadataDigest::from_sha256_hex(&"a".repeat(64)).unwrap(),
        ),
        AssetSearchProjectionWork::delete(
            workspace.clone(),
            asset.clone(),
            AssetSearchTombstone::from_sha256_hex(&"b".repeat(64)).unwrap(),
        ),
    ]);
    let metadata = Metadata(Some(record));
    let mut writer = Writer::default();

    let output = RunAssetSearchProjectionWorkerUsecase::new(
        AssetSearchProjectionWorkerPolicy::new(10, 3).unwrap(),
    )
    .execute(&mut repository, &metadata, &mut writer)
    .unwrap();

    assert_eq!(output.ready_count(), 2);
    assert_eq!(writer.upserts, 2);
    assert_eq!(writer.deletes, 0);
    assert!(
        repository
            .work
            .iter()
            .all(|work| work.state() == AssetSearchProjectionWorkState::Ready)
    );
}

#[test]
fn absent_current_metadata_removes_projection_for_upsert_and_tombstone() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let asset = record().metadata().id().clone();
    let mut queue = Queue::new(vec![
        AssetSearchProjectionWork::upsert(
            workspace.clone(),
            asset.clone(),
            AssetMetadataDigest::from_sha256_hex(&"a".repeat(64)).unwrap(),
        ),
        AssetSearchProjectionWork::delete(
            workspace,
            asset,
            AssetSearchTombstone::from_sha256_hex(&"b".repeat(64)).unwrap(),
        ),
    ]);
    let mut writer = Writer::default();
    let output = RunAssetSearchProjectionWorkerUsecase::new(
        AssetSearchProjectionWorkerPolicy::new(10, 3).unwrap(),
    )
    .execute(&mut queue, &Metadata(None), &mut writer)
    .unwrap();
    assert_eq!(output.ready_count(), 2);
    assert_eq!((writer.upserts, writer.deletes), (0, 2));
}

#[test]
fn worker_retries_transient_writer_failure_without_marking_work_ready() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let record = record();
    let mut repository = Queue::new(vec![AssetSearchProjectionWork::upsert(
        workspace,
        record.metadata().id().clone(),
        AssetMetadataDigest::from_sha256_hex(&"a".repeat(64)).unwrap(),
    )]);
    let metadata = Metadata(Some(record));
    let mut writer = Writer {
        fail: true,
        ..Writer::default()
    };

    let output = RunAssetSearchProjectionWorkerUsecase::new(
        AssetSearchProjectionWorkerPolicy::new(10, 3).unwrap(),
    )
    .execute(&mut repository, &metadata, &mut writer)
    .unwrap();

    assert_eq!(output.retry_scheduled_count(), 1);
    assert_eq!(
        repository.work[0].state(),
        AssetSearchProjectionWorkState::RetryScheduled
    );
}

struct Metadata(Option<AssetCatalogRecord>);

impl AssetMetadataCatalog for Metadata {
    fn put(
        &mut self,
        _: &WorkspaceId,
        _: AssetCatalogRecord,
    ) -> Result<AssetMetadataPutOutcome, AssetMetadataCatalogError> {
        unreachable!()
    }
    fn get(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<Option<AssetCatalogRecord>, AssetMetadataCatalogError> {
        Ok(self.0.clone())
    }
    fn list(
        &self,
        _: &WorkspaceId,
        _: Option<&str>,
        _: usize,
    ) -> Result<AssetMetadataPage, AssetMetadataCatalogError> {
        unreachable!()
    }
}

struct Queue {
    work: Vec<AssetSearchProjectionWork>,
}

impl Queue {
    fn new(work: Vec<AssetSearchProjectionWork>) -> Self {
        Self { work }
    }
}

impl AssetSearchProjectionWorkRepository for Queue {
    fn enqueue(
        &mut self,
        _: AssetSearchProjectionWork,
    ) -> Result<AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepositoryError> {
        unreachable!()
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
        work: AssetSearchProjectionWork,
        expected: AssetSearchProjectionWorkState,
    ) -> Result<(), AssetSearchProjectionWorkRepositoryError> {
        let Some(current) = self
            .work
            .iter_mut()
            .find(|current| current.idempotency_key() == work.idempotency_key())
        else {
            return Err(AssetSearchProjectionWorkRepositoryError::NotFound);
        };
        if current.state() != expected {
            return Err(AssetSearchProjectionWorkRepositoryError::Conflict);
        }
        *current = work;
        Ok(())
    }
    fn list_resumable(
        &self,
        _: usize,
    ) -> Result<Vec<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError> {
        Ok(self
            .work
            .iter()
            .filter(|work| work.state().is_resumable())
            .cloned()
            .collect())
    }
}

#[derive(Default)]
struct Writer {
    upserts: usize,
    deletes: usize,
    fail: bool,
}

impl AssetSearchProjectionWriter for Writer {
    fn upsert_asset_projection(
        &mut self,
        _: &WorkspaceId,
        _: AssetCatalogRecord,
    ) -> Result<(), AssetSearchError> {
        self.upserts += 1;
        if self.fail {
            Err(AssetSearchError::StorageUnavailable)
        } else {
            Ok(())
        }
    }
    fn delete_asset_projection(
        &mut self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<(), AssetSearchError> {
        self.deletes += 1;
        Ok(())
    }
}

fn record() -> AssetCatalogRecord {
    let id = AssetId::from_sha256_hex(&"c".repeat(64)).unwrap();
    AssetCatalogRecord::new(
        AssetMetadata::new(
            id,
            AssetFileName::new("manual.pdf").unwrap(),
            AssetMediaType::new("application/pdf").unwrap(),
            1,
        )
        .unwrap(),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap()
}
