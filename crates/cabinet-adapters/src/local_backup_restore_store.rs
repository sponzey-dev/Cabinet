//! Workspace restore mutations own snapshot admission or borrow its exact local issuer.
//! Admission excludes participating writers and pending deletion before operation effects.
//! Paths and records are bounded/non-redirected; staged bytes are rechecked before apply.
//! Attempt-owned before/after fingerprints reject newer current or corrupt rollback evidence.
//! Durable admission generations fence ambiguous rollback absence against later writers.
//! Rolling-back markers and atomic quarantine preserve resumable undo without recursive target loss.
//! Recovery discovers plain directories and preflights temporary trees before cleanup effects.
//! Discovery shares one policy-derived bound and validates canonical identities before effects.
//! Status publication and cleanup sync their directories and read back exact results.
//! Native projection handoff remains a separate unfinished boundary.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use cabinet_domain::backup::{BackupDataClass, BackupJobId, BackupPackageManifest, RestoreState};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::backup_package::{BackupPackageStore, BackupPackageStoreError};
use cabinet_ports::backup_restore::{
    BackupRecoveryReport, BackupRecoveryStore, BackupRestoreOperationSnapshot, BackupRestoreStore,
    BackupRestoreStoreError,
};

use crate::durable_asset_original_deletion_operation_repository::{DurableAssetOriginalDeletionOperationRepository, NoActiveAssetDeletionSnapshot};
use crate::durable_backup_package_store::{
    CURRENT_VERSION_POINTERS_PAYLOAD_DIR, LocalBackupPackagePolicy, LocalBackupPackageStore,
    class_name, fingerprint_restore_slot, fingerprint_staged_current_documents,
    validate_payload_against_manifest, validate_payload_class_names,
    validate_payload_entries_against_manifest,
};
use crate::local_atomic_file::write_text_atomically;
use crate::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
};
use crate::local_workspace_mutation_claim::{BorrowedStoreWorkspaceMutationClaim, LocalMutationGeneration, LocalWorkspaceMutationClaim};
use cabinet_usecases::workspace_asset_mutation_guard::{
    AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationGuard,
    WorkspaceAssetMutationGuardError, WorkspaceAssetMutationScope,
};

const STATUS_FILE: &str = "status.tsv";
const MAX_STATUS_BYTES: u64 = 64 * 1024;
const TARGET_CHECKPOINT_FILE: &str = "target-checkpoints.tsv";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalBackupRestoreStore {
    app_data_root: PathBuf,
    package_policy: LocalBackupPackagePolicy,
}

impl LocalBackupRestoreStore {
    // Called only while the restore/recovery workspace admission is held.
    fn invalidate_restored_inbox_index(&self, workspace: &WorkspaceId) -> Result<(), BackupRestoreStoreError> {
        use cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryError;
        crate::local_capture_note_store::LocalCaptureNoteStore::new(self.app_data_root.clone())
            .invalidate_inbox_index(workspace).map_err(|error| match error {
                CaptureInboxMetadataRepositoryError::StorageUnavailable => BackupRestoreStoreError::StorageUnavailable,
                CaptureInboxMetadataRepositoryError::CorruptedRecord => BackupRestoreStoreError::CorruptedOperation,
            })
    }
    /// Execute and verify projection work under whole-store exclusion, then
    /// validate every authoritative target and rollback preimage before commit.
    /// The verifier must certify current Search, Links and Graph readback; the
    /// borrowed authority and reservation snapshot cannot outlive this call.
    pub fn finish_projection_rebuild(
        &mut self,
        workspace: &WorkspaceId,
        operation: &BackupJobId,
        verify: impl FnOnce(&BorrowedStoreWorkspaceMutationClaim<'_>, &NoActiveAssetDeletionSnapshot)
            -> Result<(), BackupRestoreStoreError>,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let store = claims.acquire_store_exclusive().map_err(|_| BackupRestoreStoreError::Conflict)?;
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone())
            .acquire_no_active_store_snapshot(&store, 10_000)
            .map_err(|_| BackupRestoreStoreError::Conflict)?;
        let borrowed = claims.borrow_store_authority(&store).map_err(|_| BackupRestoreStoreError::Conflict)?;
        let initial = self.load_required(workspace, operation)?;
        if !matches!(initial.state(), RestoreState::RebuildingProjections | RestoreState::CleanupRequired) {
            return Err(BackupRestoreStoreError::Conflict);
        }
        let root = self.operation_root(workspace, operation);
        self.preflight_operation(workspace, operation)?;
        self.preflight_targets(workspace)?;
        validate_authoritative_after(&root, &self.target_slots(workspace))?;
        verify(&borrowed, &reservations)?;
        let _guard = AcquireWorkspaceAssetMutationGuardUsecase::new()
            .execute(workspace, WorkspaceAssetMutationScope::WorkspaceSnapshot, &borrowed, &reservations)
            .map_err(map_restore_admission)?;
        let snapshot = self.load_required(workspace, operation)?;
        if snapshot != initial {
            return Err(BackupRestoreStoreError::Conflict);
        }
        self.preflight_operation(workspace, operation)?;
        self.preflight_targets(workspace)?;
        if snapshot.state() == RestoreState::CleanupRequired {
            // Legacy cleanup-required records can originate after the previous
            // implementation removed rollback, so only exact restored current
            // data plus verified rebuild can authorize forward cleanup.
            validate_authoritative_after(&root, &self.target_slots(workspace))?;
        } else {
            validate_restore_slots(&root, &self.target_slots(workspace), false, true)?;
        }
        // Publish completion only after verification and authoritative readback.
        // Keeping rollback until after publication makes an interrupted cleanup
        // incapable of undoing the committed workspace.
        let completed = snapshot.with_state(RestoreState::Completed);
        self.write_status(&root, &completed)?;
        if remove_path(&root.join("rollback")).and_then(|_| remove_path(&root.join("staged"))).is_err() {
            return self.mark_cleanup_required_admitted(workspace, operation);
        }
        Ok(completed)
    }

    /// Retains exact issuing workspace authority without acquiring a nested lease.
    pub fn with_restore_admission<'a, 'claim>(
        &'a mut self,
        guard: &'a WorkspaceAssetMutationGuard<'claim>,
        origin: &'a LocalWorkspaceMutationClaim,
    ) -> Result<AdmittedLocalBackupRestoreStore<'a, 'claim>, BackupRestoreStoreError> {
        if self.app_data_root.as_os_str().is_empty()
            || !guard.was_acquired_from(origin)
            || !LocalWorkspaceMutationClaim::new(self.app_data_root.clone())
                .shares_authority_with(origin)
        {
            return Err(BackupRestoreStoreError::Conflict);
        }
        guard
            .authorize_scope(
                WorkspaceAssetMutationScope::WorkspaceSnapshot,
                &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
            )
            .map_err(map_restore_admission)?;
        let generation = origin.generation_under(guard).map_err(|error| {
            map_restore_admission(WorkspaceAssetMutationGuardError::Claim(error))
        })?;
        Ok(AdmittedLocalBackupRestoreStore {
            store: self,
            guard,
            generation,
        })
    }

