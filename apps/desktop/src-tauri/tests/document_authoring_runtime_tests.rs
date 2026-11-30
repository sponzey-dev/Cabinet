use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_document_link_catalog::DurableDocumentLinkCatalog;
use cabinet_adapters::durable_projection_work_repository::DurableProjectionWorkRepository;
use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_JOURNAL_ROOT;
use cabinet_adapters::local_current_document_revision_projection::LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT;
use cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock;
use cabinet_adapters::local_document_operation_journal::LocalDocumentOperationJournal;
use cabinet_adapters::local_mutate_document_attachments_runtime::LocalMutateDocumentAttachmentsRuntime;
use cabinet_adapters::local_restore_document_revision_runtime::LocalRestoreDocumentRevisionRuntime;
use cabinet_adapters::local_workspace_home_projection::LocalWorkspaceHomeProjectionStore;
use cabinet_desktop_shell::{
    DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime,
    DesktopDocumentMutationRequestDto, DesktopDocumentMutationRuntime,
    DesktopDocumentQueryRequestDto, DesktopDocumentQueryRuntime, DesktopProjectionRuntime,
};
use cabinet_domain::asset::AssetId;
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId};
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::document_revision_commit::{
    DocumentOperationJournalPort, DocumentOperationJournalState,
};
use cabinet_ports::link_target_resolver::{DocumentLinkTargetResolver, LinkTargetResolution};
use cabinet_ports::projection_work::ProjectionWorkRepository;
use cabinet_ports::workspace_home::{WorkspaceHomeProjectionLimits, WorkspaceHomeProjectionPort};
use cabinet_usecases::mutate_document_attachments::MutateDocumentAttachmentsInput;
use cabinet_usecases::restore_document_revision::{
    RestoreDocumentRevisionError, RestoreDocumentRevisionInput,
};

#[test]
fn legacy_canonical_fresh_update_after_modern_save_uses_authoritative_version() {
    let temp = TempRoot::new("mixed-writer-fresh-update");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);
    let modern = DesktopDocumentMutationRuntime::new(temp.path.clone(), 1024).unwrap();
    let saved = modern.execute(DesktopDocumentMutationRequestDto::Update {
        operation_id: "mixed-writer-modern-save".into(), workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(), expected_current_version_id: "v1".into(),
        body: "# Modern\nbody".into(), author: "local-user".into(), summary: "Save".into(),
    });
    assert!(saved.ok);
    let expected = saved.data.unwrap().current_version_id;
    assert!(runtime.execute(update_request(&expected, "client-v3")).ok);
    drop(runtime);
    let restarted = build_runtime(&temp);
    let current = restarted.execute(get_request()).data.unwrap();
    assert_eq!(current.current_version_id, "client-v3");
    assert_eq!(current.body.as_deref(), Some("body two"));
    let query = DesktopDocumentQueryRuntime::new(temp.path.clone(), 1024).unwrap();
    let history = query.execute(DesktopDocumentQueryRequestDto::History {
        workspace_id: "workspace-1".into(), document_id: "doc-1".into(), cursor: None, limit: 10,
    });
    assert_eq!(history.data.unwrap().entries.len(), 3);
    assert!(!temp.path.join("authoring-current-version").exists());
    assert!(!temp.path.join("authoring-versions").exists());
}

#[test]
fn legacy_canonical_handoff_failure_replays_same_request_after_restart_without_duplicates() {
    for created in [true, false] {
        let temp = TempRoot::new(if created { "create-handoff-retry" } else { "update-handoff-retry" });
        let runtime = build_runtime(&temp);
        if !created { assert!(runtime.execute(create_request()).ok); }
        let blocker = temp.path.join("home-projections").join(format!("{}.snapshot", hex("workspace-1")));
        fs::create_dir_all(blocker.parent().unwrap()).unwrap();
        if blocker.is_file() { fs::remove_file(&blocker).unwrap(); }
        fs::create_dir(&blocker).unwrap();
        let request = || if created { create_request() } else { update_request("v1", "v2") };
        let failed = runtime.execute(request());
        assert!(!failed.ok, "handoff failure must not be reported as completed");
        assert_eq!(failed.error_code.as_deref(), Some("DOCUMENT_AUTHORING_RECOVERY_REQUIRED"));
        assert!(failed.retryable);
        drop(runtime);
        fs::remove_dir(&blocker).unwrap();
        let restarted = build_runtime(&temp);
        assert!(restarted.execute(request()).ok);
        assert!(restarted.execute(request()).ok);
        let current = restarted.execute(get_request()).data.unwrap();
        assert_eq!(current.current_version_id, if created { "v1" } else { "v2" });
        let history = restarted.execute(DesktopDocumentAuthoringRequestDto::GetHistory {
            workspace_id: "workspace-1".into(), document_id: "doc-1".into(), limit: 10,
        }).data.unwrap();
        assert_eq!(history.entries.len(), if created { 1 } else { 2 });
        let work = DurableProjectionWorkRepository::new(temp.path.clone()).list_resumable(20).unwrap();
        assert_eq!(work.len(), if created { 3 } else { 6 });
        let home = LocalWorkspaceHomeProjectionStore::new(temp.path.clone())
            .load_workspace_home(&WorkspaceId::new("workspace-1").unwrap(), WorkspaceHomeProjectionLimits::new(100, 100, 100, 100, 100).unwrap())
            .unwrap();
        assert_eq!(home.recent_documents()[0].title(), if created { "Source" } else { "body two" });
    }
}

#[test]
fn legacy_canonical_rename_handoff_failure_is_not_reported_as_completed() {
    let temp = TempRoot::new("rename-handoff-retry");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);
    let blocker = temp.path.join("home-projections").join(format!("{}.snapshot", hex("workspace-1")));
    fs::remove_file(&blocker).unwrap();
    fs::create_dir(&blocker).unwrap();
    let request = || DesktopDocumentAuthoringRequestDto::Rename {
        workspace_id: "workspace-1".into(), document_id: "doc-1".into(),
        current_version_id: "v1".into(), title: "Renamed".into(), path: "notes/source.md".into(),
    };
    let failed = runtime.execute(request());
    assert!(!failed.ok, "rename must verify authoritative handoff, not only metadata readback");
    assert_eq!(failed.error_code.as_deref(), Some("DOCUMENT_AUTHORING_RECOVERY_REQUIRED"));
    assert!(failed.retryable);
    fs::remove_dir(&blocker).unwrap();
    drop(runtime);
    let restarted = build_runtime(&temp);
    assert!(restarted.execute(request()).ok);
    let current = restarted.execute(get_request()).data.unwrap();
    assert_eq!(current.current_version_id, "v1");
    assert_eq!(current.title.as_deref(), Some("Renamed"));
    assert!(restarted.execute(request()).ok);
    let work = DurableProjectionWorkRepository::new(temp.path.clone()).list_resumable(20).unwrap();
    assert_eq!(work.len(), 6);
    assert_eq!(work.iter().filter(|item| item.identity().change_kind()
        == cabinet_domain::projection_work::ProjectionChangeKind::Renamed).count(), 3);
}

#[test]
fn legacy_canonical_projection_failure_replays_same_version_without_duplicate_history() {
    for created in [true, false] {
        let temp = TempRoot::new(if created { "create-projection-retry" } else { "update-projection-retry" });
        let runtime = build_runtime(&temp);
        if !created { assert!(runtime.execute(create_request()).ok); }
        let blocker = current_projection_identity_path(&temp);
        fs::create_dir_all(blocker.parent().unwrap()).unwrap();
        let previous = if blocker.is_file() { Some(fs::read(&blocker).unwrap()) } else { None };
        if blocker.is_file() { fs::remove_file(&blocker).unwrap(); }
        fs::create_dir(&blocker).unwrap();
        let request = || if created { create_request() } else { update_request("v1", "v2") };
        let failed = runtime.execute(request());
        assert!(!failed.ok);
        assert_eq!(failed.error_code.as_deref(), Some("DOCUMENT_AUTHORING_RECOVERY_REQUIRED"));
        assert!(failed.retryable);
        drop(runtime);
        fs::remove_dir(&blocker).unwrap();
        if let Some(previous) = previous { fs::write(&blocker, previous).unwrap(); }
        let restarted = build_runtime(&temp);
        assert!(restarted.execute(request()).ok);
        assert!(restarted.execute(request()).ok);
        let current = restarted.execute(get_request()).data.unwrap();
        assert_eq!(current.current_version_id, if created { "v1" } else { "v2" });
        assert_eq!(current.body.as_deref(), Some(if created { "# Source\nbody one" } else { "body two" }));
        let history = restarted.execute(DesktopDocumentAuthoringRequestDto::GetHistory {
            workspace_id: "workspace-1".into(), document_id: "doc-1".into(), limit: 10,
        }).data.unwrap();
        assert_eq!(history.entries.len(), if created { 1 } else { 2 });
    }
}

