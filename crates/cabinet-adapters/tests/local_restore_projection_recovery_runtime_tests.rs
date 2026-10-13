use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use cabinet_adapters::guarded_document_revision_commit::GuardedDocumentRevisionCommit;
use cabinet_adapters::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_JOURNAL_ROOT, LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
    LocalCreateDocumentRevisionRuntime,
};
use cabinet_adapters::local_current_document_attachment_projection::LocalCurrentDocumentAttachmentProjection;
use cabinet_adapters::local_current_document_revision_projection::LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT;
use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use cabinet_adapters::local_document_mutation_fingerprint::LocalDocumentMutationFingerprint;
use cabinet_adapters::local_document_operation_journal::LocalDocumentOperationJournal;
use cabinet_adapters::local_document_repository::{
    DOCUMENTS_BY_PATH_DIR, LOCAL_DOCUMENTS_DIR, LocalDocumentRepository,
};
use cabinet_adapters::local_document_revision_metadata::{
    LocalDocumentRevisionMetadataSource, LocalDocumentRevisionNumberAllocator,
};
use cabinet_adapters::local_mutate_document_attachments_runtime::LocalMutateDocumentAttachmentsRuntime;
use cabinet_adapters::local_restore_document_revision_runtime::LocalRestoreDocumentRevisionRuntime;
use cabinet_adapters::local_restore_projection_recovery_runtime::LocalRestoreProjectionRecoveryRuntime;
use cabinet_adapters::local_update_document_revision_runtime::LocalUpdateDocumentRevisionRuntime;
use cabinet_adapters::local_version_store::{
    LocalVersionStore, VERSION_ATTACHMENTS_FILE, VERSION_DOCUMENTS_DIR, VERSION_SNAPSHOTS_DIR,
};
use cabinet_domain::asset::AssetId;
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId};
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
use cabinet_ports::current_document_attachment_projection::{
    CurrentDocumentAttachmentProjectionRequest, CurrentDocumentAttachmentProjectionWriter,
};
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_ports::document_revision_commit::{
    DocumentOperationJournalPort, DocumentOperationJournalState,
};
use cabinet_ports::version_preparation::{
    PreparedVersion, VersionPreparationError, VersionPreparationOutcome, VersionPreparationPort,
};
use cabinet_ports::version_publication::{
    PublishedVersion, VersionPublicationError, VersionPublicationPort,
};
use cabinet_ports::version_store::VersionRecord;
use cabinet_ports::version_store::{HistoryPageRequest, VersionStore};
use cabinet_usecases::create_document_revision::CreateDocumentRevisionInput;
use cabinet_usecases::mutate_document_attachments::MutateDocumentAttachmentsInput;
use cabinet_usecases::restore_document_revision::{
    RestoreDocumentRevisionError, RestoreDocumentRevisionInput, RestoreDocumentRevisionUsecase,
};
use cabinet_usecases::update_document_revision::UpdateDocumentRevisionInput;

#[test]
fn startup_recovery_rejects_empty_app_root_before_storage_discovery() {
    use cabinet_adapters::local_restore_projection_recovery_runtime::LocalRestoreProjectionRecoveryError;
    assert_eq!(
        LocalRestoreProjectionRecoveryRuntime::new(PathBuf::new(), policy()).recover(100),
        Err(LocalRestoreProjectionRecoveryError::InvalidPolicy),
    );
}

