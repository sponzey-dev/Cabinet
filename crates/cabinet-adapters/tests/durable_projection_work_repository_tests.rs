use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_projection_work_repository::DurableProjectionWorkRepository;
use cabinet_domain::document::DocumentId;
use cabinet_domain::projection_work::{
    ProjectionChangeKind, ProjectionKind, ProjectionWork, ProjectionWorkEvent,
    ProjectionWorkIdentity, ProjectionWorkState,
};
use cabinet_domain::version::VersionId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::projection_work::{
    ProjectionEnqueueOutcome, ProjectionWorkRepository, ProjectionWorkRepositoryError,
};

#[test]
fn oversized_valid_projection_record_is_not_read_replayed_or_replaced() {
    let temp = TempRoot::new("oversized-valid-record");
    let pending = ProjectionWork::pending(identity("version-1", ProjectionKind::Graph));
    let mut repository = DurableProjectionWorkRepository::new(temp.path.clone());
    repository.enqueue(pending.clone()).unwrap();
    let leaf = find_snapshot(&temp.path);
    let original = fs::read_to_string(&leaf).unwrap();
    let oversized = original.replacen("checksum\t", &("checksum\t".to_owned() + &"0".repeat(1_048_577 - original.len())), 1);
    assert_eq!(oversized.len(), 1_048_577);
    fs::write(&leaf, &oversized).unwrap();
    let read = repository.get(pending.identity()).err();
    let listed = repository.list_resumable(10).err();
    let replay = repository.enqueue(pending.clone()).err();
    let replaced = repository.replace(pending.transition(ProjectionWorkEvent::Start).unwrap(), ProjectionWorkState::Pending).err();
    let preserved = fs::read(&leaf).unwrap() == oversized.as_bytes();
    let corrupt = Some(ProjectionWorkRepositoryError::CorruptedRecord);
    assert_eq!((read, listed, replay, replaced, preserved), (corrupt, corrupt, corrupt, corrupt, true));
}

#[test]
fn oversized_projection_producer_and_late_batch_member_have_no_publication() {
    let mut results = Vec::new();
    for batch in [false, true] {
        let temp = TempRoot::new(&format!("oversized-producer-{batch}"));
        let mut repository = DurableProjectionWorkRepository::new(temp.path.clone());
        let seed = ProjectionWork::pending(identity("seed-version", ProjectionKind::Graph));
        repository.enqueue(seed).unwrap();
        let leaf = find_snapshot(&temp.path);
        let before = fs::read(&leaf).unwrap();
        let oversized = ProjectionWork::pending(ProjectionWorkIdentity::new(
            WorkspaceId::new(&"w".repeat(600_000)).unwrap(),
            DocumentId::new("doc-1").unwrap(), VersionId::new("oversized-version").unwrap(), ProjectionKind::Search,
        ));
        let error = if batch {
            repository.enqueue_batch(vec![ProjectionWork::pending(identity("new-version", ProjectionKind::Links)), oversized]).err()
        } else {
            repository.enqueue(oversized).err()
        };
        let count = fs::read_dir(temp.path.join("operations/projection")).unwrap().count();
        results.push((batch, error, count, fs::read(leaf).unwrap() == before));
    }
    let corrupt = Some(ProjectionWorkRepositoryError::CorruptedRecord);
    assert_eq!(results, vec![(false, corrupt, 1, true), (true, corrupt, 1, true)]);
}

#[test]
#[cfg(unix)]
fn redirected_projection_namespace_rejects_enqueue_without_foreign_writes() {
    use std::os::unix::fs::symlink;
    let temp = TempRoot::new("redirected-namespace");
    let foreign = temp.path.join("foreign");
    fs::create_dir_all(&foreign).unwrap();
    fs::create_dir_all(temp.path.join("operations")).unwrap();
    symlink(&foreign, temp.path.join("operations/projection")).unwrap();
    let mut repository = DurableProjectionWorkRepository::new(temp.path.clone());
    let result = repository.enqueue(ProjectionWork::pending(identity("version-1", ProjectionKind::Graph)));
    assert_eq!(result, Err(ProjectionWorkRepositoryError::CorruptedRecord));
    assert_eq!(fs::read_dir(foreign).unwrap().count(), 0);
    assert_eq!(repository.list_resumable(10), Err(ProjectionWorkRepositoryError::CorruptedRecord));
}

