use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_search_projection_recovery_repository::DurableAssetSearchProjectionRecoveryRepository;
use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_search_projection_work::{
    AssetMetadataDigest, AssetSearchProjectionRecovery, AssetSearchProjectionWork,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_search_projection_recovery::{
    AssetSearchProjectionRecoveryRecordOutcome, AssetSearchProjectionRecoveryRepository,
};

const ASSET_ID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const DIGEST: &str = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

#[test]
fn durable_recovery_survives_restart_is_idempotent_and_completes_once() {
    let temp = TempRoot::new("restart");
    let recovery = recovery();
    let mut writer = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
    assert_eq!(
        writer.record(recovery.clone()).unwrap(),
        AssetSearchProjectionRecoveryRecordOutcome::Recorded
    );
    assert_eq!(
        writer.record(recovery.clone()).unwrap(),
        AssetSearchProjectionRecoveryRecordOutcome::AlreadyPresent
    );
    drop(writer);

    let mut reader = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
    assert_eq!(reader.list_pending(10).unwrap(), vec![recovery.clone()]);
    reader.complete(recovery.complete().unwrap()).unwrap();
    drop(reader);

    assert!(
        DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone())
            .list_pending(10)
            .unwrap()
            .is_empty()
    );
}

fn recovery() -> AssetSearchProjectionRecovery {
    AssetSearchProjectionRecovery::pending(AssetSearchProjectionWork::upsert(
        WorkspaceId::new("workspace-1").unwrap(),
        AssetId::from_sha256_hex(ASSET_ID).unwrap(),
        AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap(),
    ))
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
            "sponzey-cabinet-asset-recovery-{label}-{}-{nonce}",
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
