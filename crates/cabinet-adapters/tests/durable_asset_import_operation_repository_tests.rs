use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_import_operation_repository::DurableAssetImportOperationRepository;
use cabinet_domain::asset_import_operation::{
    AssetImportEvent, AssetImportOperation, AssetImportOperationId, AssetImportState,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_import_operation_repository::{
    AssetImportOperationCreateOutcome, AssetImportOperationRepository,
    AssetImportOperationRepositoryError,
};

#[cfg(unix)]
#[test]
fn publication_requires_directory_barrier_before_success() {
    use std::os::unix::fs::PermissionsExt;
    struct RestorePermissions(PathBuf, fs::Permissions);
    impl Drop for RestorePermissions {
        fn drop(&mut self) { let _ = fs::set_permissions(&self.0, self.1.clone()); }
    }
    let temp = TempRoot::new("publication-barrier");
    let directory = temp.path().join("operations/asset-import");
    fs::create_dir_all(&directory).unwrap();
    let permissions = fs::metadata(&directory).unwrap().permissions();
    let restore = RestorePermissions(directory.clone(), permissions);
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o300)).unwrap();
    // The fixture still allows file creation/rename but cannot open its parent
    // directory for the required publication barrier. No system path is changed.
    assert_eq!(fs::File::open(&directory).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let result = repository.create(operation("import-1", "workspace-1"));
    drop(restore);
    assert_eq!(repository.get(&AssetImportOperationId::new("import-1").unwrap()).unwrap(),
        Some(operation("import-1", "workspace-1")),
        "the fixture must reach publication before the unavailable directory barrier");
    assert_eq!(result, Err(AssetImportOperationRepositoryError::StorageUnavailable));
}

#[cfg(unix)]
#[test]
fn publication_replay_cannot_report_existing_success_without_directory_barrier() {
    use std::os::unix::fs::PermissionsExt;
    struct RestorePermissions(PathBuf, fs::Permissions);
    impl Drop for RestorePermissions {
        fn drop(&mut self) { let _ = fs::set_permissions(&self.0, self.1.clone()); }
    }
    let temp = TempRoot::new("publication-replay-barrier");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let original = operation("import-1", "workspace-1");
    repository.create(original.clone()).unwrap();
    let record = only_record(temp.path());
    let before = fs::read(&record).unwrap();
    let directory = temp.path().join("operations/asset-import");
    let restore = RestorePermissions(directory.clone(), fs::metadata(&directory).unwrap().permissions());
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o300)).unwrap();
    assert_eq!(fs::File::open(&directory).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    let result = repository.create(original.clone());
    drop(restore);
    assert_eq!(fs::read(&record).unwrap(), before);
    assert_eq!(result, Err(AssetImportOperationRepositoryError::StorageUnavailable));
    assert_eq!(repository.create(original), Ok(AssetImportOperationCreateOutcome::AlreadyExists));
    assert_eq!(fs::read(record).unwrap(), before);
}

#[test]
fn repository_survives_restart_and_supports_idempotent_create_and_cas_replace() {
    let temp = TempRoot::new("restart");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let original = operation("import-1", "workspace-1");

    assert_eq!(
        repository.create(original.clone()).expect("create"),
        AssetImportOperationCreateOutcome::Created
    );
    assert_eq!(
        repository.create(original.clone()).expect("duplicate"),
        AssetImportOperationCreateOutcome::AlreadyExists
    );

    let restarted = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    assert_eq!(
        restarted.get(original.operation_id()).expect("get"),
        Some(original.clone())
    );

    let mut running = original;
    running.apply(AssetImportEvent::Begin, 0).expect("begin");
    repository
        .replace(running.clone(), AssetImportState::Selected)
        .expect("replace");
    assert_eq!(
        repository.get(running.operation_id()).expect("readback"),
        Some(running)
    );
}

