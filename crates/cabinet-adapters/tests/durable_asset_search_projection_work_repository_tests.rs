use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_search_projection_work_repository::DurableAssetSearchProjectionWorkRepository;
use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_search_projection_work::{
    AssetMetadataDigest, AssetSearchProjectionChange, AssetSearchProjectionWork, AssetSearchProjectionWorkEvent,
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
fn oversized_asset_work_producer_has_no_publication() {
    let temp = TempRoot::new("oversized-producer");
    let mut queue = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
    queue.enqueue(work()).unwrap();
    let records = temp.path.join("operations/asset-search");
    let leaf = fs::read_dir(&records).unwrap().next().unwrap().unwrap().path();
    let before = fs::read(&leaf).unwrap();
    let oversized = AssetSearchProjectionWork::upsert(WorkspaceId::new(&"w".repeat(40_000)).unwrap(),
        AssetId::from_sha256_hex(ASSET_ID).unwrap(), AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap());
    let result = queue.enqueue(oversized);
    assert_eq!((result.err(), fs::read_dir(records).unwrap().count()),
        (Some(AssetSearchProjectionWorkRepositoryError::CorruptedRecord), 1));
    assert_eq!(fs::read(leaf).unwrap(), before);
}

#[test]
fn oversized_same_identity_asset_work_replace_preserves_near_limit_record() {
    let temp = TempRoot::new("oversized-state-growth");
    let mut queue = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
    queue.enqueue(work()).unwrap();
    let records = temp.path.join("operations/asset-search");
    let seed = fs::read_dir(&records).unwrap().next().unwrap().unwrap().path();
    let seed_bytes = fs::read(&seed).unwrap();
    let overhead = seed_bytes.len() - "workspace-1".len() * 2;
    let workspace = "한😀".to_owned() + &"w".repeat((65_536 - overhead) / 2 - "한😀".len());
    let pending = AssetSearchProjectionWork::upsert(WorkspaceId::new(&workspace).unwrap(),
        AssetId::from_sha256_hex(ASSET_ID).unwrap(), AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap());
    queue.enqueue(pending.clone()).unwrap();
    let leaf = fs::read_dir(&records).unwrap().map(|entry| entry.unwrap().path()).find(|path| path != &seed).unwrap();
    let before = fs::read(&leaf).unwrap();
    assert!((65_535..=65_536).contains(&before.len()));
    let growth = AssetSearchProjectionWork::restore(WorkspaceId::new(&workspace).unwrap(),
        AssetId::from_sha256_hex(ASSET_ID).unwrap(), AssetSearchProjectionChange::Upsert(AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap()),
        AssetSearchProjectionWorkState::RetryScheduled, u32::MAX).unwrap();
    assert_eq!(growth.idempotency_key(), pending.idempotency_key());
    let result = queue.replace(growth, AssetSearchProjectionWorkState::Pending);
    assert_eq!((result.err(), fs::read(&leaf).unwrap() == before),
        (Some(AssetSearchProjectionWorkRepositoryError::CorruptedRecord), true));
    assert_eq!(queue.get(&pending).unwrap(), Some(pending));
    assert_eq!(fs::read(seed).unwrap(), seed_bytes);
}

#[test]
#[cfg(unix)]
fn asset_queue_rejects_redirected_namespaces_before_any_effect() {
    for component in ["operations", "operations/asset-search"] {
        let temp = TempRoot::new("namespace-redirect");
        let outside = temp.path.join("outside");
        fs::create_dir_all(&outside).unwrap();
        let redirect = temp.path.join(component);
        fs::create_dir_all(redirect.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&outside, &redirect).unwrap();
        let mut queue = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
        let expected = AssetSearchProjectionWorkRepositoryError::CorruptedRecord;
        assert_eq!(queue.get(&work()), Err(expected));
        assert_eq!(queue.enqueue(work()), Err(expected));
        assert_eq!(queue.list_resumable(10), Err(expected));
        assert_eq!(
            queue.replace(work(), AssetSearchProjectionWorkState::Pending),
            Err(expected)
        );
        assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
    }
}

#[test]
fn actual_unicode_producer_boundary_survives_restart_replay_and_guarded_replace() {
    let mut sizes = Vec::new();
    for attempt in [1, 10] {
        let temp = TempRoot::new(&format!("producer-boundary-{attempt}"));
        let build = |workspace: &str| AssetSearchProjectionWork::restore(WorkspaceId::new(workspace).unwrap(),
            AssetId::from_sha256_hex(ASSET_ID).unwrap(), AssetSearchProjectionChange::Upsert(AssetMetadataDigest::from_sha256_hex(DIGEST).unwrap()),
            AssetSearchProjectionWorkState::Indexing, attempt).unwrap();
        let mut queue = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
        queue.enqueue(build("한😀")).unwrap();
        let records = temp.path.join("operations/asset-search");
        let seed = fs::read_dir(&records).unwrap().next().unwrap().unwrap().path();
        let seed_bytes = fs::read(&seed).unwrap();
        let workspace = "한😀".to_owned() + &"w".repeat((65_536 - seed_bytes.len()) / 2);
        let value = build(&workspace);
        assert_eq!(queue.enqueue(value.clone()).unwrap(), AssetSearchProjectionEnqueueOutcome::Enqueued);
        let leaf = fs::read_dir(&records).unwrap().map(|entry| entry.unwrap().path()).find(|path| path != &seed).unwrap();
        let before = fs::read(&leaf).unwrap();
        sizes.push(before.len());
        drop(queue);
        let mut reopened = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
        assert_eq!(reopened.get(&value).unwrap(), Some(value.clone()));
        assert!(reopened.list_resumable(10).unwrap().contains(&value));
        assert_eq!(reopened.enqueue(value.clone()).unwrap(), AssetSearchProjectionEnqueueOutcome::AlreadyExists);
        assert_eq!(fs::read(&leaf).unwrap(), before);
        assert_eq!(reopened.enqueue(build(&(workspace + "w"))), Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord));
        assert_eq!(fs::read(&leaf).unwrap(), before);
        assert_eq!(fs::read_dir(&records).unwrap().count(), 2);
        let ready = value.transition(AssetSearchProjectionWorkEvent::Succeeded).unwrap();
        reopened.replace(ready.clone(), AssetSearchProjectionWorkState::Indexing).unwrap();
        drop(reopened);
        let mut final_reader = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
        assert_eq!(final_reader.get(&ready).unwrap(), Some(ready.clone()));
        let completed_bytes = fs::read(&leaf).unwrap();
        assert_eq!(final_reader.replace(ready, AssetSearchProjectionWorkState::Indexing), Err(AssetSearchProjectionWorkRepositoryError::Conflict));
        assert_eq!(fs::read(leaf).unwrap(), completed_bytes);
        assert_eq!(fs::read(seed).unwrap(), seed_bytes);
    }
    sizes.sort();
    assert_eq!(sizes, vec![65_535, 65_536]);
}