    fn with_owned_admission<T>(
        &mut self,
        workspace: &WorkspaceId,
        action: impl FnOnce(&mut Self, LocalMutationGeneration) -> Result<T, BackupRestoreStoreError>,
    ) -> Result<T, BackupRestoreStoreError> {
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let journal =
            DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone());
        let guard = AcquireWorkspaceAssetMutationGuardUsecase::new()
            .execute(
                workspace,
                WorkspaceAssetMutationScope::WorkspaceSnapshot,
                &claims,
                &journal,
            )
            .map_err(map_restore_admission)?;
        let generation = claims.generation_under(&guard).map_err(|error| {
            map_restore_admission(WorkspaceAssetMutationGuardError::Claim(error))
        })?;
        action(self, generation)
    }

    pub fn new(app_data_root: PathBuf, package_policy: LocalBackupPackagePolicy) -> Self {
        Self {
            app_data_root,
            package_policy,
        }
    }

    fn operations_root(&self, workspace: &WorkspaceId) -> PathBuf {
        self.app_data_root
            .join("restore-operations")
            .join(hex(workspace.as_str()))
    }

    fn preflight_operation(
        &self,
        workspace: &WorkspaceId,
        operation: &BackupJobId,
    ) -> Result<(), BackupRestoreStoreError> {
        for path in [
            self.operation_root(workspace, operation),
            self.preparing_root(workspace, operation),
            self.operations_root(workspace)
                .join(format!(".{}.requesting", hex(operation.as_str()))),
        ] {
            self.validate_tree(&path)?;
        }
        Ok(())
    }

    fn preflight_targets(&self, workspace: &WorkspaceId) -> Result<(), BackupRestoreStoreError> {
        for slot in self.target_slots(workspace) {
            self.validate_tree(&slot.target)?;
        }
        Ok(())
    }

    fn preflight_package(
        &self,
        workspace: &WorkspaceId,
        package: &BackupJobId,
    ) -> Result<(), BackupRestoreStoreError> {
        let root = LocalBackupPackageStore::new(self.app_data_root.clone(), self.package_policy)
            .package_root(workspace, package);
        self.validate_tree(&root)?;
        validate_status_file(&root.join("manifest.tsv"))?;
        Ok(())
    }

    fn validate_tree(&self, target: &Path) -> Result<(), BackupRestoreStoreError> {
        validate_restore_parent(&self.app_data_root, target)?;
        let mut pending = vec![target.to_path_buf()];
        let mut entries = 0_u64;
        let mut bytes = 0_u64;
        // One operation can retain both staged and rollback payloads plus journals.
        let max_entries = self
            .package_policy
            .max_file_count()
            .saturating_mul(4)
            .saturating_add(1024);
        let max_bytes = self
            .package_policy
            .max_total_bytes()
            .saturating_mul(4)
            .saturating_add(MAX_STATUS_BYTES);
        while let Some(path) = pending.pop() {
            let metadata = match fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound && path == target => {
                    continue;
                }
                Err(_) => return Err(BackupRestoreStoreError::StorageUnavailable),
            };
            entries = entries
                .checked_add(1)
                .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
            if entries > max_entries || metadata.file_type().is_symlink() {
                return Err(BackupRestoreStoreError::CorruptedOperation);
            }
            if metadata.is_file() {
                bytes = bytes
                    .checked_add(metadata.len())
                    .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
                if bytes > max_bytes {
                    return Err(BackupRestoreStoreError::CorruptedOperation);
                }
            } else if metadata.is_dir() {
                for entry in
                    fs::read_dir(&path).map_err(|_| BackupRestoreStoreError::StorageUnavailable)?
                {
                    let entry = entry.map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
                    if entries.saturating_add(pending.len() as u64) >= max_entries {
                        return Err(BackupRestoreStoreError::CorruptedOperation);
                    }
                    pending.push(entry.path());
                }
            } else {
                return Err(BackupRestoreStoreError::CorruptedOperation);
            }
        }
        Ok(())
    }

    fn operation_root(&self, workspace: &WorkspaceId, operation: &BackupJobId) -> PathBuf {
        self.operations_root(workspace)
            .join(hex(operation.as_str()))
    }

    fn preparing_root(&self, workspace: &WorkspaceId, operation: &BackupJobId) -> PathBuf {
        self.operations_root(workspace)
            .join(format!(".{}.preparing", hex(operation.as_str())))
    }

    fn write_status(
        &self,
        root: &Path,
        snapshot: &BackupRestoreOperationSnapshot,
    ) -> Result<(), BackupRestoreStoreError> {
        validate_restore_parent(&self.app_data_root, &root.join(STATUS_FILE))?;
        validate_status_file(&root.join(STATUS_FILE))?;
        let text = format!(
            "schema\t1\nworkspace\t{}\npackage\t{}\noperation\t{}\nstate\t{}\n",
            hex(snapshot.workspace_id().as_str()),
            hex(snapshot.package_id().as_str()),
            hex(snapshot.operation_id().as_str()),
            state_name(snapshot.state()),
        );
        if text.len() as u64 > MAX_STATUS_BYTES {
            return Err(BackupRestoreStoreError::CorruptedOperation);
        }
        write_text_atomically(&root.join(STATUS_FILE), text)
            .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
        sync_directory(root)?;
        let written = read_restore_status(&self.app_data_root, &root.join(STATUS_FILE))?
            .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
        if decode_status(&written)? != *snapshot {
            return Err(BackupRestoreStoreError::CorruptedOperation);
        }
        Ok(())
    }

    fn target_slots(&self, workspace: &WorkspaceId) -> Vec<TargetSlot> {
        let document_workspace = encode_document_segment(workspace.as_str());
        let workspace = hex(workspace.as_str());
        vec![
            TargetSlot::replacement_from(
                "current_version_pointers",
                format!(
                    "{}/{}",
                    class_name(BackupDataClass::CurrentDocuments),
                    CURRENT_VERSION_POINTERS_PAYLOAD_DIR
                ),
                self.app_data_root
                    .join(LOCAL_DOCUMENT_POINTER_ROOT)
                    .join(&workspace),
            ),
            TargetSlot::replacement(
                class_name(BackupDataClass::CurrentDocuments),
                self.app_data_root
                    .join("authoring-current")
                    .join(&document_workspace),
            ),
            TargetSlot::replacement(
                class_name(BackupDataClass::VersionHistory),
                self.app_data_root
                    .join(LOCAL_DOCUMENT_VERSION_ROOT)
                    .join(&document_workspace),
            ),
            TargetSlot::replacement(
                class_name(BackupDataClass::CanvasRecords),
                self.app_data_root.join("canvases").join(&workspace),
            ),
            TargetSlot::replacement(
                class_name(BackupDataClass::AssetMetadata),
                self.app_data_root.join("assets/metadata").join(&workspace),
            ),
            TargetSlot::replacement(
                class_name(BackupDataClass::AssetObjects),
                self.app_data_root.join("assets/objects").join(&workspace),
            ),
            TargetSlot::replacement(
                class_name(BackupDataClass::AssetAssociations),
                self.app_data_root
                    .join("assets/associations")
                    .join(&workspace),
            ),
            TargetSlot::replacement(
                class_name(BackupDataClass::CaptureInboxMetadata),
                self.app_data_root
                    .join("capture-note")
                    .join("inbox")
                    .join(&workspace),
            ),
            TargetSlot::remove_only(
                "graph_projection",
                self.app_data_root
                    .join("graph-projections")
                    .join(&workspace),
            ),
            TargetSlot::remove_only(
                "search_projection",
                self.app_data_root
                    .join("search-projections")
                    .join(format!("{workspace}.snapshot")),
            ),
        ]
    }

    fn load_required(
        &self,
        workspace: &WorkspaceId,
        operation: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.get_restore_status(workspace, operation)?
            .ok_or(BackupRestoreStoreError::OperationNotFound)
    }
}

impl LocalBackupRestoreStore {
    fn request_restore_admitted(
        &mut self,
        workspace_id: &WorkspaceId,
        package_id: &BackupJobId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        let root = self.operation_root(workspace_id, operation_id);
        self.preflight_operation(workspace_id, operation_id)?;
        let requesting = self
            .operations_root(workspace_id)
            .join(format!(".{}.requesting", hex(operation_id.as_str())));
        if root.exists() || requesting.exists() {
            return Err(BackupRestoreStoreError::Conflict);
        }
        fs::create_dir_all(&requesting).map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
        let snapshot = BackupRestoreOperationSnapshot::new(
            workspace_id.clone(),
            package_id.clone(),
            operation_id.clone(),
            RestoreState::Staging,
        );
        if let Err(error) = self.write_status(&requesting, &snapshot) {
            let _ = fs::remove_dir_all(&requesting);
            return Err(error);
        }
        fs::rename(&requesting, &root).map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
        sync_directory(
            root.parent()
                .ok_or(BackupRestoreStoreError::StorageUnavailable)?,
        )?;
        Ok(snapshot)
    }