#[test]
fn legacy_canonical_create_rejects_reuse_of_deleted_identity_before_pointer_or_history_write() {
    use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_POINTER_ROOT;
    use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
    use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
    let temp = TempRoot::new("deleted-identity-reuse");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);
    assert!(DesktopDocumentMutationRuntime::new(temp.path.clone(), 1024).unwrap()
        .execute(DesktopDocumentMutationRequestDto::Delete {
            workspace_id: "workspace-1".into(), document_id: "doc-1".into(),
            expected_current_version_id: "v1".into(),
        }).ok);
    let mut request = create_request();
    if let DesktopDocumentAuthoringRequestDto::Create { version_id, snapshot_ref, .. } = &mut request {
        *version_id = "v2".into(); *snapshot_ref = "snapshot-v2".into();
    }
    let failed = runtime.execute(request);
    assert!(!failed.ok);
    assert_eq!(failed.error_code.as_deref(), Some("DOCUMENT_AUTHORING_VERSION_CONFLICT"));
    assert_eq!(LocalCurrentDocumentVersionPointer::new(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .load_current_version(&WorkspaceId::new("workspace-1").unwrap(), &DocumentId::new("doc-1").unwrap()).unwrap(), None);
    let history = runtime.execute(DesktopDocumentAuthoringRequestDto::GetHistory {
        workspace_id: "workspace-1".into(), document_id: "doc-1".into(), limit: 10,
    }).data.unwrap();
    assert_eq!(history.entries.len(), 1);
    assert!(!runtime.execute(get_request()).ok);
    assert!(!authoring_entry_path(&temp, "doc-1", "v2").exists());
}

#[test]
fn legacy_canonical_create_is_visible_to_current_query_after_restart() {
    let temp = TempRoot::new("legacy-canonical-create");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);
    drop(runtime);
    let query = DesktopDocumentQueryRuntime::new(temp.path.clone(), 1024).unwrap();
    let current = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: "workspace-1".into(), document_id: "doc-1".into(),
    });
    assert!(current.ok, "legacy creation must publish authoritative current, not only its private pointer");
    assert_eq!(current.data.unwrap().body.as_deref(), Some("# Source\nbody one"));
}

#[test]
fn legacy_canonical_update_after_migration_keeps_query_and_current_body_equal() {
    use cabinet_adapters::local_document_store_migration::LocalDocumentStoreMigration;
    let temp = TempRoot::new("legacy-canonical-update");
    seed_legacy_document(&temp);
    let runtime = build_runtime(&temp);
    LocalDocumentStoreMigration::new(temp.path.clone(), DocumentBodyPolicy::new(1024).unwrap())
        .execute().unwrap();
    assert!(runtime.execute(update_request("v1", "v2")).ok);
    drop(runtime);
    let query = DesktopDocumentQueryRuntime::new(temp.path.clone(), 1024).unwrap();
    let current = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: "workspace-1".into(), document_id: "doc-1".into(),
    });
    assert!(current.ok, "canonical current query must agree with the persisted authoring body");
    assert_eq!(current.data.unwrap().body.as_deref(), Some("body two"));
}

#[test]
fn legacy_canonical_stale_update_preserves_newer_current_without_history_write() {
    use cabinet_adapters::local_document_store_migration::LocalDocumentStoreMigration;
    use cabinet_adapters::local_document_repository::LocalDocumentRepository;
    use cabinet_ports::document_repository::DocumentRepository;
    let temp = TempRoot::new("legacy-canonical-stale");
    seed_legacy_document(&temp);
    let runtime = build_runtime(&temp);
    LocalDocumentStoreMigration::new(temp.path.clone(), DocumentBodyPolicy::new(1024).unwrap())
        .execute().unwrap();
    let modern = DesktopDocumentMutationRuntime::new(temp.path.clone(), 1024).unwrap();
    let saved = modern.execute(DesktopDocumentMutationRequestDto::Update {
        operation_id: "newer-canonical-save".into(), workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(), expected_current_version_id: "v1".into(),
        body: "# Newer\ncanonical body".into(), author: "local-user".into(), summary: "Save".into(),
    });
    assert!(saved.ok);
    let events_before = runtime.product_event_count();
    let stale = runtime.execute(update_request("v1", "v2"));
    assert!(!stale.ok, "legacy pointer must not authorize rollback of a newer canonical document");
    assert_eq!(stale.error_code.as_deref(), Some("DOCUMENT_AUTHORING_VERSION_CONFLICT"));
    assert_eq!(runtime.product_event_count(), events_before);
    assert!(!authoring_entry_path(&temp, "doc-1", "v2").exists());
    let current = LocalDocumentRepository::new(temp.path.join("authoring-current"))
        .get_current_by_id(&WorkspaceId::new("workspace-1").unwrap(), &DocumentId::new("doc-1").unwrap())
        .unwrap().unwrap();
    assert_eq!(current.body().as_str(), "# Newer\ncanonical body");
}

#[test]
fn legacy_canonical_current_read_uses_newer_committed_version_after_restart() {
    use cabinet_adapters::local_document_store_migration::LocalDocumentStoreMigration;
    let temp = TempRoot::new("legacy-canonical-current-read");
    seed_legacy_document(&temp);
    let runtime = build_runtime(&temp);
    LocalDocumentStoreMigration::new(temp.path.clone(), DocumentBodyPolicy::new(1024).unwrap())
        .execute().unwrap();
    let saved = DesktopDocumentMutationRuntime::new(temp.path.clone(), 1024).unwrap()
        .execute(DesktopDocumentMutationRequestDto::Update {
            operation_id: "canonical-current-read-save".into(),
            workspace_id: "workspace-1".into(), document_id: "doc-1".into(),
            expected_current_version_id: "v1".into(),
            body: "# Newer\ncanonical body".into(), author: "local-user".into(),
            summary: "Save".into(),
        });
    assert!(saved.ok);
    let expected = saved.data.unwrap().current_version_id;
    drop(runtime);
    let current = build_runtime(&temp).execute(get_request());
    assert!(current.ok);
    let data = current.data.unwrap();
    assert_eq!(data.current_version_id, expected,
        "current body must not be paired with the obsolete private version");
    assert_eq!(data.body.as_deref(), Some("# Newer\ncanonical body"));
}

#[test]
fn legacy_canonical_current_read_never_falls_back_on_incomplete_publication() {
    use cabinet_adapters::local_create_document_revision_runtime::{
        LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
    };
    use cabinet_adapters::local_document_repository::LocalDocumentRepository;
    use cabinet_adapters::local_document_store_migration::LocalDocumentStoreMigration;
    use cabinet_ports::document_repository::DocumentRepository;
    for scenario in ["different-body", "missing-snapshot", "corrupt-pointer", "missing-pointer", "missing-current"] {
        let temp = TempRoot::new(scenario);
        seed_legacy_document(&temp);
        let runtime = build_runtime(&temp);
        LocalDocumentStoreMigration::new(temp.path.clone(), DocumentBodyPolicy::new(1024).unwrap())
            .execute().unwrap();
        let body = temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT).join("workspace-1")
            .join("documents/doc-1/snapshots/v1/body.md");
        match scenario {
            "different-body" => fs::write(body, "not the current body").unwrap(),
            "missing-snapshot" => fs::remove_file(body).unwrap(),
            "corrupt-pointer" => fs::write(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT)
                .join(hex("workspace-1")).join(hex("doc-1")).join("current.pointer"),
                "not a pointer").unwrap(),
            "missing-pointer" => fs::remove_file(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT)
                .join(hex("workspace-1")).join(hex("doc-1")).join("current.pointer")).unwrap(),
            "missing-current" => LocalDocumentRepository::new(temp.path.join("authoring-current"))
                .delete_current(&WorkspaceId::new("workspace-1").unwrap(),
                    &DocumentId::new("doc-1").unwrap()).unwrap(),
            _ => unreachable!(),
        }
        let events_before = runtime.product_event_count();
        let current = runtime.execute(get_request());
        assert!(!current.ok, "{scenario} must not fall back to private legacy state");
        assert!(current.data.is_none());
        assert_eq!(current.error_code.as_deref(), Some(if scenario == "missing-current" {
            "DOCUMENT_AUTHORING_NOT_FOUND"
        } else { "DOCUMENT_AUTHORING_RECOVERY_REQUIRED" }));
        assert_eq!(runtime.product_event_count(), events_before);
    }
}

#[test]
fn legacy_canonical_missing_required_original_is_no_write() {
    use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
    use cabinet_domain::asset::AssetAssociation;
    use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
    let temp = TempRoot::new("legacy-canonical-missing-original");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);
    DurableAssetAssociationCatalog::new(temp.path.clone()).link(
        &WorkspaceId::new("workspace-1").unwrap(),
        AssetAssociation::new(AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
            DocumentId::new("doc-1").unwrap(), "Missing original").unwrap(),
    ).unwrap();
    let events_before = runtime.product_event_count();
    let before = fs::read(authoring_entry_path(&temp, "doc-1", "v1")).unwrap();
    let response = runtime.execute(update_request("v1", "v2"));
    assert!(!response.ok, "known attachment preparation must reject missing bytes before legacy effects");
    assert_eq!(response.error_code.as_deref(), Some("DOCUMENT_AUTHORING_RECOVERY_REQUIRED"));
    assert_eq!(runtime.product_event_count(), events_before);
    assert_eq!(fs::read(authoring_entry_path(&temp, "doc-1", "v1")).unwrap(), before);
    assert!(!authoring_entry_path(&temp, "doc-1", "v2").exists());
    let current = runtime.execute(get_request()).data.unwrap();
    assert_eq!(current.current_version_id, "v1");
    assert_eq!(current.body.as_deref(), Some("# Source\nbody one"));
}