#[test]
fn valid_checksum_reader_boundaries_preserve_bytes_on_replay_and_oversize_failure() {
    for size in [65_535, 65_536, 65_537] {
        let temp = TempRoot::new(&format!("reader-boundary-{size}"));
        let value = work();
        let mut queue = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
        queue.enqueue(value.clone()).unwrap();
        let leaf = fs::read_dir(temp.path.join("operations/asset-search")).unwrap().next().unwrap().unwrap().path();
        let original = fs::read_to_string(&leaf).unwrap();
        let boundary = original.replacen("checksum\t", &("checksum\t".to_owned() + &"0".repeat(size - original.len())), 1);
        assert_eq!(boundary.len(), size);
        fs::write(&leaf, &boundary).unwrap();
        drop(queue);
        let mut reopened = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
        if size > 65_536 {
            let corrupt = AssetSearchProjectionWorkRepositoryError::CorruptedRecord;
            assert_eq!(reopened.get(&value), Err(corrupt));
            assert_eq!(reopened.list_resumable(10), Err(corrupt));
            assert_eq!(reopened.enqueue(value.clone()), Err(corrupt));
            assert_eq!(reopened.replace(value.transition(AssetSearchProjectionWorkEvent::Start).unwrap(), AssetSearchProjectionWorkState::Pending), Err(corrupt));
        } else {
            assert_eq!(reopened.get(&value).unwrap(), Some(value.clone()));
            assert_eq!(reopened.list_resumable(10).unwrap(), vec![value.clone()]);
            assert_eq!(reopened.enqueue(value).unwrap(), AssetSearchProjectionEnqueueOutcome::AlreadyExists);
        }
        assert_eq!(fs::read(leaf).unwrap(), boundary.as_bytes());
    }
}

#[test]
fn asset_queue_rejects_oversized_record_before_decode_or_replace() {
    let temp = TempRoot::new("record-bound");
    let mut queue = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
    queue.enqueue(work()).unwrap();
    let path = fs::read_dir(temp.path.join("operations/asset-search"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let bytes = "x".repeat(65_537);
    fs::write(&path, &bytes).unwrap();
    assert_eq!(
        queue.get(&work()),
        Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord)
    );
    assert_eq!(
        queue.list_resumable(10),
        Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord)
    );
    assert_eq!(
        queue.replace(work(), AssetSearchProjectionWorkState::Pending),
        Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
}

#[test]
#[cfg(unix)]
fn asset_queue_rejects_redirected_record_without_modifying_target() {
    let temp = TempRoot::new("record-redirect");
    let mut queue = DurableAssetSearchProjectionWorkRepository::new(temp.path.clone());
    queue.enqueue(work()).unwrap();
    let path = fs::read_dir(temp.path.join("operations/asset-search"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let bytes = fs::read(&path).unwrap();
    let outside = temp.path.join("outside.work");
    fs::write(&outside, &bytes).unwrap();
    fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(&outside, &path).unwrap();
    assert_eq!(
        queue.get(&work()),
        Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord)
    );
    assert_eq!(
        queue.enqueue(work()),
        Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord)
    );
    assert_eq!(
        queue.list_resumable(10),
        Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord)
    );
    assert_eq!(
        queue.replace(work(), AssetSearchProjectionWorkState::Pending),
        Err(AssetSearchProjectionWorkRepositoryError::CorruptedRecord)
    );
    assert_eq!(fs::read(&outside).unwrap(), bytes);
}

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
