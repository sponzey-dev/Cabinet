use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use cabinet_desktop_shell::{
    DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime,
    DesktopProjectionRepairOperationRuntime, DesktopProjectionRuntime,
};

#[test]
fn repair_busy_store_preserves_queued_operation_even_when_projection_is_ready() {
    let temp = Temp::new("busy-ready");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    let created = authoring.execute(DesktopDocumentAuthoringRequestDto::Create {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        path: "doc.md".into(),
        body: "body".into(),
        version_id: "version-1".into(),
        snapshot_ref: "snapshot-1".into(),
        author: "local-user".into(),
        summary: "create".into(),
    });
    assert!(created.ok, "{created:?}");
    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    assert!(projection.run_once().ok);
    assert_eq!(
        projection
            .get_freshness("workspace-1", "doc-1")
            .state
            .as_deref(),
        Some("ready")
    );
    let operations = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let started = operations.start("workspace-1", "doc-1");
    assert!(started.ok);
    let id = started.operation_id.as_deref().unwrap();
    let before = operations.status("workspace-1", id);
    let bytes = protected_bytes(&temp.path);
    let claims = cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim::new(
        temp.path.clone(),
    );
    let lease = claims.acquire_store_exclusive().unwrap();
    let result = operations.run("workspace-1", id, &projection);
    assert!(
        !result.ok && result.retryable,
        "busy repair must fail: {result:?}"
    );
    assert_eq!(operations.status("workspace-1", id), before);
    assert_eq!(protected_bytes(&temp.path), bytes);
    drop(lease);
    let completed = operations.run("workspace-1", id, &projection);
    assert!(completed.ok, "released retry: {completed:?}");
    assert_eq!(completed.state.as_deref(), Some("succeeded"));
}

#[test]
fn repair_operation_runtime_returns_identity_and_survives_restart() {
    let temp = Temp::new("restart");
    let runtime = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let started = runtime.start("workspace-1", "doc-1");
    assert!(started.ok);
    assert_eq!(started.state.as_deref(), Some("queued"));
    let id = started.operation_id.unwrap();
    drop(runtime);

    let restarted = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let status = restarted.status("workspace-1", &id);
    assert!(status.ok);
    assert_eq!(status.state.as_deref(), Some("queued"));
    assert_eq!(status.total_units, 3);

    let cancelled = restarted.cancel("workspace-1", &id);
    assert!(cancelled.ok);
    assert_eq!(cancelled.state.as_deref(), Some("cancelled"));
}

#[test]
fn repair_operation_runner_persists_success_after_projection_publish() {
    let temp = Temp::new("runner");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    let created = authoring.execute(DesktopDocumentAuthoringRequestDto::Create {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        path: "doc.md".into(),
        body: "body".into(),
        version_id: "version-1".into(),
        snapshot_ref: "snapshot-1".into(),
        author: "local-user".into(),
        summary: "create".into(),
    });
    assert!(created.ok, "create failed: {created:?}");
    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let operations = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let started = operations.start("workspace-1", "doc-1");
    let completed = operations.run(
        "workspace-1",
        started.operation_id.as_deref().unwrap(),
        &projection,
    );
    assert!(completed.ok);
    assert_eq!(completed.state.as_deref(), Some("succeeded"));
    assert_eq!(
        projection
            .get_freshness("workspace-1", "doc-1")
            .state
            .as_deref(),
        Some("ready")
    );
    drop(operations);
    let restarted = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let status = restarted.status("workspace-1", started.operation_id.as_deref().unwrap());
    assert_eq!(status.state.as_deref(), Some("succeeded"));
}