#[test]
fn committed_replay_defers_busy_or_missing_assets_and_retries_failed_handoff() {
    use cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock;
    use cabinet_adapters::local_restore_projection_recovery_runtime::LocalRestoreProjectionRecoveryError;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = TempRoot::new("committed-authority");
    seed_asset_object(&temp);
    let created = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create",
            "workspace-1",
            "doc-1",
            "old body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let target = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy())
        .execute(MutateDocumentAttachmentsInput::link(
            "link",
            "workspace-1",
            "doc-1",
            created.version_id().as_str(),
            asset_id().as_str(),
            "자료",
            "local-user",
            "Attach",
        ))
        .unwrap();
    let current = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "new body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let restored = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .unwrap();
    let journal = LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
    let operation = DocumentOperationId::new("restore").unwrap();
    let before = journal.load_operation(&operation).unwrap();
    let expected_associations = associations(&temp);
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let workspace_lease = claims.acquire(&workspace()).unwrap();
    let mut recovery = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy());
    let output = recovery
        .recover_with_handoff(100, |_, _| panic!("busy handoff"))
        .unwrap();
    assert_eq!(output.deferred_count(), 1);
    assert!(output.recovered().is_empty());
    assert_eq!(journal.load_operation(&operation).unwrap(), before);
    assert_eq!(current_version(&temp), *restored.version_id());
    assert_eq!(associations(&temp), expected_associations);
    drop(workspace_lease);

    let document_lease = LocalDocumentMutationLock::new(temp.path.clone())
        .acquire(&workspace(), &document())
        .unwrap();
    let output = recovery
        .recover_with_handoff(100, |_, _| panic!("Doc-busy handoff"))
        .unwrap();
    assert_eq!(output.deferred_count(), 1);
    assert!(output.recovered().is_empty());
    assert_eq!(journal.load_operation(&operation).unwrap(), before);
    // Recovery must release Root promptly even when a legacy Doc-only writer owns Doc.
    drop(claims.acquire(&workspace()).unwrap());
    drop(document_lease);

    let object = temp
        .path
        .join("assets/objects")
        .join(hex("workspace-1"))
        .join(&asset_id().as_str()[..2])
        .join(format!("{}.bin", asset_id().as_str()));
    fs::remove_file(&object).unwrap();
    let output = recovery
        .recover_with_handoff(100, |_, _| panic!("missing bytes handoff"))
        .unwrap();
    assert_eq!(output.deferred_count(), 1);
    assert!(output.recovered().is_empty());
    assert_eq!(journal.load_operation(&operation).unwrap(), before);
    assert_eq!(current_version(&temp), *restored.version_id());
    assert_eq!(associations(&temp), expected_associations);
    assert_eq!(history_count(&temp), 4);
    seed_asset_object(&temp);

    let reserve = |id: &str, asset: AssetId| {
        use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
        use cabinet_domain::asset_original_deletion_operation::{
            AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId,
            AssetOriginalDeletionState,
        };
        use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
        DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone())
            .reserve(
                AssetOriginalDeletionOperation::restore(
                    AssetOriginalDeletionOperationId::new(id).unwrap(),
                    workspace(),
                    asset,
                    1,
                    AssetOriginalDeletionState::Reserving,
                    None,
                )
                .unwrap(),
            )
            .unwrap();
    };
    reserve(
        "unrelated",
        AssetId::from_sha256_hex(&"b".repeat(64)).unwrap(),
    );
    let failed = recovery.recover_with_handoff(100, |candidate, lease| {
        assert_eq!(candidate.version_id(), restored.version_id());
        assert_eq!(lease.workspace_id(), &workspace());
        assert!(claims.acquire(&workspace()).is_err());
        Err(LocalRestoreProjectionRecoveryError::RecoveryRequired)
    });
    assert_eq!(
        failed,
        Err(LocalRestoreProjectionRecoveryError::RecoveryRequired)
    );
    assert_eq!(journal.load_operation(&operation).unwrap(), before);
    let output = recovery
        .recover_with_handoff(100, |candidate, lease| {
            assert_eq!(candidate.version_id(), restored.version_id());
            assert_eq!(lease.workspace_id(), &workspace());
            assert!(claims.acquire(&workspace()).is_err());
            Ok(())
        })
        .unwrap();
    assert_eq!(output.recovered().len(), 1);
    assert_eq!(output.deferred_count(), 0);
    assert_eq!(current_version(&temp), *restored.version_id());
    assert_eq!(history_count(&temp), 4);
    reserve("target", asset_id());
    let output = recovery
        .recover_with_handoff(100, |_, _| panic!("reserved handoff"))
        .unwrap();
    assert_eq!(output.deferred_count(), 1);
    assert!(output.recovered().is_empty());
    assert_eq!(journal.load_operation(&operation).unwrap(), before);
    assert_eq!(associations(&temp), expected_associations);
    assert_eq!(current_version(&temp), *restored.version_id());
    assert_eq!(history_count(&temp), 4);
}

#[test]
fn restart_replay_does_not_recreate_deleted_current_from_restore_pointer() {
    let temp = TempRoot::new("deleted-current-pointer");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create",
            "workspace-1",
            "doc-1",
            "old body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let current = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "new body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let restored = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .unwrap();
    LocalDocumentRepository::with_body_policy(temp.path.join("authoring-current"), policy())
        .delete_current(&workspace(), &document())
        .unwrap();
    assert_eq!(current_version(&temp), *restored.version_id());
    assert!(current_body(&temp).is_none());
    let result = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .unwrap();
    assert!(result.recovered().is_empty());
    assert_eq!(result.skipped_stale_count(), 1);
    assert!(current_body(&temp).is_none());
    assert_eq!(current_version(&temp), *restored.version_id());
    assert_eq!(history_count(&temp), 3);
}

