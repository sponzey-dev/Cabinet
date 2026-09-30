use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_search_projection_work::{
    AssetMetadataDigest, AssetSearchProjectionChange, AssetSearchProjectionRecovery,
    AssetSearchProjectionWork, AssetSearchProjectionWorkError, AssetSearchProjectionWorkEvent,
    AssetSearchProjectionWorkState, AssetSearchTombstone,
};
use cabinet_domain::workspace::WorkspaceId;

const ASSET_ID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const DIGEST: &str = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

#[test]
fn asset_search_projection_work_uses_asset_identity_and_metadata_digest() {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(ASSET_ID).unwrap();
    let digest = AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap();
    let first = AssetSearchProjectionWork::upsert(workspace.clone(), asset.clone(), digest.clone());
    let same = AssetSearchProjectionWork::upsert(workspace, asset.clone(), digest);

    assert_eq!(first.asset_id(), &asset);
    assert!(matches!(
        first.change(),
        AssetSearchProjectionChange::Upsert(value) if value.as_str() == DIGEST
    ));
    assert_eq!(first.idempotency_key(), same.idempotency_key());
}

#[test]
fn recovery_intent_is_idempotently_identified_and_completed_once() {
    let recovery = AssetSearchProjectionRecovery::pending(AssetSearchProjectionWork::upsert(
        WorkspaceId::new("workspace").unwrap(),
        AssetId::from_sha256_hex(ASSET_ID).unwrap(),
        AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap(),
    ));
    assert!(!recovery.is_completed());
    assert!(recovery
        .idempotency_key()
        .starts_with("recovery:asset-search:v1:"));
    let completed = recovery.complete().unwrap();
    assert!(completed.is_completed());
    assert_eq!(
        completed.complete().unwrap_err(),
        AssetSearchProjectionWorkError::TerminalState
    );
}

#[test]
fn asset_search_tombstone_is_distinct_from_an_upsert_and_has_no_document_version() {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(ASSET_ID).unwrap();
    let upsert = AssetSearchProjectionWork::upsert(
        workspace.clone(),
        asset.clone(),
        AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap(),
    );
    let deleted = AssetSearchProjectionWork::delete(
        workspace,
        asset,
        AssetSearchTombstone::from_sha256_hex(DIGEST).unwrap(),
    );

    assert!(matches!(
        deleted.change(),
        AssetSearchProjectionChange::Delete(_)
    ));
    assert_ne!(upsert.idempotency_key(), deleted.idempotency_key());
}

#[test]
fn asset_search_projection_digest_and_tombstone_fail_closed_when_not_sha256() {
    assert_eq!(
        AssetMetadataDigest::from_sha256_hex("not-a-digest").unwrap_err(),
        AssetSearchProjectionWorkError::InvalidDigest
    );
    assert_eq!(
        AssetSearchTombstone::from_sha256_hex("not-a-tombstone").unwrap_err(),
        AssetSearchProjectionWorkError::InvalidTombstone
    );
}

#[test]
fn asset_search_projection_work_has_its_own_resumable_state_machine() {
    let pending = AssetSearchProjectionWork::upsert(
        WorkspaceId::new("workspace-1").unwrap(),
        AssetId::from_sha256_hex(ASSET_ID).unwrap(),
        AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap(),
    );
    let retry = pending
        .transition(AssetSearchProjectionWorkEvent::Start)
        .unwrap()
        .transition(AssetSearchProjectionWorkEvent::RetryScheduled)
        .unwrap();

    assert_eq!(pending.state(), AssetSearchProjectionWorkState::Pending);
    assert_eq!(
        retry.state(),
        AssetSearchProjectionWorkState::RetryScheduled
    );
    assert_eq!(retry.attempt(), 1);
}
