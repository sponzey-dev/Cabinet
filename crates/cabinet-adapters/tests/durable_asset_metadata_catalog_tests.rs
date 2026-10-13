use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
use cabinet_domain::asset::{
    AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
    AssetMetadata, AssetPreviewCapability,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_metadata_catalog::{
    AssetMetadataArchiveOutcome, AssetMetadataCatalog, AssetMetadataCatalogError,
    AssetMetadataPutOutcome, AssetMetadataRemoveOutcome,
};

#[test]
fn complete_maintenance_record_snapshot_rejects_oversize_and_invalid_namespace_alias() {
    use cabinet_adapters::durable_asset_metadata_catalog::AssetMetadataSnapshotError as Error;
    let root = temp_root("complete-invalid");
    let workspace = WorkspaceId::new("zz").unwrap();
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    catalog.put(&workspace, record('a')).unwrap();
    let path = walk_first_file(&root);
    fs::write(&path, vec![b'x'; 65_537]).unwrap();
    assert_eq!(
        catalog.list_records_complete(&workspace, 10),
        Err(Error::CorruptedRecord)
    );
    fs::rename(
        root.join("assets/metadata/7a7a"),
        root.join("assets/metadata/7A7A"),
    )
    .unwrap();
    assert_eq!(
        catalog.list_workspaces_complete(10),
        Err(Error::CorruptedRecord)
    );
}

#[test]
#[cfg(unix)]
fn complete_maintenance_record_snapshot_rejects_redirected_leaf() {
    use cabinet_adapters::durable_asset_metadata_catalog::AssetMetadataSnapshotError as Error;
    use std::os::unix::fs::symlink;
    let root = temp_root("complete-leaf");
    let workspace = WorkspaceId::new("one").unwrap();
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    catalog.put(&workspace, record('a')).unwrap();
    let path = walk_first_file(&root);
    let foreign = root.join("foreign-record");
    let original = fs::read(&path).unwrap();
    fs::write(&foreign, &original).unwrap();
    fs::remove_file(&path).unwrap();
    symlink(&foreign, &path).unwrap();
    assert_eq!(
        catalog.list_records_complete(&workspace, 10),
        Err(Error::CorruptedRecord)
    );
    assert_eq!(fs::read(foreign).unwrap(), original);
}

#[test]
fn complete_maintenance_snapshots_include_asset_only_and_archived_metadata() {
    let root = temp_root("complete-snapshot");
    let workspace = WorkspaceId::new("asset-only").unwrap();
    let mut catalog = DurableAssetMetadataCatalog::new(root);
    catalog.put(&workspace, record('b')).unwrap();
    catalog.put(&workspace, record('a')).unwrap();
    catalog
        .archive(&workspace, record('a').metadata().id())
        .unwrap();
    assert_eq!(
        catalog.list_workspaces_complete(10).unwrap(),
        vec![workspace.clone()]
    );
    let records = catalog.list_records_complete(&workspace, 10).unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].metadata().id(), record('a').metadata().id());
    assert_eq!(
        records[0].lifecycle(),
        cabinet_domain::asset::AssetLifecycleState::Archived
    );
}

#[test]
fn complete_maintenance_snapshots_reject_quota_instead_of_partial_prefix() {
    use cabinet_adapters::durable_asset_metadata_catalog::AssetMetadataSnapshotError as Error;
    let root = temp_root("complete-quota");
    let workspace = WorkspaceId::new("one").unwrap();
    let mut catalog = DurableAssetMetadataCatalog::new(root);
    catalog.put(&workspace, record('a')).unwrap();
    catalog.put(&workspace, record('b')).unwrap();
    catalog
        .put(&WorkspaceId::new("two").unwrap(), record('c'))
        .unwrap();
    assert_eq!(
        catalog.list_workspaces_complete(1),
        Err(Error::LimitExceeded)
    );
    assert_eq!(
        catalog.list_records_complete(&workspace, 1),
        Err(Error::LimitExceeded)
    );
    assert_eq!(
        catalog.list_workspaces_complete(0),
        Err(Error::InvalidLimit)
    );
}