#[cfg(unix)]
#[test]
fn publication_replace_failure_keeps_published_state_and_exact_retry_finishes() {
    use std::os::unix::fs::PermissionsExt;
    struct RestorePermissions(PathBuf, fs::Permissions);
    impl Drop for RestorePermissions {
        fn drop(&mut self) { let _ = fs::set_permissions(&self.0, self.1.clone()); }
    }
    let temp = TempRoot::new("replace-barrier");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let mut next = operation("import-1", "workspace-1");
    repository.create(next.clone()).unwrap();
    next.apply(AssetImportEvent::Begin, 0).unwrap();
    let directory = temp.path().join("operations/asset-import");
    let restore = RestorePermissions(directory.clone(), fs::metadata(&directory).unwrap().permissions());
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o300)).unwrap();
    let failed = repository.replace(next.clone(), AssetImportState::Selected);
    drop(restore);
    assert_eq!(failed, Err(AssetImportOperationRepositoryError::StorageUnavailable));
    let reopened = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    assert_eq!(reopened.get(next.operation_id()).unwrap(), Some(next.clone()));
    let record = only_record(temp.path());
    let before = fs::read(&record).unwrap();
    assert_eq!(repository.replace(next.clone(), AssetImportState::Selected),
        Err(AssetImportOperationRepositoryError::Conflict));
    assert_eq!(fs::read(&record).unwrap(), before);
    repository.replace(next.clone(), next.state()).unwrap();
    assert_eq!(repository.create(operation("import-1", "workspace-1")),
        Ok(AssetImportOperationCreateOutcome::AlreadyExists));
    assert_eq!(repository.get(next.operation_id()).unwrap(), Some(next));
    assert_eq!(fs::read(record).unwrap(), before);
    assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn publication_barrier_stops_at_owned_root_not_unreadable_parent() {
    use std::os::unix::fs::PermissionsExt;
    struct RestorePermissions(PathBuf, fs::Permissions);
    impl Drop for RestorePermissions {
        fn drop(&mut self) { let _ = fs::set_permissions(&self.0, self.1.clone()); }
    }
    let temp = TempRoot::new("owned-root-boundary");
    let app_root = temp.path().join("owned-app-root");
    fs::create_dir(&app_root).unwrap();
    let restore = RestorePermissions(temp.path().to_path_buf(), fs::metadata(temp.path()).unwrap().permissions());
    fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o300)).unwrap();
    assert_eq!(fs::File::open(temp.path()).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    let mut repository = DurableAssetImportOperationRepository::new(app_root.clone());
    let original = operation("import-1", "workspace-1");
    let result = repository.create(original.clone());
    drop(restore);
    assert_eq!(result, Ok(AssetImportOperationCreateOutcome::Created));
    assert_eq!(DurableAssetImportOperationRepository::new(app_root).get(original.operation_id()).unwrap(),
        Some(original));
}

