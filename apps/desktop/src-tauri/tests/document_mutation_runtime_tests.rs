use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_document_link_catalog::DurableDocumentLinkCatalog;
use cabinet_adapters::durable_projection_work_repository::DurableProjectionWorkRepository;
use cabinet_adapters::local_capture_note_store::LocalCaptureNoteStore;
use cabinet_adapters::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
};
use cabinet_adapters::local_current_document_revision_projection::{
    LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT, LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT,
};
use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use cabinet_adapters::local_document_repository::LocalDocumentRepository;
use cabinet_adapters::local_version_store::LocalVersionStore;
use cabinet_adapters::local_workspace_home_projection::LocalWorkspaceHomeProjectionStore;
use cabinet_desktop_shell::{
    DesktopDocumentMutationRequestDto, DesktopDocumentMutationRuntime,
    DesktopDocumentQueryRequestDto, DesktopDocumentQueryRuntime, DesktopLocalCommandPayloadDto,
    DesktopLocalCommandRequestDto, DesktopProjectionRuntime, DesktopWorkspaceHomeRuntime,
};
use cabinet_domain::capture_note::{
    CaptureFacts, CaptureInboxMetadata, CaptureOrigin, CaptureTimestamp,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_inbox_metadata::CaptureInboxMetadataRepositoryPort;
use cabinet_ports::capture_inbox_query::CaptureInboxMetadataPageReader;
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_link_catalog::DocumentLinkCatalog;
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_ports::projection_work::ProjectionWorkRepository;
use cabinet_ports::version_store::{HistoryPageRequest, VersionStore};
use cabinet_ports::workspace_home::{WorkspaceHomeProjectionLimits, WorkspaceHomeProjectionPort};

#[test]
fn current_create_and_save_respect_root_authority_and_ready_readback() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_adapters::local_current_asset_reference_reader::LocalCurrentAssetReferenceReader;
    use cabinet_domain::asset::AssetId;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReader;
    let temp = TempRoot::new("root-ready");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let lease = claims.acquire(&workspace).unwrap();
    let rejected = runtime.execute(create_request("root-create", "# Current"));
    assert!(!rejected.ok);
    assert_eq!(rejected.error_code.as_deref(), Some("DOCUMENT_REVISION_RECOVERY_REQUIRED"));
    assert!(current_projection(&temp).is_none());
    drop(lease);
    let created = runtime.execute(create_request("root-create", "# Current"));
    assert!(created.ok);
    let version = created.data.unwrap().current_version_id;
    let command = DesktopDocumentMutationRequestDto::Update {
        operation_id: "root-save".into(), workspace_id: "workspace-1".into(), document_id: "doc-1".into(),
        expected_current_version_id: version, body: "# Saved".into(), author: "local-user".into(), summary: "Save".into(),
    };
    let lease = claims.acquire(&workspace).unwrap();
    let rejected = runtime.execute(command.clone());
    assert!(!rejected.ok);
    assert_eq!(rejected.error_code.as_deref(), Some("DOCUMENT_REVISION_RECOVERY_REQUIRED"));
    assert_eq!(current_projection(&temp).unwrap().body().as_str(), "# Current");
    drop(lease);
    assert!(runtime.execute(command.clone()).ok);
    let restarted = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(restarted.execute(command).ok);
    let read = LocalCurrentAssetReferenceReader::new(temp.path.clone())
        .read_current_reference_counts(&workspace, &AssetId::from_sha256_hex(&"a".repeat(64)).unwrap()).unwrap();
    assert_eq!(read.document_references(), 0);
    assert_eq!(current_projection(&temp).unwrap().body().as_str(), "# Saved");
}

#[test]
fn mutation_request_serialization_excludes_client_generated_storage_metadata() {
    let request = DesktopDocumentMutationRequestDto::Create {
        operation_id: "operation-1".into(),
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        body: "제목\n본문".into(),
        author: "local-user".into(),
        summary: "Create".into(),
    };

    let json = serde_json::to_value(request).expect("serialize request");
    let object = json.as_object().expect("request object");

    assert_eq!(
        object.get("kind").and_then(|value| value.as_str()),
        Some("create")
    );
    assert!(!object.contains_key("path"));
    assert!(!object.contains_key("versionId"));
    assert!(!object.contains_key("snapshotRef"));
}