#[test]
fn restart_recovery_does_not_promote_failed_restore_attempt() {
    let temp = TempRoot::new("restart");
    let mut create = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let target = create
        .execute(CreateDocumentRevisionInput::new(
            "create",
            "workspace-1",
            "doc-1",
            "old body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let mut update = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let current = update
        .execute(UpdateDocumentRevisionInput::new(
            "update",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "new body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let blocker = projection_identity_path(&temp);
    fs::remove_file(&blocker).unwrap();
    fs::create_dir(&blocker).unwrap();
    let error = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .expect_err("projection failure");
    assert_eq!(error, RestoreDocumentRevisionError::RecoveryRequired);
    assert_eq!(history_count(&temp), 3);
    assert_eq!(current_version(&temp), *current.version_id());
    assert_eq!(current_body(&temp).as_deref(), Some("new body"));
    fs::remove_dir(blocker).unwrap();

    let recovered = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("startup recovery");

    assert!(recovered.recovered().is_empty());
    assert_eq!(recovered.skipped_stale_count(), 0);
    assert_eq!(history_count(&temp), 3);
    assert_eq!(current_version(&temp), *current.version_id());
    assert_eq!(current_body(&temp).as_deref(), Some("new body"));

    let repeated = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("idempotent restart");
    assert!(repeated.recovered().is_empty());
    assert_eq!(history_count(&temp), 3);
    assert_eq!(current_version(&temp), *current.version_id());
}

#[test]
fn claimed_prepared_stale_prefix_does_not_hide_authoritative_restore() {
    use cabinet_domain::version::VersionId;
    use cabinet_adapters::local_restore_projection_recovery_runtime::LocalRestoreProjectionRecoveryError;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = TempRoot::new("claimed-stale-prefix");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create", "workspace-1", "doc-1", "old body", "local-user", "Create",
        ))
        .unwrap();
    let previous = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update", "workspace-1", "doc-1", target.version_id().as_str(),
            "previous body", "local-user", "Update",
        ))
        .unwrap();
    // Stop at the same usecase boundary as the existing primary-commit crash
    // test: prepared publication/current CAS happened, runtime finalization did not.
    let publish_primary_only = |operation: &str, expected: &VersionId| {
        let mut versions = LocalVersionStore::with_body_policy(
            temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT), policy(),
        );
        let reader = versions.clone();
        let allocator_reader = versions.clone();
        let mut pointer = LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT));
        let pointer_reader = pointer.clone();
        let allocator = LocalDocumentRevisionNumberAllocator::new(&allocator_reader, &pointer_reader);
        let metadata = LocalDocumentRevisionMetadataSource::new();
        let mut journal = LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
        let mut commit = GuardedDocumentRevisionCommit::new(&mut versions, &mut pointer);
        RestoreDocumentRevisionUsecase::new(policy())
            .execute(
                RestoreDocumentRevisionInput::new(
                    operation, "workspace-1", "doc-1", target.version_id().as_str(),
                    expected.as_str(), "local-user", "Restore",
                ),
                &reader, &LocalDocumentMutationFingerprint::new(), &metadata, &metadata,
                &metadata, &allocator, &mut commit, &mut journal,
            )
            .unwrap()
            .version_id().clone()
    };
    let stale = publish_primary_only("restore-a", previous.version_id());
    let latest = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-latest", "workspace-1", "doc-1", stale.as_str(),
            "latest body", "local-user", "Update",
        ))
        .unwrap();
    let authoritative = publish_primary_only("restore-z", latest.version_id());
    assert_eq!(current_version(&temp), authoritative);
    let journal = LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
    let stale_operation = DocumentOperationId::new("restore-a").unwrap();
    let before = journal.load_operation(&stale_operation).unwrap();
    assert_eq!(before.as_ref().unwrap().state(), DocumentOperationJournalState::Claimed);
    assert_eq!(journal.list_claimed_restore_candidates(1).unwrap()[0].operation_id().as_str(), "restore-a");
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let error = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover_with_handoff(1, |recovered, _| {
            assert_eq!(recovered.version_id(), latest.version_id());
            assert!(claims.acquire(&workspace()).is_err(), "Root held through claimed recovery handoff");
            Err(LocalRestoreProjectionRecoveryError::RecoveryRequired)
        })
        .unwrap_err();
    assert_eq!(error, LocalRestoreProjectionRecoveryError::RecoveryRequired);
    assert_eq!(journal.load_operation(&stale_operation).unwrap(), before);
    assert_eq!(current_version(&temp), *latest.version_id());
    assert_eq!(history_count(&temp), 5);
    let mut handoffs = 0;
    for _ in 0..2 {
        let output = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
            .recover_with_handoff(1, |recovered, _| {
                assert_eq!(recovered.version_id(), latest.version_id());
                assert!(claims.acquire(&workspace()).is_err(), "Root held through claimed recovery handoff");
                handoffs += 1;
                Ok(())
            })
            .unwrap();
        assert_eq!(output.repaired_previous().len(), 1, "stale claimed must not hide authoritative prepared restore");
    }
    assert_eq!(handoffs, 2);
    assert_eq!(journal.load_operation(&stale_operation).unwrap(), before);
    assert_eq!(history_count(&temp), 5);
    assert_eq!(current_version(&temp), *latest.version_id());
    assert_eq!(current_body(&temp).as_deref(), Some("latest body"));
}

