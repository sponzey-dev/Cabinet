use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_search_projection_work_repository::DurableAssetSearchProjectionWorkRepository;
use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_search_projection_work::{
    AssetMetadataDigest, AssetSearchProjectionWork, AssetSearchProjectionWorkEvent,
    AssetSearchProjectionWorkState,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_search_projection_work::{
    AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepository,
    AssetSearchProjectionWorkRepositoryError,
};

const ASSET_ID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const DIGEST: &str = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

#[test]
fn durable_asset_search_work_survives_restart_and_preserves_guarded_state() {
    let temp = TempRoot::new("restart");
    let pending = work();
    let mut writer = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
    assert_eq!(
        writer.enqueue(pending.clone()).unwrap(),
        AssetSearchProjectionEnqueueOutcome::Enqueued
    );
    let indexing = pending
        .transition(AssetSearchProjectionWorkEvent::Start)
        .unwrap();
    writer
        .replace(indexing.clone(), AssetSearchProjectionWorkState::Pending)
        .unwrap();
    drop(writer);

    let reader = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
    assert_eq!(reader.get(&pending).unwrap(), Some(indexing.clone()));
    assert_eq!(reader.list_resumable(10).unwrap(), vec![indexing]);
}

#[test]
fn durable_asset_search_work_rejects_corrupt_records_without_returning_them() {
    let temp = TempRoot::new("corrupt");
    let records = temp.path.join("operations").join("asset-search");
    fs::create_dir_all(&records).unwrap();
    fs::write(records.join("corrupt.work"), "schema\t999\n").unwrap();

    let error = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone())
        .list_resumable(10)
        .unwrap_err();
    assert_eq!(
        error,
        AssetSearchProjectionWorkRepositoryError::UnsupportedSchema
    );
}

fn work() -> AssetSearchProjectionWork {
    AssetSearchProjectionWork::upsert(
        WorkspaceId::new("workspace-1").unwrap(),
        AssetId::from_sha256_hex(ASSET_ID).unwrap(),
        AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap(),
    )
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sponzey-cabinet-asset-work-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