#[test]
fn repair_operation_succeeds_for_current_version_after_create_and_update() {
    let temp = Temp::new("updated-current");
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(
        authoring
            .execute(DesktopDocumentAuthoringRequestDto::Create {
                workspace_id: "workspace-1".into(),
                document_id: "doc-1".into(),
                path: "doc.md".into(),
                body: "body one".into(),
                version_id: "version-1".into(),
                snapshot_ref: "snapshot-1".into(),
                author: "local-user".into(),
                summary: "create".into(),
            })
            .ok
    );
    assert!(
        authoring
            .execute(DesktopDocumentAuthoringRequestDto::Update {
                workspace_id: "workspace-1".into(),
                document_id: "doc-1".into(),
                body: "body two".into(),
                expected_version_id: "version-1".into(),
                version_id: "version-2".into(),
                snapshot_ref: "snapshot-2".into(),
                author: "local-user".into(),
                summary: "update".into(),
            })
            .ok
    );

    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let operations = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let started = operations.start("workspace-1", "doc-1");
    let completed = operations.run(
        "workspace-1",
        started.operation_id.as_deref().unwrap(),
        &projection,
    );

    assert!(completed.ok);
    assert_eq!(completed.state.as_deref(), Some("succeeded"));
    assert_eq!(completed.completed_units, 3);
    assert_eq!(
        projection
            .get_freshness("workspace-1", "doc-1")
            .state
            .as_deref(),
        Some("ready")
    );
}

#[test]
fn repair_rejects_foreign_runtime_without_mutating_either_store() {
    let local = Temp::new("repair-local");
    let foreign = Temp::new("repair-foreign");
    let projection = ready_projection(&foreign);
    let operations = DesktopProjectionRepairOperationRuntime::new(local.path.clone());
    let started = operations.start("workspace-1", "doc-1");
    let local_before = protected_bytes(&local.path);
    let foreign_before = protected_bytes(&foreign.path);
    let result = operations.run(
        "workspace-1",
        started.operation_id.as_deref().unwrap(),
        &projection,
    );
    assert!(!result.ok, "{result:?}");
    assert_eq!(
        result.error_code.as_deref(),
        Some("projection_repair.invalid_authority")
    );
    assert_eq!(protected_bytes(&local.path), local_before);
    assert_eq!(protected_bytes(&foreign.path), foreign_before);
}

#[test]
fn repair_workspace_contention_and_corrupt_journal_are_read_only_failures() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    for mode in 0..3 {
        let temp = Temp::new(&format!("repair-preflight-{mode}"));
        let projection = ready_projection(&temp);
        let operations = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
        let started = operations.start("workspace-1", "doc-1");
        let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
        let workspace = WorkspaceId::new(if mode == 0 {
            "workspace-1"
        } else {
            "undiscovered-workspace"
        })
        .unwrap();
        let lease = if mode < 2 {
            Some(claims.acquire(&workspace).unwrap())
        } else {
            let directory = temp
                .path
                .join("operations/asset-original-deletion/records")
                .join("a".repeat(64));
            fs::create_dir_all(&directory).unwrap();
            fs::write(
                directory.join("invalid.delete"),
                b"synthetic broken deletion journal",
            )
            .unwrap();
            None
        };
        let bytes = protected_bytes(&temp.path);
        let id = started.operation_id.as_deref().unwrap();
        let status = operations.status("workspace-1", id);
        let result = operations.run("workspace-1", id, &projection);
        assert!(!result.ok && result.retryable, "mode={mode}: {result:?}");
        assert_eq!(operations.status("workspace-1", id), status);
        assert_eq!(protected_bytes(&temp.path), bytes);
        drop(lease);
        if mode < 2 {
            assert_eq!(
                operations
                    .run("workspace-1", id, &projection)
                    .state
                    .as_deref(),
                Some("succeeded")
            );
        }
    }
}

