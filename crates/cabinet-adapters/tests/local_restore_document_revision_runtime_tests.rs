use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use cabinet_adapters::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_JOURNAL_ROOT, LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
    LocalCreateDocumentRevisionRuntime,
};
use cabinet_adapters::local_current_document_revision_projection::LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT;
use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use cabinet_adapters::local_document_operation_journal::LocalDocumentOperationJournal;
use cabinet_adapters::local_document_repository::LocalDocumentRepository;
use cabinet_adapters::local_mutate_document_attachments_runtime::LocalMutateDocumentAttachmentsRuntime;
use cabinet_adapters::local_restore_document_revision_runtime::LocalRestoreDocumentRevisionRuntime;
use cabinet_adapters::local_restore_projection_recovery_runtime::LocalRestoreProjectionRecoveryRuntime;
use cabinet_adapters::local_update_document_revision_runtime::LocalUpdateDocumentRevisionRuntime;
use cabinet_adapters::local_version_store::LocalVersionStore;
use cabinet_domain::asset::AssetId;
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId};
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_ports::document_revision_commit::{
    DocumentOperationJournalPort, DocumentOperationJournalState,
};
use cabinet_ports::version_store::{HistoryPageRequest, VersionStore};
use cabinet_usecases::create_document_revision::CreateDocumentRevisionInput;
use cabinet_usecases::document_revision_commit::CommitDocumentRevisionOutcomeKind;
use cabinet_usecases::mutate_document_attachments::MutateDocumentAttachmentsInput;
use cabinet_usecases::restore_document_revision::{
    RestoreDocumentRevisionError, RestoreDocumentRevisionInput,
};
use cabinet_usecases::restore_product_log::{RestoreProductEvent, RestoreProductLogger};
use cabinet_usecases::update_document_revision::UpdateDocumentRevisionInput;

#[test]
fn normal_restore_rejects_a_truncated_compensation_baseline_before_version_append() {
    use cabinet_domain::asset::AssetAssociation;
    let temp = TempRoot::new();
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-capacity",
            "workspace-1",
            "doc-1",
            "old body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let current = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-capacity",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "new body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let mut catalog = DurableAssetAssociationCatalog::new(temp.path.clone());
    for number in 1..=501 {
        catalog
            .link(
                &workspace(),
                AssetAssociation::new(
                    AssetId::from_sha256_hex(&format!("{number:064x}")).unwrap(),
                    document(),
                    "synthetic",
                )
                .unwrap(),
            )
            .unwrap();
    }
    let before = catalog
        .list_workspace_associations_complete(&workspace(), 1_000)
        .unwrap();
    assert_eq!(before.len(), 501);
    assert_eq!(
        catalog
            .list_assets(&workspace(), &document(), 500)
            .unwrap()
            .len(),
        500
    );
    assert!(
        LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
            .execute(RestoreDocumentRevisionInput::new(
                "restore-capacity",
                "workspace-1",
                "doc-1",
                target.version_id().as_str(),
                current.version_id().as_str(),
                "local-user",
                "Restore"
            ))
            .is_err()
    );
    assert_eq!(history_count(&temp), 2);
    assert_eq!(current_version(&temp), *current.version_id());
    assert_eq!(
        catalog
            .list_workspace_associations_complete(&workspace(), 1_000)
            .unwrap(),
        before
    );
    assert!(
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT))
            .load_operation(&DocumentOperationId::new("restore-capacity").unwrap())
            .unwrap()
            .is_none()
    );
}