#[test]
fn pending_stale_prefix_does_not_hide_later_previous_current_repair() {
    use cabinet_usecases::restore_product_log::NoopRestoreProductLogger;
    use cabinet_adapters::local_restore_projection_recovery_runtime::LocalRestoreProjectionRecoveryError;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = TempRoot::new("pending-stale-prefix");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create", "workspace-1", "doc-1", "old body", "local-user", "Create",
        ))
        .unwrap();
    let current = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update", "workspace-1", "doc-1", target.version_id().as_str(),
            "new body", "local-user", "Update",
        ))
        .unwrap();
    // Match the existing partial-path-projection crash window: compensation
    // cannot switch current back while the owned path index is blocked.
    let document_record = LocalDocumentRepository::with_body_policy(
        temp.path.join("authoring-current"), policy(),
    ).get_current_by_id(&workspace(), &document()).unwrap().unwrap();
    let path_ref = temp.path.join("authoring-current").join("workspace-1")
        .join(LOCAL_DOCUMENTS_DIR).join(DOCUMENTS_BY_PATH_DIR)
        .join(format!("{}.ref", document_record.path().as_str()));
    fs::remove_file(&path_ref).unwrap();
    fs::create_dir(&path_ref).unwrap();
    let mut restore = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy());
    assert_eq!(
        restore.execute_with_logger_and_handoff(
            RestoreDocumentRevisionInput::new(
                "restore-a", "workspace-1", "doc-1", target.version_id().as_str(),
                current.version_id().as_str(), "local-user", "Restore",
            ),
            &mut NoopRestoreProductLogger,
            |_, _, _| Err(()),
        ),
        Err(RestoreDocumentRevisionError::RecoveryRequired),
    );
    let failed_candidate = current_version(&temp);
    assert_ne!(failed_candidate, *current.version_id());
    fs::remove_dir(&path_ref).unwrap();
    let latest = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-latest", "workspace-1", "doc-1", failed_candidate.as_str(),
            "latest body", "local-user", "Update",
        ))
        .unwrap();
    assert_eq!(
        restore.execute_with_logger_and_handoff(
            RestoreDocumentRevisionInput::new(
                "restore-z", "workspace-1", "doc-1", target.version_id().as_str(),
                latest.version_id().as_str(), "local-user", "Restore",
            ),
            &mut NoopRestoreProductLogger,
            |_, _, _| Err(()),
        ),
        Err(RestoreDocumentRevisionError::RecoveryRequired),
    );
    let journal = LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
    let operations = ["restore-a", "restore-z"].map(|id| DocumentOperationId::new(id).unwrap());
    let before = operations.each_ref().map(|id| journal.load_operation(id).unwrap());
    assert_eq!(journal.list_recoverable_restore_candidates(1).unwrap()[0].operation_id().as_str(), "restore-a");
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let error = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover_with_handoff(1, |recovered, _| {
            assert_eq!(recovered.version_id(), latest.version_id());
            assert!(claims.acquire(&workspace()).is_err(), "Root held through pending handoff");
            Err(LocalRestoreProjectionRecoveryError::RecoveryRequired)
        })
        .unwrap_err();
    assert_eq!(error, LocalRestoreProjectionRecoveryError::RecoveryRequired);
    assert_eq!(operations.each_ref().map(|id| journal.load_operation(id).unwrap()), before);
    let mut handoff_count = 0;
    for _ in 0..2 {
        let output = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
            .recover_with_handoff(1, |recovered, _| {
                assert_eq!(recovered.version_id(), latest.version_id());
                assert!(claims.acquire(&workspace()).is_err(), "Root held through pending handoff");
                handoff_count += 1;
                Ok(())
            })
            .unwrap();
        assert_eq!(output.repaired_previous().len(), 1, "stale pending must not hide later repair");
    }
    assert_eq!(handoff_count, 2);
    assert_eq!(operations.each_ref().map(|id| journal.load_operation(id).unwrap()), before);
    assert_eq!(history_count(&temp), 5);
    assert_eq!(current_version(&temp), *latest.version_id());
    assert_eq!(current_body(&temp).as_deref(), Some("latest body"));
}

#[test]
fn fresh_startup_recovers_current_restore_after_saturated_stale_prefix() {
    use cabinet_adapters::local_restore_projection_recovery_runtime::LocalRestoreProjectionRecoveryError;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = TempRoot::new("stale-prefix");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create", "workspace-1", "doc-1", "old body", "local-user", "Create",
        ))
        .unwrap();
    let current = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update", "workspace-1", "doc-1", target.version_id().as_str(),
            "new body", "local-user", "Update",
        ))
        .unwrap();
    let mut stale = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore-a", "workspace-1", "doc-1", target.version_id().as_str(),
            current.version_id().as_str(), "local-user", "Restore",
        ))
        .unwrap();
    for operation in ["restore-b", "restore-c"] {
        stale = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
            .execute(RestoreDocumentRevisionInput::new(
                operation, "workspace-1", "doc-1", target.version_id().as_str(),
                stale.version_id().as_str(), "local-user", "Restore",
            ))
            .unwrap();
    }
    let authoritative = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore-z", "workspace-1", "doc-1", current.version_id().as_str(),
            stale.version_id().as_str(), "local-user", "Restore",
        ))
        .unwrap();
    let journal = LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
    let operation = DocumentOperationId::new("restore-z").unwrap();
    let before = journal.load_operation(&operation).unwrap();
    // The public prefix contract must remain unchanged by private recovery paging.
    assert_eq!(
        journal.list_committed_restore_candidates(1).unwrap()[0].operation_id().as_str(),
        "restore-a",
    );
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let error = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover_with_handoff(1, |recovered, _| {
            assert_eq!(recovered.version_id(), authoritative.version_id());
            assert!(claims.acquire(&workspace()).is_err(), "Root held through handoff");
            Err(LocalRestoreProjectionRecoveryError::RecoveryRequired)
        })
        .unwrap_err();
    assert_eq!(error, LocalRestoreProjectionRecoveryError::RecoveryRequired);
    assert_eq!(journal.load_operation(&operation).unwrap(), before);
    assert_eq!(history_count(&temp), 6);
    let mut handoff_count = 0;
    for _ in 0..2 {
        let output = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
            .recover_with_handoff(1, |recovered, _| {
                assert_eq!(recovered.version_id(), authoritative.version_id());
                assert!(claims.acquire(&workspace()).is_err(), "Root held through handoff");
                handoff_count += 1;
                Ok(())
            })
            .unwrap();
        assert_eq!(output.recovered().len(), 1, "stale prefix must not hide current restore");
        assert_eq!(output.skipped_stale_count(), 3);
        assert_eq!(output.deferred_count(), 0);
    }
    assert_eq!(handoff_count, 2);
    assert_eq!(journal.load_operation(&operation).unwrap(), before);
    assert_eq!(history_count(&temp), 6);
    assert_eq!(current_version(&temp), *authoritative.version_id());
    assert_eq!(current_body(&temp).as_deref(), Some("new body"));
}