#[test]
fn current_delete_root_contention_preserves_current_and_pointer_until_restart_retry() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;

    let temp = TempRoot::new("delete-root");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    let version = runtime.execute(create_request("delete-root-create", "# Retained"))
        .data.unwrap().current_version_id;
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let command = DesktopDocumentMutationRequestDto::Delete {
        workspace_id: workspace.as_str().into(),
        document_id: document.as_str().into(),
        expected_current_version_id: version.clone(),
    };
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let lease = claims.acquire(&workspace).unwrap();
    let rejected = runtime.execute(command.clone());
    assert!(!rejected.ok, "Root-held deletion must not mutate current");
    assert_eq!(rejected.error_code.as_deref(), Some("DOCUMENT_REVISION_RECOVERY_REQUIRED"));
    assert_eq!(current_projection(&temp).unwrap().body().as_str(), "# Retained");
    let pointer = LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT));
    assert_eq!(pointer.load_current_version(&workspace, &document).unwrap().unwrap().as_str(), version);
    drop(lease);
    let restarted = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(restarted.execute(command).ok);
    assert!(current_projection(&temp).is_none());
    assert!(pointer.load_current_version(&workspace, &document).unwrap().is_none());
    assert_eq!(LocalVersionStore::new(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT))
        .list_history(&workspace, &document, HistoryPageRequest::first(20).unwrap()).unwrap().entries().len(), 1);
}

#[test]
fn current_delete_corrupt_reservation_namespace_is_no_write() {
    let temp = TempRoot::new("delete-corrupt-reservation");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    let version = runtime.execute(create_request("delete-corrupt-create", "# Retained"))
        .data.unwrap().current_version_id;
    let records = temp.path.join("operations/asset-original-deletion/records");
    fs::create_dir_all(records.parent().unwrap()).unwrap();
    fs::write(&records, "blocked").unwrap();
    let rejected = runtime.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: "workspace-1".into(), document_id: "doc-1".into(),
        expected_current_version_id: version.clone(),
    });
    assert!(!rejected.ok, "corrupt reservation scope must reject deletion");
    assert_eq!(rejected.error_code.as_deref(), Some("DOCUMENT_REVISION_RECOVERY_REQUIRED"));
    assert_eq!(current_projection(&temp).unwrap().body().as_str(), "# Retained");
    let pointer = LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT));
    assert_eq!(pointer.load_current_version(&WorkspaceId::new("workspace-1").unwrap(),
        &DocumentId::new("doc-1").unwrap()).unwrap().unwrap().as_str(), version);
}

#[test]
fn authoritative_desktop_runtime_creates_and_updates_current_projection() {
    let temp = TempRoot::new("create-update");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096)
        .expect("desktop mutation runtime");

    let created = runtime.execute(create_request("operation-1", "첫 제목\n본문 1"));
    assert!(created.ok);
    let created_data = created.data.expect("created data");
    assert_eq!(created_data.kind, "created");
    assert!(!created_data.current_version_id.is_empty());
    let updated = runtime.execute(DesktopDocumentMutationRequestDto::Update {
        operation_id: "operation-2".into(),
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        expected_current_version_id: created_data.current_version_id,
        body: "두 번째 제목\n본문 2".into(),
        author: "local-user".into(),
        summary: "Update".into(),
    });

    assert!(updated.ok);
    assert_eq!(updated.data.as_ref().unwrap().kind, "updated");
    let current = current_projection(&temp).expect("current projection");
    assert_eq!(current.metadata().title().as_str(), "두 번째 제목");
    assert_eq!(current.body().as_str(), "두 번째 제목\n본문 2");
}