#[test]
fn native_restore_refuses_common_claim_then_retries_without_duplicate_history() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = TempRoot::new("restore-root-claim");
    // Use the actual UI mutation/query stores, not the legacy authoring seed stores.
    let mutation = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).unwrap();
    let target = mutation
        .execute(DesktopDocumentMutationRequestDto::Create {
            operation_id: "create-root-claim".into(),
            workspace_id: "workspace-1".into(),
            document_id: "doc-1".into(),
            body: "old body".into(),
            author: "local-user".into(),
            summary: "Create".into(),
        })
        .data
        .unwrap()
        .current_version_id;
    let current = mutation
        .execute(DesktopDocumentMutationRequestDto::Update {
            operation_id: "update-root-claim".into(),
            workspace_id: "workspace-1".into(),
            document_id: "doc-1".into(),
            expected_current_version_id: target.clone(),
            body: "new body".into(),
            author: "local-user".into(),
            summary: "Update".into(),
        })
        .data
        .unwrap()
        .current_version_id;
    let runtime = build_runtime(&temp);
    let request = || DesktopDocumentAuthoringRequestDto::Restore {
        operation_id: "native-restore-claim".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        target_version_id: target.clone(),
        expected_current_version_id: current.clone(),
        author: "local-user".to_string(),
        summary: "Restore".to_string(),
    };
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let lease = claims
        .acquire(&WorkspaceId::new("workspace-1").unwrap())
        .unwrap();
    let blocked = runtime.execute(request());
    assert!(!blocked.ok);
    assert_eq!(
        blocked.error_code.as_deref(),
        Some("DOCUMENT_RESTORE_RECOVERY_REQUIRED")
    );
    let query = DesktopDocumentQueryRuntime::new(temp.path.clone(), 4096).unwrap();
    assert_eq!(
        query
            .execute(DesktopDocumentQueryRequestDto::Current {
                workspace_id: "workspace-1".into(),
                document_id: "doc-1".into(),
            })
            .data
            .unwrap()
            .current_version_token
            .as_deref(),
        Some(current.as_str())
    );
    assert!(
        LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT))
            .load_operation(&DocumentOperationId::new("native-restore-claim").unwrap())
            .unwrap()
            .is_none()
    );
    drop(lease);
    let retried = runtime.execute(request());
    assert!(retried.ok, "retry error={:?}", retried.error_code);
    assert!(runtime.execute(request()).ok);
    let history = query.execute(DesktopDocumentQueryRequestDto::History {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        limit: 20,
        cursor: None,
    });
    assert_eq!(history.data.unwrap().entries.len(), 3);
}

#[test]
fn durable_authoring_runtime_creates_reopens_updates_and_survives_restart() {
    let temp = TempRoot::new("restart");
    let runtime = build_runtime(&temp);

    let created = runtime.execute(create_request());
    let current = runtime.execute(get_request());
    let updated = runtime.execute(update_request("v1", "v2"));
    assert!(created.ok);
    assert_eq!(created.data.expect("created").current_version_id, "v1");
    let current_data = current.data.expect("current");
    assert_eq!(current_data.body.as_deref(), Some("# Source\nbody one"));
    assert_eq!(current_data.title.as_deref(), Some("Source"));
    let updated_data = updated.data.expect("updated");
    assert_eq!(updated_data.current_version_id, "v2");
    let updated_current = runtime
        .execute(get_request())
        .data
        .expect("updated current");
    assert_eq!(updated_current.current_version_id, "v2");
    assert_eq!(updated_current.body.as_deref(), Some("body two"));
    assert_eq!(updated_current.title.as_deref(), Some("body two"));
    assert_eq!(runtime.product_event_count(), 2);
    drop(runtime);

    let restarted = build_runtime(&temp);
    let reopened = restarted.execute(get_request());
    let data = reopened.data.expect("reopened");
    assert_eq!(data.kind, "current");
    assert_eq!(data.current_version_id, "v2");
    assert_eq!(data.body.as_deref(), Some("body two"));
    assert_eq!(data.title.as_deref(), Some("body two"));
}

#[test]
fn legacy_create_root_contention_is_no_write_and_same_request_retries() {
    assert_legacy_root_contention("create");
}

#[test]
fn legacy_update_root_contention_preserves_body_history_and_pointer() {
    assert_legacy_root_contention("update");
}

#[test]
fn legacy_rename_root_contention_preserves_metadata_and_version() {
    assert_legacy_root_contention("rename");
}

fn assert_legacy_root_contention(kind: &str) {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = TempRoot::new(&format!("legacy-root-{kind}"));
    // Build before contention: constructor migration is a separate follow-up boundary.
    let runtime = build_runtime(&temp);
    if kind != "create" { assert!(runtime.execute(create_request()).ok); }
    let before_entry = fs::read(authoring_entry_path(&temp, "doc-1", "v1")).ok();
    let before_events = runtime.product_event_count();
    let command = match kind {
        "create" => create_request(),
        "update" => update_request("v1", "v2"),
        "rename" => DesktopDocumentAuthoringRequestDto::Rename {
            workspace_id: "workspace-1".into(), document_id: "doc-1".into(),
            current_version_id: "v1".into(), title: "Changed title".into(), path: "notes/renamed.md".into(),
        },
        _ => unreachable!(),
    };
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let lease = claims.acquire(&WorkspaceId::new("workspace-1").unwrap()).unwrap();
    let response = runtime.execute(command.clone());
    assert!(!response.ok, "legacy {kind} must respect common Root authority");
    assert_eq!(response.error_code.as_deref(), Some("DOCUMENT_AUTHORING_RECOVERY_REQUIRED"));
    assert!(response.retryable);
    assert_eq!(runtime.product_event_count(), before_events);
    assert_eq!(fs::read(authoring_entry_path(&temp, "doc-1", "v1")).ok(), before_entry);
    assert!(!authoring_entry_path(&temp, "doc-1", "v2").exists());
    let current = runtime.execute(get_request());
    if kind == "create" {
        assert!(!current.ok);
    } else {
        let current = current.data.unwrap();
        assert_eq!(current.current_version_id, "v1");
        assert_eq!(current.body.as_deref(), Some("# Source\nbody one"));
        assert_eq!(current.title.as_deref(), Some("Source"));
    }
    drop(lease);
    assert!(runtime.execute(command).ok);
    let restarted = build_runtime(&temp);
    let current = restarted.execute(get_request()).data.unwrap();
    assert_eq!(current.current_version_id, if kind == "update" { "v2" } else { "v1" });
    assert_eq!(current.title.as_deref(), Some(match kind {
        "update" => "body two", "rename" => "Changed title", _ => "Source",
    }));
}

#[test]
fn legacy_create_authorizes_reserved_physical_old_scope() {
    assert_legacy_reserved_old_scope("create");
}

#[test]
fn legacy_update_authorizes_reserved_physical_old_scope() {
    assert_legacy_reserved_old_scope("update");
}

#[test]
fn legacy_rename_authorizes_reserved_physical_old_scope() {
    assert_legacy_reserved_old_scope("rename");
}

fn assert_legacy_reserved_old_scope(kind: &str) {
    use sha2::{Digest, Sha256};
    use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_domain::asset::AssetAssociation;
    use cabinet_domain::asset_original_deletion_operation::{AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState};
    use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    for reserved in ['a', 'b'] {
        let temp = TempRoot::new(&format!("legacy-scope-{kind}-{reserved}"));
        let runtime = build_runtime(&temp);
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let document = DocumentId::new("doc-1").unwrap();
        let bytes = b"synthetic legacy scope original";
        let asset = AssetId::from_sha256_hex(&format!("{:x}", Sha256::digest(bytes))).unwrap();
        let workspace_segment = workspace.as_str().as_bytes().iter()
            .map(|byte| format!("{byte:02x}")).collect::<String>();
        let object_directory = temp.path.join("assets/objects").join(workspace_segment)
            .join(&asset.as_str()[..2]);
        fs::create_dir_all(&object_directory).unwrap();
        fs::write(object_directory.join(format!("{}.bin", asset.as_str())), bytes).unwrap();
        let mut catalog = DurableAssetAssociationCatalog::new(temp.path.clone());
        catalog.link(&workspace, AssetAssociation::new(asset.clone(), document, "Old reference").unwrap()).unwrap();
        if kind != "create" { assert!(runtime.execute(create_request()).ok); }
        DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone()).reserve(
            AssetOriginalDeletionOperation::restore(AssetOriginalDeletionOperationId::new("legacy-reservation").unwrap(),
                workspace.clone(), if reserved == 'a' { asset.clone() } else { AssetId::from_sha256_hex(&"b".repeat(64)).unwrap() }, 1,
                AssetOriginalDeletionState::Reserving, None).unwrap()).unwrap();
        let before_entry = fs::read(authoring_entry_path(&temp, "doc-1", "v1")).ok();
        let before_events = runtime.product_event_count();
        let command = match kind {
            "create" => create_request(),
            "update" => update_request("v1", "v2"),
            "rename" => DesktopDocumentAuthoringRequestDto::Rename {
                workspace_id: "workspace-1".into(), document_id: "doc-1".into(),
                current_version_id: "v1".into(), title: "Changed title".into(), path: "notes/renamed.md".into(),
            },
            _ => unreachable!(),
        };
        let response = runtime.execute(command);
        if reserved == 'a' {
            assert!(!response.ok, "legacy {kind} must authorize complete physical old refs");
            assert_eq!(response.error_code.as_deref(), Some("DOCUMENT_AUTHORING_RECOVERY_REQUIRED"));
            assert_eq!(runtime.product_event_count(), before_events);
            assert_eq!(fs::read(authoring_entry_path(&temp, "doc-1", "v1")).ok(), before_entry);
            assert!(!authoring_entry_path(&temp, "doc-1", "v2").exists());
            let current = runtime.execute(get_request());
            if kind == "create" { assert!(!current.ok); } else {
                let current = current.data.unwrap();
                assert_eq!(current.current_version_id, "v1");
                assert_eq!(current.body.as_deref(), Some("# Source\nbody one"));
                assert_eq!(current.title.as_deref(), Some("Source"));
            }
        } else {
            assert!(response.ok, "independent reservation must not block legacy {kind}");
        }
        assert_eq!(catalog.reference_count(&workspace, &asset).unwrap(), 1);
    }
}