#[test]
fn restart_recovery_skips_restore_that_is_no_longer_authoritative_current() {
    let temp = TempRoot::new("stale");
    let mut create = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let target = create
        .execute(CreateDocumentRevisionInput::new(
            "create",
            "workspace-1",
            "doc-1",
            "old body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let mut update = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let current = update
        .execute(UpdateDocumentRevisionInput::new(
            "update",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "new body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let restored = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .unwrap();
    let newest = update
        .execute(UpdateDocumentRevisionInput::new(
            "update-after-restore",
            "workspace-1",
            "doc-1",
            restored.version_id().as_str(),
            "newest body",
            "local-user",
            "Update",
        ))
        .unwrap();

    let output = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("skip stale");

    assert!(output.recovered().is_empty());
    assert_eq!(output.skipped_stale_count(), 1);
    assert_eq!(current_body(&temp).as_deref(), Some("newest body"));
    assert_eq!(history_count(&temp), 4);
    assert_ne!(newest.version_id(), restored.version_id());
}

#[test]
fn restart_repairs_recoverable_restore_left_after_partial_document_write() {
    let temp = TempRoot::new("partial-document-write");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-partial",
            "workspace-1",
            "doc-1",
            "# Old title\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let current = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-partial",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Current title\ncurrent body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let record =
        LocalDocumentRepository::with_body_policy(temp.path.join("authoring-current"), policy())
            .get_current_by_id(&workspace(), &document())
            .unwrap()
            .unwrap();
    let path_ref = temp
        .path
        .join("authoring-current")
        .join("workspace-1")
        .join(LOCAL_DOCUMENTS_DIR)
        .join(DOCUMENTS_BY_PATH_DIR)
        .join(format!("{}.ref", record.path().as_str()));
    fs::remove_file(&path_ref).unwrap();
    fs::create_dir(&path_ref).unwrap();
    let error = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore-partial",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .expect_err("path index blocks document projection and compensation");
    assert_eq!(error, RestoreDocumentRevisionError::RecoveryRequired);
    assert_ne!(current_version(&temp), *current.version_id());
    fs::remove_dir(&path_ref).unwrap();

    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("startup must repair pending restore before public reads");
    assert_eq!(current_version(&temp), *current.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Current title\ncurrent body")
    );
    assert_eq!(history_count(&temp), 3);
    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("repeated startup must preserve previous current");
    assert_eq!(current_version(&temp), *current.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Current title\ncurrent body")
    );
}

#[test]
fn restart_does_not_revert_newer_current_after_failed_restore() {
    let temp = TempRoot::new("newer-after-failed-restore");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-newer",
            "workspace-1",
            "doc-1",
            "# Old title\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let current = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-newer",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Current title\ncurrent body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let path_ref = temp
        .path
        .join("authoring-current")
        .join("workspace-1")
        .join(LOCAL_DOCUMENTS_DIR)
        .join(DOCUMENTS_BY_PATH_DIR)
        .join(format!(
            "{}.ref",
            LocalDocumentRepository::with_body_policy(
                temp.path.join("authoring-current"),
                policy(),
            )
            .get_current_by_id(&workspace(), &document())
            .unwrap()
            .unwrap()
            .path()
            .as_str()
        ));
    fs::remove_file(&path_ref).unwrap();
    fs::create_dir(&path_ref).unwrap();
    LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore-newer",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .expect_err("restore projection is blocked");
    let candidate = current_version(&temp);
    assert_ne!(candidate, *current.version_id());
    fs::remove_dir(path_ref).unwrap();
    let newest = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-after-failed-restore",
            "workspace-1",
            "doc-1",
            candidate.as_str(),
            "# Newest title\nnewest body",
            "local-user",
            "Update",
        ))
        .unwrap();

    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("newer current must remain authoritative");
    assert_eq!(current_version(&temp), *newest.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Newest title\nnewest body")
    );
    assert_eq!(history_count(&temp), 4);
}

#[test]
fn restart_repairs_partial_attachment_projection_from_previous_version() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    for (reservation, missing_original) in [
        (None, false),
        (Some(asset_id()), false),
        (
            Some(AssetId::from_sha256_hex(&"b".repeat(64)).unwrap()),
            false,
        ),
        (None, true),
    ] {
        let temp = TempRoot::new("partial-attachment-write");
        seed_asset_object(&temp);
        let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
            .execute(CreateDocumentRevisionInput::new(
                "create-attachment-crash",
                "workspace-1",
                "doc-1",
                "# Old\nold body",
                "local-user",
                "Create",
            ))
            .unwrap();
        let updated = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
            .execute(UpdateDocumentRevisionInput::new(
                "update-attachment-crash",
                "workspace-1",
                "doc-1",
                target.version_id().as_str(),
                "# Current\ncurrent body",
                "local-user",
                "Update",
            ))
            .unwrap();
        let prior = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy())
            .execute(MutateDocumentAttachmentsInput::link(
                "link-attachment-crash",
                "workspace-1",
                "doc-1",
                updated.version_id().as_str(),
                asset_id().as_str(),
                "자료",
                "local-user",
                "Attach",
            ))
            .unwrap();
        let current_document = LocalDocumentRepository::with_body_policy(
            temp.path.join("authoring-current"),
            policy(),
        )
        .get_current_by_id(&workspace(), &document())
        .unwrap()
        .unwrap();
        let path_ref = temp
            .path
            .join("authoring-current")
            .join("workspace-1")
            .join(LOCAL_DOCUMENTS_DIR)
            .join(DOCUMENTS_BY_PATH_DIR)
            .join(format!("{}.ref", current_document.path().as_str()));
        fs::remove_file(&path_ref).unwrap();
        fs::create_dir(&path_ref).unwrap();
        LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
            .execute(RestoreDocumentRevisionInput::new(
                "restore-attachment-crash",
                "workspace-1",
                "doc-1",
                target.version_id().as_str(),
                prior.version_id().as_str(),
                "local-user",
                "Restore",
            ))
            .expect_err("document projection and compensation are blocked");
        let failed_version = current_version(&temp);
        assert_ne!(failed_version, *prior.version_id());
        let failed_record = LocalVersionStore::with_body_policy(
            temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT),
            policy(),
        )
        .get_committed_version_record(&workspace(), &document(), &failed_version)
        .unwrap()
        .unwrap();
        LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
            .replace_current_document_attachments(
                CurrentDocumentAttachmentProjectionRequest::new(
                    workspace(),
                    document(),
                    failed_record.entry().revision_number().unwrap(),
                    Vec::new(),
                )
                .unwrap(),
            )
            .unwrap();
        assert!(associations(&temp).is_empty());
        fs::remove_dir(path_ref).unwrap();

        let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
        let lease = claims.acquire(&workspace()).unwrap();
        let busy = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
            .recover(100)
            .expect("busy recovery must defer without blocking startup");
        assert!(busy.repaired_previous().is_empty(), "busy={busy:?}");
        assert_eq!(busy.deferred_count(), 1);
        assert!(busy.recovered().is_empty(), "busy={busy:?}");
        assert_eq!(current_version(&temp), failed_version);
        assert!(associations(&temp).is_empty());
        assert_eq!(history_count(&temp), 4);
        drop(lease);

        if missing_original {
            let id = asset_id();
            fs::remove_file(
                temp.path
                    .join("assets/objects")
                    .join(hex("workspace-1"))
                    .join(&id.as_str()[..2])
                    .join(format!("{}.bin", id.as_str())),
            )
            .unwrap();
            let missing = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
                .recover(100)
                .unwrap();
            assert_eq!(
                missing.deferred_count(),
                1,
                "missing-original restore must not write"
            );
            assert!(missing.repaired_previous().is_empty());
            assert_eq!(current_version(&temp), failed_version);
            assert!(associations(&temp).is_empty());
            assert_eq!(history_count(&temp), 4);
            continue;
        }

        if let Some(asset) = reservation.as_ref() {
            use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
            use cabinet_domain::asset_original_deletion_operation::{
                AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId,
                AssetOriginalDeletionState,
            };
            use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
            DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone())
                .reserve(
                    AssetOriginalDeletionOperation::restore(
                        AssetOriginalDeletionOperationId::new("fixture-delete").unwrap(),
                        workspace(),
                        asset.clone(),
                        1,
                        AssetOriginalDeletionState::Reserving,
                        None,
                    )
                    .unwrap(),
                )
                .unwrap();
            if asset == &asset_id() {
                let reserved =
                    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
                        .recover(100)
                        .unwrap();
                assert_eq!(reserved.deferred_count(), 1);
                assert!(reserved.repaired_previous().is_empty());
                assert_eq!(current_version(&temp), failed_version);
                assert!(associations(&temp).is_empty());
                assert_eq!(history_count(&temp), 4);
                continue;
            }
        }

        let mut handoffs = 0;
        LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
            .recover_with_handoff(100, |repaired, lease| {
                assert_eq!(lease.workspace_id(), &workspace());
                assert_eq!(repaired.version_id(), prior.version_id());
                assert!(
                    claims.acquire(&workspace()).is_err(),
                    "handoff escaped the common lease"
                );
                handoffs += 1;
                Ok(())
            })
            .expect("startup repairs prior association and document together");
        assert_eq!(handoffs, 1);
        assert_eq!(current_version(&temp), *prior.version_id());
        assert_eq!(
            current_body(&temp).as_deref(),
            Some("# Current\ncurrent body")
        );
        assert_eq!(
            associations(&temp),
            vec![(asset_id().as_str().to_string(), "자료".to_string())]
        );
        assert_eq!(history_count(&temp), 4);
    }
}