#[test]
fn current_delete_authorizes_complete_physical_old_scope_and_allows_unrelated_reservation() {
    use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_domain::asset::{AssetAssociation, AssetId};
    use cabinet_domain::asset_original_deletion_operation::{AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState};
    use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;

    for reserved in ['a', 'b'] {
        let temp = TempRoot::new("delete-physical-scope");
        let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
        let version = runtime.execute(create_request("scope-create", "# Current"))
            .data.unwrap().current_version_id;
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let document = DocumentId::new("doc-1").unwrap();
        let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
        let mut associations = DurableAssetAssociationCatalog::new(temp.path.clone());
        associations.link(&workspace, AssetAssociation::new(asset.clone(), document.clone(), "Old relation").unwrap()).unwrap();
        DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone()).reserve(
            AssetOriginalDeletionOperation::restore(AssetOriginalDeletionOperationId::new("reserved-old").unwrap(),
                workspace.clone(), AssetId::from_sha256_hex(&reserved.to_string().repeat(64)).unwrap(), 1,
                AssetOriginalDeletionState::Reserving, None).unwrap()).unwrap();
        let response = runtime.execute(DesktopDocumentMutationRequestDto::Delete {
            workspace_id: workspace.as_str().into(), document_id: document.as_str().into(),
            expected_current_version_id: version.clone(),
        });
        if reserved == 'a' {
            assert!(!response.ok, "complete physical old scope must block reserved deletion");
            assert_eq!(response.error_code.as_deref(), Some("DOCUMENT_REVISION_RECOVERY_REQUIRED"));
            assert!(current_projection(&temp).is_some());
            assert_eq!(LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT))
                .load_current_version(&workspace, &document).unwrap().unwrap().as_str(), version);
        } else {
            assert!(response.ok, "unrelated reservation must not become a workspace-wide barrier");
            assert!(current_projection(&temp).is_none());
        }
        assert_eq!(associations.reference_count(&workspace, &asset).unwrap(), 1);
    }
}

#[test]
fn current_delete_rejects_unreadable_complete_association_catalog_before_mutation() {
    let temp = TempRoot::new("delete-incomplete-scope");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    let version = runtime.execute(create_request("corrupt-scope-create", "# Current"))
        .data.unwrap().current_version_id;
    fs::create_dir_all(temp.path.join("assets")).unwrap();
    fs::write(temp.path.join("assets/associations"), "unreadable catalog").unwrap();
    let response = runtime.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: "workspace-1".into(), document_id: "doc-1".into(), expected_current_version_id: version,
    });
    assert!(!response.ok, "incomplete scope must not become empty scope");
    assert_eq!(response.error_code.as_deref(), Some("DOCUMENT_REVISION_RECOVERY_REQUIRED"));
    assert_eq!(current_projection(&temp).unwrap().body().as_str(), "# Current");
}

#[test]
fn current_delete_rejects_over_capacity_physical_scope_without_current_mutation() {
    use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
    use cabinet_domain::asset::{AssetAssociation, AssetId};
    use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;

    let temp = TempRoot::new("delete-scope-limit");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    let version = runtime.execute(create_request("scope-limit-create", "# Current"))
        .data.unwrap().current_version_id;
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let mut catalog = DurableAssetAssociationCatalog::new(temp.path.clone());
    for index in 0..501 {
        catalog.link(&workspace, AssetAssociation::new(
            AssetId::from_sha256_hex(&format!("{index:064x}")).unwrap(), document.clone(), "Old reference").unwrap()).unwrap();
    }
    let response = runtime.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: workspace.as_str().into(), document_id: document.as_str().into(),
        expected_current_version_id: version,
    });
    assert!(!response.ok);
    assert_eq!(response.error_code.as_deref(), Some("DOCUMENT_REVISION_RECOVERY_REQUIRED"));
    assert!(current_projection(&temp).is_some());
    assert_eq!(catalog.list_workspace_associations_complete(&workspace, 50_000).unwrap().len(), 501);
}