#[test]
fn legacy_commands_reject_corrupt_and_over_capacity_complete_physical_scope() {
    use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
    use cabinet_domain::asset::AssetAssociation;
    use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;

    for case in ["corrupt", "limit"] {
        let temp = TempRoot::new(&format!("legacy-bounded-{case}"));
        let runtime = build_runtime(&temp);
        assert!(runtime.execute(create_request()).ok);
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let document = DocumentId::new("doc-1").unwrap();
        if case == "corrupt" {
            fs::create_dir_all(temp.path.join("assets")).unwrap();
            fs::write(temp.path.join("assets/associations"), "blocked").unwrap();
        } else {
            let mut catalog = DurableAssetAssociationCatalog::new(temp.path.clone());
            for index in 0..501 {
                catalog.link(&workspace, AssetAssociation::new(
                    AssetId::from_sha256_hex(&format!("{index:064x}")).unwrap(), document.clone(), "Old").unwrap()).unwrap();
            }
        }
        let before = fs::read(authoring_entry_path(&temp, "doc-1", "v1")).unwrap();
        let before_events = runtime.product_event_count();
        let response = runtime.execute(update_request("v1", "v2"));
        assert!(!response.ok);
        assert_eq!(response.error_code.as_deref(), Some("DOCUMENT_AUTHORING_RECOVERY_REQUIRED"));
        assert_eq!(runtime.product_event_count(), before_events);
        assert_eq!(fs::read(authoring_entry_path(&temp, "doc-1", "v1")).unwrap(), before);
        assert!(!authoring_entry_path(&temp, "doc-1", "v2").exists());
        let current = runtime.execute(get_request()).data.unwrap();
        assert_eq!(current.current_version_id, "v1");
        assert_eq!(current.body.as_deref(), Some("# Source\nbody one"));
    }
}

#[test]
fn separate_desktop_mutation_runtimes_wait_for_the_same_document_guard() {
    let workspace_id = WorkspaceId::new("workspace-1").expect("workspace");
    let document_id = DocumentId::new("doc-1").expect("document");

    let authoring_temp = TempRoot::new("authoring-lock");
    let authoring = Arc::new(build_runtime(&authoring_temp));
    assert!(authoring.execute(create_request()).ok);
    let held_authoring_guard = LocalDocumentMutationLock::new(authoring_temp.path.clone())
        .acquire(&workspace_id, &document_id)
        .expect("hold authoring document guard");
    let authoring_for_thread = authoring.clone();
    let (authoring_started_tx, authoring_started_rx) = mpsc::channel();
    let (authoring_result_tx, authoring_result_rx) = mpsc::channel();
    let authoring_thread = thread::spawn(move || {
        authoring_started_tx.send(()).unwrap();
        authoring_result_tx
            .send(authoring_for_thread.execute(update_request("v1", "v2")))
            .unwrap();
    });
    authoring_started_rx
        .recv_timeout(Duration::from_secs(3))
        .expect("authoring update starts");
    assert!(matches!(
        authoring_result_rx.recv_timeout(Duration::from_millis(100)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    drop(held_authoring_guard);
    assert!(
        authoring_result_rx
            .recv_timeout(Duration::from_secs(3))
            .expect("authoring update resumes after guard release")
            .ok
    );
    authoring_thread.join().unwrap();

    let mutation_temp = TempRoot::new("mutation-lock");
    let mutation = Arc::new(
        DesktopDocumentMutationRuntime::new(mutation_temp.path.clone(), 4096)
            .expect("mutation runtime"),
    );
    let created = mutation.execute(DesktopDocumentMutationRequestDto::Create {
        operation_id: "create-mutation-lock".to_string(),
        workspace_id: workspace_id.as_str().to_string(),
        document_id: document_id.as_str().to_string(),
        body: "# First\nbody".to_string(),
        author: "local-user".to_string(),
        summary: "Create".to_string(),
    });
    let current_version = created.data.expect("created document").current_version_id;
    let independent_mutation = Arc::new(
        DesktopDocumentMutationRuntime::new(mutation_temp.path.clone(), 4096)
            .expect("independent mutation runtime"),
    );
    let held_mutation_guard = LocalDocumentMutationLock::new(mutation_temp.path.clone())
        .acquire(&workspace_id, &document_id)
        .expect("hold mutation document guard");
    let mutation_for_thread = independent_mutation.clone();
    let (mutation_started_tx, mutation_started_rx) = mpsc::channel();
    let (mutation_result_tx, mutation_result_rx) = mpsc::channel();
    let mutation_thread = thread::spawn(move || {
        mutation_started_tx.send(()).unwrap();
        mutation_result_tx
            .send(
                mutation_for_thread.execute(DesktopDocumentMutationRequestDto::Update {
                    operation_id: "update-mutation-lock".to_string(),
                    workspace_id: "workspace-1".to_string(),
                    document_id: "doc-1".to_string(),
                    expected_current_version_id: current_version,
                    body: "# Second\nbody".to_string(),
                    author: "local-user".to_string(),
                    summary: "Update".to_string(),
                }),
            )
            .unwrap();
    });
    mutation_started_rx
        .recv_timeout(Duration::from_secs(3))
        .expect("mutation update starts");
    assert!(matches!(
        mutation_result_rx.recv_timeout(Duration::from_millis(100)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    drop(held_mutation_guard);
    let updated = mutation_result_rx
        .recv_timeout(Duration::from_secs(3))
        .expect("mutation update resumes after guard release");
    assert!(updated.ok);
    let updated_version = updated.data.expect("updated version").current_version_id;
    mutation_thread.join().unwrap();

    let query = DesktopDocumentQueryRuntime::new(mutation_temp.path.clone(), 4096)
        .expect("query shared mutation state");
    let current = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: workspace_id.as_str().to_string(),
        document_id: document_id.as_str().to_string(),
    });
    let current = current.data.expect("updated current document");
    assert_eq!(
        current.current_version_token.as_deref(),
        Some(updated_version.as_str())
    );
    assert_eq!(current.body.as_deref(), Some("# Second\nbody"));
    let history = query.execute(DesktopDocumentQueryRequestDto::History {
        workspace_id: workspace_id.as_str().to_string(),
        document_id: document_id.as_str().to_string(),
        cursor: None,
        limit: 20,
    });
    assert_eq!(history.data.expect("shared history").entries.len(), 2);
}

#[test]
fn durable_authoring_runtime_renames_metadata_and_preserves_identity_body_and_version() {
    let temp = TempRoot::new("rename");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);
    let renamed = runtime.execute(DesktopDocumentAuthoringRequestDto::Rename {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        current_version_id: "v1".to_string(),
        title: "새 제목".to_string(),
        path: "notes/source.md".to_string(),
    });
    assert!(renamed.ok);
    let current = runtime.execute(get_request()).data.expect("current");
    assert_eq!(current.document_id, "doc-1");
    assert_eq!(current.current_version_id, "v1");
    assert_eq!(current.title.as_deref(), Some("새 제목"));
    assert_eq!(current.body.as_deref(), Some("# Source\nbody one"));
}

#[test]
fn durable_authoring_runtime_rejects_stale_or_empty_rename_without_mutation() {
    let temp = TempRoot::new("rename-guard");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);

    let stale = runtime.execute(DesktopDocumentAuthoringRequestDto::Rename {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        current_version_id: "stale".to_string(),
        title: "잘못된 제목".to_string(),
        path: "notes/source.md".to_string(),
    });
    let empty = runtime.execute(DesktopDocumentAuthoringRequestDto::Rename {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        current_version_id: "v1".to_string(),
        title: "   ".to_string(),
        path: "notes/source.md".to_string(),
    });

    assert!(!stale.ok);
    assert_eq!(
        stale.error_code.as_deref(),
        Some("DOCUMENT_AUTHORING_VERSION_CONFLICT")
    );
    assert!(!empty.ok);
    assert_eq!(
        empty.error_code.as_deref(),
        Some("DOCUMENT_AUTHORING_INVALID_INPUT")
    );
    let current = runtime.execute(get_request()).data.expect("current");
    assert_eq!(current.title.as_deref(), Some("Source"));
    assert_eq!(current.current_version_id, "v1");
}

#[test]
fn durable_authoring_runtime_returns_persisted_history_creation_time() {
    let temp = TempRoot::new("history-created-at");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);

    let history = runtime.execute(DesktopDocumentAuthoringRequestDto::GetHistory {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        limit: 10,
    });
    let data = history.data.expect("history");
    let created_at = &data.entries[0].created_at;
    let revision_number = data.entries[0].revision_number;

    assert_ne!(created_at, "local-version");
    assert!(created_at.parse::<u64>().expect("epoch milliseconds") > 0);
    assert_eq!(revision_number, 1);
}

#[test]
fn desktop_runtime_startup_migrates_legacy_revision_numbers_idempotently() {
    let temp = TempRoot::new("startup-revision-migration");
    seed_legacy_document(&temp);
    remove_revision_number(&authoring_entry_path(&temp, "doc-1", "v1"));

    let restarted = build_runtime(&temp);
    let history = restarted.execute(DesktopDocumentAuthoringRequestDto::GetHistory {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        limit: 10,
    });
    assert_eq!(history.data.expect("history").entries[0].revision_number, 1);
    drop(restarted);
    let after_first = fs::read(authoring_entry_path(&temp, "doc-1", "v1")).expect("entry");

    drop(build_runtime(&temp));
    let after_second = fs::read(authoring_entry_path(&temp, "doc-1", "v1")).expect("entry");

    assert_eq!(after_first, after_second);
}

#[test]
fn startup_revision_authority_root_contention_defers_both_constructor_migrations() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    for projection in [false, true] {
        let temp = TempRoot::new("constructor-root-contention");
        seed_legacy_document(&temp);
        // This fixture tests deferred revision migration on an initialized app,
        // not permission to initialize a missing SQLite store while Root is busy.
        if projection { drop(cabinet_platform::fts5_search_index::Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap()); }
        let entry = authoring_entry_path(&temp, "doc-1", "v1");
        remove_revision_number(&entry);
        let before = fs::read(&entry).unwrap();
        let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
        let held = claims.acquire(&WorkspaceId::new("workspace-1").unwrap()).unwrap();
        let result = start_revision_constructor(&temp, projection);
        assert!(fs::read(&entry).unwrap() == before, "constructor must defer revision writes under Root contention");
        assert!(result.is_ok(), "busy migration must preserve runtime startup availability");
        drop(held);
        start_revision_constructor(&temp, projection).unwrap();
        assert!(fs::read_to_string(entry).unwrap().contains("revision_number=1"));
    }
}