#[test]
fn restart_repairs_legacy_unknown_previous_associations_after_partial_restore() {
    let temp = TempRoot::new("legacy-attachment-write");
    seed_asset_object(&temp);
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-legacy-crash",
            "workspace-1",
            "doc-1",
            "# Old\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let updated = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-legacy-crash",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Current\ncurrent body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let prior = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy())
        .execute(MutateDocumentAttachmentsInput::link(
            "link-legacy-crash",
            "workspace-1",
            "doc-1",
            updated.version_id().as_str(),
            asset_id().as_str(),
            "자료",
            "local-user",
            "Attach",
        ))
        .unwrap();
    let sidecar = temp
        .path
        .join(LOCAL_DOCUMENT_VERSION_ROOT)
        .join("workspace-1")
        .join(VERSION_DOCUMENTS_DIR)
        .join("doc-1")
        .join(VERSION_SNAPSHOTS_DIR)
        .join(encoded_path_segment(prior.version_id().as_str()))
        .join(VERSION_ATTACHMENTS_FILE);
    fs::remove_file(sidecar).unwrap();
    assert_eq!(associations(&temp).len(), 1);
    let current_document =
        LocalDocumentRepository::with_body_policy(temp.path.join("authoring-current"), policy())
            .get_current_by_id(&workspace(), &document())
            .unwrap()
            .unwrap();
    let path_ref = temp
        .path
        .join("authoring-current")
        .join("workspace-1")
        .join(LOCAL_DOCUMENTS_DIR)
        .join(DOCUMENTS_BY_PATH_DIR)
        .join(format!("{}.ref", current_document.path().as_str()));
    fs::remove_file(&path_ref).unwrap();
    fs::create_dir(&path_ref).unwrap();
    LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore-legacy-crash",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            prior.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .expect_err("document projection and compensation are blocked");
    let failed_version = current_version(&temp);
    assert_ne!(failed_version, *prior.version_id());
    let failed_record =
        LocalVersionStore::with_body_policy(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT), policy())
            .get_committed_version_record(&workspace(), &document(), &failed_version)
            .unwrap()
            .unwrap();
    LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
        .replace_current_document_attachments(
            CurrentDocumentAttachmentProjectionRequest::new(
                workspace(),
                document(),
                failed_record.entry().revision_number().unwrap(),
                Vec::new(),
            )
            .unwrap(),
        )
        .unwrap();
    assert!(associations(&temp).is_empty());
    fs::remove_dir(path_ref).unwrap();

    let preimage = temp
        .path
        .join("restore-attachment-preimages")
        .join(format!("{}.json", hex("restore-legacy-crash")));
    let preimage_bytes = fs::read(&preimage).unwrap();
    let operation = DocumentOperationId::new("restore-legacy-crash").unwrap();
    let journal = LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
    let before = journal.load_operation(&operation).unwrap();
    for corrupt in [true, false] {
        if corrupt {
            fs::write(&preimage, b"invalid preimage").unwrap();
        } else {
            fs::remove_file(&preimage).unwrap();
        }
        let output = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
            .recover_with_handoff(100, |_, _| panic!("unknown preimage handoff"))
            .unwrap();
        assert_eq!(output.deferred_count(), 1);
        assert!(output.repaired_previous().is_empty());
        assert_eq!(journal.load_operation(&operation).unwrap(), before);
        assert_eq!(current_version(&temp), failed_version);
        assert!(associations(&temp).is_empty());
        assert_eq!(history_count(&temp), 4);
    }
    fs::write(&preimage, preimage_bytes).unwrap();

    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("startup must repair the legacy previous association");
    assert_eq!(current_version(&temp), *prior.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Current\ncurrent body")
    );
    assert_eq!(
        associations(&temp),
        vec![(asset_id().as_str().to_string(), "자료".to_string())]
    );
    assert_eq!(history_count(&temp), 4);
    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("repeated startup must preserve the repaired legacy association");
    assert_eq!(current_version(&temp), *prior.version_id());
    assert_eq!(
        associations(&temp),
        vec![(asset_id().as_str().to_string(), "자료".to_string())]
    );
    let retried = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(RestoreDocumentRevisionInput::new(
            "restore-legacy-crash",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            prior.version_id().as_str(),
            "local-user",
            "Restore",
        ))
        .expect("same operation can finish without another version append");
    assert_eq!(current_version(&temp), *retried.version_id());
    assert_eq!(history_count(&temp), 4);
}