#[test]
fn guarded_delete_removes_only_current_state_and_survives_restart() {
    let temp = TempRoot::new("delete-current");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    let created = runtime.execute(create_request("operation-1", "삭제할 제목\n본문"));
    let version = created.data.unwrap().current_version_id;
    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    assert_eq!(projection.run_once().ready_count, 3);

    let conflict = runtime.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        expected_current_version_id: "stale-version".into(),
    });
    assert!(!conflict.ok);
    assert_eq!(
        conflict.error_code.as_deref(),
        Some("DOCUMENT_REVISION_CONFLICT")
    );
    assert!(current_projection(&temp).is_some());

    let deleted = runtime.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        expected_current_version_id: version,
    });
    assert!(deleted.ok);
    assert_eq!(deleted.data.as_ref().unwrap().kind, "deleted");
    assert!(current_projection(&temp).is_none());
    let deleted_projection = projection.run_once();
    assert_eq!(deleted_projection.ready_count, 3);
    assert_eq!(deleted_projection.failed_count, 0);

    let restarted_query = DesktopDocumentQueryRuntime::new(temp.path.clone(), 4096).unwrap();
    let current = restarted_query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
    });
    assert!(!current.ok);
    assert_eq!(
        current.error_code.as_deref(),
        Some("DOCUMENT_QUERY_NOT_FOUND")
    );

    let history = LocalVersionStore::new(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT))
        .list_history(
            &WorkspaceId::new("workspace-1").unwrap(),
            &DocumentId::new("doc-1").unwrap(),
            HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap();
    assert_eq!(history.entries().len(), 1);
}

#[test]
fn guarded_delete_removes_capture_inbox_metadata_and_index_entry() {
    let temp = TempRoot::new("delete-capture-inbox");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096)
        .expect("desktop mutation runtime");
    let created = runtime.execute(create_request("operation-1", "캡처 문서\n본문"));
    let version = created.data.unwrap().current_version_id;
    seed_capture_inbox_metadata(&temp, "doc-1");

    let deleted = runtime.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        expected_current_version_id: version,
    });
    assert!(deleted.ok, "deleted={deleted:?}");

    let store = LocalCaptureNoteStore::new(temp.path.clone());
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    assert!(store.load_current(&workspace, &document).unwrap().is_none());
    assert!(
        store
            .list_inbox_metadata(&workspace, None, None, 20)
            .unwrap()
            .records()
            .is_empty()
    );
}

#[test]
fn delete_capture_inbox_cleanup_failure_is_recoverable_before_pointer_cleanup() {
    let temp = TempRoot::new("delete-capture-inbox-recovery");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096)
        .expect("desktop mutation runtime");
    let created = runtime.execute(create_request("operation-1", "복구할 캡처 문서\n본문"));
    let version = created.data.unwrap().current_version_id;
    seed_capture_inbox_metadata(&temp, "doc-1");
    let index_directory = temp.path.join("capture-note/inbox-index");
    fs::remove_dir_all(&index_directory).expect("remove synthetic Inbox index");
    fs::write(&index_directory, "blocked").expect("block Inbox index invalidation");

    let failed = runtime.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        expected_current_version_id: version.clone(),
    });
    assert!(!failed.ok, "failed={failed:?}");
    assert_eq!(
        failed.error_code.as_deref(),
        Some("DOCUMENT_REVISION_RECOVERY_REQUIRED")
    );
    assert!(failed.retryable && failed.repair_required);

    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let store = LocalCaptureNoteStore::new(temp.path.clone());
    assert!(store.load_current(&workspace, &document).unwrap().is_some());
    assert!(current_projection(&temp).is_none());
    assert_eq!(
        LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT))
            .load_current_version(&workspace, &document)
            .unwrap()
            .as_ref()
            .map(|current| current.as_str()),
        Some(version.as_str())
    );

    drop(runtime);
    fs::remove_file(&index_directory).expect("remove synthetic Inbox index blocker");
    let restarted = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096)
        .expect("restarted desktop mutation runtime");
    let retried = restarted.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        expected_current_version_id: version,
    });
    assert!(retried.ok, "retried={retried:?}");
    let store = LocalCaptureNoteStore::new(temp.path.clone());
    assert!(store.load_current(&workspace, &document).unwrap().is_none());
    assert!(
        LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT))
            .load_current_version(&workspace, &document)
            .unwrap()
            .is_none()
    );
    assert!(
        store
            .list_inbox_metadata(&workspace, None, None, 20)
            .unwrap()
            .records()
            .is_empty()
    );
}

