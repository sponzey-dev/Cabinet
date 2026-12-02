use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_backup_package_store::{
    LocalBackupPackagePolicy, LocalBackupPackageStore,
};
use cabinet_adapters::local_backup_restore_store::LocalBackupRestoreStore;
use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::backup::{BackupJobId, RestoreState};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::backup_package::BackupPackageStore;
use cabinet_ports::backup_restore::BackupRecoveryStore;
use cabinet_ports::backup_restore::{BackupRestoreStore, BackupRestoreStoreError};
use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;

#[test]
fn restore_and_rollback_invalidate_stale_inbox_index() {
    let fixture = Fixture::new("restore-inbox-cache");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let index = fixture.root.join("capture-note/inbox-index").join(format!("{}.json", hex("workspace-1")));
    fs::create_dir_all(index.parent().unwrap()).unwrap();
    fs::write(&index, b"stale-before-restore").unwrap();
    let mut store = fixture.restore_store();
    store.prepare_restore(&workspace(), &package(), &operation(), &manifest).unwrap();
    store.apply_restore(&workspace(), &operation()).unwrap();
    assert!(!index.exists(), "restore must not retain the previous workspace inbox cache");
    fs::write(&index, b"stale-after-restore").unwrap();
    store.rollback_restore(&workspace(), &operation()).unwrap();
    assert!(!index.exists(), "rollback must invalidate a cache built from the restored workspace");
}

#[test]
fn interrupted_projection_rebuild_keeps_restored_data_and_never_rolls_back() {
    let fixture = Fixture::new("rebuilding-roll-forward");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    store.prepare_restore(&workspace(), &package(), &operation(), &manifest).unwrap();
    store.apply_restore(&workspace(), &operation()).unwrap();
    let restored = fixture.authoritative_values();
    assert_eq!(store.begin_projection_rebuild(&workspace(), &operation()).unwrap().state(),
        RestoreState::RebuildingProjections);
    drop(store);
    let mut reopened = fixture.restore_store();
    let report = reopened.recover_startup(&workspace()).unwrap();
    assert!(report.rolled_back_operation_ids().is_empty());
    assert_eq!(report.cleanup_required_operation_ids(), &[operation().as_str()]);
    assert_eq!(fixture.authoritative_values(), restored);
    assert_eq!(reopened.get_restore_status(&workspace(), &operation()).unwrap().unwrap().state(),
        RestoreState::RebuildingProjections);
}

#[test]
fn rebuilding_commit_refuses_changed_authoritative_data() {
    let fixture = Fixture::new("rebuilding-changed-current");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    store.prepare_restore(&workspace(), &package(), &operation(), &manifest).unwrap();
    store.apply_restore(&workspace(), &operation()).unwrap();
    fixture.seed_snapshot("intervening");
    let current = fixture.authoritative_values();
    assert_eq!(store.begin_projection_rebuild(&workspace(), &operation()), Err(BackupRestoreStoreError::Conflict));
    assert_eq!(fixture.authoritative_values(), current);
    assert_eq!(store.get_restore_status(&workspace(), &operation()).unwrap().unwrap().state(), RestoreState::Reopening);
}

#[test]
fn rebuild_finalization_requires_successful_verification_under_exclusive_store() {
    let fixture = Fixture::new("rebuilding-verifier");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    store.prepare_restore(&workspace(), &package(), &operation(), &manifest).unwrap();
    store.apply_restore(&workspace(), &operation()).unwrap();
    store.begin_projection_rebuild(&workspace(), &operation()).unwrap();
    let current = fixture.authoritative_values();
    let contender = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let failed = store.finish_projection_rebuild(&workspace(), &operation(), |_, _| {
        assert!(matches!(contender.acquire(&workspace()), Err(_)));
        Err(BackupRestoreStoreError::StorageUnavailable)
    });
    assert_eq!(failed, Err(BackupRestoreStoreError::StorageUnavailable));
    assert_eq!(fixture.authoritative_values(), current);
    assert_eq!(store.get_restore_status(&workspace(), &operation()).unwrap().unwrap().state(), RestoreState::RebuildingProjections);
    assert_eq!(store.finish_projection_rebuild(&workspace(), &operation(), |_, _| Ok(())).unwrap().state(), RestoreState::Completed);
}

#[test]
fn rebuild_finalization_rejects_changed_authoritative_slots_after_verification() {
    let fixture = Fixture::new("rebuilding-finalize-tamper");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    store.prepare_restore(&workspace(), &package(), &operation(), &manifest).unwrap();
    store.apply_restore(&workspace(), &operation()).unwrap();
    store.begin_projection_rebuild(&workspace(), &operation()).unwrap();
    let result = store.finish_projection_rebuild(&workspace(), &operation(), |_, _| {
        fixture.seed_snapshot("external-change");
        Ok(())
    });
    assert_eq!(result, Err(BackupRestoreStoreError::Conflict));
    assert_eq!(store.get_restore_status(&workspace(), &operation()).unwrap().unwrap().state(), RestoreState::RebuildingProjections);
}

#[test]
fn completed_restore_finishes_interrupted_owned_cleanup_without_rollback() {
    let fixture = Fixture::new("completed-cleanup-recovery");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    store.prepare_restore(&workspace(), &package(), &operation(), &manifest).unwrap();
    store.apply_restore(&workspace(), &operation()).unwrap();
    store.begin_projection_rebuild(&workspace(), &operation()).unwrap();
    store.finish_projection_rebuild(&workspace(), &operation(), |_, _| Ok(())).unwrap();
    let current = fixture.authoritative_values();
    let rollback = fixture.operation_root().join("rollback");
    fs::create_dir_all(&rollback).unwrap();
    fs::write(rollback.join("pending-cleanup"), b"synthetic").unwrap();
    let report = store.recover_startup(&workspace()).unwrap();
    assert!(report.rolled_back_operation_ids().is_empty());
    assert!(report.cleanup_required_operation_ids().is_empty());
    assert!(!rollback.exists());
    assert_eq!(fixture.authoritative_values(), current);
}

#[test]
fn direct_apply_refuses_busy_workspace_without_changing_data_or_status() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let fixture = Fixture::new("direct-apply-busy");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let before = fixture.live_values();
    let mut store = fixture.restore_store();
    let prepared = store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .unwrap();
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let lease = claims.acquire(&workspace()).unwrap();
    assert_eq!(
        store.apply_restore(&workspace(), &operation()),
        Err(BackupRestoreStoreError::Conflict)
    );
    assert_eq!(fixture.live_values(), before);
    assert_eq!(
        store
            .get_restore_status(&workspace(), &operation())
            .unwrap(),
        Some(prepared)
    );
    drop(lease);
    assert_eq!(
        store
            .apply_restore(&workspace(), &operation())
            .unwrap()
            .state(),
        RestoreState::Reopening
    );
}