    fn prepare_restore_admitted(
        &mut self,
        workspace_id: &WorkspaceId,
        package_id: &BackupJobId,
        operation_id: &BackupJobId,
        manifest: &BackupPackageManifest,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        let root = self.operation_root(workspace_id, operation_id);
        self.preflight_operation(workspace_id, operation_id)?;
        self.preflight_package(workspace_id, package_id)?;
        let preparing = self.preparing_root(workspace_id, operation_id);
        if root.exists() {
            let snapshot = self.load_required(workspace_id, operation_id)?;
            if snapshot.state() != RestoreState::Staging
                || snapshot.package_id() != package_id
                || root.join("staged").exists()
            {
                return Err(BackupRestoreStoreError::Conflict);
            }
            let staged_payload = root.join("staged/data");
            fs::create_dir_all(&staged_payload)
                .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
            let mut packages =
                LocalBackupPackageStore::new(self.app_data_root.clone(), self.package_policy);
            let inspected = packages
                .inspect_manifest(workspace_id, package_id)
                .map_err(map_package_error)?;
            if inspected != *manifest
                || !packages
                    .validate_package(workspace_id, package_id, manifest)
                    .map_err(map_package_error)?
                    .is_valid()
            {
                let _ = fs::remove_dir_all(root.join("staged"));
                return Err(BackupRestoreStoreError::PackageInvalid);
            }
            if let Err(error) = copy_directory(
                &packages.package_root(workspace_id, package_id).join("data"),
                &staged_payload,
                self.package_policy.max_file_count(),
                self.package_policy.max_total_bytes(),
            ) {
                let _ = fs::remove_dir_all(root.join("staged"));
                return Err(error);
            }
            if !validate_payload_against_manifest(&staged_payload, manifest)
                .map_err(map_package_error)?
                .is_valid()
            {
                let _ = fs::remove_dir_all(root.join("staged"));
                return Err(BackupRestoreStoreError::PackageInvalid);
            }
            fs::create_dir_all(
                staged_payload.join(class_name(BackupDataClass::CaptureInboxMetadata)),
            )
            .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
            return Ok(snapshot);
        }
        if preparing.exists() {
            return Err(BackupRestoreStoreError::Conflict);
        }
        let mut packages =
            LocalBackupPackageStore::new(self.app_data_root.clone(), self.package_policy);
        let inspected = packages
            .inspect_manifest(workspace_id, package_id)
            .map_err(map_package_error)?;
        if inspected != *manifest
            || !packages
                .validate_package(workspace_id, package_id, manifest)
                .map_err(map_package_error)?
                .is_valid()
        {
            return Err(BackupRestoreStoreError::PackageInvalid);
        }
        fs::create_dir_all(preparing.join("staged/data"))
            .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
        let package_payload = packages.package_root(workspace_id, package_id).join("data");
        let staged_payload = preparing.join("staged/data");
        if let Err(error) = copy_directory(
            &package_payload,
            &staged_payload,
            self.package_policy.max_file_count(),
            self.package_policy.max_total_bytes(),
        ) {
            let _ = fs::remove_dir_all(&preparing);
            return Err(error);
        }
        if !validate_payload_against_manifest(&staged_payload, manifest)
            .map_err(map_package_error)?
            .is_valid()
        {
            let _ = fs::remove_dir_all(&preparing);
            return Err(BackupRestoreStoreError::PackageInvalid);
        }
        fs::create_dir_all(staged_payload.join(class_name(BackupDataClass::CaptureInboxMetadata)))
            .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
        let snapshot = BackupRestoreOperationSnapshot::new(
            workspace_id.clone(),
            package_id.clone(),
            operation_id.clone(),
            RestoreState::Staging,
        );
        self.write_status(&preparing, &snapshot)?;
        fs::rename(&preparing, &root).map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
        sync_directory(
            root.parent()
                .ok_or(BackupRestoreStoreError::StorageUnavailable)?,
        )?;
        Ok(snapshot)
    }

    fn apply_restore_admitted(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
        generation: LocalMutationGeneration,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        let snapshot = self.load_required(workspace_id, operation_id)?;
        if snapshot.state() != RestoreState::Staging {
            return Err(BackupRestoreStoreError::Conflict);
        }
        let root = self.operation_root(workspace_id, operation_id);
        self.preflight_operation(workspace_id, operation_id)?;
        self.preflight_targets(workspace_id)?;
        let slots = self.target_slots(workspace_id);
        for slot in &slots {
            if slot.replacement && !root.join("staged/data").join(&slot.staged_key).is_dir() {
                return Err(BackupRestoreStoreError::CorruptedOperation);
            }
        }
        let mut packages =
            LocalBackupPackageStore::new(self.app_data_root.clone(), self.package_policy);
        self.preflight_package(workspace_id, snapshot.package_id())?;
        let manifest = packages
            .inspect_manifest(workspace_id, snapshot.package_id())
            .map_err(map_package_error)?;
        let payload = root.join("staged/data");
        let validation = if manifest.schema_version() == 1 {
            // Preparation intentionally appends this empty legacy compatibility class.
            validate_payload_class_names(&payload, 2).map_err(map_package_error)?;
            let inbox = payload.join(class_name(BackupDataClass::CaptureInboxMetadata));
            if fs::read_dir(inbox)
                .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?
                .next()
                .transpose()
                .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?
                .is_some()
            {
                return Err(BackupRestoreStoreError::PackageInvalid);
            }
            validate_payload_entries_against_manifest(&payload, &manifest)
                .map_err(map_package_error)?
        } else {
            validate_payload_against_manifest(&payload, &manifest).map_err(map_package_error)?
        };
        if !validation.is_valid() {
            return Err(BackupRestoreStoreError::PackageInvalid);
        }
        // Compensation authority is live infrastructure, not restorable user data.
        // Publish its new epoch under the retained workspace admission before effects.
        crate::local_asset_import_ownership::invalidate_epoch(&self.app_data_root, workspace_id)
            .map_err(|error| match error {
                crate::local_asset_import_ownership::OwnershipError::Corrupted => BackupRestoreStoreError::CorruptedOperation,
                crate::local_asset_import_ownership::OwnershipError::Unavailable => BackupRestoreStoreError::StorageUnavailable,
            })?;
        write_target_checkpoints(&root, &snapshot, &slots)?;
        write_recovery_generation(&root, generation)?;
        let applying = snapshot.with_state(RestoreState::Applying);
        self.write_status(&root, &applying)?;
        for slot in &slots {
            let rollback = root.join("rollback").join(slot.key);
            let rollback_expected = slot.target.exists();
            write_slot_marker(&root, slot, rollback_expected, SlotMarkerPhase::Intent)?;
            if rollback_expected {
                create_parent(&rollback)?;
                fs::rename(&slot.target, &rollback)
                    .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
                sync_directory(
                    slot.target
                        .parent()
                        .ok_or(BackupRestoreStoreError::StorageUnavailable)?,
                )?;
                sync_directory(
                    rollback
                        .parent()
                        .ok_or(BackupRestoreStoreError::StorageUnavailable)?,
                )?;
            }
            if slot.replacement {
                let staged = root.join("staged/data").join(&slot.staged_key);
                create_parent(&slot.target)?;
                if fs::rename(&staged, &slot.target).is_err() {
                    let state = if restore_slots(&root, &slots, generation)
                        .and_then(|_| self.invalidate_restored_inbox_index(workspace_id)).is_ok() {
                        RestoreState::RolledBack
                    } else {
                        RestoreState::RecoveryRequired
                    };
                    let _ = self.write_status(&root, &snapshot.with_state(state));
                    return Err(BackupRestoreStoreError::StorageUnavailable);
                }
                sync_directory(
                    staged
                        .parent()
                        .ok_or(BackupRestoreStoreError::StorageUnavailable)?,
                )?;
                sync_directory(
                    slot.target
                        .parent()
                        .ok_or(BackupRestoreStoreError::StorageUnavailable)?,
                )?;
            }
            write_slot_marker(&root, slot, rollback_expected, SlotMarkerPhase::Applied)?;
        }
        self.invalidate_restored_inbox_index(workspace_id)?;
        validate_restore_slots(&root, &slots, false, false)?;
        let applied = snapshot.with_state(RestoreState::Reopening);
        self.write_status(&root, &applied)?;
        Ok(applied)
    }

    fn rollback_restore_admitted(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
        generation: LocalMutationGeneration,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        let snapshot = self.load_required(workspace_id, operation_id)?;
        if snapshot.state() != RestoreState::Reopening {
            return Err(BackupRestoreStoreError::Conflict);
        }
        let root = self.operation_root(workspace_id, operation_id);
        self.preflight_operation(workspace_id, operation_id)?;
        self.preflight_targets(workspace_id)?;
        validate_restore_slots(&root, &self.target_slots(workspace_id), true, false)?;
        authorize_recovery_generation(&root, &self.target_slots(workspace_id), generation)?;
        self.write_status(&root, &snapshot.with_state(RestoreState::RollbackRequired))?;
        restore_slots(&root, &self.target_slots(workspace_id), generation)?;
        self.invalidate_restored_inbox_index(workspace_id)?;
        let rolled_back = snapshot.with_state(RestoreState::RolledBack);
        self.write_status(&root, &rolled_back)?;
        Ok(rolled_back)
    }