#[test]
fn delete_fanout_failure_is_recovery_required_and_retry_finishes_pointer_cleanup() {
    let temp = TempRoot::new("delete-recovery");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    let created = runtime.execute(create_request("operation-1", "복구할 삭제\n본문"));
    let version = created.data.unwrap().current_version_id;
    fs::remove_dir_all(temp.path.join("home-projections")).unwrap();
    fs::write(temp.path.join("home-projections"), "blocked").unwrap();

    let failed = runtime.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        expected_current_version_id: version.clone(),
    });
    assert!(!failed.ok);
    assert_eq!(
        failed.error_code.as_deref(),
        Some("DOCUMENT_REVISION_RECOVERY_REQUIRED")
    );
    assert!(failed.retryable);
    assert!(failed.repair_required);
    assert!(current_projection(&temp).is_none());

    fs::remove_file(temp.path.join("home-projections")).unwrap();
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let lease = claims.acquire(&workspace).unwrap();
    let blocked_retry = runtime.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        expected_current_version_id: version.clone(),
    });
    assert!(!blocked_retry.ok, "partial deletion retry must retain common authority");
    assert_eq!(blocked_retry.error_code.as_deref(), Some("DOCUMENT_REVISION_RECOVERY_REQUIRED"));
    assert!(LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .load_current_version(&workspace, &DocumentId::new("doc-1").unwrap()).unwrap().is_some());
    drop(lease);
    let retried = runtime.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        expected_current_version_id: version,
    });
    assert!(retried.ok);
    assert_eq!(retried.data.as_ref().unwrap().kind, "deleted");
}

#[test]
fn maps_operation_conflict_and_projection_recovery_without_payload_leakage() {
    let temp = TempRoot::new("errors");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(
        runtime
            .execute(create_request("operation-1", "정상 제목\n본문"))
            .ok
    );

    let conflict = runtime.execute(create_request("operation-1", "변경된 payload"));
    assert!(!conflict.ok);
    assert_eq!(
        conflict.error_code.as_deref(),
        Some("DOCUMENT_REVISION_CONFLICT")
    );
    assert!(!conflict.retryable);
    assert!(!conflict.repair_required);

    let blocked = TempRoot::new("recovery");
    fs::write(
        blocked
            .path
            .join(LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT),
        "block projection",
    )
    .unwrap();
    let recovery_runtime = DesktopDocumentMutationRuntime::new(blocked.path.clone(), 4096).unwrap();
    let recovery = recovery_runtime.execute(create_request("operation-2", "복구 제목\n본문"));
    assert!(!recovery.ok);
    assert_eq!(
        recovery.error_code.as_deref(),
        Some("DOCUMENT_REVISION_RECOVERY_REQUIRED")
    );
    assert!(recovery.retryable);
    assert!(recovery.repair_required);
    assert!(!format!("{recovery:?}").contains("복구 제목"));
}