#[test]
fn restore_refuses_corrupt_import_authority_before_any_target_or_status_effect() {
    let fixture = Fixture::new("restore-import-authority-corrupt");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live");
    let before = fixture.live_values();
    let mut store = fixture.restore_store();
    let prepared = store.prepare_restore(&workspace(), &package(), &operation(), &manifest).unwrap();
    let authority = fixture.root.join("asset-import-authority");
    fs::create_dir_all(&authority).unwrap();
    let epoch = authority.join(format!("{}.epoch", hex("workspace-1")));
    fs::write(&epoch, b"invalid authority").unwrap();
    assert_eq!(store.apply_restore(&workspace(), &operation()), Err(BackupRestoreStoreError::CorruptedOperation));
    assert_eq!(fixture.live_values(), before);
    assert_eq!(store.get_restore_status(&workspace(), &operation()).unwrap(), Some(prepared));
    assert_eq!(fs::read(epoch).unwrap(), b"invalid authority");
}

#[test]
fn restore_view_requires_exact_origin_root_and_workspace_and_borrows_live_lease() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_usecases::workspace_asset_mutation_guard::{
        AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationScope,
    };
    let fixture = Fixture::new("restore-admission");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let before = fixture.live_values();
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let journal = DurableAssetOriginalDeletionOperationRepository::new(fixture.root.clone());
    let guard = AcquireWorkspaceAssetMutationGuardUsecase::new()
        .execute(
            &workspace(),
            WorkspaceAssetMutationScope::WorkspaceSnapshot,
            &claims,
            &journal,
        )
        .unwrap();
    let mut store = fixture.restore_store();
    let other_origin = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    assert!(matches!(
        store.with_restore_admission(&guard, &other_origin),
        Err(BackupRestoreStoreError::Conflict)
    ));
    let foreign = Fixture::new("restore-foreign");
    assert!(matches!(
        foreign
            .restore_store()
            .with_restore_admission(&guard, &claims),
        Err(BackupRestoreStoreError::Conflict)
    ));
    let mut view = store.with_restore_admission(&guard, &claims).unwrap();
    assert_eq!(
        view.request_restore(
            &WorkspaceId::new("other-workspace").unwrap(),
            &package(),
            &operation()
        ),
        Err(BackupRestoreStoreError::Conflict)
    );
    view.prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .unwrap();
    view.apply_restore(&workspace(), &operation()).unwrap();
    view.rollback_restore(&workspace(), &operation()).unwrap();
    assert_eq!(fixture.live_values(), before);
}

#[test]
fn busy_rollback_and_startup_recovery_preserve_applied_bytes_and_status() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let fixture = Fixture::new("rollback-recovery-busy");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let before = fixture.live_values();
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .unwrap();
    let applied = store.apply_restore(&workspace(), &operation()).unwrap();
    let applied_bytes = fixture.authoritative_values();
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let lease = claims.acquire(&workspace()).unwrap();
    assert_eq!(
        store.rollback_restore(&workspace(), &operation()),
        Err(BackupRestoreStoreError::Conflict)
    );
    assert_eq!(
        store.recover_startup(&workspace()),
        Err(BackupRestoreStoreError::Conflict)
    );
    assert_eq!(fixture.authoritative_values(), applied_bytes);
    assert_eq!(
        store
            .get_restore_status(&workspace(), &operation())
            .unwrap(),
        Some(applied)
    );
    drop(lease);
    let report = store.recover_startup(&workspace()).unwrap();
    assert_eq!(report.rolled_back_operation_ids(), &[operation().as_str()]);
    assert_eq!(fixture.live_values(), before);
}

#[test]
fn direct_apply_rejects_related_or_corrupt_deletion_journal_but_allows_other_workspace() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository as Journal;
    use cabinet_domain::{
        asset::AssetId,
        asset_original_deletion_operation::{
            AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId,
            AssetOriginalDeletionState,
        },
    };
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    for mode in 0..3 {
        let fixture = Fixture::new(&format!("restore-reservation-{mode}"));
        fixture.seed_snapshot("backup");
        let manifest = fixture.build_package();
        fixture.seed_snapshot("live-newer");
        let before = fixture.live_values();
        let mut store = fixture.restore_store();
        let prepared = store
            .prepare_restore(&workspace(), &package(), &operation(), &manifest)
            .unwrap();
        Journal::new(fixture.root.clone())
            .reserve(
                AssetOriginalDeletionOperation::restore(
                    AssetOriginalDeletionOperationId::new("pending-delete").unwrap(),
                    if mode == 1 {
                        WorkspaceId::new("other-workspace").unwrap()
                    } else {
                        workspace()
                    },
                    AssetId::from_sha256_hex(&"d".repeat(64)).unwrap(),
                    1,
                    AssetOriginalDeletionState::Reserving,
                    None,
                )
                .unwrap(),
            )
            .unwrap();
        if mode == 2 {
            let records = fixture
                .root
                .join("operations/asset-original-deletion/records");
            let directory = fs::read_dir(records)
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            let record = fs::read_dir(directory)
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            fs::write(record, "corrupt").unwrap();
        }
        let result = store.apply_restore(&workspace(), &operation());
        if mode == 1 {
            assert_eq!(result.unwrap().state(), RestoreState::Reopening);
        } else {
            assert_eq!(
                result,
                Err(if mode == 0 {
                    BackupRestoreStoreError::Conflict
                } else {
                    BackupRestoreStoreError::CorruptedOperation
                })
            );
            assert_eq!(fixture.live_values(), before);
            assert_eq!(
                store
                    .get_restore_status(&workspace(), &operation())
                    .unwrap(),
                Some(prepared)
            );
        }
    }
}

#[test]
#[cfg(unix)]
fn restore_preflight_rejects_redirected_target_parent_before_status_or_current_changes() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new("redirected-target-parent");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    let prepared = store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .unwrap();
    let before = fixture.live_values();
    let assets = fixture.root.join("assets");
    let redirected = fixture.root.join("redirected-assets");
    fs::rename(&assets, &redirected).unwrap();
    symlink(&redirected, &assets).unwrap();
    assert_eq!(
        store.apply_restore(&workspace(), &operation()),
        Err(BackupRestoreStoreError::CorruptedOperation)
    );
    assert_eq!(fixture.live_values(), before);
    assert_eq!(
        store
            .get_restore_status(&workspace(), &operation())
            .unwrap(),
        Some(prepared)
    );
}