#[test]
fn repair_rejects_undiscovered_workspace_reservation_without_operation_or_queue_writes() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository as Journal;
    use cabinet_domain::{
        asset::AssetId,
        asset_original_deletion_operation::{
            AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId,
            AssetOriginalDeletionState,
        },
        workspace::WorkspaceId,
    };
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    let temp = Temp::new("repair-reserved");
    let projection = ready_projection(&temp);
    let operations = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let started = operations.start("workspace-1", "doc-1");
    Journal::new(temp.path.clone())
        .reserve(
            AssetOriginalDeletionOperation::restore(
                AssetOriginalDeletionOperationId::new("other-delete").unwrap(),
                WorkspaceId::new("undiscovered-workspace").unwrap(),
                AssetId::from_sha256_hex(&"d".repeat(64)).unwrap(),
                1,
                AssetOriginalDeletionState::Reserving,
                None,
            )
            .unwrap(),
        )
        .unwrap();
    let bytes = protected_bytes(&temp.path);
    let result = operations.run(
        "workspace-1",
        started.operation_id.as_deref().unwrap(),
        &projection,
    );
    assert!(!result.ok && result.retryable, "{result:?}");
    assert_eq!(protected_bytes(&temp.path), bytes);
    assert_eq!(
        operations
            .status("workspace-1", started.operation_id.as_deref().unwrap())
            .state
            .as_deref(),
        Some("queued")
    );
    assert_eq!(
        protected_bytes(&temp.path),
        bytes,
        "status is read-only even with a reservation"
    );
}

#[test]
fn repair_rejects_busy_document_before_operation_changes_and_can_retry() {
    use cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock;
    use cabinet_domain::{document::DocumentId, workspace::WorkspaceId};
    let temp = Temp::new("repair-doc-busy");
    let projection = ready_projection(&temp);
    let operations = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let started = operations.start("workspace-1", "doc-1");
    let locks = LocalDocumentMutationLock::new(temp.path.clone());
    let lease = locks
        .try_acquire(
            &WorkspaceId::new("workspace-1").unwrap(),
            &DocumentId::new("doc-1").unwrap(),
        )
        .unwrap()
        .unwrap();
    let bytes = protected_bytes(&temp.path);
    let result = operations.run(
        "workspace-1",
        started.operation_id.as_deref().unwrap(),
        &projection,
    );
    assert!(!result.ok && result.retryable, "{result:?}");
    assert_eq!(protected_bytes(&temp.path), bytes);
    drop(lease);
    assert_eq!(
        operations
            .run(
                "workspace-1",
                started.operation_id.as_deref().unwrap(),
                &projection
            )
            .state
            .as_deref(),
        Some("succeeded")
    );
}

#[test]
fn repair_does_not_certify_absent_current_from_stale_ready_history() {
    use cabinet_adapters::local_document_repository::LocalDocumentRepository;
    use cabinet_domain::{document::DocumentId, workspace::WorkspaceId};
    use cabinet_ports::document_repository::DocumentRepository;
    let temp = Temp::new("repair-removed-current");
    let projection = ready_projection(&temp);
    let operations = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let started = operations.start("workspace-1", "doc-1");
    // Synthetic partial-deletion fixture: keep pointer/history/Ready work but remove current.
    let mut current = LocalDocumentRepository::new(temp.path.join("authoring-current"));
    current
        .delete_current(
            &WorkspaceId::new("workspace-1").unwrap(),
            &DocumentId::new("doc-1").unwrap(),
        )
        .unwrap();
    let bytes = protected_bytes(&temp.path);
    let result = operations.run(
        "workspace-1",
        started.operation_id.as_deref().unwrap(),
        &projection,
    );
    assert!(
        !result.ok,
        "stale Ready must not certify absent current: {result:?}"
    );
    assert_eq!(protected_bytes(&temp.path), bytes);
}

fn ready_projection(temp: &Temp) -> DesktopProjectionRuntime {
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    let created = authoring.execute(DesktopDocumentAuthoringRequestDto::Create {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        path: "doc.md".into(),
        body: "body".into(),
        version_id: "version-1".into(),
        snapshot_ref: "snapshot-1".into(),
        author: "local-user".into(),
        summary: "create".into(),
    });
    assert!(created.ok, "{created:?}");
    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    assert!(projection.run_once().ok);
    assert_eq!(
        projection
            .get_freshness("workspace-1", "doc-1")
            .state
            .as_deref(),
        Some("ready")
    );
    projection
}