#[test]
fn bounded_reader_preserves_schema_and_legacy_path_compatibility_at_the_limit() {
    for schema in 1..=3 {
        for legacy in [false, true] {
            for size in [1_048_575, 1_048_576, 1_048_577] {
                let temp = TempRoot::new(&format!("schema-{schema}-legacy-{legacy}-{size}"));
                let pending = ProjectionWork::pending(identity("version-1", ProjectionKind::Graph));
                let mut writer = DurableProjectionWorkRepository::new(temp.path.clone());
                writer.enqueue(pending.clone()).unwrap();
                let mut leaf = find_snapshot(&temp.path);
                let original = fs::read_to_string(&leaf).unwrap();
                let payload = original.lines().skip(2).filter(|line| {
                    (schema >= 2 || !line.starts_with("change\t")) && (schema >= 3 || !line.starts_with("occurred_at_epoch_ms\t"))
                }).collect::<Vec<_>>().join("\n") + "\n";
                let checksum = payload.bytes().fold(0xcbf29ce484222325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3));
                let encoded = format!("schema\t{schema}\nchecksum\t{checksum:016x}\n{payload}");
                let boundary = encoded.replacen("checksum\t", &("checksum\t".to_owned() + &"0".repeat(size - encoded.len())), 1);
                assert_eq!(boundary.len(), size);
                fs::write(&leaf, &boundary).unwrap();
                if legacy {
                    let target = leaf.parent().unwrap().join(format!("{}.work", hex_encode(&pending.identity().idempotency_key())));
                    fs::rename(&leaf, &target).unwrap();
                    leaf = target;
                }
                drop(writer);
                let mut reopened = DurableProjectionWorkRepository::new(temp.path.clone());
                if size > 1_048_576 {
                    let corrupt = ProjectionWorkRepositoryError::CorruptedRecord;
                    assert_eq!(reopened.get(pending.identity()), Err(corrupt));
                    assert_eq!(reopened.list_resumable(10), Err(corrupt));
                    assert_eq!(reopened.enqueue(pending.clone()), Err(corrupt));
                    assert_eq!(reopened.replace(pending.transition(ProjectionWorkEvent::Start).unwrap(), ProjectionWorkState::Pending), Err(corrupt));
                    assert_eq!(fs::read(&leaf).unwrap(), boundary.as_bytes());
                } else {
                    assert_eq!(reopened.get(pending.identity()).unwrap(), Some(pending.clone()));
                    assert_eq!(reopened.list_resumable(10).unwrap(), vec![pending.clone()]);
                    assert_eq!(reopened.enqueue(pending.clone()).unwrap(), ProjectionEnqueueOutcome::AlreadyExists);
                    assert_eq!(fs::read(&leaf).unwrap(), boundary.as_bytes());
                    let indexing = pending.transition(ProjectionWorkEvent::Start).unwrap();
                    reopened.replace(indexing.clone(), ProjectionWorkState::Pending).unwrap();
                    drop(reopened);
                    assert_eq!(DurableProjectionWorkRepository::new(temp.path.clone()).get(indexing.identity()).unwrap(), Some(indexing));
                }
            }
        }
    }
}