#[test]
fn startup_revision_authority_pending_deletion_defers_then_resumes_both_constructors() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository as Journal;
    use cabinet_domain::asset_original_deletion_operation::{AssetOriginalDeletionOperation as Operation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState, AssetOriginalDeletionEvent as Event};
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    for projection in [false, true] {
        let temp = TempRoot::new("constructor-reserved");
        seed_legacy_document(&temp);
        if projection { drop(cabinet_platform::fts5_search_index::Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap()); }
        let entry = authoring_entry_path(&temp, "doc-1", "v1");
        remove_revision_number(&entry);
        let before = fs::read(&entry).unwrap();
        let mut operation = Operation::restore(AssetOriginalDeletionOperationId::new("constructor-reservation").unwrap(),
            WorkspaceId::new("workspace-1").unwrap(), AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
            1, AssetOriginalDeletionState::Reserving, None).unwrap();
        let mut journal = Journal::new(temp.path.clone());
        journal.reserve(operation.clone()).unwrap();
        let result = start_revision_constructor(&temp, projection);
        assert!(fs::read(&entry).unwrap() == before, "reserved constructor must not migrate revision metadata");
        assert!(result.is_ok(), "reserved migration is deferred, not startup failure");
        for event in [Event::ReservationPersisted, Event::ObjectDeleted, Event::MetadataRemoved,
            Event::SearchTombstoneEnqueued, Event::ReadbackMatched, Event::ReservationCleared] {
            let expected = operation.state();
            operation.apply(event).unwrap();
            journal.replace(operation.workspace_id(), operation.operation_id(), operation.clone(), expected).unwrap();
        }
        start_revision_constructor(&temp, projection).unwrap();
        assert!(fs::read_to_string(entry).unwrap().contains("revision_number=1"));
    }
}

#[test]
fn startup_revision_authority_corrupt_reservations_prevent_constructor_writes() {
    for projection in [false, true] {
        let temp = TempRoot::new("constructor-corrupt-reservations");
        seed_legacy_document(&temp);
        let entry = authoring_entry_path(&temp, "doc-1", "v1");
        remove_revision_number(&entry);
        let before = fs::read(&entry).unwrap();
        fs::create_dir_all(temp.path.join("operations")).unwrap();
        let blocker = temp.path.join("operations/asset-original-deletion");
        fs::write(&blocker, "corrupt reservation namespace").unwrap();
        let result = start_revision_constructor(&temp, projection);
        assert!(fs::read(&entry).unwrap() == before, "corrupt reservation evidence must precede constructor writes");
        assert!(result.is_err());
        fs::remove_file(blocker).unwrap();
        start_revision_constructor(&temp, projection).unwrap();
        assert!(fs::read_to_string(entry).unwrap().contains("revision_number=1"));
    }
}

fn start_revision_constructor(temp: &TempRoot, projection: bool) -> Result<(), &'static str> {
    if projection {
        DesktopProjectionRuntime::new(temp.path.clone(), 1024, 20, 3).map(drop)
    } else {
        let runtime = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 1024)?;
        let current = runtime.execute(get_request()).data.expect("current remains readable during deferred migration");
        assert_eq!(current.body.as_deref(), Some("# Source\nbody one"));
        assert_eq!(current.current_version_id, "v1");
        Ok(())
    }
}

#[test]
fn startup_revision_authority_projection_canonical_root_is_guarded_and_resumes() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = TempRoot::new("canonical-constructor-authority");
    assert!(build_runtime(&temp).execute(create_request()).ok);
    drop(cabinet_platform::fts5_search_index::Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap());
    let entry = authoring_entry_path(&temp, "doc-1", "v1");
    remove_revision_number(&entry);
    let before = fs::read(&entry).unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let held = claims.acquire(&WorkspaceId::new("workspace-1").unwrap()).unwrap();
    drop(DesktopProjectionRuntime::new(temp.path.clone(), 1024, 20, 3).unwrap());
    assert!(fs::read(&entry).unwrap() == before, "canonical revision migration must use the same gate as legacy");
    drop(held);
    drop(DesktopProjectionRuntime::new(temp.path.clone(), 1024, 20, 3).unwrap());
    assert!(fs::read_to_string(entry).unwrap().contains("revision_number=1"));
}

#[test]
fn desktop_runtimes_reject_corrupt_revision_number_at_startup() {
    let temp = TempRoot::new("startup-revision-corruption");
    seed_legacy_document(&temp);
    replace_revision_number(&authoring_entry_path(&temp, "doc-1", "v1"), 2);

    assert_eq!(
        DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 1024)
            .err()
            .expect("authoring startup must fail"),
        "DOCUMENT_AUTHORING_REVISION_MIGRATION_FAILED"
    );
    assert_eq!(
        DesktopProjectionRuntime::new(temp.path.clone(), 1024, 20, 3)
            .err()
            .expect("projection startup must fail"),
        "PROJECTION_REVISION_MIGRATION_FAILED"
    );
}

#[test]
fn desktop_projection_rejects_a_missing_historical_body_without_rewriting_history() {
    let temp = TempRoot::new("startup-missing-historical-body");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);
    assert!(runtime.execute(update_request("v1", "v2")).ok);
    drop(runtime);
    let entry = authoring_entry_path(&temp, "doc-1", "v1");
    let body = entry.with_file_name("body.md");
    let history = entry.parent().unwrap().parent().unwrap().parent().unwrap().join("history.txt");
    remove_revision_number(&entry);
    let entry_before = fs::read(&entry).unwrap();
    let history_before = fs::read(&history).unwrap();
    fs::remove_file(&body).unwrap();

    assert_eq!(
        DesktopProjectionRuntime::open_or_recover(temp.path.clone(), 1024, 20, 3).err(),
        Some("PROJECTION_REVISION_MIGRATION_FAILED")
    );
    assert_eq!(fs::read(history).unwrap(), history_before);
    assert_eq!(fs::read(entry).unwrap(), entry_before);
    assert!(!body.exists());
}