#[test]
fn restore_preflight_missing_staged_class_preserves_staging_and_all_current_data() {
    let fixture = Fixture::new("missing-staged-class");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    let prepared = store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .unwrap();
    let before = fixture.live_values();
    fs::remove_dir_all(fixture.operation_root().join("staged/data/asset_objects")).unwrap();
    assert_eq!(
        store.apply_restore(&workspace(), &operation()),
        Err(BackupRestoreStoreError::CorruptedOperation)
    );
    assert_eq!(fixture.live_values(), before);
    assert_eq!(
        store
            .get_restore_status(&workspace(), &operation())
            .unwrap(),
        Some(prepared)
    );
}

#[test]
#[cfg(unix)]
fn restore_preflight_status_rejects_redirected_operation_and_status_file() {
    use std::os::unix::fs::symlink;
    for mode in 0..2 {
        let fixture = Fixture::new(&format!("redirected-status-{mode}"));
        let mut store = fixture.restore_store();
        store
            .request_restore(&workspace(), &package(), &operation())
            .unwrap();
        let target = if mode == 0 {
            fixture.operation_root()
        } else {
            fixture.operation_root().join("status.tsv")
        };
        let redirected = fixture.root.join("redirected-record");
        fs::rename(&target, &redirected).unwrap();
        symlink(&redirected, &target).unwrap();
        assert_eq!(
            store.get_restore_status(&workspace(), &operation()),
            Err(BackupRestoreStoreError::CorruptedOperation)
        );
        assert_eq!(
            store.cancel_restore(&workspace(), &operation()),
            Err(BackupRestoreStoreError::CorruptedOperation)
        );
    }
}

#[test]
fn restore_preflight_status_requires_one_schema_unique_fields_and_bounded_record() {
    for mode in 0..3 {
        let fixture = Fixture::new(&format!("malformed-status-{mode}"));
        let mut store = fixture.restore_store();
        store
            .request_restore(&workspace(), &package(), &operation())
            .unwrap();
        let path = fixture.operation_root().join("status.tsv");
        let original = fs::read_to_string(&path).unwrap();
        let malformed = match mode {
            0 => original.replace("schema\t1\n", ""),
            1 => format!("{original}state\tstaging\n"),
            _ => format!("{}{original}", "schema\t1\n".repeat(9000)),
        };
        fs::write(&path, &malformed).unwrap();
        assert_eq!(
            store.get_restore_status(&workspace(), &operation()),
            Err(BackupRestoreStoreError::CorruptedOperation)
        );
        assert_eq!(
            store.cancel_restore(&workspace(), &operation()),
            Err(BackupRestoreStoreError::CorruptedOperation)
        );
        assert_eq!(fs::read_to_string(path).unwrap(), malformed);
    }
}

#[test]
fn restore_preflight_rechecks_staged_payload_before_any_current_or_status_change() {
    let fixture = Fixture::new("tampered-staged-payload");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    let prepared = store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .unwrap();
    let before = fixture.live_values();
    fs::write(
        fixture
            .operation_root()
            .join("staged/data/asset_objects/asset.bin"),
        b"tampered staged asset",
    )
    .unwrap();
    assert_eq!(
        store.apply_restore(&workspace(), &operation()),
        Err(BackupRestoreStoreError::PackageInvalid)
    );
    assert_eq!(fixture.live_values(), before);
    assert_eq!(
        store
            .get_restore_status(&workspace(), &operation())
            .unwrap(),
        Some(prepared)
    );
}

#[test]
#[cfg(unix)]
fn restore_preflight_rejects_redirected_package_parent_before_staging() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new("redirected-package-parent");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    let packages = fixture.root.join("backup-packages");
    let redirected = fixture.root.join("redirected-packages");
    fs::rename(&packages, &redirected).unwrap();
    symlink(&redirected, &packages).unwrap();
    assert_eq!(
        fixture
            .restore_store()
            .prepare_restore(&workspace(), &package(), &operation(), &manifest),
        Err(BackupRestoreStoreError::CorruptedOperation)
    );
    assert!(!fixture.root.join("restore-operations").exists());
}

#[test]
#[cfg(unix)]
fn restore_preflight_rejects_redirected_target_during_rollback_finalize_and_recovery() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new("redirected-target-recovery");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .unwrap();
    let applied = store.apply_restore(&workspace(), &operation()).unwrap();
    let before = fixture.authoritative_values();
    let status_before = fs::read(fixture.operation_root().join("status.tsv")).unwrap();
    let assets = fixture.root.join("assets");
    let redirected = fixture.root.join("redirected-assets");
    fs::rename(&assets, &redirected).unwrap();
    symlink(&redirected, &assets).unwrap();
    assert_eq!(
        store.rollback_restore(&workspace(), &operation()),
        Err(BackupRestoreStoreError::CorruptedOperation)
    );
    assert_eq!(
        store.finalize_restore(&workspace(), &operation()),
        Err(BackupRestoreStoreError::CorruptedOperation)
    );
    assert_eq!(
        store.recover_startup(&workspace()),
        Err(BackupRestoreStoreError::CorruptedOperation)
    );
    assert_eq!(fixture.authoritative_values(), before);
    assert_eq!(
        store
            .get_restore_status(&workspace(), &operation())
            .unwrap(),
        Some(applied)
    );
    assert_eq!(
        fs::read(fixture.operation_root().join("status.tsv")).unwrap(),
        status_before
    );
    assert!(
        fixture
            .operation_root()
            .join("rollback/asset_objects")
            .is_dir()
    );
}

#[test]
fn restore_checkpoint_rollback_preserves_data_written_after_interrupted_restore() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let fixture = Fixture::new("rollback-newer-writer");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("pre-restore-current");
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .unwrap();
    let applied = store.apply_restore(&workspace(), &operation()).unwrap();
    // Simulate a later participating writer after interruption released the lease.
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let lease = claims.acquire(&workspace()).unwrap();
    fixture.seed_snapshot("newer-writer-current");
    drop(lease);
    let before = fixture.live_values();
    assert_eq!(
        store.rollback_restore(&workspace(), &operation()),
        Err(BackupRestoreStoreError::Conflict)
    );
    assert_eq!(fixture.live_values(), before);
    assert_eq!(
        store
            .get_restore_status(&workspace(), &operation())
            .unwrap(),
        Some(applied)
    );
}