    fn finalize_restore_admitted(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        let snapshot = self.load_required(workspace_id, operation_id)?;
        if snapshot.state() != RestoreState::Reopening {
            return Err(BackupRestoreStoreError::Conflict);
        }
        let root = self.operation_root(workspace_id, operation_id);
        self.preflight_operation(workspace_id, operation_id)?;
        self.preflight_targets(workspace_id)?;
        validate_restore_slots(&root, &self.target_slots(workspace_id), false, false)?;
        remove_path(&root.join("rollback"))?;
        remove_path(&root.join("staged"))?;
        let completed = snapshot.with_state(RestoreState::Completed);
        self.write_status(&root, &completed)?;
        Ok(completed)
    }

    fn begin_projection_rebuild_admitted(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        let snapshot = self.load_required(workspace_id, operation_id)?;
        if snapshot.state() != RestoreState::Reopening {
            return Err(BackupRestoreStoreError::Conflict);
        }
        let root = self.operation_root(workspace_id, operation_id);
        self.preflight_operation(workspace_id, operation_id)?;
        self.preflight_targets(workspace_id)?;
        validate_restore_slots(&root, &self.target_slots(workspace_id), false, false)?;
        let rebuilding = snapshot.with_state(RestoreState::RebuildingProjections);
        self.write_status(&root, &rebuilding)?;
        Ok(rebuilding)
    }

    fn cancel_restore_admitted(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        let snapshot = self.load_required(workspace_id, operation_id)?;
        if snapshot.state() != RestoreState::Staging {
            return Err(BackupRestoreStoreError::Conflict);
        }
        let root = self.operation_root(workspace_id, operation_id);
        self.preflight_operation(workspace_id, operation_id)?;
        remove_path(&root.join("staged"))?;
        let cancelled = snapshot.with_state(RestoreState::Cancelled);
        self.write_status(&root, &cancelled)?;
        Ok(cancelled)
    }

    fn get_restore_status_admitted(
        &self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<Option<BackupRestoreOperationSnapshot>, BackupRestoreStoreError> {
        let path = self
            .operation_root(workspace_id, operation_id)
            .join(STATUS_FILE);
        let text = match read_restore_status(&self.app_data_root, &path)? {
            Some(text) => text,
            None => return Ok(None),
        };
        let snapshot = decode_status(&text)?;
        if snapshot.workspace_id() != workspace_id || snapshot.operation_id() != operation_id {
            return Err(BackupRestoreStoreError::CorruptedOperation);
        }
        Ok(Some(snapshot))
    }

    fn mark_cleanup_required_admitted(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        let snapshot = self.load_required(workspace_id, operation_id)?;
        if snapshot.state() != RestoreState::Completed {
            return Err(BackupRestoreStoreError::Conflict);
        }
        let required = snapshot.with_state(RestoreState::CleanupRequired);
        self.write_status(&self.operation_root(workspace_id, operation_id), &required)?;
        Ok(required)
    }

    fn mark_recovery_required_admitted(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        let snapshot = self.load_required(workspace_id, operation_id)?;
        if !matches!(
            snapshot.state(),
            RestoreState::Reopening
                | RestoreState::RollbackRequired
                | RestoreState::RecoveryRequired
        ) {
            return Err(BackupRestoreStoreError::Conflict);
        }
        let required = snapshot.with_state(RestoreState::RecoveryRequired);
        self.write_status(&self.operation_root(workspace_id, operation_id), &required)?;
        Ok(required)
    }
}

impl LocalBackupRestoreStore {
    fn recover_startup_admitted(
        &mut self,
        workspace_id: &WorkspaceId,
        generation: LocalMutationGeneration,
    ) -> Result<BackupRecoveryReport, BackupRestoreStoreError> {
        self.preflight_targets(workspace_id)?;
        for path in [
            self.operations_root(workspace_id),
            self.app_data_root
                .join("backup-packages")
                .join(hex(workspace_id.as_str())),
        ] {
            validate_restore_parent(&self.app_data_root, &path.join("unused"))?;
        }
        let operations_root = self.operations_root(workspace_id);
        // Complete discovery must precede the first cleanup effect. In particular,
        // a redirected operation must not be hidden after unrelated staging was removed.
        let max_entries = self
            .package_policy
            .max_file_count()
            .saturating_mul(4)
            .saturating_add(1024);
        let operation_entries = discover_recovery_directories(&operations_root, max_entries)?;
        let package_entries = discover_recovery_directories(
            &self
                .app_data_root
                .join("backup-packages")
                .join(hex(workspace_id.as_str())),
            max_entries.saturating_sub(operation_entries.len() as u64),
        )?;
        let mut temporary = Vec::new();
        let mut operations = Vec::new();
        for path in &package_entries {
            let name = recovery_directory_name(path)?;
            if is_recovery_temporary(name, &[".staging"])? {
                temporary.push(path.clone());
            } else {
                decode_recovery_directory_id(name)?;
            }
        }
        for path in &operation_entries {
            let name = recovery_directory_name(path)?;
            if is_recovery_temporary(name, &[".preparing", ".requesting"])? {
                temporary.push(path.clone());
            } else {
                operations.push(decode_recovery_directory_id(name)?);
            }
        }
        for path in &temporary {
            self.validate_tree(path)?;
        }
        let mut cleaned = 0;
        for path in temporary {
            fs::remove_dir_all(&path).map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
            sync_directory(
                path.parent()
                    .ok_or(BackupRestoreStoreError::CorruptedOperation)?,
            )?;
            match fs::symlink_metadata(&path) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                _ => return Err(BackupRestoreStoreError::StorageUnavailable),
            }
            cleaned += 1;
        }
        let mut rolled_back = Vec::new();
        let mut cleanup_required = Vec::new();
        for operation in operations {
            let operation_value = operation.as_str().to_string();
            let snapshot = match self.get_restore_status(workspace_id, &operation) {
                Ok(Some(value)) => value,
                Ok(None) | Err(_) => {
                    cleanup_required.push(operation_value);
                    continue;
                }
            };
            if snapshot.state() == RestoreState::Completed {
                let root = self.operation_root(workspace_id, &operation);
                if self.preflight_operation(workspace_id, &operation).is_err() {
                    cleanup_required.push(operation_value);
                    continue;
                }
                let rollback = root.join("rollback");
                let staged = root.join("staged");
                let had_cleanup = rollback.exists() || staged.exists();
                if remove_path(&rollback).and_then(|_| remove_path(&staged))
                    .and_then(|_| sync_directory(&root)).is_err()
                {
                    cleanup_required.push(operation_value);
                    continue;
                }
                if had_cleanup { cleaned += 1; }
                continue;
            }
            // This is a roll-forward commit point. Never run the legacy rollback
            // over a workspace whose derived data may already have been rebuilt.
            // Until the rebuild is resumed and verified, expose an incomplete result.
            if snapshot.state() == RestoreState::RebuildingProjections {
                cleanup_required.push(operation_value);
                continue;
            }
            if snapshot.state() == RestoreState::CleanupRequired {
                cleanup_required.push(operation_value);
                continue;
            }
            if matches!(
                snapshot.state(),
                RestoreState::Applying
                    | RestoreState::Reopening
                    | RestoreState::RollbackRequired
                    | RestoreState::RecoveryRequired
            ) {
                let root = self.operation_root(workspace_id, &operation);
                if self.preflight_operation(workspace_id, &operation).is_err() {
                    cleanup_required.push(operation_value);
                    continue;
                }
                if restore_slots(&root, &self.target_slots(workspace_id), generation).is_err() {
                    cleanup_required.push(operation_value);
                    continue;
                }
                if self.invalidate_restored_inbox_index(workspace_id).is_err() {
                    cleanup_required.push(operation_value);
                    continue;
                }
                let recovered = snapshot.with_state(RestoreState::RolledBack);
                if self.write_status(&root, &recovered).is_err() {
                    cleanup_required.push(operation_value);
                    continue;
                }
                rolled_back.push(operation_value);
            }
        }
        Ok(BackupRecoveryReport::new(
            cleaned,
            rolled_back,
            cleanup_required,
        ))
    }
}