#[test]
fn actual_unicode_producer_limit_is_durable_and_state_growth_is_no_write() {
    let mut sizes = Vec::new();
    for attempt in [1, 10] {
        let temp = TempRoot::new(&format!("unicode-producer-{attempt}"));
        let build = |workspace: &str| ProjectionWork::restore(ProjectionWorkIdentity::new(
            WorkspaceId::new(workspace).unwrap(), DocumentId::new("문😀").unwrap(), VersionId::new("버😀").unwrap(), ProjectionKind::Graph,
        ).with_occurred_at_epoch_ms(u64::MAX).unwrap(), ProjectionWorkState::Indexing, attempt).unwrap();
        let mut writer = DurableProjectionWorkRepository::new(temp.path.clone());
        let seed = build("한😀");
        writer.enqueue(seed.clone()).unwrap();
        let seed_leaf = find_snapshot(&temp.path);
        let seed_bytes = fs::read(&seed_leaf).unwrap();
        let workspace = "한😀".to_owned() + &"w".repeat((1_048_576 - seed_bytes.len()) / 2);
        let value = build(&workspace);
        writer.enqueue_batch(vec![value.clone(), value.clone()]).unwrap();
        let records = temp.path.join("operations/projection");
        let leaf = fs::read_dir(&records).unwrap().map(|entry| entry.unwrap().path()).find(|path| path != &seed_leaf).unwrap();
        let before = fs::read(&leaf).unwrap();
        sizes.push(before.len());
        drop(writer);
        let mut reopened = DurableProjectionWorkRepository::new(temp.path.clone());
        assert_eq!(reopened.get(value.identity()).unwrap(), Some(value.clone()));
        assert_eq!(reopened.enqueue(value.clone()).unwrap(), ProjectionEnqueueOutcome::AlreadyExists);
        let growth = ProjectionWork::restore(value.identity().clone(), ProjectionWorkState::RetryScheduled, u32::MAX).unwrap();
        assert_eq!(reopened.replace(growth, ProjectionWorkState::Indexing), Err(ProjectionWorkRepositoryError::CorruptedRecord));
        assert_eq!(reopened.enqueue(build(&(workspace + "w"))), Err(ProjectionWorkRepositoryError::CorruptedRecord));
        assert_eq!(fs::read(&leaf).unwrap(), before);
        assert_eq!(fs::read(seed_leaf).unwrap(), seed_bytes);
        assert_eq!(fs::read_dir(records).unwrap().count(), 2);
    }
    sizes.sort();
    assert_eq!(sizes, vec![1_048_575, 1_048_576]);
}

#[test]
#[cfg(unix)]
fn redirected_projection_record_rejects_read_and_replace_without_foreign_writes() {
    use std::os::unix::fs::symlink;
    let temp = TempRoot::new("redirected-record");
    let pending = ProjectionWork::pending(identity("version-1", ProjectionKind::Graph));
    let mut repository = DurableProjectionWorkRepository::new(temp.path.clone());
    repository.enqueue(pending.clone()).unwrap();
    let record = find_snapshot(&temp.path);
    let foreign = temp.path.join("foreign.work");
    fs::rename(&record, &foreign).unwrap();
    symlink(&foreign, &record).unwrap();
    let before = fs::read(&foreign).unwrap();
    assert_eq!(repository.get(pending.identity()), Err(ProjectionWorkRepositoryError::CorruptedRecord));
    assert_eq!(repository.replace(pending.transition(ProjectionWorkEvent::Start).unwrap(),
        ProjectionWorkState::Pending), Err(ProjectionWorkRepositoryError::CorruptedRecord));
    assert_eq!(fs::read(foreign).unwrap(), before);
    assert!(fs::symlink_metadata(record).unwrap().file_type().is_symlink());
}

#[test]
fn durable_projection_work_survives_restart_and_preserves_guarded_state() {
    let temp = TempRoot::new("restart");
    let pending = ProjectionWork::pending(identity("version-1", ProjectionKind::Graph));
    let mut writer = DurableProjectionWorkRepository::new(temp.path.clone());
    assert_eq!(
        writer.enqueue(pending.clone()).expect("enqueue"),
        ProjectionEnqueueOutcome::Enqueued
    );
    assert_eq!(
        writer.enqueue(pending.clone()).expect("duplicate"),
        ProjectionEnqueueOutcome::AlreadyExists
    );
    let indexing = pending
        .transition(ProjectionWorkEvent::Start)
        .expect("start");
    writer
        .replace(indexing.clone(), ProjectionWorkState::Pending)
        .expect("replace");
    assert_eq!(
        writer.replace(indexing.clone(), ProjectionWorkState::Pending),
        Err(ProjectionWorkRepositoryError::Conflict)
    );
    drop(writer);

    let reader = DurableProjectionWorkRepository::new(temp.path.clone());
    assert_eq!(
        reader.get(indexing.identity()).expect("read"),
        Some(indexing.clone())
    );
    assert_eq!(reader.list_resumable(10).expect("resume"), vec![indexing]);
}