#[test]
fn normal_restore_authorizes_previous_and_target_assets_but_allows_unrelated_reservations() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_domain::asset_original_deletion_operation::{
        AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId,
        AssetOriginalDeletionState,
    };
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    for case in ["target", "previous", "unrelated", "corrupt"] {
        let temp = TempRoot::new();
        seed_asset_object(&temp);
        let created = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
            .execute(CreateDocumentRevisionInput::new(
                "create-scope",
                "workspace-1",
                "doc-1",
                "old body",
                "local-user",
                "Create",
            ))
            .unwrap();
        let linked = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy())
            .execute(MutateDocumentAttachmentsInput::link(
                "link-scope",
                "workspace-1",
                "doc-1",
                created.version_id().as_str(),
                asset_id().as_str(),
                "자료",
                "local-user",
                "Attach",
            ))
            .unwrap();
        let (target, current) = if case == "previous" {
            (created.version_id().clone(), linked.version_id().clone())
        } else {
            let unlinked = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy())
                .execute(MutateDocumentAttachmentsInput::unlink(
                    "unlink-scope",
                    "workspace-1",
                    "doc-1",
                    linked.version_id().as_str(),
                    asset_id().as_str(),
                    "local-user",
                    "Detach",
                ))
                .unwrap();
            (linked.version_id().clone(), unlinked.version_id().clone())
        };
        if case == "corrupt" {
            let namespace = temp.path.join("operations/asset-original-deletion");
            fs::create_dir_all(&namespace).unwrap();
            fs::write(namespace.join("records"), b"invalid record namespace").unwrap();
        } else {
            let asset = if case == "unrelated" {
                AssetId::from_sha256_hex(&"b".repeat(64)).unwrap()
            } else {
                asset_id()
            };
            DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone())
                .reserve(
                    AssetOriginalDeletionOperation::restore(
                        AssetOriginalDeletionOperationId::new("scope-delete").unwrap(),
                        workspace(),
                        asset,
                        1,
                        AssetOriginalDeletionState::Reserving,
                        None,
                    )
                    .unwrap(),
                )
                .unwrap();
        }
        let before_history = history_count(&temp);
        let before_associations = associations(&temp);
        let before_body = LocalDocumentRepository::with_body_policy(
            temp.path.join("authoring-current"),
            policy(),
        )
        .get_current_by_id(&workspace(), &document())
        .unwrap();
        let result = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy()).execute(
            RestoreDocumentRevisionInput::new(
                "restore-scope",
                "workspace-1",
                "doc-1",
                target.as_str(),
                current.as_str(),
                "local-user",
                "Restore",
            ),
        );
        if case == "unrelated" {
            let restored =
                result.expect("unrelated reservation cannot block the exact effect scope");
            assert_eq!(current_version(&temp), *restored.version_id());
            assert_eq!(history_count(&temp), before_history + 1);
            assert_eq!(associations(&temp).len(), 1);
        } else {
            assert!(result.is_err(), "case={case}");
            assert_eq!(current_version(&temp), current, "case={case}");
            assert_eq!(history_count(&temp), before_history, "case={case}");
            assert_eq!(associations(&temp), before_associations, "case={case}");
            assert_eq!(
                LocalDocumentRepository::with_body_policy(
                    temp.path.join("authoring-current"),
                    policy()
                )
                .get_current_by_id(&workspace(), &document())
                .unwrap(),
                before_body
            );
            assert!(
                LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT))
                    .load_operation(&DocumentOperationId::new("restore-scope").unwrap())
                    .unwrap()
                    .is_none()
            );
        }
    }
}

