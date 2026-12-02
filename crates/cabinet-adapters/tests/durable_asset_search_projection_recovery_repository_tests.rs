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
    AssetSearchProjectionRecoveryError,
    AssetSearchProjectionRecoveryRecordOutcome, AssetSearchProjectionRecoveryRepository,
};

const ASSET_ID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const DIGEST: &str = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

#[test]
fn boundary_existing_records_survive_reopen_replay_and_completion() {
    for size in [1_048_575, 1_048_576] {
        let temp = TempRoot::new(&format!("boundary-{size}"));
        let mut writer = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
        let pending = recovery();
        writer.record(pending.clone()).unwrap();
        let leaf = fs::read_dir(temp.path.join("operations/asset-search-recovery")).unwrap().next().unwrap().unwrap().path();
        let original = fs::read_to_string(&leaf).unwrap();
        let boundary = original.replacen("checksum\t", &("checksum\t".to_owned() + &"0".repeat(size - original.len())), 1);
        assert_eq!(boundary.len(), size);
        fs::write(&leaf, &boundary).unwrap();
        drop(writer);
        let mut reader = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
        assert_eq!(reader.list_pending(10).unwrap(), vec![pending.clone()]);
        assert_eq!(reader.record(pending.clone()).unwrap(), AssetSearchProjectionRecoveryRecordOutcome::AlreadyPresent);
        assert_eq!(fs::read(&leaf).unwrap(), boundary.as_bytes());
        let completed = pending.complete().unwrap();
        reader.complete(completed.clone()).unwrap();
        drop(reader);
        let mut reopened = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
        assert!(reopened.list_pending(10).unwrap().is_empty());
        let before = fs::read(&leaf).unwrap();
        assert_eq!(reopened.complete(completed).err(), Some(AssetSearchProjectionRecoveryError::Conflict));
        assert_eq!(fs::read(leaf).unwrap(), before);
    }
}