/// Narrow restore view; it cannot outlive the admitted workspace lease.
pub struct AdmittedLocalBackupRestoreStore<'a, 'claim> {
    store: &'a mut LocalBackupRestoreStore,
    guard: &'a WorkspaceAssetMutationGuard<'claim>,
    generation: LocalMutationGeneration,
}
impl AdmittedLocalBackupRestoreStore<'_, '_> {
    fn check_workspace(&self, workspace: &WorkspaceId) -> Result<(), BackupRestoreStoreError> {
        if workspace != self.guard.workspace_id() {
            return Err(BackupRestoreStoreError::Conflict);
        }
        Ok(())
    }
}
fn map_restore_admission(error: WorkspaceAssetMutationGuardError) -> BackupRestoreStoreError {
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepositoryError;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimError;
    match error {
        WorkspaceAssetMutationGuardError::Claim(
            WorkspaceMutationClaimError::StorageUnavailable,
        )
        | WorkspaceAssetMutationGuardError::ReservationRead(
            AssetOriginalDeletionOperationRepositoryError::StorageUnavailable,
        ) => BackupRestoreStoreError::StorageUnavailable,
        WorkspaceAssetMutationGuardError::Claim(WorkspaceMutationClaimError::Conflict)
        | WorkspaceAssetMutationGuardError::AssetReserved
        | WorkspaceAssetMutationGuardError::ReservationRead(
            AssetOriginalDeletionOperationRepositoryError::Conflict
            | AssetOriginalDeletionOperationRepositoryError::AssetReserved,
        ) => BackupRestoreStoreError::Conflict,
        _ => BackupRestoreStoreError::CorruptedOperation,
    }
}

impl BackupRestoreStore for LocalBackupRestoreStore {
    fn request_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        package_id: &BackupJobId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.with_owned_admission(workspace_id, |store, _generation| {
            store.request_restore_admitted(workspace_id, package_id, operation_id)
        })
    }
    fn prepare_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        package_id: &BackupJobId,
        operation_id: &BackupJobId,
        manifest: &BackupPackageManifest,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.with_owned_admission(workspace_id, |store, _generation| {
            store.prepare_restore_admitted(workspace_id, package_id, operation_id, manifest)
        })
    }
    fn apply_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.with_owned_admission(workspace_id, |store, generation| {
            store.apply_restore_admitted(workspace_id, operation_id, generation)
        })
    }
    fn rollback_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.with_owned_admission(workspace_id, |store, generation| {
            store.rollback_restore_admitted(workspace_id, operation_id, generation)
        })
    }
    fn finalize_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.with_owned_admission(workspace_id, |store, _generation| {
            store.finalize_restore_admitted(workspace_id, operation_id)
        })
    }
    fn begin_projection_rebuild(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.with_owned_admission(workspace_id, |store, _| {
            store.begin_projection_rebuild_admitted(workspace_id, operation_id)
        })
    }
    fn cancel_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.with_owned_admission(workspace_id, |store, _generation| {
            store.cancel_restore_admitted(workspace_id, operation_id)
        })
    }
    fn mark_cleanup_required(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.with_owned_admission(workspace_id, |store, _generation| {
            store.mark_cleanup_required_admitted(workspace_id, operation_id)
        })
    }
    fn mark_recovery_required(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.with_owned_admission(workspace_id, |store, _generation| {
            store.mark_recovery_required_admitted(workspace_id, operation_id)
        })
    }
    fn get_restore_status(
        &self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<Option<BackupRestoreOperationSnapshot>, BackupRestoreStoreError> {
        self.get_restore_status_admitted(workspace_id, operation_id)
    }
}
impl BackupRecoveryStore for LocalBackupRestoreStore {
    fn recover_startup(
        &mut self,
        workspace_id: &WorkspaceId,
    ) -> Result<BackupRecoveryReport, BackupRestoreStoreError> {
        self.with_owned_admission(workspace_id, |store, generation| {
            store.recover_startup_admitted(workspace_id, generation)
        })
    }
}

impl BackupRestoreStore for AdmittedLocalBackupRestoreStore<'_, '_> {
    fn request_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        package_id: &BackupJobId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.check_workspace(workspace_id)?;
        self.store
            .request_restore_admitted(workspace_id, package_id, operation_id)
    }
    fn prepare_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        package_id: &BackupJobId,
        operation_id: &BackupJobId,
        manifest: &BackupPackageManifest,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.check_workspace(workspace_id)?;
        self.store
            .prepare_restore_admitted(workspace_id, package_id, operation_id, manifest)
    }
    fn apply_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.check_workspace(workspace_id)?;
        self.store
            .apply_restore_admitted(workspace_id, operation_id, self.generation)
    }
    fn rollback_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.check_workspace(workspace_id)?;
        self.store
            .rollback_restore_admitted(workspace_id, operation_id, self.generation)
    }
    fn finalize_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.check_workspace(workspace_id)?;
        self.store
            .finalize_restore_admitted(workspace_id, operation_id)
    }
    fn begin_projection_rebuild(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.check_workspace(workspace_id)?;
        self.store.begin_projection_rebuild_admitted(workspace_id, operation_id)
    }
    fn cancel_restore(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.check_workspace(workspace_id)?;
        self.store
            .cancel_restore_admitted(workspace_id, operation_id)
    }
    fn mark_cleanup_required(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.check_workspace(workspace_id)?;
        self.store
            .mark_cleanup_required_admitted(workspace_id, operation_id)
    }
    fn mark_recovery_required(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
        self.check_workspace(workspace_id)?;
        self.store
            .mark_recovery_required_admitted(workspace_id, operation_id)
    }
    fn get_restore_status(
        &self,
        workspace_id: &WorkspaceId,
        operation_id: &BackupJobId,
    ) -> Result<Option<BackupRestoreOperationSnapshot>, BackupRestoreStoreError> {
        self.check_workspace(workspace_id)?;
        self.store
            .get_restore_status_admitted(workspace_id, operation_id)
    }
}
impl BackupRecoveryStore for AdmittedLocalBackupRestoreStore<'_, '_> {
    fn recover_startup(
        &mut self,
        workspace_id: &WorkspaceId,
    ) -> Result<BackupRecoveryReport, BackupRestoreStoreError> {
        self.check_workspace(workspace_id)?;
        self.store
            .recover_startup_admitted(workspace_id, self.generation)
    }
}

struct TargetSlot {
    key: &'static str,
    staged_key: PathBuf,
    target: PathBuf,
    replacement: bool,
}

impl TargetSlot {
    fn replacement(key: &'static str, target: PathBuf) -> Self {
        Self {
            key,
            staged_key: PathBuf::from(key),
            target,
            replacement: true,
        }
    }

    fn replacement_from(key: &'static str, staged_key: String, target: PathBuf) -> Self {
        Self {
            key,
            staged_key: PathBuf::from(staged_key),
            target,
            replacement: true,
        }
    }

    fn remove_only(key: &'static str, target: PathBuf) -> Self {
        Self {
            key,
            staged_key: PathBuf::from(key),
            target,
            replacement: false,
        }
    }
}

fn recovery_generation_text(
    root: &Path,
    generation: LocalMutationGeneration,
) -> Result<String, BackupRestoreStoreError> {
    let status = read_restore_status(root, &root.join(STATUS_FILE))?
        .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
    let snapshot = decode_status(&status)?;
    Ok(format!(
        "{}store_generation\t{}\nworkspace_generation\t{}\n",
        checkpoint_prefix(&snapshot),
        generation.store,
        generation.workspace
    ))
}

