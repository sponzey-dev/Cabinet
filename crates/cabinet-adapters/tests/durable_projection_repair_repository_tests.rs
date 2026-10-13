use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_projection_repair_repository::DurableProjectionRepairRepository;
use cabinet_domain::document::DocumentId;
use cabinet_domain::projection_repair::{
    ProjectionRepairEvent, ProjectionRepairOperation, ProjectionRepairOperationId,
    ProjectionRepairState,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::projection_repair::{
    ProjectionRepairCreateOutcome, ProjectionRepairRepository, ProjectionRepairRepositoryError,
};

#[test]
fn repair_operation_survives_restart_and_expected_state_blocks_stale_writer() {
    let temp = TempRoot::new("restart");
    let queued = operation("repair-1", "workspace-1");
    let mut writer = DurableProjectionRepairRepository::new(temp.path.clone());
    assert_eq!(
        writer.create(queued.clone()).unwrap(),
        ProjectionRepairCreateOutcome::Created
    );
    assert_eq!(
        writer.create(queued.clone()).unwrap(),
        ProjectionRepairCreateOutcome::AlreadyExists
    );
    let running = queued
        .transition(ProjectionRepairEvent::Start)
        .unwrap()
        .into_operation();
    writer
        .replace(running.clone(), ProjectionRepairState::Queued)
        .unwrap();
    assert_eq!(
        writer.replace(running.clone(), ProjectionRepairState::Queued),
        Err(ProjectionRepairRepositoryError::Conflict)
    );
    drop(writer);

    let reader = DurableProjectionRepairRepository::new(temp.path.clone());
    assert_eq!(
        reader.get(running.operation_id()).unwrap(),
        Some(running.clone())
    );
    assert_eq!(
        reader
            .list_active(&WorkspaceId::new("workspace-1").unwrap(), 10)
            .unwrap(),
        vec![running]
    );
}

#[test]
fn repair_repository_lists_only_workspace_active_operations_in_stable_bounded_order() {
    let temp = TempRoot::new("active");
    let mut repository = DurableProjectionRepairRepository::new(temp.path.clone());
    let active_a = operation("repair-a", "workspace-1");
    let active_b = operation("repair-b", "workspace-1")
        .transition(ProjectionRepairEvent::Start)
        .unwrap()
        .into_operation();
    let terminal = operation("repair-c", "workspace-1")
        .transition(ProjectionRepairEvent::Start)
        .unwrap()
        .into_operation()
        .transition(ProjectionRepairEvent::Succeeded)
        .unwrap()
        .into_operation();
    let other = operation("repair-d", "workspace-2");
    for value in [other, terminal, active_b.clone(), active_a.clone()] {
        repository.create(value).unwrap();
    }

    let workspace = WorkspaceId::new("workspace-1").unwrap();
    assert_eq!(
        repository.list_active(&workspace, 1).unwrap(),
        vec![active_a.clone()]
    );
    assert_eq!(
        repository.list_active(&workspace, 10).unwrap(),
        vec![active_a, active_b]
    );
    assert_eq!(
        repository.list_active(&workspace, 0),
        Err(ProjectionRepairRepositoryError::InvalidLimit)
    );
}

#[test]
fn repair_repository_exposes_corruption_schema_and_missing_without_raw_data() {
    let temp = TempRoot::new("corrupt");
    let operation = operation("repair-private", "workspace-1");
    let mut repository = DurableProjectionRepairRepository::new(temp.path.clone());
    repository.create(operation.clone()).unwrap();
    let snapshot = find_snapshot(&temp.path);

    fs::write(
        &snapshot,
        "schema\t1\nchecksum\t0000000000000000\n/Users/private/raw\n",
    )
    .unwrap();
    assert_eq!(
        repository.get(operation.operation_id()),
        Err(ProjectionRepairRepositoryError::CorruptedRecord)
    );
    fs::write(&snapshot, "schema\t999\nchecksum\t0000000000000000\n").unwrap();
    assert_eq!(
        repository.get(operation.operation_id()),
        Err(ProjectionRepairRepositoryError::UnsupportedSchema)
    );
    assert_eq!(
        repository
            .get(&ProjectionRepairOperationId::new("missing").unwrap())
            .unwrap(),
        None
    );
}

#[cfg(unix)]
#[test]
fn repair_repository_rejects_redirected_namespace_before_any_entry_effect() {
    use std::os::unix::fs::symlink;
    for parent in [false, true] {
        let temp = TempRoot::new("redirect-owner");
        let foreign = TempRoot::new("redirect-target");
        let queued = operation("repair-redirected", "workspace-1");
        let mut repository = DurableProjectionRepairRepository::new(temp.path.clone());
        repository.create(queued.clone()).unwrap();
        let owned = if parent {
            temp.path.join("operations")
        } else {
            temp.path.join("operations/projection-repair")
        };
        let target = foreign.path.join("moved");
        fs::rename(&owned, &target).unwrap();
        symlink(&target, &owned).unwrap();
        let record = if parent {
            target
                .join("projection-repair")
                .join(format!("{}.repair", hex("repair-redirected")))
        } else {
            target.join(format!("{}.repair", hex("repair-redirected")))
        };
        let before = fs::read(&record).unwrap();
        let running = queued
            .clone()
            .transition(ProjectionRepairEvent::Start)
            .unwrap()
            .into_operation();
        assert_eq!(
            repository.get(queued.operation_id()),
            Err(ProjectionRepairRepositoryError::CorruptedRecord)
        );
        assert_eq!(
            repository.create(operation("repair-new", "workspace-1")),
            Err(ProjectionRepairRepositoryError::CorruptedRecord)
        );
        assert_eq!(
            repository.replace(running, ProjectionRepairState::Queued),
            Err(ProjectionRepairRepositoryError::CorruptedRecord)
        );
        assert_eq!(
            repository.list_active(queued.workspace_id(), 10),
            Err(ProjectionRepairRepositoryError::CorruptedRecord)
        );
        assert_eq!(fs::read(&record).unwrap(), before);
        assert_eq!(fs::read_dir(record.parent().unwrap()).unwrap().count(), 1);
    }
}

#[test]
fn repair_repository_rejects_wrong_identity_and_oversized_record_without_replace() {
    let temp = TempRoot::new("identity-bound");
    let mut repository = DurableProjectionRepairRepository::new(temp.path.clone());
    let queued = operation("repair-one", "workspace-1");
    repository.create(queued.clone()).unwrap();
    let foreign = operation("repair-one", "workspace-2")
        .transition(ProjectionRepairEvent::Start)
        .unwrap()
        .into_operation();
    assert_eq!(
        repository.replace(foreign, ProjectionRepairState::Queued),
        Err(ProjectionRepairRepositoryError::Conflict)
    );
    assert_eq!(
        repository.get(queued.operation_id()).unwrap(),
        Some(queued.clone())
    );
    let record = find_snapshot(&temp.path);
    let alias = record
        .parent()
        .unwrap()
        .join(format!("{}.repair", hex("repair-two")));
    fs::rename(&record, &alias).unwrap();
    assert_eq!(
        repository.get(&ProjectionRepairOperationId::new("repair-two").unwrap()),
        Err(ProjectionRepairRepositoryError::CorruptedRecord)
    );
    assert_eq!(
        repository.list_active(queued.workspace_id(), 10),
        Err(ProjectionRepairRepositoryError::CorruptedRecord)
    );
    fs::rename(&alias, &record).unwrap();
    let original = vec![b'x'; 65_537];
    fs::write(&record, &original).unwrap();
    assert_eq!(
        repository.get(queued.operation_id()),
        Err(ProjectionRepairRepositoryError::CorruptedRecord)
    );
    let running = queued
        .transition(ProjectionRepairEvent::Start)
        .unwrap()
        .into_operation();
    assert_eq!(
        repository.replace(running, ProjectionRepairState::Queued),
        Err(ProjectionRepairRepositoryError::CorruptedRecord)
    );
    assert_eq!(fs::read(&record).unwrap(), original);
}

#[cfg(unix)]
#[test]
fn repair_repository_rejects_redirected_record_without_touching_target() {
    use std::os::unix::fs::symlink;
    let temp = TempRoot::new("record-redirect");
    let foreign = TempRoot::new("record-target");
    let queued = operation("repair-one", "workspace-1");
    let mut repository = DurableProjectionRepairRepository::new(temp.path.clone());
    repository.create(queued.clone()).unwrap();
    let record = find_snapshot(&temp.path);
    let target = foreign.path.join("original.repair");
    fs::rename(&record, &target).unwrap();
    symlink(&target, &record).unwrap();
    let before = fs::read(&target).unwrap();
    assert_eq!(
        repository.get(queued.operation_id()),
        Err(ProjectionRepairRepositoryError::CorruptedRecord)
    );
    assert_eq!(
        repository.create(queued.clone()),
        Err(ProjectionRepairRepositoryError::CorruptedRecord)
    );
    let running = queued
        .transition(ProjectionRepairEvent::Start)
        .unwrap()
        .into_operation();
    assert_eq!(
        repository.replace(running, ProjectionRepairState::Queued),
        Err(ProjectionRepairRepositoryError::CorruptedRecord)
    );
    assert_eq!(fs::read(&target).unwrap(), before);
    assert!(fs::symlink_metadata(&record)
        .unwrap()
        .file_type()
        .is_symlink());
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn operation(id: &str, workspace: &str) -> ProjectionRepairOperation {
    ProjectionRepairOperation::queued(
        ProjectionRepairOperationId::new(id).unwrap(),
        WorkspaceId::new(workspace).unwrap(),
        DocumentId::new("doc-1").unwrap(),
    )
}

fn find_snapshot(root: &PathBuf) -> PathBuf {
    fs::read_dir(root.join("operations").join("projection-repair"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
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
            "sponzey-phase012-repair-{label}-{}-{nonce}",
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