#[test]
fn oversized_completion_preserves_existing_pending_record() {
    use cabinet_domain::asset_search_projection_work::{AssetSearchProjectionChange, AssetSearchProjectionWorkState};
    let temp = TempRoot::new("oversized-completion");
    let mut writer = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
    writer.record(recovery()).unwrap();
    let records = temp.path.join("operations/asset-search-recovery");
    let seed_leaf = fs::read_dir(&records).unwrap().next().unwrap().unwrap().path();
    let seed_bytes = fs::read(&seed_leaf).unwrap();
    let overhead = seed_bytes.len() - "workspace-1".len() * 2;
    let workspace = format!("한😀{}", "w".repeat((1_048_576 - overhead) / 2 - "한😀".len()));
    let pending = AssetSearchProjectionRecovery::pending(AssetSearchProjectionWork::upsert(
        WorkspaceId::new(&workspace).unwrap(), AssetId::from_sha256_hex(ASSET_ID).unwrap(),
        AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap(),
    ));
    writer.record(pending.clone()).unwrap();
    let leaf = fs::read_dir(&records).unwrap().map(|entry| entry.unwrap().path()).find(|path| path != &seed_leaf).unwrap();
    let before = fs::read(&leaf).unwrap();
    assert!((1_048_575..=1_048_576).contains(&before.len()));
    let large = AssetSearchProjectionRecovery::restore(AssetSearchProjectionWork::restore(
        WorkspaceId::new(&workspace).unwrap(),
        AssetId::from_sha256_hex(ASSET_ID).unwrap(),
        AssetSearchProjectionChange::Upsert(AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap()),
        AssetSearchProjectionWorkState::RetryScheduled, u32::MAX,
    ).unwrap(), true);
    assert_eq!(large.idempotency_key(), pending.idempotency_key());
    assert_eq!(writer.complete(large).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
    assert_eq!(fs::read(leaf).unwrap(), before);
    assert!(writer.list_pending(10).unwrap().contains(&pending));
    assert_eq!(fs::read(&seed_leaf).unwrap(), seed_bytes);
    assert_eq!(fs::read_dir(records).unwrap().count(), 2);
}

#[test]
fn unicode_producer_boundary_is_durable_and_complete_is_idempotent() {
    use cabinet_domain::asset_search_projection_work::{AssetSearchProjectionChange, AssetSearchProjectionWorkState};
    let mut sizes = Vec::new();
    for attempt in [1, 10] {
        let temp = TempRoot::new(&format!("producer-boundary-{attempt}"));
        let build = |workspace: &str| AssetSearchProjectionRecovery::pending(AssetSearchProjectionWork::restore(
            WorkspaceId::new(workspace).unwrap(), AssetId::from_sha256_hex(ASSET_ID).unwrap(),
            AssetSearchProjectionChange::Upsert(AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap()),
            AssetSearchProjectionWorkState::Indexing, attempt,
        ).unwrap());
        let mut writer = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
        writer.record(build("한😀")).unwrap();
        let records = temp.path.join("operations/asset-search-recovery");
        let seed = fs::read_dir(&records).unwrap().next().unwrap().unwrap().path();
        let overhead = fs::read(&seed).unwrap().len() - "한😀".len() * 2;
        let workspace = format!("한😀{}", "w".repeat((1_048_576 - overhead) / 2 - "한😀".len()));
        let pending = build(&workspace);
        assert_eq!(writer.record(pending.clone()).unwrap(), AssetSearchProjectionRecoveryRecordOutcome::Recorded);
        let leaf = fs::read_dir(&records).unwrap().map(|entry| entry.unwrap().path()).find(|path| path != &seed).unwrap();
        let before = fs::read(&leaf).unwrap();
        sizes.push(before.len());
        drop(writer);
        let mut reopened = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
        assert!(reopened.list_pending(10).unwrap().contains(&pending));
        assert_eq!(reopened.record(pending.clone()).unwrap(), AssetSearchProjectionRecoveryRecordOutcome::AlreadyPresent);
        assert_eq!(fs::read(&leaf).unwrap(), before);
        assert_eq!(reopened.record(build(&(workspace + "w"))).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
        assert_eq!(fs::read_dir(&records).unwrap().count(), 2);
        assert_eq!(fs::read(&leaf).unwrap(), before);
        reopened.complete(pending.complete().unwrap()).unwrap();
        assert_eq!(fs::read(leaf).unwrap().len(), before.len());
    }
    sizes.sort();
    assert_eq!(sizes, vec![1_048_575, 1_048_576]);
}

#[test]
fn oversized_existing_recovery_is_not_listed_replayed_or_completed() {
    let temp = TempRoot::new("oversized-existing");
    let mut writer = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
    let pending = recovery();
    writer.record(pending.clone()).unwrap();
    let leaf = fs::read_dir(temp.path.join("operations/asset-search-recovery")).unwrap().next().unwrap().unwrap().path();
    let original = fs::read_to_string(&leaf).unwrap();
    let oversized = original.replacen("checksum\t", &("checksum\t".to_owned() + &"0".repeat(1_048_577 - original.len())), 1);
    assert_eq!(oversized.len(), 1_048_577);
    fs::write(&leaf, &oversized).unwrap();
    let listed = writer.list_pending(10);
    let replay = writer.record(pending.clone());
    let completed = writer.complete(pending.complete().unwrap());
    let preserved = fs::read(&leaf).unwrap() == oversized.as_bytes();
    let corrupt = Some(AssetSearchProjectionRecoveryError::CorruptedRecord);
    assert_eq!((listed.err(), replay.err(), completed.err(), preserved), (corrupt, corrupt, corrupt, true));
}

#[test]
fn oversized_recovery_producer_fails_before_publication() {
    let temp = TempRoot::new("oversized-producer");
    let mut writer = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
    writer.record(recovery()).unwrap();
    let records = temp.path.join("operations/asset-search-recovery");
    let leaf = fs::read_dir(&records).unwrap().next().unwrap().unwrap().path();
    let before = fs::read(&leaf).unwrap();
    let large = AssetSearchProjectionRecovery::pending(AssetSearchProjectionWork::upsert(
        WorkspaceId::new(&"w".repeat(600_000)).unwrap(),
        AssetId::from_sha256_hex(ASSET_ID).unwrap(),
        AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap(),
    ));
    let result = writer.record(large);
    let count = fs::read_dir(&records).unwrap().count();
    assert_eq!((result.err(), count), (Some(AssetSearchProjectionRecoveryError::CorruptedRecord), 1));
    assert_eq!(fs::read(leaf).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn redirected_operations_cannot_publish_a_recovery_record() {
    use std::os::unix::fs::symlink;
    let temp = TempRoot::new("redirected-operations");
    let foreign = TempRoot::new("foreign-operations");
    symlink(&foreign.path, temp.path.join("operations")).unwrap();
    let mut writer = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
    assert_eq!(writer.record(recovery()).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
    assert_eq!(fs::read_dir(&foreign.path).unwrap().count(), 0);
    assert!(fs::symlink_metadata(temp.path.join("operations")).unwrap().file_type().is_symlink());
}

#[cfg(unix)]
#[test]
fn redirects_and_dangling_redirects_cannot_supply_or_complete_recovery_intents() {
    use std::os::unix::fs::symlink;
    for dangling in [false, true] {
        for depth in 0..4 {
            let temp = TempRoot::new(&format!("redirect-{dangling}-{depth}"));
            let foreign = TempRoot::new(&format!("foreign-{dangling}-{depth}"));
            let mut writer = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
            let pending = recovery();
            writer.record(pending.clone()).unwrap();
            let records = temp.path.join("operations/asset-search-recovery");
            let leaf = fs::read_dir(&records).unwrap().next().unwrap().unwrap().path();
            let target = match depth {
                0 => temp.path.clone(),
                1 => temp.path.join("operations"),
                2 => records,
                _ => leaf.clone(),
            };
            let foreign_target = foreign.path.join("owned-fixture");
            fs::rename(&target, &foreign_target).unwrap();
            let foreign_leaf = if depth == 3 {
                foreign_target.clone()
            } else {
                foreign_target.join(leaf.strip_prefix(&target).unwrap())
            };
            let before = fs::read(&foreign_leaf).unwrap();
            let link_target = if dangling { foreign.path.join("nonexistent") } else { foreign_target };
            symlink(&link_target, &target).unwrap();
            assert_eq!(writer.record(pending.clone()).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
            assert_eq!(writer.list_pending(10).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
            assert_eq!(writer.complete(pending.complete().unwrap()).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
            assert_eq!(fs::read(foreign_leaf).unwrap(), before);
            assert_eq!(fs::read_link(&target).unwrap(), link_target);
            assert!(!foreign.path.join("nonexistent").exists());
        }
    }
}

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

#[test]
fn non_directory_namespace_and_non_plain_leaf_do_not_change_recovery_state() {
    for depth in 0..3 {
        let temp = TempRoot::new(&format!("file-obstruction-{depth}"));
        let root = temp.path.join("owned-root");
        let target = match depth {
            0 => root.clone(),
            1 => root.join("operations"),
            _ => root.join("operations/asset-search-recovery"),
        };
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, b"existing-obstruction").unwrap();
        let mut writer = DurableAssetSearchProjectionRecoveryRepository::new(root);
        assert_eq!(writer.record(recovery()).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
        assert_eq!(writer.list_pending(10).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
        assert_eq!(writer.complete(recovery().complete().unwrap()).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
        assert_eq!(fs::read(target).unwrap(), b"existing-obstruction");
    }
    let temp = TempRoot::new("directory-leaf");
    let mut writer = DurableAssetSearchProjectionRecoveryRepository::new(temp.path.clone());
    writer.record(recovery()).unwrap();
    let leaf = fs::read_dir(temp.path.join("operations/asset-search-recovery")).unwrap().next().unwrap().unwrap().path();
    fs::remove_file(&leaf).unwrap();
    fs::create_dir(&leaf).unwrap();
    assert_eq!(writer.record(recovery()).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
    assert_eq!(writer.list_pending(10).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
    assert_eq!(writer.complete(recovery().complete().unwrap()).err(), Some(AssetSearchProjectionRecoveryError::CorruptedRecord));
    assert_eq!(fs::read_dir(leaf).unwrap().count(), 0);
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