#[test]
fn startup_recovery_preserves_rebuilt_projection_after_interrupted_restore() {
    let fixture = Fixture::new("checkpoint-rebuilt-projection");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("before-restore");
    let mut store = fixture.restore_store();
    store.prepare_restore(&workspace(), &package(), &operation(), &manifest).unwrap();
    store.apply_restore(&workspace(), &operation()).unwrap();
    let authoritative_before = fixture.authoritative_values();
    let graph = fixture.graph_projection();
    fs::create_dir_all(graph.parent().unwrap()).unwrap();
    fs::write(&graph, b"rebuilt graph").unwrap();

    let report = fixture.restore_store().recover_startup(&workspace()).unwrap();
    assert!(report.rolled_back_operation_ids().is_empty());
    assert_eq!(report.cleanup_required_operation_ids(), &[operation().as_str()]);
    assert_eq!(fixture.authoritative_values(), authoritative_before);
    assert_eq!(fs::read(graph).unwrap(), b"rebuilt graph");
}

#[test]
fn restore_checkpoint_startup_preserves_newer_current_and_cannot_finalize_it() {
    let fixture = Fixture::new("checkpoint-startup-drift");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("before-restore");
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .unwrap();
    let applied = store.apply_restore(&workspace(), &operation()).unwrap();
    fixture.seed_snapshot("newer-current");
    let before = fixture.live_values();
    assert_eq!(
        store.finalize_restore(&workspace(), &operation()),
        Err(BackupRestoreStoreError::Conflict)
    );
    let report = fixture
        .restore_store()
        .recover_startup(&workspace())
        .unwrap();
    assert!(report.rolled_back_operation_ids().is_empty());
    assert_eq!(
        report.cleanup_required_operation_ids(),
        &[operation().as_str()]
    );
    assert_eq!(fixture.live_values(), before);
    assert_eq!(
        store
            .get_restore_status(&workspace(), &operation())
            .unwrap(),
        Some(applied)
    );
}

#[test]
fn restore_checkpoint_rejects_missing_foreign_or_corrupt_preimage_without_status_write() {
    for mode in 0..3 {
        let fixture = Fixture::new(&format!("checkpoint-corrupt-{mode}"));
        fixture.seed_snapshot("backup");
        let manifest = fixture.build_package();
        fixture.seed_snapshot("before-restore");
        let mut store = fixture.restore_store();
        store
            .prepare_restore(&workspace(), &package(), &operation(), &manifest)
            .unwrap();
        let applied = store.apply_restore(&workspace(), &operation()).unwrap();
        let checkpoint = fixture.operation_root().join("target-checkpoints.tsv");
        match mode {
            0 => fs::remove_file(checkpoint).unwrap(),
            1 => {
                let text = fs::read_to_string(&checkpoint).unwrap();
                fs::write(
                    checkpoint,
                    text.replace(&hex(operation().as_str()), &hex("foreign-operation")),
                )
                .unwrap();
            }
            _ => fs::write(
                fixture
                    .operation_root()
                    .join("rollback/asset_objects/asset.bin"),
                b"corrupt preimage",
            )
            .unwrap(),
        }
        let before = fixture.authoritative_values();
        assert_eq!(
            store.rollback_restore(&workspace(), &operation()),
            Err(BackupRestoreStoreError::CorruptedOperation)
        );
        assert_eq!(fixture.authoritative_values(), before);
        assert_eq!(
            store
                .get_restore_status(&workspace(), &operation())
                .unwrap(),
            Some(applied)
        );
    }
}

#[test]
fn restore_checkpoint_survives_package_discard_and_partial_rollback_restart() {
    let fixture = Fixture::new("checkpoint-independent-package");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("before-restore");
    let before = fixture.live_values();
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .unwrap();
    store.apply_restore(&workspace(), &operation()).unwrap();
    fixture
        .package_store()
        .discard_package(&workspace(), &package())
        .unwrap();
    let target = fixture
        .root
        .join("assets/objects")
        .join(hex(workspace().as_str()));
    fs::remove_dir_all(&target).unwrap();
    fs::rename(
        fixture.operation_root().join("rollback/asset_objects"),
        &target,
    )
    .unwrap();
    fs::remove_file(
        fixture
            .operation_root()
            .join("journal/asset_objects.applied"),
    )
    .unwrap();
    let report = fixture
        .restore_store()
        .recover_startup(&workspace())
        .unwrap();
    assert_eq!(report.rolled_back_operation_ids(), &[operation().as_str()]);
    assert_eq!(fixture.live_values(), before);
    let second = fixture
        .restore_store()
        .recover_startup(&workspace())
        .unwrap();
    assert!(second.rolled_back_operation_ids().is_empty());
    assert_eq!(fixture.live_values(), before);
}

#[test]
fn restore_checkpoint_resumes_rollback_after_target_removal_or_preimage_rename() {
    for mode in 0..5 {
        let fixture = Fixture::new(&format!("rollback-checkpoint-window-{mode}"));
        fixture.seed_snapshot("backup");
        let manifest = fixture.build_package();
        fixture.seed_snapshot("before-restore");
        let before = fixture.live_values();
        let mut store = fixture.restore_store();
        store
            .prepare_restore(&workspace(), &package(), &operation(), &manifest)
            .unwrap();
        store.apply_restore(&workspace(), &operation()).unwrap();
        let marker = fixture
            .operation_root()
            .join("journal/asset_objects.applied");
        let original = fs::read_to_string(&marker).unwrap();
        fs::write(
            &marker,
            original.replace("phase\tapplied", "phase\trolling_back"),
        )
        .unwrap();
        let target = fixture
            .root
            .join("assets/objects")
            .join(hex(workspace().as_str()));
        if mode < 2 {
            fs::remove_dir_all(&target).unwrap();
        } else {
            let discarded = fixture.operation_root().join("discarded/asset_objects");
            fs::create_dir_all(discarded.parent().unwrap()).unwrap();
            fs::rename(&target, discarded).unwrap();
        }
        if mode % 2 == 1 || mode == 4 {
            fs::rename(
                fixture.operation_root().join("rollback/asset_objects"),
                &target,
            )
            .unwrap();
        }
        if mode == 4 {
            fs::remove_file(&marker).unwrap();
            let discarded = fixture.operation_root().join("discarded/asset_objects");
            fs::remove_dir_all(&discarded).unwrap();
            fs::create_dir(&discarded).unwrap();
            fs::write(discarded.join("partial-cleanup"), b"leftover").unwrap();
        }
        let report = fixture
            .restore_store()
            .recover_startup(&workspace())
            .unwrap();
        assert_eq!(report.rolled_back_operation_ids(), &[operation().as_str()]);
        assert_eq!(fixture.live_values(), before);
        assert!(!fixture.operation_root().join("discarded").exists());
    }
}