#[test]
fn normal_restore_respects_common_workspace_claim_before_any_canonical_write() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = TempRoot::new();
    seed_asset_object(&temp);
    let created = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-claim",
            "workspace-1",
            "doc-1",
            "old body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let target = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy())
        .execute(MutateDocumentAttachmentsInput::link(
            "link-claim",
            "workspace-1",
            "doc-1",
            created.version_id().as_str(),
            asset_id().as_str(),
            "자료",
            "local-user",
            "Attach",
        ))
        .unwrap();
    let current = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy())
        .execute(MutateDocumentAttachmentsInput::unlink(
            "unlink-claim",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            asset_id().as_str(),
            "local-user",
            "Detach",
        ))
        .unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let _lease = claims.acquire(&workspace()).unwrap();
    let result = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy()).execute(
        RestoreDocumentRevisionInput::new(
            "restore-claim",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        ),
    );
    assert!(
        result.is_err(),
        "restore must not bypass the live Root lease: {result:?}"
    );
    assert_eq!(current_version(&temp), *current.version_id());
    assert_eq!(history_count(&temp), 3);
    assert!(associations(&temp).is_empty());
    assert!(
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT))
            .load_operation(&DocumentOperationId::new("restore-claim").unwrap())
            .unwrap()
            .is_none()
    );
    drop(_lease);
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock;
    use cabinet_usecases::workspace_asset_mutation_guard::{
        AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationScope,
    };
    let command = || {
        RestoreDocumentRevisionInput::new(
            "restore-claim",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            current.version_id().as_str(),
            "local-user",
            "Restore",
        )
    };
    let mut runtime = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let foreign_temp = TempRoot::new();
    let foreign_claims = LocalWorkspaceMutationClaim::new(foreign_temp.path.clone());
    let foreign_lease = AcquireWorkspaceAssetMutationGuardUsecase::new()
        .execute(
            &workspace(),
            WorkspaceAssetMutationScope::Targets(&[]),
            &foreign_claims,
            &DurableAssetOriginalDeletionOperationRepository::new(foreign_temp.path.clone()),
        )
        .unwrap();
    let doc_lease = LocalDocumentMutationLock::new(temp.path.clone())
        .acquire(&workspace(), &document())
        .unwrap();
    assert!(
        runtime
            .execute_with_logger_and_handoff_with_guards(
                command(),
                &mut RecordingRestoreLogger::default(),
                &doc_lease,
                &foreign_lease,
                &foreign_claims,
                |_, _, _| panic!("foreign-root handoff"),
            )
            .is_err()
    );
    assert_eq!(history_count(&temp), 3);
    assert_eq!(current_version(&temp), *current.version_id());
    drop(doc_lease);
    drop(foreign_lease);
    let root_lease = AcquireWorkspaceAssetMutationGuardUsecase::new()
        .execute(
            &workspace(),
            WorkspaceAssetMutationScope::Targets(&[]),
            &claims,
            &DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone()),
        )
        .unwrap();
    let doc_lease = LocalDocumentMutationLock::new(temp.path.clone())
        .acquire(&workspace(), &document())
        .unwrap();
    let wrong_origin = claims.clone();
    assert!(
        runtime
            .execute_with_logger_and_handoff_with_guards(
                command(),
                &mut RecordingRestoreLogger::default(),
                &doc_lease,
                &root_lease,
                &wrong_origin,
                |_, _, _| panic!("wrong-origin handoff"),
            )
            .is_err()
    );
    assert_eq!(history_count(&temp), 3);
    assert_eq!(current_version(&temp), *current.version_id());
    assert!(associations(&temp).is_empty());
    let restored = runtime
        .execute_with_logger_and_handoff_with_guards(
            command(),
            &mut RecordingRestoreLogger::default(),
            &doc_lease,
            &root_lease,
            &claims,
            |_, _, _| {
                assert!(claims.acquire(&workspace()).is_err());
                Ok(())
            },
        )
        .unwrap();
    assert_eq!(current_version(&temp), *restored.version_id());
    assert_eq!(history_count(&temp), 4);
    assert_eq!(associations(&temp).len(), 1);
}