#[test]
fn durable_authoring_runtime_returns_camel_case_safe_conflict_response() {
    let temp = TempRoot::new("conflict");
    let runtime = build_runtime(&temp);
    runtime.execute(create_request());

    let response = runtime.execute(update_request("stale", "v2"));
    let json = serde_json::to_string(&response).expect("json");
    let debug = format!("{response:?}");

    assert!(!response.ok);
    assert_eq!(
        response.error_code.as_deref(),
        Some("DOCUMENT_AUTHORING_VERSION_CONFLICT")
    );
    assert!(!response.retryable);
    assert!(!response.repair_required);
    assert!(json.contains("\"errorCode\""));
    assert!(json.contains("\"repairRequired\""));
    assert!(!json.contains("error_code"));
    assert!(!debug.contains("body two"));
    assert!(!debug.contains("notes/source.md"));
    assert!(!debug.contains(&temp.path.display().to_string()));

    let current = runtime.execute(get_request()).data.expect("current");
    assert_eq!(current.current_version_id, "v1");
    assert_eq!(current.body.as_deref(), Some("# Source\nbody one"));
}

#[test]
fn durable_authoring_runtime_validates_startup_policy_and_redacts_current_debug() {
    let temp = TempRoot::new("policy-debug");
    assert_eq!(
        DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 0)
            .err()
            .expect("invalid policy"),
        "DOCUMENT_AUTHORING_INVALID_BODY_POLICY"
    );
    let runtime = build_runtime(&temp);
    runtime.execute(create_request());

    let current = runtime.execute(get_request());
    let json = serde_json::to_string(&current).expect("json");
    let debug = format!("{current:?}");

    assert!(json.contains("\"currentVersionId\":\"v1\""));
    assert!(json.contains("\"body\":\"# Source\\nbody one\""));
    assert!(!debug.contains("# Source"));
    assert!(!debug.contains("notes/source.md"));
}

#[test]
fn durable_authoring_runtime_lists_history_and_blocks_stale_restore() {
    let temp = TempRoot::new("history-restore");
    let runtime = build_runtime(&temp);
    runtime.execute(create_request());
    runtime.execute(update_request("v1", "v2"));

    let history = runtime.execute(DesktopDocumentAuthoringRequestDto::GetHistory {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        limit: 20,
    });
    let version = runtime.execute(DesktopDocumentAuthoringRequestDto::GetVersion {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        version_id: "v1".to_string(),
    });
    assert_eq!(history.data.expect("history").entries.len(), 2);
    assert_eq!(
        version.data.expect("version").body.as_deref(),
        Some("# Source\nbody one")
    );
}

#[test]
fn restore_preview_reads_authoritative_current_pointer_and_rich_diff() {
    let temp = TempRoot::new("authoritative-restore-preview");
    let mutation = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).expect("mutation");
    let created = mutation.execute(DesktopDocumentMutationRequestDto::Create {
        operation_id: "create-restore-preview".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        body: "# 과거 제목\n과거 본문".to_string(),
        author: "local-user".to_string(),
        summary: "Create".to_string(),
    });
    let target_version = created.data.expect("created").current_version_id;
    let updated = mutation.execute(DesktopDocumentMutationRequestDto::Update {
        operation_id: "update-restore-preview".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        expected_current_version_id: target_version.clone(),
        body: "# 현재 제목\n현재 본문".to_string(),
        author: "local-user".to_string(),
        summary: "Update".to_string(),
    });
    let current_version = updated.data.expect("updated").current_version_id;
    let runtime = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).expect("authoring");

    let preview = runtime.execute(DesktopDocumentAuthoringRequestDto::PreviewRestore {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        target_version_id: target_version.clone(),
    });

    let preview_json = serde_json::to_value(&preview).expect("serialize preview response");
    assert_eq!(
        preview_json["data"]["missingAssetLabels"],
        serde_json::json!([])
    );
    assert!(preview_json["data"]["lines"].is_array());

    let data = preview.data.expect("preview");
    assert_eq!(
        data.expected_current_version_id.as_deref(),
        Some(current_version.as_str())
    );
    assert_eq!(
        data.target_version_id.as_deref(),
        Some(target_version.as_str())
    );
    assert_eq!(data.can_restore, Some(true));
    let diff = data.restore_diff.expect("rich restore diff");
    assert_eq!(diff.kind, "complete");
    assert_eq!(diff.left_version_token, current_version);
    assert_eq!(diff.right_version_token, target_version);
    assert!(!diff.hunks.is_empty());

    let restored = runtime.execute(DesktopDocumentAuthoringRequestDto::Restore {
        operation_id: "restore-authoritative-1".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        target_version_id: target_version.clone(),
        expected_current_version_id: current_version.clone(),
        author: "local-user".to_string(),
        summary: "Restore".to_string(),
    });
    let restored_data = restored.data.expect("restored");
    assert_eq!(
        runtime.restore_product_event_names(),
        vec![
            "document.restore.requested",
            "document.restore.primary_committed",
            "document.restore.completed",
        ]
    );
    assert_ne!(
        restored_data.restored_version_id.as_deref(),
        Some(target_version.as_str())
    );
    assert_eq!(
        restored_data.restored_version_id.as_deref(),
        Some(restored_data.current_version_id.as_str())
    );
    let query = DesktopDocumentQueryRuntime::new(temp.path.clone(), 4096).expect("query");
    let current = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
    });
    assert_eq!(
        current.data.expect("current").body.as_deref(),
        Some("# 과거 제목\n과거 본문")
    );
    assert_eq!(
        DurableProjectionWorkRepository::new(temp.path.clone())
            .list_resumable(20)
            .expect("restore projection work")
            .len(),
        9
    );

    let stale = runtime.execute(DesktopDocumentAuthoringRequestDto::Restore {
        operation_id: "restore-authoritative-stale".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        target_version_id: target_version,
        expected_current_version_id: current_version,
        author: "local-user".to_string(),
        summary: "Restore".to_string(),
    });
    assert!(!stale.ok);
    assert_eq!(
        stale.error_code.as_deref(),
        Some("DOCUMENT_RESTORE_VERSION_CONFLICT")
    );
    assert_eq!(
        runtime.restore_product_event_names(),
        vec![
            "document.restore.requested",
            "document.restore.primary_committed",
            "document.restore.completed",
            "document.restore.requested",
            "document.restore.conflict",
        ]
    );
    let after_conflict_query = DesktopDocumentQueryRuntime::new(temp.path.clone(), 4096)
        .expect("query after stale restore");
    let after_conflict_current =
        after_conflict_query.execute(DesktopDocumentQueryRequestDto::Current {
            workspace_id: "workspace-1".to_string(),
            document_id: "doc-1".to_string(),
        });
    assert_eq!(
        after_conflict_current
            .data
            .as_ref()
            .and_then(|data| data.current_version_token.as_deref()),
        Some(restored_data.current_version_id.as_str())
    );
    assert_eq!(
        after_conflict_current
            .data
            .as_ref()
            .and_then(|data| data.body.as_deref()),
        Some("# 과거 제목\n과거 본문")
    );
    let after_conflict_history =
        after_conflict_query.execute(DesktopDocumentQueryRequestDto::History {
            workspace_id: "workspace-1".to_string(),
            document_id: "doc-1".to_string(),
            cursor: None,
            limit: 20,
        });
    assert_eq!(
        after_conflict_history
            .data
            .as_ref()
            .map(|data| data.entries.len()),
        Some(3),
        "stale restore conflict must not append a version"
    );
    assert_eq!(
        DurableProjectionWorkRepository::new(temp.path.clone())
            .list_resumable(20)
            .expect("unchanged restore projection work")
            .len(),
        9,
        "stale restore conflict must not enqueue derived work"
    );
}