#[test]
#[cfg(unix)]
fn complete_maintenance_workspace_discovery_rejects_redirected_parent() {
    use cabinet_adapters::durable_asset_metadata_catalog::AssetMetadataSnapshotError as Error;
    use std::os::unix::fs::symlink;
    let root = temp_root("complete-redirect");
    let foreign = temp_root("complete-foreign");
    symlink(&foreign, root.join("assets")).unwrap();
    let catalog = DurableAssetMetadataCatalog::new(root);
    assert_eq!(
        catalog.list_workspaces_complete(10),
        Err(Error::CorruptedRecord)
    );
}

#[test]
fn backup_restore_does_not_reactivate_old_import_compensation_ownership() {
    assert_restore_invalidates_import_ownership(true, false);
}

#[test]
fn backup_restore_does_not_grant_cleanup_authority_from_payload_alone() {
    assert_restore_invalidates_import_ownership(false, false);
}

#[test]
fn backup_restore_rollback_does_not_restore_old_cleanup_authority() {
    assert_restore_invalidates_import_ownership(false, true);
}

fn assert_restore_invalidates_import_ownership(archive_before_restore: bool, rollback: bool) {
    use cabinet_adapters::durable_backup_package_store::{LocalBackupPackagePolicy, LocalBackupPackageStore};
    use cabinet_adapters::local_backup_restore_store::LocalBackupRestoreStore;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_domain::asset_import_operation::AssetImportOperationId;
    use cabinet_domain::backup::{BackupJobId, RestoreState};
    use cabinet_ports::backup_package::BackupPackageStore;
    use cabinet_ports::backup_restore::BackupRestoreStore;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;

    let root = temp_root("restored-import-owner");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let owner = AssetImportOperationId::new("old-import").unwrap();
    let asset = record('a').metadata().id().clone();
    let claims = LocalWorkspaceMutationClaim::new(root.clone());
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    {
        let _lease = claims.acquire(&workspace).unwrap();
        catalog.put_import_owned(&workspace, record('a'), &owner).unwrap();
    }
    let foreign_workspace = WorkspaceId::new("independent-workspace").unwrap();
    {
        let _lease = claims.acquire(&foreign_workspace).unwrap();
        catalog.put_import_owned(&foreign_workspace, record('a'), &owner).unwrap();
    }
    let metadata_path = root.join("assets/metadata/776f726b73706163652d31").join(format!("{}.asset", asset.as_str()));
    let backed_up_metadata = fs::read(&metadata_path).unwrap();
    let policy = LocalBackupPackagePolicy::new(200, 1024 * 1024).unwrap();
    let package = BackupJobId::new("owner-package").unwrap();
    let operation = BackupJobId::new("owner-restore").unwrap();
    let manifest = LocalBackupPackageStore::new(root.clone(), policy)
        .build_package(&workspace, &package).unwrap();
    if archive_before_restore {
        let _lease = claims.acquire(&workspace).unwrap();
        catalog.archive(&workspace, &asset).unwrap();
        assert_eq!(catalog.remove_import_owned(&workspace, &asset, &owner),
            Err(AssetMetadataCatalogError::Conflict));
    }
    let mut restore = LocalBackupRestoreStore::new(root.clone(), policy);
    restore.prepare_restore(&workspace, &package, &operation, &manifest).unwrap();
    restore.apply_restore(&workspace, &operation).unwrap();
    if rollback {
        assert_eq!(restore.rollback_restore(&workspace, &operation).unwrap().state(), RestoreState::RolledBack);
    } else {
        assert_eq!(restore.finalize_restore(&workspace, &operation).unwrap().state(), RestoreState::Completed);
    }
    let before = catalog.get(&workspace, &asset).unwrap();
    assert_eq!(before, Some(record('a')), "backup restores canonical metadata content");
    assert_eq!(fs::read(&metadata_path).unwrap(), backed_up_metadata, "restore preserves payload bytes; live authority is separate");
    {
        let _lease = claims.acquire(&workspace).unwrap();
        assert_eq!(catalog.remove_import_owned(&workspace, &asset, &owner),
            Err(AssetMetadataCatalogError::Conflict),
            "restored metadata must not resurrect invalidated import cleanup authority");
        assert_eq!(catalog.get(&workspace, &asset).unwrap(), before);
        let new_owner = AssetImportOperationId::new("fresh-import").unwrap();
        catalog.put_import_owned(&workspace, record('b'), &new_owner).unwrap();
        assert_eq!(catalog.remove_import_owned(&workspace, record('b').metadata().id(), &new_owner), Ok(AssetMetadataRemoveOutcome::Removed));
    }
    {
        let _lease = claims.acquire(&foreign_workspace).unwrap();
        assert_eq!(catalog.remove_import_owned(&foreign_workspace, &asset, &owner), Ok(AssetMetadataRemoveOutcome::Removed), "restore must not invalidate other workspaces");
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn import_cleanup_ownership_survives_restart_but_not_archive_or_same_hash_reimport() {
    use cabinet_domain::asset_import_operation::AssetImportOperationId;
    let root = temp_root("import-owner");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let old = AssetImportOperationId::new("old-import").unwrap();
    let new = AssetImportOperationId::new("new-import").unwrap();
    let id = record('a').metadata().id().clone();
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    assert_eq!(
        catalog
            .put_import_owned(&workspace, record('a'), &old)
            .unwrap(),
        AssetMetadataPutOutcome::Created
    );
    // A shared import never steals the first attempt's compensation ownership.
    assert_eq!(
        catalog
            .put_import_owned(&workspace, record('a'), &new)
            .unwrap(),
        AssetMetadataPutOutcome::AlreadyPresent
    );
    let mut restarted = DurableAssetMetadataCatalog::new(root);
    assert_eq!(
        restarted.remove_import_owned(&workspace, &id, &new),
        Err(AssetMetadataCatalogError::Conflict)
    );
    assert_eq!(
        restarted
            .remove_import_owned(&workspace, &id, &old)
            .unwrap(),
        AssetMetadataRemoveOutcome::Removed
    );
    restarted
        .put_import_owned(&workspace, record('a'), &new)
        .unwrap();
    assert_eq!(
        restarted.remove_import_owned(&workspace, &id, &old),
        Err(AssetMetadataCatalogError::Conflict)
    );
    restarted.archive(&workspace, &id).unwrap();
    let changed = restarted.get(&workspace, &id).unwrap();
    assert_eq!(
        restarted.remove_import_owned(&workspace, &id, &new),
        Err(AssetMetadataCatalogError::Conflict)
    );
    assert_eq!(restarted.get(&workspace, &id).unwrap(), changed);
    restarted.put(&workspace, record('b')).unwrap();
    assert_eq!(
        restarted.remove_import_owned(&workspace, record('b').metadata().id(), &old),
        Err(AssetMetadataCatalogError::Conflict)
    );
}

#[test]
fn missing_import_epoch_cannot_reauthorize_old_owner_when_new_import_initializes_it() {
    use cabinet_domain::asset_import_operation::AssetImportOperationId;
    let root = temp_root("missing-owner-epoch");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let old = AssetImportOperationId::new("old-import").unwrap();
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    catalog.put_import_owned(&workspace, record('a'), &old).unwrap();
    let epoch = root.join("asset-import-authority/776f726b73706163652d31.epoch");
    let previous = fs::read(&epoch).unwrap();
    fs::remove_file(&epoch).unwrap();
    assert_eq!(catalog.remove_import_owned(&workspace, record('a').metadata().id(), &old), Err(AssetMetadataCatalogError::Conflict));
    catalog.put_import_owned(&workspace, record('b'), &AssetImportOperationId::new("new-import").unwrap()).unwrap();
    assert_ne!(fs::read(&epoch).unwrap(), previous, "missing epoch must never reset to a reusable value");
    assert_eq!(catalog.remove_import_owned(&workspace, record('a').metadata().id(), &old), Err(AssetMetadataCatalogError::Conflict));
    assert_eq!(catalog.get(&workspace, record('a').metadata().id()).unwrap(), Some(record('a')));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn malformed_import_epoch_blocks_cleanup_and_new_owned_publication_without_metadata_effects() {
    use cabinet_domain::asset_import_operation::AssetImportOperationId;
    for malformed in [b"schema\t1\nepoch\tinvalid\n".to_vec(), vec![b'x'; 129]] {
        let root = temp_root("bad-owner-epoch");
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let owner = AssetImportOperationId::new("owner").unwrap();
        let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
        catalog.put_import_owned(&workspace, record('a'), &owner).unwrap();
        let metadata = walk_first_file(&root);
        let before = fs::read(&metadata).unwrap();
        fs::write(root.join("asset-import-authority/776f726b73706163652d31.epoch"), &malformed).unwrap();
        assert_eq!(catalog.remove_import_owned(&workspace, record('a').metadata().id(), &owner), Err(AssetMetadataCatalogError::CorruptedRecord));
        assert_eq!(catalog.put_import_owned(&workspace, record('b'), &owner), Err(AssetMetadataCatalogError::CorruptedRecord));
        assert_eq!(fs::read(metadata).unwrap(), before);
        assert_eq!(catalog.get(&workspace, record('b').metadata().id()).unwrap(), None);
        let _ = fs::remove_dir_all(root);
    }
}

#[test]
#[cfg(unix)]
fn redirected_import_epoch_parent_and_leaf_preserve_local_and_foreign_records() {
    use std::os::unix::fs::symlink;
    use cabinet_domain::asset_import_operation::AssetImportOperationId;
    for parent_redirect in [true, false] {
        let root = temp_root("redirect-owner-epoch");
        let foreign = temp_root("foreign-owner-epoch");
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let owner = AssetImportOperationId::new("owner").unwrap();
        let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
        catalog.put_import_owned(&workspace, record('a'), &owner).unwrap();
        let foreign_record = foreign.join("keep");
        fs::write(&foreign_record, b"foreign bytes").unwrap();
        let authority = root.join("asset-import-authority");
        if parent_redirect {
            fs::rename(&authority, root.join("private-authority-preimage")).unwrap();
            symlink(&foreign, &authority).unwrap();
        } else {
            let epoch = authority.join("776f726b73706163652d31.epoch");
            fs::remove_file(&epoch).unwrap();
            symlink(&foreign_record, &epoch).unwrap();
        }
        let before = catalog.get(&workspace, record('a').metadata().id()).unwrap();
        assert_eq!(catalog.remove_import_owned(&workspace, record('a').metadata().id(), &owner), Err(AssetMetadataCatalogError::CorruptedRecord));
        assert_eq!(catalog.put_import_owned(&workspace, record('b'), &owner), Err(AssetMetadataCatalogError::CorruptedRecord));
        assert_eq!(catalog.get(&workspace, record('a').metadata().id()).unwrap(), before);
        assert_eq!(fs::read(foreign_record).unwrap(), b"foreign bytes");
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(foreign);
    }
}

#[test]
fn legacy_schema3_metadata_remains_readable_but_does_not_certify_live_cleanup() {
    use cabinet_domain::asset_import_operation::AssetImportOperationId;
    let root = temp_root("legacy-owner");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let owner = AssetImportOperationId::new("owner").unwrap();
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    catalog.put_import_owned(&workspace, record('a'), &owner).unwrap();
    let metadata = walk_first_file(&root);
    let current = fs::read_to_string(&metadata).unwrap();
    let payload = current.lines().skip(2).filter(|line| !line.starts_with("import_epoch\t"))
        .map(|line| format!("{line}\n")).collect::<String>();
    let checksum = payload.bytes().fold(0xcbf29ce484222325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3));
    let legacy = format!("schema\t3\nchecksum\t{checksum:016x}\n{payload}");
    fs::write(&metadata, &legacy).unwrap();
    assert_eq!(catalog.get(&workspace, record('a').metadata().id()).unwrap(), Some(record('a')));
    assert_eq!(catalog.remove_import_owned(&workspace, record('a').metadata().id(), &owner), Err(AssetMetadataCatalogError::Conflict));
    assert_eq!(fs::read_to_string(metadata).unwrap(), legacy);
    let _ = fs::remove_dir_all(root);
}

#[test]
#[cfg(unix)]
fn metadata_namespace_and_record_aliases_fail_closed_without_foreign_changes() {
    use std::os::unix::fs::symlink;
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let encoded_workspace = workspace
        .as_str()
        .bytes()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    for relative in [
        "assets".to_owned(),
        "assets/metadata".to_owned(),
        format!("assets/metadata/{encoded_workspace}"),
        format!(
            "assets/metadata/{encoded_workspace}/{}.asset",
            record('a').metadata().id().as_str()
        ),
    ] {
        let root = temp_root("alias-local");
        let foreign = temp_root("alias-foreign");
        let mut foreign_catalog = DurableAssetMetadataCatalog::new(foreign.clone());
        foreign_catalog.put(&workspace, record('a')).unwrap();
        let foreign_record = walk_first_file(&foreign);
        let before = fs::read(&foreign_record).unwrap();
        let alias = root.join(&relative);
        fs::create_dir_all(alias.parent().unwrap()).unwrap();
        symlink(foreign.join(&relative), &alias).unwrap();
        let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
        let id = record('a').metadata().id().clone();
        let operation =
            cabinet_domain::asset_import_operation::AssetImportOperationId::new("alias-import")
                .unwrap();
        assert_eq!(
            catalog.put_import_owned(&workspace, record('a'), &operation),
            Err(AssetMetadataCatalogError::CorruptedRecord)
        );
        assert_eq!(
            catalog.remove_import_owned(&workspace, &id, &operation),
            Err(AssetMetadataCatalogError::CorruptedRecord)
        );
        assert_eq!(
            catalog.put(&workspace, record('a')),
            Err(AssetMetadataCatalogError::CorruptedRecord)
        );
        assert_eq!(
            catalog.get(&workspace, &id),
            Err(AssetMetadataCatalogError::CorruptedRecord)
        );
        assert_eq!(
            catalog.remove(&workspace, &id),
            Err(AssetMetadataCatalogError::CorruptedRecord)
        );
        assert_eq!(
            catalog.archive(&workspace, &id),
            Err(AssetMetadataCatalogError::CorruptedRecord)
        );
        assert_eq!(
            catalog.list(&workspace, None, 10),
            Err(AssetMetadataCatalogError::CorruptedRecord)
        );
        assert!(
            fs::symlink_metadata(&alias)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read(&foreign_record).unwrap(), before);
        if relative.ends_with(".asset") {
            assert_eq!(
                catalog.put(&workspace, record('b')).unwrap(),
                AssetMetadataPutOutcome::Created
            );
            assert_eq!(
                catalog
                    .get(&workspace, record('b').metadata().id())
                    .unwrap(),
                Some(record('b'))
            );
        }
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(foreign).unwrap();
    }
}

#[test]
fn metadata_path_identity_mismatch_is_not_a_current_record() {
    let root = temp_root("wrong-identity");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    catalog.put(&workspace, record('b')).unwrap();
    let path = walk_first_file(&root);
    fs::rename(
        path.clone(),
        path.with_file_name(format!("{}.asset", record('a').metadata().id().as_str())),
    )
    .unwrap();
    assert_eq!(
        catalog.get(&workspace, record('a').metadata().id()),
        Err(AssetMetadataCatalogError::CorruptedRecord)
    );
    assert_eq!(
        catalog.list(&workspace, None, 10),
        Err(AssetMetadataCatalogError::CorruptedRecord)
    );
    assert_eq!(
        catalog.archive(&workspace, record('a').metadata().id()),
        Err(AssetMetadataCatalogError::CorruptedRecord)
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn catalog_survives_restart_is_idempotent_and_lists_stable_cursor_pages() {
    let root = temp_root("restart");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    assert_eq!(
        catalog.put(&workspace, record('a')).expect("put a"),
        AssetMetadataPutOutcome::Created
    );
    assert_eq!(
        catalog.put(&workspace, record('b')).expect("put b"),
        AssetMetadataPutOutcome::Created
    );
    assert_eq!(
        catalog.put(&workspace, record('a')).expect("duplicate"),
        AssetMetadataPutOutcome::AlreadyPresent
    );
    let restarted = DurableAssetMetadataCatalog::new(root.clone());
    let first = restarted.list(&workspace, None, 1).expect("first");
    assert_eq!(first.records().len(), 1);
    assert!(first.next_cursor().is_some());
    let second = restarted
        .list(&workspace, first.next_cursor(), 1)
        .expect("second");
    assert_eq!(second.records().len(), 1);
    assert_ne!(
        first.records()[0].metadata().id(),
        second.records()[0].metadata().id()
    );
    assert_eq!(
        restarted
            .get(&workspace, first.records()[0].metadata().id())
            .expect("get"),
        Some(first.records()[0].clone())
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn catalog_reports_invalid_limit_and_corruption() {
    let root = temp_root("corrupt");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    catalog.put(&workspace, record('a')).expect("put");
    assert_eq!(
        catalog.list(&workspace, None, 0).expect_err("limit"),
        AssetMetadataCatalogError::InvalidLimit
    );
    let record_path = walk_first_file(&root);
    fs::write(record_path, "schema\t99\n").expect("unsupported future schema");
    assert_eq!(
        catalog.list(&workspace, None, 10).expect_err("schema"),
        AssetMetadataCatalogError::UnsupportedSchema
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn catalog_archival_is_idempotent_and_survives_restart() {
    let root = temp_root("archive");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let record = record('d');
    let id = record.metadata().id().clone();
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    catalog.put(&workspace, record).expect("put");

    assert_eq!(
        catalog.archive(&workspace, &id).expect("archive"),
        AssetMetadataArchiveOutcome::Archived
    );
    assert_eq!(
        DurableAssetMetadataCatalog::new(root.clone())
            .get(&workspace, &id)
            .expect("restart get")
            .expect("record")
            .lifecycle(),
        cabinet_domain::asset::AssetLifecycleState::Archived
    );
    assert_eq!(
        catalog.archive(&workspace, &id).expect("duplicate archive"),
        AssetMetadataArchiveOutcome::AlreadyArchived
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn catalog_removal_is_idempotent_and_survives_restart() {
    let root = temp_root("remove");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let record = record('c');
    let id = record.metadata().id().clone();
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    catalog.put(&workspace, record).expect("put");
    assert_eq!(
        catalog.remove(&workspace, &id).expect("remove"),
        AssetMetadataRemoveOutcome::Removed
    );
    assert_eq!(
        DurableAssetMetadataCatalog::new(root.clone())
            .get(&workspace, &id)
            .expect("restart get"),
        None
    );
    assert_eq!(
        catalog.remove(&workspace, &id).expect("duplicate remove"),
        AssetMetadataRemoveOutcome::NotPresent
    );
    let _ = fs::remove_dir_all(root);
}

fn record(fill: char) -> AssetCatalogRecord {
    let id = fill.to_string().repeat(64);
    AssetCatalogRecord::new(
        AssetMetadata::new(
            AssetId::from_sha256_hex(&id).expect("id"),
            AssetFileName::new(&format!("{fill}.pdf")).expect("name"),
            AssetMediaType::new("application/pdf").expect("media"),
            10,
        )
        .expect("metadata"),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .expect("record")
}
fn temp_root(label: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!(
        "sponzey-asset-catalog-{label}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("root");
    root
}
fn walk_first_file(root: &std::path::Path) -> std::path::PathBuf {
    let workspace = fs::read_dir(root.join("assets/metadata"))
        .expect("workspace")
        .next()
        .expect("workspace entry")
        .expect("entry")
        .path();
    fs::read_dir(workspace)
        .expect("records")
        .next()
        .expect("record")
        .expect("entry")
        .path()
}