#[test]
fn durable_projection_work_preserves_change_kind_after_restart() {
    let temp = TempRoot::new("change-kind");
    let identity = ProjectionWorkIdentity::for_change(
        WorkspaceId::new("workspace-1").expect("workspace"),
        DocumentId::new("doc-1").expect("document"),
        VersionId::new("version-1").expect("version"),
        ProjectionKind::Graph,
        ProjectionChangeKind::Deleted,
    );
    let work = ProjectionWork::pending(identity.clone());
    DurableProjectionWorkRepository::new(temp.path.clone())
        .enqueue(work)
        .expect("enqueue");

    let loaded = DurableProjectionWorkRepository::new(temp.path.clone())
        .get(&identity)
        .expect("get")
        .expect("work");
    assert_eq!(
        loaded.identity().change_kind(),
        ProjectionChangeKind::Deleted
    );
}

#[test]
fn durable_projection_work_preserves_canonical_change_time_after_restart() {
    let temp = TempRoot::new("occurred-at");
    let identity = identity("version-occurred-at", ProjectionKind::Search)
        .with_occurred_at_epoch_ms(1_723_960_000_123)
        .expect("occurred at");
    DurableProjectionWorkRepository::new(temp.path.clone())
        .enqueue(ProjectionWork::pending(identity.clone()))
        .expect("enqueue");

    let loaded = DurableProjectionWorkRepository::new(temp.path.clone())
        .get(&identity)
        .expect("get")
        .expect("work");
    assert_eq!(
        loaded.identity().occurred_at_epoch_ms(),
        Some(1_723_960_000_123)
    );
}

#[test]
fn durable_projection_work_matches_idempotency_when_reindex_omits_timestamp_metadata() {
    let temp = TempRoot::new("idempotency-with-timestamp");
    let timestamped = identity("version-reindex", ProjectionKind::Search)
        .with_occurred_at_epoch_ms(1_723_960_000_123)
        .expect("occurred at");
    let untimestamped = identity("version-reindex", ProjectionKind::Search);
    let pending = ProjectionWork::pending(timestamped);
    let mut repository = DurableProjectionWorkRepository::new(temp.path.clone());
    repository.enqueue(pending.clone()).expect("enqueue");

    assert_eq!(
        repository.get(&untimestamped).expect("idempotency read"),
        Some(pending.clone())
    );
    let indexing = pending
        .transition(ProjectionWorkEvent::Start)
        .expect("start");
    repository
        .replace(indexing.clone(), ProjectionWorkState::Pending)
        .expect("idempotency replace");
    drop(repository);

    assert_eq!(
        DurableProjectionWorkRepository::new(temp.path.clone())
            .get(&untimestamped)
            .expect("restart read"),
        Some(indexing)
    );
}

#[test]
fn durable_projection_work_supports_runtime_sized_document_and_version_ids() {
    let temp = TempRoot::new("runtime-sized-ids");
    let identity = ProjectionWorkIdentity::for_change(
        WorkspaceId::new("workspace-1").expect("workspace"),
        DocumentId::new("doc-4953cdb4-ef07-4bf2-a491-948a05335b14").expect("document"),
        VersionId::new("version-1784039246720321000-4953cdb4-ef07-4bf2-a491-948a05335b14")
            .expect("version"),
        ProjectionKind::Graph,
        ProjectionChangeKind::Created,
    );
    let pending = ProjectionWork::pending(identity.clone());
    let mut repository = DurableProjectionWorkRepository::new(temp.path.clone());

    assert_eq!(
        repository.enqueue(pending.clone()).expect("enqueue"),
        ProjectionEnqueueOutcome::Enqueued
    );
    let indexing = pending
        .transition(ProjectionWorkEvent::Start)
        .expect("start");
    repository
        .replace(indexing.clone(), ProjectionWorkState::Pending)
        .expect("replace");
    drop(repository);

    assert_eq!(
        DurableProjectionWorkRepository::new(temp.path.clone())
            .get(&identity)
            .expect("restart read"),
        Some(indexing)
    );
    let file_name = find_snapshot(&temp.path)
        .file_name()
        .and_then(|value| value.to_str())
        .expect("utf-8 file name")
        .to_string();
    assert!(file_name.len() <= 255, "file name must fit platform limits");
}