#[test]
fn restart_repairs_restore_after_primary_commit_before_pending_journal_record() {
    let temp = TempRoot::new("claimed-after-primary");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-claimed",
            "workspace-1",
            "doc-1",
            "# Old\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let previous = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-claimed",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Previous\nprevious body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let operation_id = "restore-claimed-crash";
    let mut versions =
        LocalVersionStore::with_body_policy(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT), policy());
    let reader = versions.clone();
    let allocator_reader = versions.clone();
    let mut pointer =
        LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT));
    let pointer_reader = pointer.clone();
    let allocator = LocalDocumentRevisionNumberAllocator::new(&allocator_reader, &pointer_reader);
    let mut journal =
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
    let metadata = LocalDocumentRevisionMetadataSource::new();
    let mut commit = GuardedDocumentRevisionCommit::new(&mut versions, &mut pointer);
    let restored = RestoreDocumentRevisionUsecase::new(policy())
        .execute(
            RestoreDocumentRevisionInput::new(
                operation_id,
                "workspace-1",
                "doc-1",
                target.version_id().as_str(),
                previous.version_id().as_str(),
                "local-user",
                "Restore",
            ),
            &reader,
            &LocalDocumentMutationFingerprint::new(),
            &metadata,
            &metadata,
            &metadata,
            &allocator,
            &mut commit,
            &mut journal,
        )
        .unwrap();
    assert_eq!(current_version(&temp), *restored.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Previous\nprevious body")
    );
    assert_eq!(
        journal
            .load_operation(&DocumentOperationId::new(operation_id).unwrap())
            .unwrap()
            .unwrap()
            .state(),
        DocumentOperationJournalState::Claimed,
    );

    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("claimed restore with published prepared version must be repaired");
    assert_eq!(current_version(&temp), *previous.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Previous\nprevious body")
    );
    assert_eq!(history_count(&temp), 3);
    assert_eq!(
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT))
            .load_operation(&DocumentOperationId::new(operation_id).unwrap())
            .unwrap()
            .unwrap()
            .state(),
        DocumentOperationJournalState::RecoveryRequired,
    );
}