#[test]
fn recovery_generation_preserves_actual_deletion_after_interrupted_rollback() {
    for whole_store in [false, true] {
        let fixture = Fixture::new("rollback-later-deletion");
        fixture.seed_snapshot("backup");
        let manifest = fixture.build_package();
        fixture.seed_snapshot("before-restore");
        let mut store = fixture.restore_store();
        store
            .prepare_restore(&workspace(), &package(), &operation(), &manifest)
            .unwrap();
        store.apply_restore(&workspace(), &operation()).unwrap();
        let marker = fixture
            .operation_root()
            .join("journal/asset_objects.applied");
        let original = fs::read_to_string(&marker).unwrap();
        fs::write(
            &marker,
            original.replace("phase\tapplied", "phase\trolling_back"),
        )
        .unwrap();
        let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
        let target = fixture
            .root
            .join("assets/objects")
            .join(hex(workspace().as_str()));
        if whole_store {
            let _lease = claims.acquire_store_exclusive().unwrap();
            fs::remove_dir_all(&target).unwrap();
        } else {
            let _lease = claims.acquire(&workspace()).unwrap();
            fs::remove_dir_all(&target).unwrap();
        }
        let status = fs::read(fixture.operation_root().join("status.tsv")).unwrap();
        let ownership = fs::read(fixture.operation_root().join("recovery-generation.tsv")).unwrap();
        let report = fixture
            .restore_store()
            .recover_startup(&workspace())
            .unwrap();
        assert!(report.rolled_back_operation_ids().is_empty());
        assert_eq!(
            report.cleanup_required_operation_ids(),
            &[operation().as_str()]
        );
        assert!(
            !target.exists(),
            "old recovery must not resurrect legitimately deleted bytes"
        );
        assert_eq!(
            fs::read(fixture.operation_root().join("status.tsv")).unwrap(),
            status
        );
        assert_eq!(
            fs::read(fixture.operation_root().join("recovery-generation.tsv")).unwrap(),
            ownership
        );
    }
}

#[test]
fn recovery_generation_corruption_preserves_current_and_status() {
    for mode in 0..3 {
        let fixture = Fixture::new("rollback-corrupt-generation");
        fixture.seed_snapshot("backup");
        let manifest = fixture.build_package();
        fixture.seed_snapshot("before-restore");
        let mut store = fixture.restore_store();
        store
            .prepare_restore(&workspace(), &package(), &operation(), &manifest)
            .unwrap();
        store.apply_restore(&workspace(), &operation()).unwrap();
        let before = fixture.authoritative_values();
        let status = fs::read(fixture.operation_root().join("status.tsv")).unwrap();
        let path = fixture.operation_root().join("recovery-generation.tsv");
        match mode {
            0 => fs::remove_file(&path).unwrap(),
            1 => {
                let text = fs::read_to_string(&path).unwrap();
                fs::write(
                    &path,
                    text.replace(
                        &format!("operation\t{}", hex(operation().as_str())),
                        "operation\t00",
                    ),
                )
                .unwrap();
            }
            _ => fs::write(
                &path,
                "schema\t1\nworkspace_generation\t18446744073709551616\n",
            )
            .unwrap(),
        }
        assert_eq!(
            store.rollback_restore(&workspace(), &operation()),
            Err(BackupRestoreStoreError::CorruptedOperation)
        );
        assert_eq!(fixture.authoritative_values(), before);
        assert_eq!(
            fs::read(fixture.operation_root().join("status.tsv")).unwrap(),
            status
        );
    }
}

#[test]
fn request_persists_staging_before_copy_and_prepare_resumes_registered_operation() {
    let fixture = Fixture::new("request-resume");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    let mut store = fixture.restore_store();

    let requested = store
        .request_restore(&workspace(), &package(), &operation())
        .expect("request");
    assert_eq!(requested.state(), RestoreState::Staging);
    assert_eq!(
        fixture
            .restore_store()
            .get_restore_status(&workspace(), &operation())
            .unwrap()
            .unwrap()
            .state(),
        RestoreState::Staging
    );
    assert_eq!(
        store.request_restore(&workspace(), &package(), &operation()),
        Err(BackupRestoreStoreError::Conflict)
    );

    let prepared = store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .expect("resume prepare");
    assert_eq!(prepared.state(), RestoreState::Staging);
}

#[test]
fn prepare_requires_valid_package_and_persists_staging_status_across_restart() {
    let fixture = Fixture::new("prepare");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    let package_manifest = fixture.package_root().join("manifest.tsv");
    let package_manifest_before = fs::read(&package_manifest).expect("package manifest");

    let snapshot = fixture
        .restore_store()
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .expect("prepare restore");

    assert_eq!(snapshot.state(), RestoreState::Staging);
    assert_eq!(
        fs::read(package_manifest).expect("package unchanged"),
        package_manifest_before
    );
    let restarted = fixture
        .restore_store()
        .get_restore_status(&workspace(), &operation())
        .expect("read status")
        .expect("operation exists");
    assert_eq!(restarted.state(), RestoreState::Staging);
    assert_eq!(restarted.package_id(), &package());
    let live_before = fixture.live_values();

    let object = fixture.package_root().join("data/asset_objects/asset.bin");
    fs::write(object, b"tampered").expect("tamper");
    assert_eq!(
        fixture.restore_store().prepare_restore(
            &workspace(),
            &package(),
            &BackupJobId::new("operation-2").expect("id"),
            &manifest,
        ),
        Err(BackupRestoreStoreError::PackageInvalid)
    );
    assert_eq!(fixture.live_values(), live_before);
}