#[test]
fn durable_projection_work_reads_and_replaces_legacy_short_key_records() {
    let temp = TempRoot::new("legacy-short-key");
    let identity = identity("version-legacy", ProjectionKind::Links);
    let pending = ProjectionWork::pending(identity.clone());
    let mut repository = DurableProjectionWorkRepository::new(temp.path.clone());
    repository.enqueue(pending.clone()).expect("enqueue");
    let current_path = find_snapshot(&temp.path);
    let legacy_path = temp
        .path
        .join("operations")
        .join("projection")
        .join(format!("{}.work", hex_encode(&identity.idempotency_key())));
    fs::rename(current_path, &legacy_path).expect("move to legacy path");

    assert_eq!(
        repository.get(&identity).expect("legacy read"),
        Some(pending.clone())
    );
    let ready = pending
        .transition(ProjectionWorkEvent::Start)
        .expect("start")
        .transition(ProjectionWorkEvent::Succeeded)
        .expect("ready");
    repository
        .replace(ready.clone(), ProjectionWorkState::Pending)
        .expect("legacy replace");
    assert_eq!(
        repository.get(&identity).expect("updated read"),
        Some(ready)
    );
}

#[test]
fn durable_projection_work_lists_only_resumable_records_in_stable_bounded_order() {
    let temp = TempRoot::new("resume");
    let mut repository = DurableProjectionWorkRepository::new(temp.path.clone());
    let pending = ProjectionWork::pending(identity("version-a", ProjectionKind::Search));
    let ready = ProjectionWork::pending(identity("version-b", ProjectionKind::Links))
        .transition(ProjectionWorkEvent::Start)
        .expect("start")
        .transition(ProjectionWorkEvent::Succeeded)
        .expect("ready");
    let retry = ProjectionWork::pending(identity("version-c", ProjectionKind::Graph))
        .transition(ProjectionWorkEvent::Start)
        .expect("start")
        .transition(ProjectionWorkEvent::RetryScheduled)
        .expect("retry");
    repository.enqueue(retry).expect("retry enqueue");
    repository.enqueue(ready).expect("ready enqueue");
    repository.enqueue(pending).expect("pending enqueue");

    let first = repository.list_resumable(1).expect("bounded");
    let all = repository.list_resumable(10).expect("all");

    assert_eq!(first.len(), 1);
    assert_eq!(all.len(), 2);
    assert!(all.iter().all(|work| work.state().is_resumable()));
    assert_eq!(
        repository.list_resumable(0),
        Err(ProjectionWorkRepositoryError::InvalidLimit)
    );
}

#[test]
fn durable_projection_work_distinguishes_corruption_unsupported_schema_and_missing() {
    let temp = TempRoot::new("corruption");
    let work = ProjectionWork::pending(identity("version-1", ProjectionKind::Graph));
    let mut repository = DurableProjectionWorkRepository::new(temp.path.clone());
    repository.enqueue(work.clone()).expect("enqueue");
    let snapshot = find_snapshot(&temp.path);

    fs::write(
        &snapshot,
        "schema\t1\nchecksum\t0000000000000000\nprivate-body\n",
    )
    .expect("corrupt");
    assert_eq!(
        repository.get(work.identity()),
        Err(ProjectionWorkRepositoryError::CorruptedRecord)
    );
    fs::write(&snapshot, "schema\t999\nchecksum\t0000000000000000\n").expect("schema");
    assert_eq!(
        repository.get(work.identity()),
        Err(ProjectionWorkRepositoryError::UnsupportedSchema)
    );
    assert_eq!(
        repository
            .get(&identity("missing", ProjectionKind::Graph))
            .expect("missing"),
        None
    );
}

fn identity(version: &str, kind: ProjectionKind) -> ProjectionWorkIdentity {
    ProjectionWorkIdentity::new(
        WorkspaceId::new("workspace-1").expect("workspace"),
        DocumentId::new("doc-1").expect("document"),
        VersionId::new(version).expect("version"),
        kind,
    )
}

fn find_snapshot(root: &PathBuf) -> PathBuf {
    fs::read_dir(root.join("operations").join("projection"))
        .expect("operation root")
        .next()
        .expect("snapshot")
        .expect("entry")
        .path()
}

fn hex_encode(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sponzey-cabinet-phase012-work-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp root");
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