#[test]
fn local_restore_commits_new_revision_projects_attachments_and_replays_after_restart() {
    let temp = TempRoot::new();
    seed_asset_object(&temp);
    let mut create = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let created = create
        .execute(CreateDocumentRevisionInput::new(
            "create-1",
            "workspace-1",
            "doc-1",
            "# 과거 제목\n과거 본문",
            "local-user",
            "Create",
        ))
        .unwrap();
    let mut attachments = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy());
    let linked = attachments
        .execute(MutateDocumentAttachmentsInput::link(
            "link-1",
            "workspace-1",
            "doc-1",
            created.version_id().as_str(),
            asset_id().as_str(),
            "설계 자료",
            "local-user",
            "Attach",
        ))
        .unwrap();
    let target_version = linked.version_id().clone();
    let unlinked = attachments
        .execute(MutateDocumentAttachmentsInput::unlink(
            "unlink-1",
            "workspace-1",
            "doc-1",
            target_version.as_str(),
            asset_id().as_str(),
            "local-user",
            "Detach",
        ))
        .unwrap();
    assert!(associations(&temp).is_empty());
    let command = RestoreDocumentRevisionInput::new(
        "restore-1",
        "workspace-1",
        "doc-1",
        target_version.as_str(),
        unlinked.version_id().as_str(),
        "local-user",
        "Restore",
    );

    let mut logger = RecordingRestoreLogger::default();
    let restored = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute_with_logger(command.clone(), &mut logger)
        .expect("restore");
    assert_eq!(
        logger.events,
        vec![
            RestoreProductEvent::Requested,
            RestoreProductEvent::PrimaryCommitted
        ]
    );
    assert_eq!(restored.kind(), CommitDocumentRevisionOutcomeKind::Fresh);
    assert_ne!(restored.version_id(), &target_version);
    assert_eq!(current_version(&temp), *restored.version_id());
    assert_eq!(history_count(&temp), 4);
    assert_eq!(
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT))
            .load_operation(&DocumentOperationId::new("restore-1").unwrap())
            .unwrap()
            .unwrap()
            .state(),
        DocumentOperationJournalState::Committed,
    );
    assert_eq!(
        associations(&temp),
        vec![(asset_id().as_str().to_string(), "설계 자료".to_string())]
    );

    let replayed = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(command)
        .expect("replay");
    assert_eq!(replayed.kind(), CommitDocumentRevisionOutcomeKind::Replayed);
    assert_eq!(replayed.version_id(), restored.version_id());
    assert_eq!(history_count(&temp), 4);
}