fn write_recovery_generation(
    root: &Path,
    generation: LocalMutationGeneration,
) -> Result<(), BackupRestoreStoreError> {
    let text = recovery_generation_text(root, generation)?;
    let path = root.join("recovery-generation.tsv");
    // Validate existing namespace before atomic replacement, not after redirect effects.
    read_restore_status(root, &path)?;
    write_text_atomically(&path, &text).map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
    sync_directory(root)?;
    if read_restore_status(root, &path)?.as_deref() != Some(text.as_str()) {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    Ok(())
}

fn authorize_recovery_generation(
    root: &Path,
    slots: &[TargetSlot],
    current: LocalMutationGeneration,
) -> Result<(), BackupRestoreStoreError> {
    let text = read_restore_status(root, &root.join("recovery-generation.tsv"))?
        .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
    let status = read_restore_status(root, &root.join(STATUS_FILE))?
        .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
    let snapshot = decode_status(&status)?;
    let remainder = text
        .strip_prefix(&checkpoint_prefix(&snapshot))
        .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
    let mut lines = remainder.lines();
    let mut number = |key: &str| -> Result<u64, BackupRestoreStoreError> {
        let raw = lines
            .next()
            .and_then(|line| line.strip_prefix(key))
            .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
        raw.parse::<u64>()
            .ok()
            .filter(|value| raw == value.to_string())
            .ok_or(BackupRestoreStoreError::CorruptedOperation)
    };
    let previous = LocalMutationGeneration {
        store: number("store_generation\t")?,
        workspace: number("workspace_generation\t")?,
    };
    if previous.workspace == 0 {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    if lines.next().is_some() || text != recovery_generation_text(root, previous)? {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    // Full after/current and private-before matches can re-establish ownership after
    // a no-effect admission. Only an ambiguous missing target needs the no-intervening
    // admission fence; never treat that absence as proof of rollback progress.
    let checkpoints = load_target_checkpoints(root, slots)?;
    let mut ambiguous = false;
    for (slot, checkpoint) in slots.iter().zip(checkpoints) {
        if fingerprint_restore_slot(&slot.target).map_err(map_package_error)? == "missing"
            && checkpoint.after != "missing"
            && checkpoint.before != "missing"
        {
            ambiguous = true;
        }
    }
    if ambiguous && !current.follows(previous) {
        return Err(BackupRestoreStoreError::Conflict);
    }
    Ok(())
}

fn restore_slots(
    root: &Path,
    slots: &[TargetSlot],
    generation: LocalMutationGeneration,
) -> Result<(), BackupRestoreStoreError> {
    let markers = validate_restore_slots(root, slots, true, false)?;
    authorize_recovery_generation(root, slots, generation)?;
    // Claim this retry durably before any target move. A later admission invalidates
    // ambiguous absence even when the bytes happen to match an old fingerprint.
    write_recovery_generation(root, generation)?;
    let checkpoints = load_target_checkpoints(root, slots)?;
    for ((slot, marker), checkpoint) in slots.iter().zip(markers).zip(checkpoints).rev() {
        let Some(marker) = marker else {
            continue;
        };
        let rollback = root.join("rollback").join(slot.key);
        let before = &checkpoint.before;
        let current = fingerprint_restore_slot(&slot.target).map_err(map_package_error)?;
        let preimage = fingerprint_restore_slot(&rollback).map_err(map_package_error)?;
        let restored = current == *before && preimage == "missing";
        write_slot_marker(
            root,
            slot,
            marker.rollback_expected,
            SlotMarkerPhase::RollingBack,
        )?;
        if !restored && current != "missing" {
            // Atomic quarantine avoids an unrecognizable partially-recursively-removed tree.
            let discarded = root.join("discarded").join(slot.key);
            if discarded.exists() {
                return Err(BackupRestoreStoreError::CorruptedOperation);
            }
            create_parent(&discarded)?;
            fs::rename(&slot.target, &discarded)
                .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
            sync_directory(
                slot.target
                    .parent()
                    .ok_or(BackupRestoreStoreError::StorageUnavailable)?,
            )?;
            sync_directory(
                discarded
                    .parent()
                    .ok_or(BackupRestoreStoreError::StorageUnavailable)?,
            )?;
        }
        if marker.rollback_expected && !restored {
            create_parent(&slot.target)?;
            fs::rename(&rollback, &slot.target)
                .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
            sync_directory(
                rollback
                    .parent()
                    .ok_or(BackupRestoreStoreError::StorageUnavailable)?,
            )?;
            sync_directory(
                slot.target
                    .parent()
                    .ok_or(BackupRestoreStoreError::StorageUnavailable)?,
            )?;
        }
        if fingerprint_restore_slot(&slot.target).map_err(map_package_error)? != *before {
            return Err(BackupRestoreStoreError::CorruptedOperation);
        }
        remove_path(&slot_marker(root, slot))?;
        sync_directory(&root.join("journal"))?;
    }
    // At this point all current targets match the preimage and markers are absent.
    // Interrupted private cleanup can therefore be retried without deleting current data.
    validate_restore_slots(root, slots, true, false)?;
    remove_path(&root.join("discarded"))?;
    sync_directory(root)?;
    Ok(())
}

struct TargetCheckpoint {
    before: String,
    after: String,
}

fn checkpoint_prefix(snapshot: &BackupRestoreOperationSnapshot) -> String {
    format!(
        "schema\t1\nworkspace\t{}\noperation\t{}\npackage\t{}\n",
        hex(snapshot.workspace_id().as_str()),
        hex(snapshot.operation_id().as_str()),
        hex(snapshot.package_id().as_str())
    )
}

fn write_target_checkpoints(
    root: &Path,
    snapshot: &BackupRestoreOperationSnapshot,
    slots: &[TargetSlot],
) -> Result<(), BackupRestoreStoreError> {
    let mut text = checkpoint_prefix(snapshot);
    for slot in slots {
        let before = fingerprint_restore_slot(&slot.target).map_err(map_package_error)?;
        let after = if slot.key == class_name(BackupDataClass::CurrentDocuments) {
            fingerprint_staged_current_documents(&root.join("staged/data").join(&slot.staged_key))
                .map_err(map_package_error)?
        } else if slot.replacement {
            fingerprint_restore_slot(&root.join("staged/data").join(&slot.staged_key))
                .map_err(map_package_error)?
        } else {
            "missing".into()
        };
        text.push_str(&format!("{}\t{before}\t{after}\n", slot.key));
    }
    let path = root.join(TARGET_CHECKPOINT_FILE);
    if text.len() as u64 > MAX_STATUS_BYTES {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    if let Some(existing) = read_restore_status(root, &path)? {
        if existing != text {
            return Err(BackupRestoreStoreError::Conflict);
        }
        return Ok(());
    }
    write_text_atomically(&path, text.clone())
        .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
    if read_restore_status(root, &path)?.as_deref() != Some(text.as_str()) {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    Ok(())
}

fn load_target_checkpoints(
    root: &Path,
    slots: &[TargetSlot],
) -> Result<Vec<TargetCheckpoint>, BackupRestoreStoreError> {
    let snapshot = decode_status(
        &read_restore_status(root, &root.join(STATUS_FILE))?
            .ok_or(BackupRestoreStoreError::CorruptedOperation)?,
    )?;
    let text = read_restore_status(root, &root.join(TARGET_CHECKPOINT_FILE))?
        .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
    let prefix = checkpoint_prefix(&snapshot);
    let body = text
        .strip_prefix(&prefix)
        .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
    let mut lines = body.lines();
    let mut checkpoints = Vec::with_capacity(slots.len());
    for slot in slots {
        let fields = lines
            .next()
            .ok_or(BackupRestoreStoreError::CorruptedOperation)?
            .split('\t')
            .collect::<Vec<_>>();
        if fields.len() != 3
            || fields[0] != slot.key
            || !valid_fingerprint(fields[1])
            || !valid_fingerprint(fields[2])
        {
            return Err(BackupRestoreStoreError::CorruptedOperation);
        }
        checkpoints.push(TargetCheckpoint {
            before: fields[1].into(),
            after: fields[2].into(),
        });
    }
    if lines.next().is_some() {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    Ok(checkpoints)
}

fn valid_fingerprint(value: &str) -> bool {
    value == "missing"
        || value
            .strip_prefix("d:")
            .or_else(|| value.strip_prefix("f:"))
            .is_some_and(|digest| {
                digest.len() == 64
                    && digest
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            })
}

fn validate_authoritative_after(root: &Path, slots: &[TargetSlot]) -> Result<(), BackupRestoreStoreError> {
    for (slot, checkpoint) in slots.iter().zip(load_target_checkpoints(root, slots)?) {
        if slot.replacement && fingerprint_restore_slot(&slot.target).map_err(map_package_error)? != checkpoint.after {
            return Err(BackupRestoreStoreError::Conflict);
        }
    }
    Ok(())
}

fn validate_restore_slots(
    root: &Path,
    slots: &[TargetSlot],
    allow_undo: bool,
    allow_rebuilt_projections: bool,
) -> Result<Vec<Option<SlotMarker>>, BackupRestoreStoreError> {
    let checkpoints = load_target_checkpoints(root, slots)?;
    let mut markers = Vec::with_capacity(slots.len());
    for (slot, checkpoint) in slots.iter().zip(checkpoints) {
        let marker_path = slot_marker(root, slot);
        let marker = match fs::symlink_metadata(&marker_path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => {
                let text = read_restore_status(root, &marker_path)?
                    .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
                Some(decode_slot_marker(&text)?)
            }
            Ok(_) => return Err(BackupRestoreStoreError::CorruptedOperation),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(_) => return Err(BackupRestoreStoreError::StorageUnavailable),
        };
        let rollback = root.join("rollback").join(slot.key);
        let current = fingerprint_restore_slot(&slot.target).map_err(map_package_error)?;
        let discarded = fingerprint_restore_slot(&root.join("discarded").join(slot.key))
            .map_err(map_package_error)?;
        if !allow_undo && marker.is_none() {
            return Err(BackupRestoreStoreError::CorruptedOperation);
        }
        if marker.is_some_and(|value| !matches!(value._phase, SlotMarkerPhase::RollingBack))
            && discarded != "missing"
        {
            return Err(BackupRestoreStoreError::CorruptedOperation);
        }
        if marker.is_some() && discarded != "missing" && discarded != checkpoint.after {
            return Err(BackupRestoreStoreError::CorruptedOperation);
        }
        if let Some(marker) = marker {
            if marker.rollback_expected != (checkpoint.before != "missing") {
                return Err(BackupRestoreStoreError::CorruptedOperation);
            }
            let preimage = fingerprint_restore_slot(&rollback).map_err(map_package_error)?;
            if !allow_undo && matches!(marker._phase, SlotMarkerPhase::RollingBack) {
                return Err(BackupRestoreStoreError::Conflict);
            }
            let pending = preimage == checkpoint.before
                && (current == checkpoint.after
                    || (allow_rebuilt_projections && !slot.replacement)
                    || (matches!(
                        marker._phase,
                        SlotMarkerPhase::Intent | SlotMarkerPhase::RollingBack
                    ) && current == "missing"));
            let restored = allow_undo
                && matches!(
                    marker._phase,
                    SlotMarkerPhase::Intent | SlotMarkerPhase::RollingBack
                )
                && current == checkpoint.before
                && preimage == "missing";
            if preimage != checkpoint.before && !restored {
                return Err(BackupRestoreStoreError::CorruptedOperation);
            }
            if !pending && !restored {
                return Err(BackupRestoreStoreError::Conflict);
            }
        } else if current != checkpoint.before {
            return Err(BackupRestoreStoreError::Conflict);
        }
        if let Some(marker) = marker {
            match fs::symlink_metadata(&rollback) {
                Ok(metadata)
                    if marker.rollback_expected
                        && !metadata.file_type().is_symlink()
                        && (metadata.is_dir() || metadata.is_file()) => {}
                Ok(_) => return Err(BackupRestoreStoreError::CorruptedOperation),
                Err(error)
                    if error.kind() == std::io::ErrorKind::NotFound
                        && !marker.rollback_expected => {}
                Err(error)
                    if error.kind() == std::io::ErrorKind::NotFound
                        && matches!(
                            marker._phase,
                            SlotMarkerPhase::Intent | SlotMarkerPhase::RollingBack
                        )
                        && current == checkpoint.before => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Err(BackupRestoreStoreError::CorruptedOperation);
                }
                Err(_) => return Err(BackupRestoreStoreError::StorageUnavailable),
            }
        } else {
            match fs::symlink_metadata(&rollback) {
                Ok(_) => return Err(BackupRestoreStoreError::CorruptedOperation),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err(BackupRestoreStoreError::StorageUnavailable),
            }
        }
        markers.push(marker);
    }
    Ok(markers)
}

#[derive(Clone, Copy)]
struct SlotMarker {
    rollback_expected: bool,
    _phase: SlotMarkerPhase,
}

#[derive(Clone, Copy)]
enum SlotMarkerPhase {
    Intent,
    Applied,
    RollingBack,
}

fn write_slot_marker(
    root: &Path,
    slot: &TargetSlot,
    rollback_expected: bool,
    phase: SlotMarkerPhase,
) -> Result<(), BackupRestoreStoreError> {
    let phase = match phase {
        SlotMarkerPhase::Intent => "intent",
        SlotMarkerPhase::Applied => "applied",
        SlotMarkerPhase::RollingBack => "rolling_back",
    };
    let text = format!(
        "schema\t1\nrollback_expected\t{}\nphase\t{phase}\n",
        u8::from(rollback_expected)
    );
    write_text_atomically(&slot_marker(root, slot), &text)
        .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
    sync_directory(&root.join("journal"))?;
    if read_restore_status(root, &slot_marker(root, slot))?.as_deref() != Some(text.as_str()) {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    Ok(())
}

fn decode_slot_marker(text: &str) -> Result<SlotMarker, BackupRestoreStoreError> {
    let mut schema = None;
    let mut rollback_expected = None;
    let mut phase = None;
    for line in text.lines() {
        let (key, value) = line
            .split_once('\t')
            .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
        match key {
            "schema" if schema.replace(value).is_none() => {}
            "rollback_expected" if rollback_expected.replace(value).is_none() => {}
            "phase" if phase.replace(value).is_none() => {}
            _ => return Err(BackupRestoreStoreError::CorruptedOperation),
        }
    }
    if schema != Some("1") {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    let rollback_expected = match rollback_expected {
        Some("0") => false,
        Some("1") => true,
        _ => return Err(BackupRestoreStoreError::CorruptedOperation),
    };
    let phase = match phase {
        Some("intent") => SlotMarkerPhase::Intent,
        Some("applied") => SlotMarkerPhase::Applied,
        Some("rolling_back") => SlotMarkerPhase::RollingBack,
        _ => return Err(BackupRestoreStoreError::CorruptedOperation),
    };
    Ok(SlotMarker {
        rollback_expected,
        _phase: phase,
    })
}

fn slot_marker(root: &Path, slot: &TargetSlot) -> PathBuf {
    root.join("journal").join(format!("{}.applied", slot.key))
}

fn recovery_directory_name(path: &Path) -> Result<&str, BackupRestoreStoreError> {
    path.file_name()
        .and_then(|name| name.to_str())
        .ok_or(BackupRestoreStoreError::CorruptedOperation)
}

fn is_recovery_temporary(name: &str, suffixes: &[&str]) -> Result<bool, BackupRestoreStoreError> {
    if !name.starts_with('.') {
        return Ok(false);
    }
    // Preserve legacy .stale temporary names, but never silently discard unknown hidden entries.
    if name.is_ascii()
        && suffixes.iter().any(|suffix| {
            name.strip_suffix(suffix)
                .is_some_and(|prefix| prefix.len() > 1)
        })
    {
        Ok(true)
    } else {
        Err(BackupRestoreStoreError::CorruptedOperation)
    }
}

fn decode_recovery_directory_id(name: &str) -> Result<BackupJobId, BackupRestoreStoreError> {
    let value = decode_hex(name)?;
    if name != hex(&value) {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    BackupJobId::new(&value).map_err(|_| BackupRestoreStoreError::CorruptedOperation)
}

fn discover_recovery_directories(
    root: &Path,
    max_entries: u64,
) -> Result<Vec<PathBuf>, BackupRestoreStoreError> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err(BackupRestoreStoreError::StorageUnavailable),
    };
    let mut paths = Vec::new();
    for entry in entries {
        if paths.len() as u64 >= max_entries {
            return Err(BackupRestoreStoreError::CorruptedOperation);
        }
        let path = entry
            .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?
            .path();
        recovery_directory_name(&path)?;
        let metadata =
            fs::symlink_metadata(&path).map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(BackupRestoreStoreError::CorruptedOperation);
        }
        paths.push(path);
    }
    paths.sort();
    Ok(paths)
}

fn copy_directory(
    source: &Path,
    destination: &Path,
    max_files: u64,
    max_bytes: u64,
) -> Result<(), BackupRestoreStoreError> {
    let mut pending = vec![(source.to_path_buf(), destination.to_path_buf())];
    let mut files = 0_u64;
    let mut bytes = 0_u64;
    while let Some((from, to)) = pending.pop() {
        let metadata =
            fs::symlink_metadata(&from).map_err(|_| BackupRestoreStoreError::PackageInvalid)?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(BackupRestoreStoreError::PackageInvalid);
        }
        fs::create_dir_all(&to).map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
        for entry in fs::read_dir(from).map_err(|_| BackupRestoreStoreError::StorageUnavailable)? {
            let source_path = entry
                .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?
                .path();
            let metadata = fs::symlink_metadata(&source_path)
                .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
            if metadata.file_type().is_symlink() {
                return Err(BackupRestoreStoreError::PackageInvalid);
            }
            let target = to.join(
                source_path
                    .file_name()
                    .ok_or(BackupRestoreStoreError::PackageInvalid)?,
            );
            if metadata.is_dir() {
                pending.push((source_path, target));
            } else if metadata.is_file() {
                files = files
                    .checked_add(1)
                    .ok_or(BackupRestoreStoreError::PackageInvalid)?;
                bytes = bytes
                    .checked_add(metadata.len())
                    .ok_or(BackupRestoreStoreError::PackageInvalid)?;
                if files > max_files || bytes > max_bytes {
                    return Err(BackupRestoreStoreError::PackageInvalid);
                }
                fs::copy(source_path, &target)
                    .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
                File::open(target)
                    .and_then(|file| file.sync_all())
                    .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
            } else {
                return Err(BackupRestoreStoreError::PackageInvalid);
            }
        }
    }
    Ok(())
}

fn validate_restore_parent(root: &Path, target: &Path) -> Result<(), BackupRestoreStoreError> {
    let parent = target
        .parent()
        .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
    crate::local_reference_snapshot_io::validate_directories(root, parent).map_err(|error| {
        if error == cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable {
            BackupRestoreStoreError::StorageUnavailable
        } else { BackupRestoreStoreError::CorruptedOperation }
    })
}

fn validate_status_file(path: &Path) -> Result<Option<u64>, BackupRestoreStoreError> {
    match fs::symlink_metadata(path) {
        Ok(metadata)
            if metadata.is_file()
                && !metadata.file_type().is_symlink()
                && metadata.len() <= MAX_STATUS_BYTES =>
        {
            Ok(Some(metadata.len()))
        }
        Ok(_) => Err(BackupRestoreStoreError::CorruptedOperation),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(BackupRestoreStoreError::StorageUnavailable),
    }
}

fn read_restore_status(
    root: &Path,
    path: &Path,
) -> Result<Option<String>, BackupRestoreStoreError> {
    validate_restore_parent(root, path)?;
    if validate_status_file(path)?.is_none() {
        return Ok(None);
    }
    let file = File::open(path).map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
    let mut bytes = Vec::new();
    file.take(MAX_STATUS_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| BackupRestoreStoreError::StorageUnavailable)?;
    if bytes.len() as u64 > MAX_STATUS_BYTES {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| BackupRestoreStoreError::CorruptedOperation)
}

fn decode_status(text: &str) -> Result<BackupRestoreOperationSnapshot, BackupRestoreStoreError> {
    let mut schema = None;
    let mut workspace = None;
    let mut package = None;
    let mut operation = None;
    let mut state = None;
    for line in text.lines() {
        let (key, value) = line
            .split_once('\t')
            .ok_or(BackupRestoreStoreError::CorruptedOperation)?;
        match key {
            "schema" if value == "1" && schema.replace(value).is_none() => {}
            "workspace" if workspace.is_none() => workspace = Some(decode_hex(value)?),
            "package" if package.is_none() => package = Some(decode_hex(value)?),
            "operation" if operation.is_none() => operation = Some(decode_hex(value)?),
            "state" if state.is_none() => state = Some(parse_state(value)?),
            _ => return Err(BackupRestoreStoreError::CorruptedOperation),
        }
    }
    if schema != Some("1") {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    Ok(BackupRestoreOperationSnapshot::new(
        WorkspaceId::new(&workspace.ok_or(BackupRestoreStoreError::CorruptedOperation)?)
            .map_err(|_| BackupRestoreStoreError::CorruptedOperation)?,
        BackupJobId::new(&package.ok_or(BackupRestoreStoreError::CorruptedOperation)?)
            .map_err(|_| BackupRestoreStoreError::CorruptedOperation)?,
        BackupJobId::new(&operation.ok_or(BackupRestoreStoreError::CorruptedOperation)?)
            .map_err(|_| BackupRestoreStoreError::CorruptedOperation)?,
        state.ok_or(BackupRestoreStoreError::CorruptedOperation)?,
    ))
}

fn encode_document_segment(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' {
            encoded.push(byte as char);
        } else {
            encoded.push('~');
            encoded.push_str(&format!("{byte:02x}"));
        }
    }
    encoded
}

fn state_name(state: RestoreState) -> &'static str {
    match state {
        RestoreState::Staging => "staging",
        RestoreState::Applying => "applying",
        RestoreState::Reopening => "reopening",
        RestoreState::RebuildingProjections => "rebuilding_projections",
        RestoreState::RollbackRequired => "rollback_required",
        RestoreState::RecoveryRequired => "recovery_required",
        RestoreState::RolledBack => "rolled_back",
        RestoreState::Completed => "completed",
        RestoreState::CleanupRequired => "cleanup_required",
        RestoreState::Cancelled => "cancelled",
        _ => "invalid",
    }
}

fn parse_state(value: &str) -> Result<RestoreState, BackupRestoreStoreError> {
    match value {
        "staging" => Ok(RestoreState::Staging),
        "applying" => Ok(RestoreState::Applying),
        "reopening" => Ok(RestoreState::Reopening),
        "rebuilding_projections" => Ok(RestoreState::RebuildingProjections),
        "rollback_required" => Ok(RestoreState::RollbackRequired),
        "recovery_required" => Ok(RestoreState::RecoveryRequired),
        "rolled_back" => Ok(RestoreState::RolledBack),
        "completed" => Ok(RestoreState::Completed),
        "cleanup_required" => Ok(RestoreState::CleanupRequired),
        "cancelled" => Ok(RestoreState::Cancelled),
        _ => Err(BackupRestoreStoreError::CorruptedOperation),
    }
}

fn map_package_error(error: BackupPackageStoreError) -> BackupRestoreStoreError {
    match error {
        BackupPackageStoreError::PackageNotFound | BackupPackageStoreError::CorruptedPackage => {
            BackupRestoreStoreError::PackageInvalid
        }
        BackupPackageStoreError::StorageUnavailable => BackupRestoreStoreError::StorageUnavailable,
        BackupPackageStoreError::Conflict => BackupRestoreStoreError::Conflict,
    }
}

fn create_parent(path: &Path) -> Result<(), BackupRestoreStoreError> {
    fs::create_dir_all(
        path.parent()
            .ok_or(BackupRestoreStoreError::StorageUnavailable)?,
    )
    .map_err(|_| BackupRestoreStoreError::StorageUnavailable)
}

fn remove_path(path: &Path) -> Result<(), BackupRestoreStoreError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {
            fs::remove_dir_all(path).map_err(|_| BackupRestoreStoreError::StorageUnavailable)
        }
        Ok(_) => fs::remove_file(path).map_err(|_| BackupRestoreStoreError::StorageUnavailable),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(BackupRestoreStoreError::StorageUnavailable),
    }
}

fn sync_directory(path: &Path) -> Result<(), BackupRestoreStoreError> {
    File::open(path)
        .and_then(|directory| directory.sync_all())
        .map_err(|_| BackupRestoreStoreError::StorageUnavailable)
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn decode_hex(value: &str) -> Result<String, BackupRestoreStoreError> {
    if !value.is_ascii() || !value.len().is_multiple_of(2) {
        return Err(BackupRestoreStoreError::CorruptedOperation);
    }
    let bytes = (0..value.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&value[index..index + 2], 16))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| BackupRestoreStoreError::CorruptedOperation)?;
    String::from_utf8(bytes).map_err(|_| BackupRestoreStoreError::CorruptedOperation)
}

#[cfg(all(test, unix))]
mod recovery_name_tests {
    use super::recovery_directory_name;
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use std::path::PathBuf;

    #[test]
    fn non_utf8_recovery_entry_is_an_error_without_filesystem_creation() {
        let path = PathBuf::from("synthetic-root").join(OsString::from_vec(vec![0xff]));
        assert!(recovery_directory_name(&path).is_err());
    }
}