#[test]
fn apply_restores_authoritative_data_removes_stale_projections_and_rollback_restores_previous_data()
{
    let fixture = Fixture::new("apply-rollback");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let live_before = fixture.live_values();
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .expect("prepare");

    let applied = store
        .apply_restore(&workspace(), &operation())
        .expect("apply");

    assert_eq!(applied.state(), RestoreState::Reopening);
    for value in fixture.authoritative_values() {
        assert!(String::from_utf8(value).expect("utf8").contains("backup"));
    }
    assert!(!fixture.graph_projection().exists());
    assert!(!fixture.search_projection().exists());

    let rolled_back = store
        .rollback_restore(&workspace(), &operation())
        .expect("rollback");
    assert_eq!(rolled_back.state(), RestoreState::RolledBack);
    assert_eq!(fixture.live_values(), live_before);
    assert!(fixture.graph_projection().exists());
    assert!(fixture.search_projection().exists());
}

#[test]
fn schema_one_restore_without_capture_metadata_clears_live_capture_classification() {
    let fixture = Fixture::new("legacy-capture");
    fixture.seed_snapshot("backup");
    fixture.make_package_legacy_without_capture_metadata();
    let manifest = fixture
        .package_store()
        .inspect_manifest(&workspace(), &package())
        .unwrap();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .unwrap();
    store.apply_restore(&workspace(), &operation()).unwrap();

    assert!(!fixture.capture_metadata().exists());
}

#[test]
fn finalize_requires_applied_state_and_preserves_completed_status() {
    let fixture = Fixture::new("finalize");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .expect("prepare");
    assert_eq!(
        store.finalize_restore(&workspace(), &operation()),
        Err(BackupRestoreStoreError::Conflict)
    );
    store
        .apply_restore(&workspace(), &operation())
        .expect("apply");

    let completed = store
        .finalize_restore(&workspace(), &operation())
        .expect("finalize");

    assert_eq!(completed.state(), RestoreState::Completed);
    assert_eq!(
        fixture
            .restore_store()
            .get_restore_status(&workspace(), &operation())
            .expect("status")
            .expect("completed")
            .state(),
        RestoreState::Completed
    );
}

#[test]
fn cancel_removes_prepared_payload_and_persists_cancelled_status() {
    let fixture = Fixture::new("cancel");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let live_before = fixture.live_values();
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .expect("prepare");

    let cancelled = store
        .cancel_restore(&workspace(), &operation())
        .expect("cancel");

    assert_eq!(cancelled.state(), RestoreState::Cancelled);
    assert_eq!(
        fixture
            .restore_store()
            .get_restore_status(&workspace(), &operation())
            .expect("status")
            .expect("cancelled")
            .state(),
        RestoreState::Cancelled
    );
    assert!(
        !fixture
            .root
            .join("restore-operations")
            .join(hex("workspace-1"))
            .join(hex("operation-1"))
            .join("staged")
            .exists()
    );
    assert_eq!(fixture.live_values(), live_before);
}

#[test]
fn startup_recovery_rolls_back_interrupted_reopen_cleans_temps_and_is_idempotent() {
    let fixture = Fixture::new("startup-recovery");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let live_before = fixture.live_values();
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .expect("prepare");
    store
        .apply_restore(&workspace(), &operation())
        .expect("apply");
    let ws = hex("workspace-1");
    fs::create_dir_all(
        fixture
            .root
            .join("backup-packages")
            .join(&ws)
            .join(".stale.staging"),
    )
    .expect("stale package staging");
    fs::create_dir_all(
        fixture
            .root
            .join("restore-operations")
            .join(&ws)
            .join(".stale.preparing"),
    )
    .expect("stale restore preparing");

    let report = store
        .recover_startup(&workspace())
        .expect("recover startup");

    assert_eq!(report.cleaned_staging_count(), 2);
    assert_eq!(report.rolled_back_operation_ids(), &["operation-1"]);
    assert_eq!(
        fixture
            .restore_store()
            .get_restore_status(&workspace(), &operation())
            .expect("restart status readback")
            .expect("persisted terminal operation")
            .state(),
        RestoreState::RolledBack
    );
    assert_eq!(fixture.live_values(), live_before);
    let second = fixture
        .restore_store()
        .recover_startup(&workspace())
        .expect("idempotent recovery");
    assert_eq!(second.cleaned_staging_count(), 0);
    assert!(second.rolled_back_operation_ids().is_empty());
}

#[test]
fn startup_recovery_retries_durable_recovery_required_operation() {
    let fixture = Fixture::new("recovery-required-restart");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let live_before = fixture.live_values();
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .expect("prepare");
    store
        .apply_restore(&workspace(), &operation())
        .expect("apply");
    store
        .mark_recovery_required(&workspace(), &operation())
        .expect("persist recovery required");

    let report = fixture
        .restore_store()
        .recover_startup(&workspace())
        .expect("restart recovery");

    assert_eq!(report.rolled_back_operation_ids(), &["operation-1"]);
    assert_eq!(fixture.live_values(), live_before);
    assert_eq!(
        fixture
            .restore_store()
            .get_restore_status(&workspace(), &operation())
            .expect("status")
            .expect("operation")
            .state(),
        RestoreState::RolledBack
    );
}

#[test]
fn startup_recovery_fails_closed_before_mutation_when_expected_rollback_slot_is_missing() {
    let fixture = Fixture::new("missing-rollback-slot");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .expect("prepare");
    store
        .apply_restore(&workspace(), &operation())
        .expect("apply");
    store
        .mark_recovery_required(&workspace(), &operation())
        .expect("recovery required");
    let applied_values = fixture.authoritative_values();
    fs::remove_dir_all(fixture.operation_root().join("rollback/current_documents"))
        .expect("remove expected rollback slot");

    let report = fixture
        .restore_store()
        .recover_startup(&workspace())
        .expect("isolate corrupt rollback");

    assert!(report.rolled_back_operation_ids().is_empty());
    assert_eq!(report.cleanup_required_operation_ids(), &["operation-1"]);
    assert_eq!(fixture.authoritative_values(), applied_values);
    assert_eq!(
        fixture
            .restore_store()
            .get_restore_status(&workspace(), &operation())
            .unwrap()
            .unwrap()
            .state(),
        RestoreState::RecoveryRequired
    );
}