#[test]
fn interruption_after_handoff_restarts_nonterminal_and_reuses_restore_version() {
    const CHILD_MODE: &str = "CABINET_RESTORE_HANDOFF_CRASH_CHILD";
    if let Some(app_data_root) = std::env::var_os(CHILD_MODE) {
        let app_data_root = PathBuf::from(app_data_root);
        let target_version = std::env::var("CABINET_RESTORE_HANDOFF_CRASH_TARGET").unwrap();
        let previous_version = std::env::var("CABINET_RESTORE_HANDOFF_CRASH_PREVIOUS").unwrap();
        let _ = LocalRestoreDocumentRevisionRuntime::new(app_data_root.clone(), policy())
            .execute_with_logger_and_handoff(
                RestoreDocumentRevisionInput::new(
                    "restore-handoff-interruption",
                    "workspace-1",
                    "doc-1",
                    &target_version,
                    &previous_version,
                    "local-user",
                    "Restore",
                ),
                &mut RecordingRestoreLogger::default(),
                |workspace_id, document_id, version_id| {
                    let mut receipt = fs::File::create(app_data_root.join("handoff-receipt"))
                        .expect("write durable handoff receipt");
                    writeln!(
                        receipt,
                        "{}\n{}\n{}",
                        workspace_id.as_str(),
                        document_id.as_str(),
                        version_id.as_str()
                    )
                    .expect("record completed handoff identity");
                    receipt.sync_all().expect("sync handoff receipt");
                    std::process::exit(77);
                },
            );
        panic!("child must exit at the handoff boundary");
    }

    let temp = TempRoot::new();
    let target = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-handoff-interruption",
            "workspace-1",
            "doc-1",
            "# Target title\ntarget body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let previous = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(UpdateDocumentRevisionInput::new(
            "update-handoff-interruption",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Previous title\nprevious body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let command = RestoreDocumentRevisionInput::new(
        "restore-handoff-interruption",
        "workspace-1",
        "doc-1",
        target.version_id().as_str(),
        previous.version_id().as_str(),
        "local-user",
        "Restore",
    );
    let child = Command::new(std::env::current_exe().unwrap())
        .arg("--exact")
        .arg("interruption_after_handoff_restarts_nonterminal_and_reuses_restore_version")
        .arg("--nocapture")
        .env(CHILD_MODE, &temp.path)
        .env(
            "CABINET_RESTORE_HANDOFF_CRASH_TARGET",
            target.version_id().as_str(),
        )
        .env(
            "CABINET_RESTORE_HANDOFF_CRASH_PREVIOUS",
            previous.version_id().as_str(),
        )
        .current_dir(&temp.path)
        .output()
        .expect("launch crash-boundary child process");
    assert_eq!(
        child.status.code(),
        Some(77),
        "child must terminate after durable handoff and before terminal journal; stdout={}, stderr={}",
        String::from_utf8_lossy(&child.stdout),
        String::from_utf8_lossy(&child.stderr)
    );
    let candidate = current_version(&temp);
    assert_ne!(candidate, *previous.version_id());
    assert_eq!(
        fs::read_to_string(temp.path.join("handoff-receipt")).unwrap(),
        format!("workspace-1\ndoc-1\n{}\n", candidate.as_str())
    );
    assert_eq!(history_count(&temp), 3);
    assert_eq!(
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT))
            .load_operation(&DocumentOperationId::new("restore-handoff-interruption").unwrap())
            .unwrap()
            .unwrap()
            .state(),
        DocumentOperationJournalState::RecoveryRequired,
    );
    let recovered = LocalRestoreProjectionRecoveryRuntime::new(temp.path.clone(), policy())
        .recover(100)
        .expect("restart repairs the interrupted restore");
    assert_eq!(recovered.repaired_previous().len(), 1);
    assert_eq!(current_version(&temp), *previous.version_id());
    assert_eq!(
        LocalDocumentRepository::with_body_policy(temp.path.join("authoring-current"), policy())
            .get_current_by_id(&workspace(), &document())
            .unwrap()
            .unwrap()
            .body()
            .as_str(),
        "# Previous title\nprevious body"
    );
    assert_eq!(history_count(&temp), 3);

    let mut retried_delivery = Vec::new();
    let retried = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute_with_logger_and_handoff(
            command,
            &mut RecordingRestoreLogger::default(),
            |workspace_id, document_id, version_id| {
                retried_delivery.push((
                    workspace_id.as_str().to_string(),
                    document_id.as_str().to_string(),
                    version_id.as_str().to_string(),
                ));
                Ok(())
            },
        )
        .expect("same operation resumes after restart");

    assert_eq!(retried.kind(), CommitDocumentRevisionOutcomeKind::Resuming);
    assert_eq!(retried.version_id(), &candidate);
    assert_eq!(current_version(&temp), candidate);
    assert_eq!(history_count(&temp), 3);
    assert_eq!(
        retried_delivery,
        vec![(
            "workspace-1".to_string(),
            "doc-1".to_string(),
            candidate.as_str().to_string(),
        )]
    );
    assert_eq!(
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT))
            .load_operation(&DocumentOperationId::new("restore-handoff-interruption").unwrap())
            .unwrap()
            .unwrap()
            .state(),
        DocumentOperationJournalState::Committed,
    );
}