#[test]
fn explicit_repair_rebuilds_missing_index_even_with_old_ready_work() {
    use cabinet_domain::{document::DocumentId, workspace::WorkspaceId};
    use cabinet_platform::fts5_search_index::Fts5SearchIndex;
    use cabinet_ports::search_index::{SearchIndex, SearchQuery};
    let temp = Temp::new("repair-old-ready-empty-index");
    let projection = ready_projection(&temp);
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let mut index = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    index
        .delete_document(&workspace, &DocumentId::new("doc-1").unwrap())
        .unwrap();
    assert!(index
        .search(&workspace, SearchQuery::new("body", 20).unwrap())
        .unwrap()
        .results()
        .is_empty());
    let operations = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let started = operations.start("workspace-1", "doc-1");
    let result = operations.run(
        "workspace-1",
        started.operation_id.as_deref().unwrap(),
        &projection,
    );
    assert_eq!(result.state.as_deref(), Some("succeeded"), "{result:?}");
    assert_eq!(
        index
            .search(&workspace, SearchQuery::new("body", 20).unwrap())
            .unwrap()
            .results()
            .len(),
        1
    );
}

#[test]
fn repair_completes_target_across_small_worker_batches() {
    let temp = Temp::new("repair-small-batches");
    let initial = ready_projection(&temp);
    drop(initial);
    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 2, 3).unwrap();
    let operations = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let started = operations.start("workspace-1", "doc-1");
    let result = operations.run(
        "workspace-1",
        started.operation_id.as_deref().unwrap(),
        &projection,
    );
    assert_eq!(result.state.as_deref(), Some("succeeded"), "{result:?}");
    assert_eq!(
        projection
            .get_freshness("workspace-1", "doc-1")
            .state
            .as_deref(),
        Some("ready")
    );
}

#[cfg(unix)]
#[test]
fn repair_run_and_status_reject_redirected_journal_before_projection_effects() {
    use std::os::unix::fs::symlink;
    let temp = Temp::new("repair-redirected-journal");
    let foreign = Temp::new("repair-journal-target");
    let projection = ready_projection(&temp);
    let operations = DesktopProjectionRepairOperationRuntime::new(temp.path.clone());
    let started = operations.start("workspace-1", "doc-1");
    let owned = temp.path.join("operations/projection-repair");
    let target = foreign.path.join("moved-journal");
    fs::rename(&owned, &target).unwrap();
    symlink(&target, &owned).unwrap();
    let local_before = protected_bytes(&temp.path);
    let foreign_before = protected_bytes(&foreign.path);
    let id = started.operation_id.as_deref().unwrap();
    assert!(!operations.status("workspace-1", id).ok);
    assert!(!operations.run("workspace-1", id, &projection).ok);
    assert_eq!(protected_bytes(&temp.path), local_before);
    assert_eq!(protected_bytes(&foreign.path), foreign_before);
    assert!(fs::symlink_metadata(&owned)
        .unwrap()
        .file_type()
        .is_symlink());
}

fn protected_bytes(root: &std::path::Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn visit(
        root: &std::path::Path,
        directory: &std::path::Path,
        result: &mut Vec<(PathBuf, Vec<u8>)>,
    ) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if ["workspace-mutation-locks", "document-mutation-locks"]
                .iter()
                .any(|name| path == root.join(name))
            {
                continue;
            }
            if path.is_dir() {
                visit(root, &path, result);
            } else {
                result.push((
                    path.strip_prefix(root).unwrap().to_path_buf(),
                    fs::read(path).unwrap(),
                ));
            }
        }
    }
    let mut result = Vec::new();
    visit(root, root, &mut result);
    result.sort();
    result
}

struct Temp {
    path: PathBuf,
}
impl Temp {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-repair-runtime-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