#[cfg(unix)]
#[test]
fn startup_recovery_rejects_rollback_symlink_without_touching_outside_or_live_data() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new("rollback-symlink");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .expect("prepare");
    store
        .apply_restore(&workspace(), &operation())
        .expect("apply");
    store
        .mark_recovery_required(&workspace(), &operation())
        .expect("recovery required");
    let applied_values = fixture.authoritative_values();
    let outside = fixture.root.join("outside-protected");
    fs::create_dir_all(&outside).expect("outside");
    fs::write(outside.join("sentinel"), b"outside-safe").expect("sentinel");
    let rollback = fixture.operation_root().join("rollback/current_documents");
    fs::remove_dir_all(&rollback).expect("remove rollback");
    symlink(&outside, &rollback).expect("rollback symlink");

    let report = fixture
        .restore_store()
        .recover_startup(&workspace())
        .expect("isolate symlink");

    assert!(report.rolled_back_operation_ids().is_empty());
    assert_eq!(report.cleanup_required_operation_ids(), &["operation-1"]);
    assert_eq!(fixture.authoritative_values(), applied_values);
    assert_eq!(fs::read(outside.join("sentinel")).unwrap(), b"outside-safe");
}

#[test]
fn startup_recovery_isolates_legacy_ambiguous_marker_without_mutation() {
    let fixture = Fixture::new("legacy-rollback-marker");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    fixture.seed_snapshot("live-newer");
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .expect("prepare");
    store
        .apply_restore(&workspace(), &operation())
        .expect("apply");
    store
        .mark_recovery_required(&workspace(), &operation())
        .expect("recovery required");
    let applied_values = fixture.authoritative_values();
    fs::write(
        fixture
            .operation_root()
            .join("journal/current_documents.applied"),
        b"applied\n",
    )
    .expect("legacy marker");

    let report = fixture
        .restore_store()
        .recover_startup(&workspace())
        .expect("isolate legacy marker");

    assert!(report.rolled_back_operation_ids().is_empty());
    assert_eq!(report.cleanup_required_operation_ids(), &["operation-1"]);
    assert_eq!(fixture.authoritative_values(), applied_values);
}

#[test]
fn startup_recovery_preserves_prepared_operation_and_isolates_corrupt_status() {
    let fixture = Fixture::new("recovery-isolation");
    fixture.seed_snapshot("backup");
    let manifest = fixture.build_package();
    let mut store = fixture.restore_store();
    store
        .prepare_restore(&workspace(), &package(), &operation(), &manifest)
        .expect("prepared operation");
    let corrupt_id = BackupJobId::new("corrupt-operation").expect("id");
    let corrupt_root = fixture
        .root
        .join("restore-operations")
        .join(hex("workspace-1"))
        .join(hex(corrupt_id.as_str()));
    fs::create_dir_all(&corrupt_root).expect("corrupt operation root");
    fs::write(corrupt_root.join("status.tsv"), b"broken").expect("corrupt status");

    let report = store
        .recover_startup(&workspace())
        .expect("isolated recovery");

    assert_eq!(
        report.cleanup_required_operation_ids(),
        &["corrupt-operation"]
    );
    assert_eq!(
        store
            .get_restore_status(&workspace(), &operation())
            .expect("status")
            .expect("prepared remains")
            .state(),
        RestoreState::Staging
    );
}

#[cfg(unix)]
#[test]
fn startup_recovery_preserves_staging_before_rejecting_redirected_operation_entry() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new("complete-recovery-discovery");
    fixture.seed_snapshot("current");
    let before = fixture.authoritative_values();
    let staging = fixture
        .root
        .join("backup-packages")
        .join(hex(workspace().as_str()))
        .join(".pending.staging");
    fs::create_dir_all(&staging).expect("synthetic staging");
    fs::write(staging.join("keep"), b"pending bytes").expect("pending bytes");
    let operations = fixture
        .root
        .join("restore-operations")
        .join(hex(workspace().as_str()));
    fs::create_dir_all(&operations).expect("operations namespace");
    let outside = fixture.root.join("synthetic-outside-operation");
    fs::create_dir_all(&outside).expect("synthetic outside directory");
    symlink(&outside, operations.join(hex("redirect-operation")))
        .expect("redirected operation entry");

    let result = fixture.restore_store().recover_startup(&workspace());
    assert_eq!(fixture.authoritative_values(), before);
    assert_eq!(
        fs::read(staging.join("keep")).expect("staging preserved"),
        b"pending bytes"
    );
    assert!(result.is_err());
}

#[test]
fn startup_recovery_preserves_staging_on_noncanonical_operation_alias() {
    assert_invalid_recovery_name_preserves_staging(&hex("operation-alias").to_uppercase());
}

#[test]
fn startup_recovery_preserves_staging_on_unicode_operation_name() {
    assert_invalid_recovery_name_preserves_staging("한글");
}

#[test]
fn startup_recovery_preserves_staging_on_unknown_hidden_operation() {
    assert_invalid_recovery_name_preserves_staging(".unknown");
}

fn assert_invalid_recovery_name_preserves_staging(name: &str) {
    let fixture = Fixture::new("invalid-recovery-name");
    fixture.seed_snapshot("current");
    let before = fixture.live_values();
    let staging = fixture.seed_recovery_staging();
    let operations = fixture
        .root
        .join("restore-operations")
        .join(hex("workspace-1"));
    fs::create_dir_all(operations.join(name)).expect("invalid operation namespace");
    let result = fixture.restore_store().recover_startup(&workspace());
    assert_eq!(fixture.live_values(), before);
    assert_eq!(
        fs::read(staging.join("keep")).expect("staging preserved"),
        b"pending bytes"
    );
    assert!(
        result.is_err(),
        "invalid namespace cannot be reported as complete"
    );
}

#[test]
fn startup_recovery_preserves_staging_on_combined_discovery_limit() {
    let fixture = Fixture::new("recovery-list-limit");
    fixture.seed_snapshot("current");
    let before = fixture.live_values();
    let staging = fixture.seed_recovery_staging();
    let operations = fixture
        .root
        .join("restore-operations")
        .join(hex("workspace-1"));
    // Reuse the immutable tree-policy bound across both discovered namespaces.
    let limit = 100 * 4 + 1024; // Fixture::policy configures 100 files.
    for index in 0..limit {
        fs::create_dir_all(operations.join(hex(&format!("operation-{index}"))))
            .expect("bounded synthetic operation");
    }
    let result = fixture.restore_store().recover_startup(&workspace());
    assert_eq!(fixture.live_values(), before);
    assert_eq!(
        fs::read(staging.join("keep")).expect("staging preserved"),
        b"pending bytes"
    );
    assert!(
        result.is_err(),
        "combined namespaces must obey one discovery bound"
    );
}