#[test]
fn restore_derived_handoff_failure_preserves_previous_current_and_nonterminal_journal() {
    let temp = TempRoot::new("restore-derived-handoff-failure");
    let mutation = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).expect("mutation");
    let target = mutation
        .execute(DesktopDocumentMutationRequestDto::Create {
            operation_id: "create-handoff".to_string(),
            workspace_id: "workspace-1".to_string(),
            document_id: "doc-1".to_string(),
            body: "# Before\nold body".to_string(),
            author: "local-user".to_string(),
            summary: "Create".to_string(),
        })
        .data
        .expect("target")
        .current_version_id;
    let previous = mutation
        .execute(DesktopDocumentMutationRequestDto::Update {
            operation_id: "update-handoff".to_string(),
            workspace_id: "workspace-1".to_string(),
            document_id: "doc-1".to_string(),
            expected_current_version_id: target.clone(),
            body: "# Current\ncurrent body".to_string(),
            author: "local-user".to_string(),
            summary: "Update".to_string(),
        })
        .data
        .expect("previous")
        .current_version_id;
    let runtime = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).expect("authoring");
    let work_root = temp.path.join("operations").join("projection");
    let held_work_root = temp.path.join("operations").join("projection-held");
    fs::rename(&work_root, &held_work_root).expect("hold existing work");
    fs::write(&work_root, b"blocked").expect("block new projection work");

    let failed = runtime.execute(DesktopDocumentAuthoringRequestDto::Restore {
        operation_id: "restore-handoff".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        target_version_id: target.clone(),
        expected_current_version_id: previous.clone(),
        author: "local-user".to_string(),
        summary: "Restore".to_string(),
    });
    assert!(!failed.ok);
    assert_eq!(
        failed.error_code.as_deref(),
        Some("DOCUMENT_RESTORE_RECOVERY_REQUIRED")
    );
    let current = DesktopDocumentQueryRuntime::new(temp.path.clone(), 4096)
        .expect("query")
        .execute(DesktopDocumentQueryRequestDto::Current {
            workspace_id: "workspace-1".to_string(),
            document_id: "doc-1".to_string(),
        });
    let current = current.data.expect("previous current remains readable");
    assert_eq!(
        current.current_version_token.as_deref(),
        Some(previous.as_str())
    );
    assert_eq!(current.body.as_deref(), Some("# Current\ncurrent body"));
    let journal = LocalDocumentOperationJournal::new(temp.path.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
    let attempt = journal
        .load_operation(&DocumentOperationId::new("restore-handoff").unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(
        attempt.state(),
        DocumentOperationJournalState::RecoveryRequired
    );

    fs::remove_file(&work_root).unwrap();
    fs::rename(held_work_root, work_root).unwrap();
    drop(runtime);
    let restarted = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096)
        .expect("startup repairs derived projections for the previous current");
    let home = LocalWorkspaceHomeProjectionStore::new(temp.path.clone())
        .load_workspace_home(
            &WorkspaceId::new("workspace-1").unwrap(),
            WorkspaceHomeProjectionLimits::new(100, 100, 100, 100, 100).unwrap(),
        )
        .unwrap();
    assert_eq!(home.recent_documents()[0].title(), "Current");
    let retried = restarted.execute(DesktopDocumentAuthoringRequestDto::Restore {
        operation_id: "restore-handoff".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        target_version_id: target,
        expected_current_version_id: previous,
        author: "local-user".to_string(),
        summary: "Restore".to_string(),
    });
    assert!(
        retried.ok,
        "same operation should finish after derived work is available: {:?}",
        retried.error_code
    );
    let history = DesktopDocumentQueryRuntime::new(temp.path.clone(), 4096)
        .expect("query")
        .execute(DesktopDocumentQueryRequestDto::History {
            workspace_id: "workspace-1".to_string(),
            document_id: "doc-1".to_string(),
            cursor: None,
            limit: 20,
        });
    assert_eq!(history.data.expect("history").entries.len(), 3);
}

#[test]
fn restore_home_catalog_and_fanout_handoff_failures_repair_previous_on_restart() {
    for (label, directory) in [
        ("home", "home-projections"),
        ("catalog", "document-link-catalog"),
        ("fanout", "link-projections"),
    ] {
        let temp = TempRoot::new(label);
        let mutation =
            DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).expect("mutation");
        let target = mutation
            .execute(DesktopDocumentMutationRequestDto::Create {
                operation_id: format!("create-{label}"),
                workspace_id: "workspace-1".to_string(),
                document_id: "doc-1".to_string(),
                body: "# Before\nold body".to_string(),
                author: "local-user".to_string(),
                summary: "Create".to_string(),
            })
            .data
            .expect("target")
            .current_version_id;
        let previous = mutation
            .execute(DesktopDocumentMutationRequestDto::Update {
                operation_id: format!("update-{label}"),
                workspace_id: "workspace-1".to_string(),
                document_id: "doc-1".to_string(),
                expected_current_version_id: target.clone(),
                body: "# Current\ncurrent body".to_string(),
                author: "local-user".to_string(),
                summary: "Update".to_string(),
            })
            .data
            .expect("previous")
            .current_version_id;
        let runtime =
            DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).expect("authoring");
        let blocker = if label == "fanout" {
            temp.path.join(directory)
        } else {
            temp.path
                .join(directory)
                .join(format!("{}.snapshot", hex("workspace-1")))
        };
        let original = if label == "fanout" {
            let held = temp.path.join("link-projections-held");
            if blocker.exists() {
                fs::rename(&blocker, held).unwrap();
            }
            fs::write(&blocker, b"blocked").unwrap();
            None
        } else {
            let original = fs::read(&blocker).expect("existing projection");
            fs::remove_file(&blocker).unwrap();
            fs::create_dir(&blocker).unwrap();
            Some(original)
        };
        let failed = runtime.execute(DesktopDocumentAuthoringRequestDto::Restore {
            operation_id: format!("restore-{label}"),
            workspace_id: "workspace-1".to_string(),
            document_id: "doc-1".to_string(),
            target_version_id: target,
            expected_current_version_id: previous.clone(),
            author: "local-user".to_string(),
            summary: "Restore".to_string(),
        });
        assert_eq!(
            failed.error_code.as_deref(),
            Some("DOCUMENT_RESTORE_RECOVERY_REQUIRED")
        );
        let current = DesktopDocumentQueryRuntime::new(temp.path.clone(), 4096)
            .expect("query")
            .execute(DesktopDocumentQueryRequestDto::Current {
                workspace_id: "workspace-1".to_string(),
                document_id: "doc-1".to_string(),
            })
            .data
            .expect("previous current");
        assert_eq!(
            current.current_version_token.as_deref(),
            Some(previous.as_str())
        );
        assert_eq!(current.body.as_deref(), Some("# Current\ncurrent body"));
        if let Some(original) = original {
            fs::remove_dir(&blocker).unwrap();
            fs::write(&blocker, original).unwrap();
        } else {
            fs::remove_file(&blocker).unwrap();
            let held = temp.path.join("link-projections-held");
            if held.exists() {
                fs::rename(held, &blocker).unwrap();
            }
        }
        drop(runtime);
        let _restarted = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096)
            .expect("previous event replay");
        let home = LocalWorkspaceHomeProjectionStore::new(temp.path.clone())
            .load_workspace_home(
                &WorkspaceId::new("workspace-1").unwrap(),
                WorkspaceHomeProjectionLimits::new(100, 100, 100, 100, 100).unwrap(),
            )
            .unwrap();
        assert_eq!(home.recent_documents()[0].title(), "Current");
    }
}

#[test]
fn restore_preview_and_apply_block_unchanged_missing_target_asset_without_writes() {
    let temp = TempRoot::new("authoritative-restore-missing-asset");
    let mutation = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).expect("mutation");
    let created = mutation.execute(DesktopDocumentMutationRequestDto::Create {
        operation_id: "create-restore-missing".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        body: "# 과거 제목\n과거 본문".to_string(),
        author: "local-user".to_string(),
        summary: "Create".to_string(),
    });
    let created_version = created.data.expect("created").current_version_id;
    let missing_asset = AssetId::from_sha256_hex(&"a".repeat(64)).expect("asset id");
    let mut attachments = LocalMutateDocumentAttachmentsRuntime::new(
        temp.path.clone(),
        DocumentBodyPolicy::new(4096).expect("body policy"),
    );
    let target = attachments
        .execute(MutateDocumentAttachmentsInput::link(
            "link-restore-missing",
            "workspace-1",
            "doc-1",
            &created_version,
            missing_asset.as_str(),
            "누락 자료",
            "local-user",
            "Attach",
        ))
        .expect("link missing reference");
    let target_version = target.version_id().as_str().to_string();
    let updated = mutation.execute(DesktopDocumentMutationRequestDto::Update {
        operation_id: "update-restore-missing".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        expected_current_version_id: target_version.clone(),
        body: "# 현재 제목\n현재 본문".to_string(),
        author: "local-user".to_string(),
        summary: "Update".to_string(),
    });
    let current_version = updated.data.expect("updated").current_version_id;
    let runtime = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).expect("authoring");

    let preview = runtime.execute(DesktopDocumentAuthoringRequestDto::PreviewRestore {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        target_version_id: target_version.clone(),
    });
    let preview_data = preview.data.expect("blocked preview");
    assert_eq!(preview_data.can_restore, Some(false));
    assert_eq!(preview_data.missing_asset_labels, vec!["누락 자료"]);
    assert!(
        preview_data
            .restore_diff
            .expect("diff")
            .attachment_diff
            .added
            .is_empty()
    );

    let blocked = runtime.execute(DesktopDocumentAuthoringRequestDto::Restore {
        operation_id: "restore-missing".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        target_version_id: target_version,
        expected_current_version_id: current_version.clone(),
        author: "local-user".to_string(),
        summary: "Restore".to_string(),
    });
    assert!(!blocked.ok);
    assert_eq!(
        blocked.error_code.as_deref(),
        Some("DOCUMENT_RESTORE_MISSING_DEPENDENCY")
    );
    assert!(!blocked.retryable);

    let query = DesktopDocumentQueryRuntime::new(temp.path.clone(), 4096).expect("query");
    let current = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
    });
    assert_eq!(
        current
            .data
            .expect("current")
            .current_version_token
            .as_deref(),
        Some(current_version.as_str())
    );
    let history = query.execute(DesktopDocumentQueryRequestDto::History {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        cursor: None,
        limit: 20,
    });
    assert_eq!(history.data.expect("history").entries.len(), 3);
}