#[cfg(unix)]
#[test]
fn redirected_root_rejects_create_without_foreign_writes() {
    let temp = TempRoot::new("redirected-root");
    let foreign = temp.path().join("foreign");
    fs::create_dir(&foreign).unwrap();
    fs::write(foreign.join("sentinel"), b"unchanged").unwrap();
    let app_root = temp.path().join("app-root");
    std::os::unix::fs::symlink(&foreign, &app_root).unwrap();
    let mut repository = DurableAssetImportOperationRepository::new(app_root.clone());
    assert_eq!(repository.create(operation("import-1", "workspace-1")),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(fs::read(foreign.join("sentinel")).unwrap(), b"unchanged");
    assert_eq!(fs::read_dir(&foreign).unwrap().count(), 1);
    assert!(fs::symlink_metadata(app_root).unwrap().file_type().is_symlink());
}

#[cfg(unix)]
#[test]
fn redirected_record_rejects_read_replace_create_and_discovery() {
    let temp = TempRoot::new("redirected-record");
    let app_root = temp.path().join("app-root");
    let mut repository = DurableAssetImportOperationRepository::new(app_root.clone());
    let original = operation("import-1", "workspace-1");
    repository.create(original.clone()).unwrap();
    let record = only_record(&app_root);
    let foreign = temp.path().join("foreign-record");
    fs::rename(&record, &foreign).unwrap();
    let before = fs::read(&foreign).unwrap();
    std::os::unix::fs::symlink(&foreign, &record).unwrap();
    assert_eq!(repository.get(original.operation_id()),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.replace(original.clone(), AssetImportState::Selected),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.create(original),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.list_active(&workspace("workspace-1"), 10),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(fs::read(foreign).unwrap(), before);
    assert!(fs::symlink_metadata(record).unwrap().file_type().is_symlink());
}

#[cfg(unix)]
#[test]
fn redirected_empty_parent_cannot_report_missing_or_empty_operations() {
    let temp = TempRoot::new("redirected-empty");
    let app_root = temp.path().join("app-root");
    fs::create_dir_all(app_root.join("operations")).unwrap();
    let foreign = temp.path().join("foreign-empty");
    fs::create_dir(&foreign).unwrap();
    fs::write(foreign.join("sentinel"), b"unchanged").unwrap();
    let redirected = app_root.join("operations/asset-import");
    std::os::unix::fs::symlink(&foreign, &redirected).unwrap();
    let repository = DurableAssetImportOperationRepository::new(app_root);
    assert_eq!(repository.get(&AssetImportOperationId::new("missing").unwrap()),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.list_active(&workspace("workspace-1"), 10),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    let mut repository = repository;
    let original = operation("missing", "workspace-1");
    assert_eq!(repository.create(original.clone()),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.replace(original, AssetImportState::Selected),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(fs::read(foreign.join("sentinel")).unwrap(), b"unchanged");
    assert_eq!(fs::read_dir(foreign).unwrap().count(), 1);
}

#[test]
fn non_regular_record_rejects_read_and_preserves_the_directory() {
    let temp = TempRoot::new("non-regular");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let original = operation("import-1", "workspace-1");
    repository.create(original.clone()).unwrap();
    let path = only_record(temp.path());
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    fs::write(path.join("sentinel"), b"unchanged").unwrap();
    assert_eq!(repository.get(original.operation_id()),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.create(original.clone()),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.replace(original, AssetImportState::Selected),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.list_active(&workspace("workspace-1"), 10),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(fs::read(path.join("sentinel")).unwrap(), b"unchanged");
    assert_eq!(fs::read_dir(path).unwrap().count(), 1);
}

#[test]
fn repository_enforces_expected_state_workspace_scope_and_active_limit() {
    let temp = TempRoot::new("cas");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let first = operation("import-1", "workspace-1");
    let second = operation("import-2", "workspace-1");
    repository.create(first.clone()).expect("first");
    repository.create(second).expect("second");

    assert_eq!(
        repository
            .replace(first, AssetImportState::Staging)
            .expect_err("conflict"),
        AssetImportOperationRepositoryError::Conflict
    );
    assert_eq!(
        repository
            .list_active(&workspace("workspace-1"), 0)
            .expect_err("limit"),
        AssetImportOperationRepositoryError::InvalidLimit
    );
    assert_eq!(
        repository
            .list_active(&workspace("workspace-1"), 1)
            .expect("active")
            .len(),
        1
    );
    assert!(
        repository
            .list_active(&workspace("other"), 10)
            .expect("other")
            .is_empty()
    );
}

#[test]
fn mismatched_record_identity_rejects_get_create_and_replace_without_writes() {
    let temp = TempRoot::new("mismatched-identity");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let first = operation("import-first", "workspace-1");
    let second = operation("import-second", "workspace-1");
    repository.create(first.clone()).unwrap();
    repository.create(second.clone()).unwrap();
    let directory = temp.path().join("operations/asset-import");
    let first_path = directory.join(format!("{}.import", hex(first.operation_id().as_str())));
    let second_path = directory.join(format!("{}.import", hex(second.operation_id().as_str())));
    let first_bytes = fs::read(&first_path).unwrap();
    fs::write(&second_path, &first_bytes).unwrap();

    assert_eq!(repository.get(second.operation_id()),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.create(second.clone()),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.replace(second, AssetImportState::Selected),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(fs::read(first_path).unwrap(), first_bytes);
    assert_eq!(fs::read(second_path).unwrap(), first_bytes);
    assert_eq!(fs::read_dir(directory).unwrap().count(), 2);
}

#[test]
fn mismatched_record_identity_is_not_returned_as_a_recovery_candidate() {
    let temp = TempRoot::new("mismatched-candidate");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let first = operation("import-first", "workspace-1");
    let second = operation("import-second", "workspace-1");
    repository.create(first.clone()).unwrap();
    repository.create(second.clone()).unwrap();
    let directory = temp.path().join("operations/asset-import");
    let first_path = directory.join(format!("{}.import", hex(first.operation_id().as_str())));
    let second_path = directory.join(format!("{}.import", hex(second.operation_id().as_str())));
    let before = fs::read(first_path).unwrap();
    fs::write(&second_path, &before).unwrap();
    assert_eq!(repository.list_active(&workspace("workspace-1"), 10),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(fs::read(second_path).unwrap(), before);
}

#[test]
fn repository_reports_unknown_schema_and_checksum_corruption() {
    let temp = TempRoot::new("corrupt");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let operation = operation("import-1", "workspace-1");
    repository.create(operation.clone()).expect("create");
    let path = only_record(temp.path());

    fs::write(&path, "schema\t3\n").expect("future schema");
    assert_eq!(
        repository
            .get(operation.operation_id())
            .expect_err("schema"),
        AssetImportOperationRepositoryError::UnsupportedSchema
    );

    fs::write(
        &path,
        "schema\t1\nchecksum\t0000000000000000\nstate\tselected\n",
    )
    .expect("corrupt");
    assert_eq!(
        repository
            .get(operation.operation_id())
            .expect_err("corrupt"),
        AssetImportOperationRepositoryError::CorruptedRecord
    );
}

#[test]
fn repository_persists_published_asset_result_for_completed_operation_replay() {
    let temp = TempRoot::new("published-result");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let mut operation = operation("import-result", "workspace-1");
    for (event, progress) in [
        (AssetImportEvent::Begin, 0),
        (AssetImportEvent::ValidationSucceeded, 0),
        (AssetImportEvent::StagingSucceeded, 8),
        (AssetImportEvent::HashingSucceeded, 8),
        (AssetImportEvent::ObjectPublished, 8),
    ] {
        operation.apply(event, progress).expect("advance");
    }
    let asset_id = cabinet_domain::asset::AssetId::from_sha256_hex(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    )
    .expect("asset id");
    operation
        .record_published_asset(asset_id.clone())
        .expect("record published asset");
    repository
        .create(operation.clone())
        .expect("create operation");

    let restarted = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let loaded = restarted
        .get(operation.operation_id())
        .expect("read operation")
        .expect("operation exists");
    assert_eq!(loaded.asset_id(), Some(&asset_id));
    assert_eq!(loaded.state(), AssetImportState::PersistingMetadata);
}

#[test]
fn repository_recovers_metadata_cleanup_intent_after_restart() {
    let temp = TempRoot::new("metadata-cleanup-restart");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let mut operation = operation("import-cleanup", "workspace-1");
    for event in [
        AssetImportEvent::Begin,
        AssetImportEvent::ValidationSucceeded,
        AssetImportEvent::StagingSucceeded,
        AssetImportEvent::HashingSucceeded,
        AssetImportEvent::ObjectPublished,
        AssetImportEvent::MetadataPersisted,
        AssetImportEvent::LinkCleanupFailed,
    ] {
        operation
            .apply(event, 0)
            .expect("advance to cleanup intent");
    }
    let asset_id = cabinet_domain::asset::AssetId::from_sha256_hex(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    )
    .expect("asset id");
    operation
        .record_published_asset(asset_id.clone())
        .expect("record published asset");
    repository
        .create(operation.clone())
        .expect("persist intent");

    let restarted = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let recovered = restarted
        .get(operation.operation_id())
        .expect("read after restart")
        .expect("cleanup intent retained");

    assert_eq!(recovered.state(), AssetImportState::MetadataCleanupRequired);
    assert_eq!(recovered.asset_id(), Some(&asset_id));
    assert_eq!(
        restarted
            .list_active(&workspace("workspace-1"), 10)
            .expect("active")
            .len(),
        1
    );
}

#[test]
fn repository_reads_schema_one_operations_without_a_published_asset_result() {
    let temp = TempRoot::new("schema-one");
    let operation_id = "import-legacy";
    let payload = format!(
        "operation\t{}\nworkspace\t{}\ndocument\t{}\nstate\tcompleted\nattempt\t1\ncompleted\t8\ntotal\t8\n",
        hex(operation_id),
        hex("workspace-1"),
        hex("doc-1")
    );
    let record_path = temp
        .path()
        .join("operations/asset-import")
        .join(format!("{}.import", hex(operation_id)));
    fs::create_dir_all(record_path.parent().expect("parent")).expect("records directory");
    fs::write(
        &record_path,
        format!(
            "schema\t1\nchecksum\t{:016x}\n{payload}",
            checksum(payload.as_bytes())
        ),
    )
    .expect("legacy record");

    let repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let loaded = repository
        .get(&AssetImportOperationId::new(operation_id).expect("operation id"))
        .expect("legacy read")
        .expect("record exists");
    assert_eq!(loaded.state(), AssetImportState::Completed);
    assert_eq!(loaded.asset_id(), None);
}

fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

#[test]
fn oversized_valid_legacy_record_is_rejected_without_rewriting_it() {
    let temp = TempRoot::new("oversized-legacy");
    let id = AssetImportOperationId::new("import-oversized").unwrap();
    let payload = format!(
        "operation\t{}\nworkspace\t{}\ndocument\t{}\nstate\tselected\nattempt\t0\ncompleted\t0\ntotal\t8\n",
        hex(id.as_str()), hex("workspace-1"), hex(&"d".repeat(16 * 1024)),
    );
    let encoded = format!("schema\t1\nchecksum\t{:016x}\n{payload}", checksum(payload.as_bytes()));
    let path = temp.path().join("operations/asset-import").join(format!("{}.import", hex(id.as_str())));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, &encoded).unwrap();
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    assert!(matches!(repository.get(&id), Err(AssetImportOperationRepositoryError::CorruptedRecord)),
        "valid oversized record must not be deserialized as an operation");
    assert!(matches!(repository.list_active(&workspace("workspace-1"), 10),
        Err(AssetImportOperationRepositoryError::CorruptedRecord)));
    let replacement = operation(id.as_str(), "workspace-1");
    assert_eq!(repository.create(replacement.clone()), Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.replace(replacement, AssetImportState::Selected), Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(fs::read(path).unwrap(), encoded.as_bytes());
}

#[test]
fn oversized_new_record_is_not_published_or_used_to_replace_a_valid_record() {
    let temp = TempRoot::new("oversized-publication");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let oversized = |id: &str| AssetImportOperation::new(
        AssetImportOperationId::new(id).unwrap(), workspace("workspace-1"),
        DocumentId::new(&"d".repeat(16 * 1024)).unwrap(), 8,
    ).unwrap();
    assert_eq!(repository.create(oversized("import-new")),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert!(!temp.path().join("operations").exists());

    let original = operation("import-existing", "workspace-1");
    repository.create(original.clone()).unwrap();
    let path = only_record(temp.path());
    let before = fs::read(&path).unwrap();
    assert_eq!(repository.replace(oversized("import-existing"), AssetImportState::Selected),
        Err(AssetImportOperationRepositoryError::CorruptedRecord));
    assert_eq!(repository.get(original.operation_id()).unwrap(), Some(original));
    assert_eq!(fs::read(path).unwrap(), before);
    assert_eq!(fs::read_dir(temp.path().join("operations/asset-import")).unwrap().count(), 1);
}

#[test]
fn valid_schema_one_record_at_the_byte_budget_is_readable() {
    let temp = TempRoot::new("legacy-budget-boundary");
    let id = "import-boundary";
    let encode = |document: &str, total: u64| {
        let payload = format!(
            "operation\t{}\nworkspace\t{}\ndocument\t{}\nstate\tselected\nattempt\t0\ncompleted\t0\ntotal\t{total}\n",
            hex(id), hex("workspace-1"), hex(document),
        );
        format!("schema\t1\nchecksum\t{:016x}\n{payload}", checksum(payload.as_bytes()))
    };
    let budget = 16 * 1024;
    let overhead = encode("d", 8).len() - 2;
    let total = if (budget - overhead) % 2 == 0 { 8 } else { 80 };
    let overhead = encode("d", total).len() - 2;
    let document = "d".repeat((budget - overhead) / 2);
    let content = encode(&document, total);
    assert_eq!(content.len(), budget);
    let path = temp.path().join("operations/asset-import").join(format!("{}.import", hex(id)));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, &content).unwrap();
    let repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let expected = AssetImportOperation::new(AssetImportOperationId::new(id).unwrap(),
        workspace("workspace-1"), DocumentId::new(&document).unwrap(), total).unwrap();
    assert!(repository.get(expected.operation_id()).unwrap().as_ref() == Some(&expected));
    assert!(repository.list_active(&workspace("workspace-1"), 10).unwrap() == vec![expected]);
    assert_eq!(fs::read(path).unwrap(), content.as_bytes());
}

#[test]
fn schema_two_publication_near_the_budget_survives_reopen() {
    let probe = TempRoot::new("budget-probe");
    let id = "import-boundary";
    let make_operation = |document: &str| AssetImportOperation::new(
        AssetImportOperationId::new(id).unwrap(), workspace("workspace-1"),
        DocumentId::new(document).unwrap(), 8,
    ).unwrap();
    DurableAssetImportOperationRepository::new(probe.path().to_path_buf())
        .create(make_operation("d")).unwrap();
    let overhead = fs::read(only_record(probe.path())).unwrap().len() - 2;
    let document = "d".repeat((16 * 1024 - overhead) / 2);
    let temp = TempRoot::new("schema-two-budget-boundary");
    let mut repository = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    let expected = make_operation(&document);
    assert_eq!(repository.create(expected.clone()).unwrap(), AssetImportOperationCreateOutcome::Created);
    let length = fs::metadata(only_record(temp.path())).unwrap().len();
    assert!(length <= 16 * 1024 && 16 * 1024 - length <= 1);
    let reopened = DurableAssetImportOperationRepository::new(temp.path().to_path_buf());
    assert!(reopened.get(expected.operation_id()).unwrap().as_ref() == Some(&expected));
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn operation(id: &str, workspace_id: &str) -> AssetImportOperation {
    AssetImportOperation::new(
        AssetImportOperationId::new(id).expect("id"),
        workspace(workspace_id),
        DocumentId::new("doc-1").expect("document"),
        8,
    )
    .expect("operation")
}

fn workspace(value: &str) -> WorkspaceId {
    WorkspaceId::new(value).expect("workspace")
}

fn only_record(root: &Path) -> PathBuf {
    fs::read_dir(root.join("operations/asset-import"))
        .expect("records")
        .next()
        .expect("record")
        .expect("entry")
        .path()
}

struct TempRoot(PathBuf);
impl TempRoot {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sponzey-asset-operation-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp root");
        Self(path)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