#[cfg(unix)]
#[test]
fn startup_recovery_preflights_all_temporary_trees_before_any_cleanup() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new("all-temp-preflight");
    fixture.seed_snapshot("current");
    let before = fixture.live_values();
    let staging = fixture.seed_recovery_staging();
    let preparing = fixture
        .root
        .join("restore-operations")
        .join(hex("workspace-1"))
        .join(".late.preparing");
    fs::create_dir_all(&preparing).expect("preparing directory");
    let outside = fixture.root.join("synthetic-foreign-file");
    fs::write(&outside, b"foreign bytes").expect("outside bytes");
    symlink(&outside, preparing.join("redirect")).expect("nested redirect");
    assert!(
        fixture
            .restore_store()
            .recover_startup(&workspace())
            .is_err()
    );
    assert_eq!(fixture.live_values(), before);
    assert_eq!(
        fs::read(staging.join("keep")).expect("staging preserved"),
        b"pending bytes"
    );
    assert!(preparing.join("redirect").is_symlink());
    assert_eq!(
        fs::read(outside).expect("outside preserved"),
        b"foreign bytes"
    );
}

#[test]
fn startup_recovery_accepts_exact_combined_discovery_bound() {
    let fixture = Fixture::new("recovery-exact-bound");
    fixture.seed_snapshot("current");
    let before = fixture.live_values();
    let staging = fixture.seed_recovery_staging();
    let operations = fixture
        .root
        .join("restore-operations")
        .join(hex("workspace-1"));
    let operation_count = 100 * 4 + 1024 - 1; // One package staging entry shares the bound.
    for index in 0..operation_count {
        fs::create_dir_all(operations.join(hex(&format!("operation-{index}"))))
            .expect("bounded synthetic operation");
    }
    let report = fixture
        .restore_store()
        .recover_startup(&workspace())
        .expect("exact bound allowed");
    assert_eq!(report.cleaned_staging_count(), 1);
    assert_eq!(
        report.cleanup_required_operation_ids().len(),
        operation_count
    );
    assert!(report.rolled_back_operation_ids().is_empty());
    assert!(!staging.exists());
    assert_eq!(fixture.live_values(), before);
}

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "cabinet-restore-{name}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&root).expect("root");
        Self { root }
    }

    fn policy(&self) -> LocalBackupPackagePolicy {
        LocalBackupPackagePolicy::new(100, 1024 * 1024).expect("policy")
    }

    fn seed_recovery_staging(&self) -> PathBuf {
        let staging = self
            .root
            .join("backup-packages")
            .join(hex("workspace-1"))
            .join(".pending.staging");
        fs::create_dir_all(&staging).expect("synthetic staging");
        fs::write(staging.join("keep"), b"pending bytes").expect("pending bytes");
        staging
    }

    fn package_store(&self) -> LocalBackupPackageStore {
        LocalBackupPackageStore::new(self.root.clone(), self.policy())
    }

    fn restore_store(&self) -> LocalBackupRestoreStore {
        LocalBackupRestoreStore::new(self.root.clone(), self.policy())
    }

    fn operation_root(&self) -> PathBuf {
        self.root
            .join("restore-operations")
            .join(hex("workspace-1"))
            .join(hex("operation-1"))
    }

    fn build_package(&self) -> cabinet_domain::backup::BackupPackageManifest {
        self.package_store()
            .build_package(&workspace(), &package())
            .expect("package")
    }

    fn make_package_legacy_without_capture_metadata(&self) {
        self.build_package();
        fs::remove_dir_all(self.package_root().join("data/capture_inbox_metadata")).unwrap();
        let manifest_path = self.package_root().join("manifest.tsv");
        let manifest = fs::read_to_string(&manifest_path).unwrap();
        let legacy = manifest
            .replace("schema\t2\n", "schema\t1\n")
            .lines()
            .filter(|line| !line.contains("capture_inbox_metadata"))
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(manifest_path, format!("{legacy}\n")).unwrap();
    }

    fn seed_snapshot(&self, marker: &str) {
        let ws = hex("workspace-1");
        for relative in [
            "authoring-current/workspace-1/document.txt".to_string(),
            format!("document-current-pointers/{ws}/pointer.txt"),
            "document-versions/workspace-1/version.txt".to_string(),
            format!("canvases/{ws}/canvas.txt"),
            format!("assets/metadata/{ws}/asset.asset"),
            format!("assets/objects/{ws}/asset.bin"),
            format!("assets/associations/{ws}/asset.link"),
            format!("capture-note/inbox/{ws}/capture.json"),
            format!("graph-projections/{ws}/graph.snapshot"),
            format!("search-projections/{ws}.snapshot"),
        ] {
            let path = self.root.join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("dir");
            fs::write(path, format!("{marker}-data")).expect("fixture");
        }
    }

    fn authoritative_values(&self) -> Vec<Vec<u8>> {
        let ws = hex("workspace-1");
        [
            "authoring-current/workspace-1/document.txt".to_string(),
            format!("document-current-pointers/{ws}/pointer.txt"),
            "document-versions/workspace-1/version.txt".to_string(),
            format!("canvases/{ws}/canvas.txt"),
            format!("assets/metadata/{ws}/asset.asset"),
            format!("assets/objects/{ws}/asset.bin"),
            format!("assets/associations/{ws}/asset.link"),
            format!("capture-note/inbox/{ws}/capture.json"),
        ]
        .into_iter()
        .map(|path| fs::read(self.root.join(path)).expect("live value"))
        .collect()
    }

    fn live_values(&self) -> Vec<Vec<u8>> {
        let mut values = self.authoritative_values();
        values.push(fs::read(self.graph_projection()).expect("graph"));
        values.push(fs::read(self.search_projection()).expect("search"));
        values
    }

    fn graph_projection(&self) -> PathBuf {
        self.root
            .join("graph-projections")
            .join(hex("workspace-1"))
            .join("graph.snapshot")
    }

    fn search_projection(&self) -> PathBuf {
        self.root
            .join("search-projections")
            .join(format!("{}.snapshot", hex("workspace-1")))
    }

    fn capture_metadata(&self) -> PathBuf {
        self.root
            .join("capture-note")
            .join("inbox")
            .join(hex("workspace-1"))
            .join("capture.json")
    }

    fn package_root(&self) -> PathBuf {
        self.root
            .join("backup-packages")
            .join(hex("workspace-1"))
            .join(hex("package-1"))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").expect("workspace")
}

fn package() -> BackupJobId {
    BackupJobId::new("package-1").expect("package")
}

fn operation() -> BackupJobId {
    BackupJobId::new("operation-1").expect("operation")
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