#[test]
fn restart_publishes_prepared_restore_after_pointer_switch_crash() {
    let temp = TempRoot::new("claimed-before-publication");
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-before-publish",
            "workspace-1",
            "doc-1",
            "# Old\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let previous = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-before-publish",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Previous\nprevious body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let mut versions =
        LocalVersionStore::with_body_policy(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT), policy());
    let reader = versions.clone();
    let allocator_reader = versions.clone();
    let mut pointer =
        LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT));
    let pointer_reader = pointer.clone();
    let allocator = LocalDocumentRevisionNumberAllocator::new(&allocator_reader, &pointer_reader);
    let mut journal =
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
    let metadata = LocalDocumentRevisionMetadataSource::new();
    let mut fail_publication = FailBeforePublication {
        inner: &mut versions,
    };
    let mut commit = GuardedDocumentRevisionCommit::new(&mut fail_publication, &mut pointer);
    let error = RestoreDocumentRevisionUsecase::new(policy())
        .execute(
            RestoreDocumentRevisionInput::new(
                "restore-before-publish",
                "workspace-1",
                "doc-1",
                target.version_id().as_str(),
                previous.version_id().as_str(),
                "local-user",
                "Restore",
            ),
            &reader,
            &LocalDocumentMutationFingerprint::new(),
            &metadata,
            &metadata,
            &metadata,
            &allocator,
            &mut commit,
            &mut journal,
        )
        .expect_err("publication failure after pointer CAS");
    assert_eq!(error, RestoreDocumentRevisionError::RecoveryRequired);
    assert_ne!(current_version(&temp), *previous.version_id());
    assert_eq!(history_count(&temp), 2);
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Previous\nprevious body")
    );

    // Claimed recovery must not publish the prepared version while Root is occupied.
    {
        use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
        use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
        let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
        let _lease = claims.acquire(&workspace()).unwrap();
        let operation = DocumentOperationId::new("restore-before-publish").unwrap();
        let journal =
            LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
        let before = journal.load_operation(&operation).unwrap();
        let failed = current_version(&temp);
        let output = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
            .recover(100)
            .unwrap();
        assert_eq!(output.deferred_count(), 1);
        assert!(output.recovered().is_empty());
        assert!(output.repaired_previous().is_empty());
        assert_eq!(journal.load_operation(&operation).unwrap(), before);
        assert_eq!(current_version(&temp), failed);
        assert_eq!(history_count(&temp), 2);
    }

    LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("startup publishes and compensates the claimed restore");
    assert_eq!(current_version(&temp), *previous.version_id());
    assert_eq!(
        current_body(&temp).as_deref(),
        Some("# Previous\nprevious body")
    );
    assert_eq!(history_count(&temp), 3);
}

struct FailBeforePublication<'a> {
    inner: &'a mut LocalVersionStore,
}

impl VersionPreparationPort for FailBeforePublication<'_> {
    fn prepare_version(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &DocumentOperationId,
        record: VersionRecord,
    ) -> Result<VersionPreparationOutcome, VersionPreparationError> {
        self.inner
            .prepare_version(workspace_id, operation_id, record)
    }

    fn load_prepared(
        &self,
        workspace_id: &WorkspaceId,
        operation_id: &DocumentOperationId,
    ) -> Result<Option<PreparedVersion>, VersionPreparationError> {
        self.inner.load_prepared(workspace_id, operation_id)
    }

    fn discard_prepared(
        &mut self,
        workspace_id: &WorkspaceId,
        operation_id: &DocumentOperationId,
    ) -> Result<(), VersionPreparationError> {
        self.inner.discard_prepared(workspace_id, operation_id)
    }
}

impl VersionPublicationPort for FailBeforePublication<'_> {
    fn publish_prepared(
        &mut self,
        _workspace_id: &WorkspaceId,
        _operation_id: &DocumentOperationId,
    ) -> Result<PublishedVersion, VersionPublicationError> {
        Err(VersionPublicationError::StorageUnavailable)
    }
}

fn current_body(temp: &TempRoot) -> Option<String> {
    LocalDocumentRepository::with_body_policy(temp.path.join("authoring-current"), policy())
        .get_current_by_id(&workspace(), &document())
        .unwrap()
        .map(|record| record.body().as_str().to_string())
}

fn current_version(temp: &TempRoot) -> cabinet_domain::version::VersionId {
    LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .load_current_version(&workspace(), &document())
        .unwrap()
        .unwrap()
}

fn associations(temp: &TempRoot) -> Vec<(String, String)> {
    DurableAssetAssociationCatalog::new(temp.path.clone())
        .list_assets(&workspace(), &document(), 20)
        .unwrap()
        .into_iter()
        .map(|association| {
            (
                association.asset_id().as_str().to_string(),
                association.label().to_string(),
            )
        })
        .collect()
}

fn asset_id() -> AssetId {
    AssetId::from_sha256_hex(&"a".repeat(64)).unwrap()
}

fn encoded_path_segment(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("~{byte:02x}"));
        }
    }
    encoded
}

fn seed_asset_object(temp: &TempRoot) {
    let id = asset_id();
    let path = temp
        .path
        .join("assets/objects")
        .join(hex("workspace-1"))
        .join(&id.as_str()[..2])
        .join(format!("{}.bin", id.as_str()));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"asset").unwrap();
}

fn history_count(temp: &TempRoot) -> usize {
    LocalVersionStore::with_body_policy(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT), policy())
        .list_history(
            &workspace(),
            &document(),
            HistoryPageRequest::first(20).unwrap(),
        )
        .unwrap()
        .entries()
        .len()
}

fn projection_identity_path(temp: &TempRoot) -> PathBuf {
    temp.path
        .join(LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT)
        .join(hex("workspace-1"))
        .join(hex("doc-1"))
        .join("current.projection")
}

fn hex(value: &str) -> String {
    value.bytes().map(|byte| format!("{byte:02x}")).collect()
}

fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").unwrap()
}
fn document() -> DocumentId {
    DocumentId::new("doc-1").unwrap()
}
fn policy() -> DocumentBodyPolicy {
    DocumentBodyPolicy::new(4096).unwrap()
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
            "sponzey-restore-projection-recovery-{label}-{}-{nonce}",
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