#[test]
fn authoring_startup_repairs_failed_restore_previous_derived_work() {
    let temp = TempRoot::new("startup-restore-recovery");
    let mutation = DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).expect("mutation");
    let target = mutation.execute(DesktopDocumentMutationRequestDto::Create {
        operation_id: "create-startup-recovery".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        body: "# 과거 제목\n과거 본문".to_string(),
        author: "local-user".to_string(),
        summary: "Create".to_string(),
    });
    let target_version = target.data.expect("target").current_version_id;
    let current = mutation.execute(DesktopDocumentMutationRequestDto::Update {
        operation_id: "update-startup-recovery".to_string(),
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        expected_current_version_id: target_version.clone(),
        body: "# 현재 제목\n현재 본문".to_string(),
        author: "local-user".to_string(),
        summary: "Update".to_string(),
    });
    let current_version = current.data.expect("current").current_version_id;
    let blocker = current_projection_identity_path(&temp);
    fs::remove_file(&blocker).unwrap();
    fs::create_dir(&blocker).unwrap();
    let error = LocalRestoreDocumentRevisionRuntime::new(
        temp.path.clone(),
        DocumentBodyPolicy::new(4096).unwrap(),
    )
    .execute(RestoreDocumentRevisionInput::new(
        "restore-startup-recovery",
        "workspace-1",
        "doc-1",
        &target_version,
        &current_version,
        "local-user",
        "Restore",
    ))
    .expect_err("projection failure");
    assert_eq!(error, RestoreDocumentRevisionError::RecoveryRequired);
    fs::remove_dir(blocker).unwrap();

    let _runtime =
        DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).expect("startup recovery");
    let query = DesktopDocumentQueryRuntime::new(temp.path.clone(), 4096).expect("query");
    let current = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
    });
    assert_eq!(
        current.data.expect("recovered current").body.as_deref(),
        Some("# 현재 제목\n현재 본문")
    );
    let history = query.execute(DesktopDocumentQueryRequestDto::History {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        cursor: None,
        limit: 20,
    });
    assert_eq!(history.data.expect("history").entries.len(), 3);
    assert_eq!(
        DurableProjectionWorkRepository::new(temp.path.clone())
            .list_resumable(20)
            .expect("projection work")
            .len(),
        6
    );
    let _second_restart = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096)
        .expect("idempotent startup recovery");
    assert_eq!(
        DurableProjectionWorkRepository::new(temp.path.clone())
            .list_resumable(20)
            .expect("idempotent projection work")
            .len(),
        6
    );
}

#[test]
fn durable_authoring_runtime_enqueues_projection_work_that_survives_restart() {
    let temp = TempRoot::new("projection-work");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);
    assert!(runtime.execute(update_request("v1", "v2")).ok);
    drop(runtime);

    let repository = DurableProjectionWorkRepository::new(temp.path.clone());
    let work = repository.list_resumable(20).expect("restart work");

    assert_eq!(work.len(), 6);
    assert_eq!(
        work.iter()
            .filter(|item| item.identity().version_id().as_str() == "v1")
            .count(),
        3
    );
    assert_eq!(
        work.iter()
            .filter(|item| item.identity().version_id().as_str() == "v2")
            .count(),
        3
    );
}

#[test]
fn durable_authoring_runtime_catalogs_created_document_for_restart_resolution() {
    let temp = TempRoot::new("document-link-catalog");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);
    drop(runtime);

    let workspace_id = WorkspaceId::new("workspace-1").expect("workspace");
    let catalog = DurableDocumentLinkCatalog::new(temp.path.clone());
    for target in ["Source", "source", "notes/source.md"] {
        let LinkTargetResolution::Resolved(resolved) = catalog
            .resolve(&workspace_id, target)
            .expect("resolve after restart")
        else {
            panic!("created document should resolve");
        };
        assert_eq!(resolved.document_id().as_str(), "doc-1");
    }

    let work = DurableProjectionWorkRepository::new(temp.path.clone())
        .list_resumable(20)
        .expect("projection work");
    assert_eq!(work.len(), 3);
}

#[test]
fn durable_authoring_runtime_updates_restart_safe_home_projection_after_create() {
    let temp = TempRoot::new("home-projection");
    let runtime = build_runtime(&temp);
    assert!(runtime.execute(create_request()).ok);
    drop(runtime);

    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let projection = LocalWorkspaceHomeProjectionStore::new(temp.path.clone())
        .load_workspace_home(
            &workspace,
            WorkspaceHomeProjectionLimits::new(20, 20, 20, 20, 20).expect("limits"),
        )
        .expect("restart home projection");

    assert_eq!(projection.recent_documents().len(), 1);
    assert_eq!(projection.recent_documents()[0].document_id(), "doc-1");
    assert_eq!(projection.recent_documents()[0].title(), "Source");
    assert_eq!(projection.recent_documents()[0].path(), "notes/source.md");
}

fn build_runtime(temp: &TempRoot) -> DesktopDocumentAuthoringRuntime {
    DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 1024).expect("runtime")
}

fn create_request() -> DesktopDocumentAuthoringRequestDto {
    DesktopDocumentAuthoringRequestDto::Create {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        path: "notes/source.md".to_string(),
        body: "# Source\nbody one".to_string(),
        version_id: "v1".to_string(),
        snapshot_ref: "snapshot-v1".to_string(),
        author: "local-user".to_string(),
        summary: "Created".to_string(),
    }
}

fn update_request(
    expected_version_id: &str,
    version_id: &str,
) -> DesktopDocumentAuthoringRequestDto {
    DesktopDocumentAuthoringRequestDto::Update {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
        body: "body two".to_string(),
        expected_version_id: expected_version_id.to_string(),
        version_id: version_id.to_string(),
        snapshot_ref: format!("snapshot-{version_id}"),
        author: "local-user".to_string(),
        summary: "Updated".to_string(),
    }
}

fn get_request() -> DesktopDocumentAuthoringRequestDto {
    DesktopDocumentAuthoringRequestDto::GetCurrent {
        workspace_id: "workspace-1".to_string(),
        document_id: "doc-1".to_string(),
    }
}

fn authoring_entry_path(temp: &TempRoot, document_id: &str, version_id: &str) -> PathBuf {
    let canonical = temp.path.join(cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_VERSION_ROOT)
        .join("workspace-1").join("documents").join(document_id)
        .join("snapshots").join(version_id).join("entry.txt");
    if canonical.exists() { return canonical; }
    temp.path
        .join("authoring-versions")
        .join("workspace-1")
        .join("documents")
        .join(document_id)
        .join("snapshots")
        .join(version_id)
        .join("entry.txt")
}

// Old-profile evidence is constructed through actual legacy storage adapters, never
// through the production command whose new writes must now be canonical-only.
fn seed_legacy_document(temp: &TempRoot) {
    use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
    use cabinet_adapters::local_document_repository::LocalDocumentRepository;
    use cabinet_adapters::local_version_store::LocalVersionStore;
    use cabinet_domain::document::{DocumentBody, DocumentMetadata, DocumentPath, DocumentTitle};
    use cabinet_domain::version::{CurrentDocumentSnapshot, DocumentSnapshotRef, VersionAuthor, VersionEntry, VersionId, VersionSummary};
    use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
    use cabinet_ports::document_repository::{CurrentDocumentRecord, DocumentRepository};
    use cabinet_ports::version_store::{VersionRecord, VersionSnapshot, VersionStore};
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let version = VersionId::new("v1").unwrap();
    let reference = DocumentSnapshotRef::new("snapshot-v1").unwrap();
    let body = DocumentBody::new("# Source\nbody one", DocumentBodyPolicy::new(1024).unwrap()).unwrap();
    LocalVersionStore::new(temp.path.join("authoring-versions")).append_version(&workspace,
        VersionRecord::new(VersionEntry::new(version.clone(), document.clone(), reference.clone(),
            VersionAuthor::new("local-user").unwrap(), VersionSummary::new("Created").unwrap()).unwrap(),
            VersionSnapshot::new(document.clone(), reference, body.clone())).unwrap()).unwrap();
    LocalCurrentDocumentVersionPointer::new(temp.path.join("authoring-current-version"))
        .compare_and_set_current_version(&workspace, &document, None, version).unwrap();
    LocalDocumentRepository::new(temp.path.join("authoring-current")).put_current(&workspace,
        CurrentDocumentRecord::new(DocumentMetadata::new(document.clone(), DocumentTitle::new("Source").unwrap(),
            DocumentPath::new("notes/source.md").unwrap()).unwrap(),
            CurrentDocumentSnapshot::new(document, body)).unwrap()).unwrap();
}

fn current_projection_identity_path(temp: &TempRoot) -> PathBuf {
    temp.path
        .join(LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT)
        .join(hex("workspace-1"))
        .join(hex("doc-1"))
        .join("current.projection")
}

fn hex(value: &str) -> String {
    value.bytes().map(|byte| format!("{byte:02x}")).collect()
}

fn remove_revision_number(path: &PathBuf) {
    let content = fs::read_to_string(path).expect("entry");
    let legacy = content
        .lines()
        .filter(|line| !line.starts_with("revision_number="))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    fs::write(path, legacy).expect("legacy entry");
}

fn replace_revision_number(path: &PathBuf, revision_number: u64) {
    let content = fs::read_to_string(path).expect("entry");
    let mut lines = content
        .lines()
        .filter(|line| !line.starts_with("revision_number="))
        .map(str::to_string)
        .collect::<Vec<_>>();
    lines.push(format!("revision_number={revision_number}"));
    fs::write(path, lines.join("\n") + "\n").expect("corrupt entry");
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
            "sponzey-phase011-authoring-{label}-{}-{nonce}",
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