#[test]
fn missing_target_asset_blocks_restore_before_new_history_or_pointer_write() {
    let temp = TempRoot::new();
    let mut create = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let created = create
        .execute(CreateDocumentRevisionInput::new(
            "create-missing",
            "workspace-1",
            "doc-1",
            "body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let mut attachments = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy());
    let target = attachments
        .execute(MutateDocumentAttachmentsInput::link(
            "link-missing",
            "workspace-1",
            "doc-1",
            created.version_id().as_str(),
            asset_id().as_str(),
            "누락 자료",
            "local-user",
            "Attach",
        ))
        .unwrap();
    let current = attachments
        .execute(MutateDocumentAttachmentsInput::unlink(
            "unlink-missing",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            asset_id().as_str(),
            "local-user",
            "Detach",
        ))
        .unwrap();

    let mut logger = RecordingRestoreLogger::default();
    let error = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute_with_logger(
            RestoreDocumentRevisionInput::new(
                "restore-missing",
                "workspace-1",
                "doc-1",
                target.version_id().as_str(),
                current.version_id().as_str(),
                "local-user",
                "Restore",
            ),
            &mut logger,
        )
        .expect_err("missing asset");

    assert_eq!(error, RestoreDocumentRevisionError::MissingDependency);
    assert_eq!(
        logger.events,
        vec![
            RestoreProductEvent::Requested,
            RestoreProductEvent::BlockedMissingAsset
        ]
    );
    assert_eq!(current_version(&temp), *current.version_id());
    assert_eq!(history_count(&temp), 3);
    assert!(associations(&temp).is_empty());
}

#[test]
fn stale_local_restore_does_not_publish_revision_or_attachment_projection() {
    let temp = TempRoot::new();
    let mut create = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let created = create
        .execute(CreateDocumentRevisionInput::new(
            "create-1",
            "workspace-1",
            "doc-1",
            "body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let before = current_version(&temp);

    let mut logger = RecordingRestoreLogger::default();
    let error = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute_with_logger(
            RestoreDocumentRevisionInput::new(
                "restore-stale",
                "workspace-1",
                "doc-1",
                created.version_id().as_str(),
                "stale-version",
                "local-user",
                "Restore",
            ),
            &mut logger,
        )
        .expect_err("stale");

    assert_eq!(error, RestoreDocumentRevisionError::CommitConflict);
    assert_eq!(
        logger.events,
        vec![
            RestoreProductEvent::Requested,
            RestoreProductEvent::Conflict
        ]
    );
    assert_eq!(current_version(&temp), before);
    assert_eq!(history_count(&temp), 1);
}

#[test]
fn projection_failure_logs_primary_commit_before_recovery_required() {
    let temp = TempRoot::new();
    let mut create = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let target = create
        .execute(CreateDocumentRevisionInput::new(
            "create-recovery-log",
            "workspace-1",
            "doc-1",
            "# Old title\nold body",
            "local-user",
            "Create",
        ))
        .unwrap();
    let mut update = LocalUpdateDocumentRevisionRuntime::new(temp.path.clone(), policy());
    let current = update
        .execute(UpdateDocumentRevisionInput::new(
            "update-recovery-log",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            "# Current title\ncurrent body",
            "local-user",
            "Update",
        ))
        .unwrap();
    let identity = projection_identity_path(&temp);
    fs::remove_file(&identity).unwrap();
    fs::create_dir(&identity).unwrap();
    let mut logger = RecordingRestoreLogger::default();

    let error = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute_with_logger(
            RestoreDocumentRevisionInput::new(
                "restore-recovery-log",
                "workspace-1",
                "doc-1",
                target.version_id().as_str(),
                current.version_id().as_str(),
                "local-user",
                "Restore",
            ),
            &mut logger,
        )
        .expect_err("projection must require recovery");

    assert_eq!(error, RestoreDocumentRevisionError::RecoveryRequired);
    assert_eq!(
        logger.events,
        vec![
            RestoreProductEvent::Requested,
            RestoreProductEvent::PrimaryCommitted,
            RestoreProductEvent::RecoveryRequired,
        ]
    );
    assert_eq!(history_count(&temp), 3);
    let prior_pointer_preserved = current_version(&temp) == *current.version_id();
    let public_current =
        LocalDocumentRepository::with_body_policy(temp.path.join("authoring-current"), policy())
            .get_current_by_id(&workspace(), &document())
            .unwrap()
            .unwrap();
    let prior_body_preserved = public_current.body().as_str() == "# Current title\ncurrent body";
    let prior_title_preserved = public_current.metadata().title().as_str() == "Current title";
    let journal = LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT))
        .load_operation(&DocumentOperationId::new("restore-recovery-log").unwrap())
        .unwrap()
        .unwrap();
    let attempt_recoverable = journal.state() == DocumentOperationJournalState::RecoveryRequired;
    assert_eq!(
        (
            prior_pointer_preserved,
            prior_body_preserved,
            prior_title_preserved,
            attempt_recoverable,
        ),
        (true, true, true, true),
        "failed restore must preserve previous current and leave an incomplete attempt",
    );
}

#[test]
fn document_projection_failure_restores_prior_attachment_associations() {
    let temp = TempRoot::new();
    seed_asset_object(&temp);
    let created = LocalCreateDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(CreateDocumentRevisionInput::new(
            "create-attachment-rollback",
            "workspace-1",
            "doc-1",
            "# Prior title\nbody",
            "local-user",
            "Create",
        ))
        .unwrap();
    let mut attachments = LocalMutateDocumentAttachmentsRuntime::new(temp.path.clone(), policy());
    let target = attachments
        .execute(MutateDocumentAttachmentsInput::link(
            "link-attachment-rollback",
            "workspace-1",
            "doc-1",
            created.version_id().as_str(),
            asset_id().as_str(),
            "자료",
            "local-user",
            "Attach",
        ))
        .unwrap();
    let prior = attachments
        .execute(MutateDocumentAttachmentsInput::unlink(
            "unlink-attachment-rollback",
            "workspace-1",
            "doc-1",
            target.version_id().as_str(),
            asset_id().as_str(),
            "local-user",
            "Detach",
        ))
        .unwrap();
    assert!(associations(&temp).is_empty());
    let identity = projection_identity_path(&temp);
    fs::remove_file(&identity).unwrap();
    fs::create_dir(&identity).unwrap();

    let command = RestoreDocumentRevisionInput::new(
        "restore-attachment-rollback",
        "workspace-1",
        "doc-1",
        target.version_id().as_str(),
        prior.version_id().as_str(),
        "local-user",
        "Restore",
    );
    let error = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(command.clone())
        .expect_err("document projection must fail");

    assert_eq!(error, RestoreDocumentRevisionError::RecoveryRequired);
    assert_eq!(history_count(&temp), 4);
    assert_eq!(
        (current_version(&temp), associations(&temp)),
        (prior.version_id().clone(), Vec::new()),
        "failed restore must preserve pointer and current associations together",
    );
    fs::remove_dir(identity).unwrap();

    let resumed = LocalRestoreDocumentRevisionRuntime::new(temp.path.clone(), policy())
        .execute(command)
        .expect("same operation resumes published version");
    assert_eq!(history_count(&temp), 4);
    assert_eq!(current_version(&temp), *resumed.version_id());
    assert_eq!(
        associations(&temp),
        vec![(asset_id().as_str().to_string(), "자료".to_string())],
    );
}

fn current_version(temp: &TempRoot) -> cabinet_domain::version::VersionId {
    LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .load_current_version(&workspace(), &document())
        .unwrap()
        .unwrap()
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

fn associations(temp: &TempRoot) -> Vec<(String, String)> {
    DurableAssetAssociationCatalog::new(temp.path.clone())
        .list_assets(&workspace(), &document(), 20)
        .unwrap()
        .into_iter()
        .map(|value| {
            (
                value.asset_id().as_str().to_string(),
                value.label().to_string(),
            )
        })
        .collect()
}

fn asset_id() -> AssetId {
    AssetId::from_sha256_hex(&"a".repeat(64)).unwrap()
}

fn seed_asset_object(temp: &TempRoot) {
    let id = asset_id();
    let workspace_hex = "workspace-1"
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let path = temp
        .path
        .join("assets/objects")
        .join(workspace_hex)
        .join(&id.as_str()[..2])
        .join(format!("{}.bin", id.as_str()));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"asset").unwrap();
}

fn projection_identity_path(temp: &TempRoot) -> PathBuf {
    temp.path
        .join(LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT)
        .join(hex("workspace-1"))
        .join(hex("doc-1"))
        .join("current.projection")
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[derive(Default)]
struct RecordingRestoreLogger {
    events: Vec<RestoreProductEvent>,
}

impl RestoreProductLogger for RecordingRestoreLogger {
    fn write_restore_product(&mut self, event: RestoreProductEvent) {
        self.events.push(event);
    }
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
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sponzey-local-restore-runtime-{}-{nonce}-{}",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed),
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