#[test]
fn authoritative_mutation_updates_home_and_enqueues_projection_work_for_each_revision() {
    let temp = TempRoot::new("fanout");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    let created = runtime.execute(create_request("operation-1", "첫 제목\n본문"));
    let first_version = created.data.unwrap().current_version_id;
    let created_work = DurableProjectionWorkRepository::new(temp.path.clone())
        .list_resumable(20)
        .unwrap();
    assert_eq!(created_work.len(), 3);
    assert!(created_work.iter().all(|item| {
        item.identity().document_id().as_str() == "doc-1"
            && item.identity().version_id().as_str() == first_version
    }));
    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let projected_create = projection.run_once();
    assert!(projected_create.ok);
    assert_eq!(projected_create.ready_count, 3);
    assert_eq!(projected_create.retry_scheduled_count, 0);
    assert_eq!(projected_create.failed_count, 0);

    let updated = runtime.execute(DesktopDocumentMutationRequestDto::Update {
        operation_id: "operation-2".into(),
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        expected_current_version_id: first_version.clone(),
        body: "바뀐 제목\n본문".into(),
        author: "local-user".into(),
        summary: "Update".into(),
    });
    assert!(updated.ok);
    let second_version = updated.data.unwrap().current_version_id;

    let home = LocalWorkspaceHomeProjectionStore::new(temp.path.clone())
        .load_workspace_home(
            &WorkspaceId::new("workspace-1").unwrap(),
            WorkspaceHomeProjectionLimits::new(10, 10, 10, 10, 10).unwrap(),
        )
        .unwrap();
    assert_eq!(home.recent_documents().len(), 1);
    assert_eq!(home.recent_documents()[0].title(), "바뀐 제목");

    let home_response = DesktopWorkspaceHomeRuntime::new(temp.path.clone()).execute(home_request());
    assert!(home_response.ok);
    let home_data = home_response.data.expect("home command data");
    assert_eq!(home_data.recent_documents.len(), 1);
    assert_eq!(home_data.recent_documents[0].title, "바뀐 제목");
    assert_eq!(home_data.document_count, 1);
    assert!(home_data.summary_unavailable.is_empty());

    let restarted_home_response =
        DesktopWorkspaceHomeRuntime::new(temp.path.clone()).execute(home_request());
    assert!(restarted_home_response.ok);
    let restarted_home_data = restarted_home_response
        .data
        .expect("restarted home command data");
    assert_eq!(restarted_home_data.recent_documents.len(), 1);
    assert_eq!(restarted_home_data.recent_documents[0].title, "바뀐 제목");
    assert_eq!(restarted_home_data.document_count, 1);
    assert!(restarted_home_data.summary_unavailable.is_empty());

    let updated_work = DurableProjectionWorkRepository::new(temp.path.clone())
        .list_resumable(20)
        .unwrap();
    assert_eq!(updated_work.len(), 3);
    assert!(updated_work.iter().all(|item| {
        item.identity().document_id().as_str() == "doc-1"
            && item.identity().version_id().as_str() == second_version
    }));
    let projected_update = projection.run_once();
    assert!(projected_update.ok);
    assert_eq!(projected_update.ready_count, 3);
    assert_eq!(projected_update.retry_scheduled_count, 0);
    assert_eq!(projected_update.failed_count, 0);
    assert!(
        DurableProjectionWorkRepository::new(temp.path.clone())
            .list_resumable(20)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn fanout_failure_is_recovery_required_and_same_operation_retry_does_not_add_revision() {
    let temp = TempRoot::new("fanout-recovery");
    fs::write(temp.path.join("home-projections"), "blocked").unwrap();
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();

    let failed = runtime.execute(create_request("operation-1", "복구 제목\n본문"));

    assert!(!failed.ok);
    assert_eq!(
        failed.error_code.as_deref(),
        Some("DOCUMENT_REVISION_RECOVERY_REQUIRED")
    );
    assert!(failed.retryable);
    assert!(failed.repair_required);
    fs::remove_file(temp.path.join("home-projections")).unwrap();
    let retried = runtime.execute(create_request("operation-1", "복구 제목\n본문"));
    assert!(retried.ok);
    let history = LocalVersionStore::new(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT))
        .list_history(
            &WorkspaceId::new("workspace-1").unwrap(),
            &DocumentId::new("doc-1").unwrap(),
            HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap();
    assert_eq!(history.entries().len(), 1);
    let home = LocalWorkspaceHomeProjectionStore::new(temp.path.clone())
        .load_workspace_home(
            &WorkspaceId::new("workspace-1").unwrap(),
            WorkspaceHomeProjectionLimits::new(10, 10, 10, 10, 10).unwrap(),
        )
        .unwrap();
    assert_eq!(home.recent_documents()[0].title(), "복구 제목");
}

#[test]
fn title_change_updates_link_catalog_and_reindexes_authoritative_dependents() {
    let temp = TempRoot::new("title-dependent-fanout");
    let runtime = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    let target = runtime.execute(DesktopDocumentMutationRequestDto::Create {
        operation_id: "operation-target-create".into(),
        workspace_id: "workspace-1".into(),
        document_id: "target".into(),
        body: "Old title\nTarget body".into(),
        author: "local-user".into(),
        summary: "Create target".into(),
    });
    assert!(target.ok);
    let target_version = target.data.unwrap().current_version_id;
    assert!(
        runtime
            .execute(DesktopDocumentMutationRequestDto::Create {
                operation_id: "operation-source-create".into(),
                workspace_id: "workspace-1".into(),
                document_id: "source".into(),
                body: "Source title\n[[Old title]]".into(),
                author: "local-user".into(),
                summary: "Create source".into(),
            })
            .ok
    );
    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let initial_projection = projection.run_once();
    assert_eq!(initial_projection.ready_count, 6);
    assert_eq!(initial_projection.failed_count, 0);

    let updated = runtime.execute(DesktopDocumentMutationRequestDto::Update {
        operation_id: "operation-target-update".into(),
        workspace_id: "workspace-1".into(),
        document_id: "target".into(),
        expected_current_version_id: target_version,
        body: "New title\nTarget body".into(),
        author: "local-user".into(),
        summary: "Rename through first line".into(),
    });
    assert!(updated.ok);

    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let catalog = DurableDocumentLinkCatalog::new(temp.path.clone())
        .list(&workspace)
        .unwrap();
    let target_record = catalog
        .iter()
        .find(|record| record.document_id().as_str() == "target")
        .expect("target catalog record");
    assert_eq!(target_record.title().as_str(), "New title");

    let work = DurableProjectionWorkRepository::new(temp.path.clone())
        .list_resumable(20)
        .unwrap();
    assert_eq!(
        work.iter()
            .filter(|item| item.identity().document_id().as_str() == "target")
            .count(),
        3
    );
    assert_eq!(
        work.iter()
            .filter(|item| item.identity().document_id().as_str() == "source")
            .count(),
        3
    );
}

#[test]
fn tauri_main_registers_authoritative_document_mutation_command() {
    let main_source = include_str!("../src/main.rs");
    assert!(main_source.contains("execute_desktop_document_mutation"));
    assert!(main_source.contains("DesktopDocumentMutationRuntime"));
}

fn create_request(operation_id: &str, body: &str) -> DesktopDocumentMutationRequestDto {
    DesktopDocumentMutationRequestDto::Create {
        operation_id: operation_id.into(),
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        body: body.into(),
        author: "local-user".into(),
        summary: "Create".into(),
    }
}

fn home_request() -> DesktopLocalCommandRequestDto {
    DesktopLocalCommandRequestDto {
        command_name: "local_workspace_home".into(),
        payload: DesktopLocalCommandPayloadDto::WorkspaceHome {
            workspace_id: "workspace-1".into(),
            recent_documents: 10,
            favorites: 10,
            tags: 10,
            recent_changes: 10,
            unfinished_items: 10,
        },
    }
}

fn seed_capture_inbox_metadata(temp: &TempRoot, document_id: &str) {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new(document_id).unwrap();
    let facts = CaptureFacts::new(
        DocumentOperationId::new(&format!("capture-{document_id}")).unwrap(),
        document,
        CaptureTimestamp::new(42).unwrap(),
        CaptureOrigin::StatusBar,
    );
    let mut store = LocalCaptureNoteStore::new(temp.path.clone());
    store
        .create_pending(&workspace, CaptureInboxMetadata::pending(facts))
        .unwrap();
}

fn current_projection(
    temp: &TempRoot,
) -> Option<cabinet_ports::document_repository::CurrentDocumentRecord> {
    LocalDocumentRepository::new(temp.path.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT))
        .get_current_by_id(
            &WorkspaceId::new("workspace-1").unwrap(),
            &DocumentId::new("doc-1").unwrap(),
        )
        .unwrap()
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-desktop-mutation-{name}-{}-{nanos}",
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
