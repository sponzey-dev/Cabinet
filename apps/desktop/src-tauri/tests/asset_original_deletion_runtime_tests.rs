use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
use cabinet_desktop_shell::asset_original_deletion_runtime::DesktopAssetOriginalDeletionRuntime;
use cabinet_domain::{
    asset::{
        AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
        AssetMetadata, AssetPreviewCapability,
    },
    workspace::WorkspaceId,
};
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::{
    asset_metadata_catalog::AssetMetadataCatalog,
    asset_search_index::{AssetSearchProjectionPresenceReader, AssetSearchProjectionWriter},
};
use cabinet_usecases::{
    delete_original_asset::DeleteOriginalAssetInput,
    preview_original_asset_deletion::PreviewOriginalAssetDeletionInput,
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn unused_asset_preview_reads_current_catalog_and_complete_reference_counts() {
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let preview = runtime
        .preview(PreviewOriginalAssetDeletionInput::new("workspace-1", asset.as_str()).unwrap())
        .expect("current asset preview");
    assert!(preview.deletion_allowed());
    assert_eq!(preview.expected_asset_version(), 1);
    assert_eq!(preview.record().metadata().id(), &asset);
    assert!(
        object_path(&temp.0, &asset).is_file(),
        "preview is read-only"
    );
}

#[test]
fn unused_asset_delete_removes_actual_publisher_bytes_catalog_and_search_after_reopen() {
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let input =
        DeleteOriginalAssetInput::new("workspace-1", asset.as_str(), 1, "delete-1").unwrap();
    let result = runtime
        .delete(input.clone())
        .expect("unused original deletion");
    assert!(!result.replayed());
    drop(runtime);
    assert!(
        !object_path(&temp.0, &asset).exists(),
        "actual current publisher path"
    );
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    assert!(DurableAssetMetadataCatalog::new(temp.0.clone())
        .get(&workspace, &asset)
        .unwrap()
        .is_none());
    let search = Fts5SearchIndex::open_read_only(&temp.0.join("search-projection.sqlite")).unwrap();
    assert!(!search
        .contains_asset_projection(&workspace, &asset)
        .unwrap());
    let reopened = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    assert!(reopened
        .delete(input)
        .expect("same operation replay")
        .replayed());
}

#[test]
fn metadata_version_changed_after_preview_rejects_delete_without_canonical_effects() {
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let preview = runtime
        .preview(PreviewOriginalAssetDeletionInput::new("workspace-1", asset.as_str()).unwrap())
        .unwrap();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let mut catalog = DurableAssetMetadataCatalog::new(temp.0.clone());
    let before = catalog.get(&workspace, &asset).unwrap().unwrap();
    // Archive preserves the asset version. Model a real replacement version explicitly.
    catalog.remove(&workspace, &asset).unwrap();
    catalog
        .put(
            &workspace,
            AssetCatalogRecord::new(
                before.metadata().clone(),
                2,
                before.preview(),
                before.extraction(),
            )
            .unwrap(),
        )
        .unwrap();
    assert_ne!(
        catalog.get(&workspace, &asset).unwrap().unwrap().version(),
        preview.expected_asset_version()
    );
    assert_eq!(
        runtime
            .delete(
                DeleteOriginalAssetInput::new(
                    "workspace-1",
                    asset.as_str(),
                    preview.expected_asset_version(),
                    "stale-delete"
                )
                .unwrap()
            )
            .unwrap_err(),
        "asset_original_delete.version_conflict"
    );
    assert_original_preserved(&temp.0, &asset);
}

#[test]
fn busy_workspace_blocks_preview_and_command_then_retries_after_release() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let lease = claims.acquire(&workspace).unwrap();
    assert_eq!(
        runtime
            .preview(PreviewOriginalAssetDeletionInput::new("workspace-1", asset.as_str()).unwrap())
            .unwrap_err(),
        "workspace_mutation_claim.conflict"
    );
    let input =
        DeleteOriginalAssetInput::new("workspace-1", asset.as_str(), 1, "busy-delete").unwrap();
    assert_eq!(
        runtime.delete(input.clone()).unwrap_err(),
        "workspace_mutation_claim.conflict"
    );
    assert_original_preserved(&temp.0, &asset);
    drop(lease);
    assert!(!runtime.delete(input).unwrap().replayed());
}

#[test]
fn current_document_reference_blocks_original_deletion_and_preserves_document() {
    use cabinet_desktop_shell::{
        DesktopAssetLinkRequestDto, DesktopDocumentAssetsRuntime,
        DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime,
    };
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.0.clone(), 10 * 1024 * 1024).unwrap();
    assert!(
        authoring
            .execute(DesktopDocumentAuthoringRequestDto::Create {
                workspace_id: "workspace-1".into(),
                document_id: "doc-1".into(),
                path: "notes/fixture.md".into(),
                body: "# Shared original".into(),
                version_id: "v1".into(),
                snapshot_ref: "snapshot-v1".into(),
                author: "local-user".into(),
                summary: "Created".into(),
            })
            .ok
    );
    let assets = DesktopDocumentAssetsRuntime::new(temp.0.clone(), 10 * 1024 * 1024).unwrap();
    let linked = assets.link(DesktopAssetLinkRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        asset_id: asset.as_str().into(),
        label: "Shared fixture".into(),
    });
    assert!(linked.ok && linked.linked, "{linked:?}");
    let document_before = document_snapshot(&temp.0);
    assert!(
        document_before
            .keys()
            .any(|path| path.starts_with("document-versions")),
        "the fixture includes actual canonical history"
    );
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let preview = runtime
        .preview(PreviewOriginalAssetDeletionInput::new("workspace-1", asset.as_str()).unwrap())
        .unwrap();
    assert!(!preview.deletion_allowed());
    assert_eq!(preview.reference_counts().document_references(), 1);
    assert_eq!(
        runtime
            .delete(
                DeleteOriginalAssetInput::new("workspace-1", asset.as_str(), 1, "shared-delete")
                    .unwrap()
            )
            .unwrap_err(),
        "asset_original_delete.still_referenced"
    );
    assert_assets_referenced(&runtime, &asset, 1, 0);
    assert_original_preserved(&temp.0, &asset);
    assert_eq!(
        document_snapshot(&temp.0),
        document_before,
        "denial preserves current document, pointers and retained history byte-for-byte"
    );
}

#[test]
fn busy_root_is_checked_before_opening_a_missing_search_index() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let _lease = claims.acquire(&workspace).unwrap();
    let path = temp.0.join("search-projection.sqlite");
    fs::remove_file(&path).unwrap();
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    assert_eq!(
        runtime
            .delete(
                DeleteOriginalAssetInput::new(
                    "workspace-1",
                    asset.as_str(),
                    1,
                    "busy-index-delete"
                )
                .unwrap()
            )
            .unwrap_err(),
        "workspace_mutation_claim.conflict"
    );
    assert!(
        !path.exists(),
        "busy admission must not initialize or inspect a replacement index"
    );
    assert!(object_path(&temp.0, &asset).exists());
    assert!(DurableAssetMetadataCatalog::new(temp.0.clone())
        .get(&workspace, &asset)
        .unwrap()
        .is_some());
}

#[test]
fn active_and_archived_canvas_references_both_block_original_deletion() {
    use cabinet_desktop_shell::{DesktopCanvasRequestDto, DesktopCanvasRuntime};
    for archived in [false, true] {
        let temp = TempRoot::new();
        let asset = seed_asset(&temp.0);
        let canvas = DesktopCanvasRuntime::new(temp.0.clone()).unwrap();
        assert!(
            canvas
                .execute(DesktopCanvasRequestDto::Create {
                    workspace_id: "workspace-1".into(),
                    canvas_id: "canvas-1".into(),
                    title: "Original reference".into()
                })
                .ok
        );
        assert!(
            canvas
                .execute(DesktopCanvasRequestDto::AddAssetNode {
                    workspace_id: "workspace-1".into(),
                    canvas_id: "canvas-1".into(),
                    expected_revision: 1,
                    node_id: "asset-1".into(),
                    asset_id: asset.as_str().into(),
                    x: 0,
                    y: 0,
                    width: 320,
                    height: 180,
                    operation_id: "canvas-asset".into()
                })
                .ok
        );
        if archived {
            assert!(
                canvas
                    .execute(DesktopCanvasRequestDto::Archive {
                        workspace_id: "workspace-1".into(),
                        canvas_id: "canvas-1".into(),
                        expected_revision: 2,
                        operation_id: "canvas-archive".into()
                    })
                    .ok
            );
        }
        let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
        let preview = runtime
            .preview(PreviewOriginalAssetDeletionInput::new("workspace-1", asset.as_str()).unwrap())
            .unwrap();
        assert!(!preview.deletion_allowed());
        assert_eq!(preview.reference_counts().canvas_references(), 1);
        assert_eq!(
            runtime
                .delete(
                    DeleteOriginalAssetInput::new(
                        "workspace-1",
                        asset.as_str(),
                        1,
                        "canvas-delete"
                    )
                    .unwrap()
                )
                .unwrap_err(),
            "asset_original_delete.still_referenced"
        );
        assert_assets_referenced(&runtime, &asset, 0, 1);
        assert_original_preserved(&temp.0, &asset);
    }
}

#[test]
fn search_failure_after_object_and_metadata_removal_is_recovery_required_and_resumes_after_reopen()
{
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_domain::asset_original_deletion_operation::{
        AssetOriginalDeletionOperationId, AssetOriginalDeletionState,
    };
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let path = temp.0.join("search-projection.sqlite");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER synthetic_delete_failure BEFORE DELETE ON asset_projection_keys
         BEGIN SELECT RAISE(ABORT, 'synthetic deletion failure'); END;",
        )
        .unwrap();
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let input =
        DeleteOriginalAssetInput::new("workspace-1", asset.as_str(), 1, "retry-search-delete")
            .unwrap();
    assert_eq!(
        runtime.delete(input.clone()).unwrap_err(),
        "asset_original_delete.recovery_required"
    );
    assert!(!object_path(&temp.0, &asset).exists());
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let operation = AssetOriginalDeletionOperationId::new("retry-search-delete").unwrap();
    let journal = DurableAssetOriginalDeletionOperationRepository::new(temp.0.clone());
    assert_eq!(
        journal
            .get(&workspace, &operation)
            .unwrap()
            .unwrap()
            .state(),
        AssetOriginalDeletionState::RecoveryRequired
    );
    assert!(
        journal
            .active_for_asset(&workspace, &asset)
            .unwrap()
            .is_some(),
        "reservation survives partial effects"
    );
    assert!(DurableAssetMetadataCatalog::new(temp.0.clone())
        .get(&workspace, &asset)
        .unwrap()
        .is_none());
    drop(runtime);
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch("DROP TRIGGER synthetic_delete_failure")
        .unwrap();
    let reopened = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    assert!(!reopened
        .delete(input.clone())
        .expect("resume exact partial operation")
        .replayed());
    assert!(reopened.delete(input).unwrap().replayed());
    assert_eq!(
        journal
            .get(&workspace, &operation)
            .unwrap()
            .unwrap()
            .state(),
        AssetOriginalDeletionState::Completed
    );
    assert!(journal
        .active_for_asset(&workspace, &asset)
        .unwrap()
        .is_none());
    assert!(!Fts5SearchIndex::open_read_only(&path)
        .unwrap()
        .contains_asset_projection(&workspace, &asset)
        .unwrap());
}

#[test]
fn completed_operation_replay_preserves_re_registered_same_hash_original() {
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let input =
        DeleteOriginalAssetInput::new("workspace-1", asset.as_str(), 1, "old-completed-delete")
            .unwrap();
    assert!(!runtime.delete(input.clone()).unwrap().replayed());
    assert_eq!(seed_asset(&temp.0), asset);
    drop(runtime);
    let reopened = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    assert!(reopened.delete(input).unwrap().replayed());
    let wire_replay = reopened.delete_for_assets(
        cabinet_desktop_shell::asset_original_deletion_presentation::DesktopOriginalDeletionCommandRequest {
            workspace_id: "workspace-1".into(), asset_id: asset.as_str().into(),
            expected_asset_version: 1, operation_id: "old-completed-delete".into(),
        },
    );
    assert!(wire_replay.ok && wire_replay.replayed && wire_replay.status == "Completed");
    assert_original_preserved(&temp.0, &asset);
}

#[cfg(unix)]
#[test]
fn redirected_original_is_preserved_and_exact_operation_retries_after_namespace_repair() {
    let temp = TempRoot::new();
    let foreign = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let path = object_path(&temp.0, &asset);
    let backup = temp.0.join("synthetic-held-original.bin");
    fs::rename(&path, &backup).unwrap();
    let foreign_path = foreign.0.join("foreign.bin");
    fs::write(&foreign_path, b"foreign bytes must survive").unwrap();
    std::os::unix::fs::symlink(&foreign_path, &path).unwrap();
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let input =
        DeleteOriginalAssetInput::new("workspace-1", asset.as_str(), 1, "redirect-delete").unwrap();
    assert_eq!(
        runtime.delete(input.clone()).unwrap_err(),
        "asset_original_delete.recovery_required"
    );
    assert!(fs::symlink_metadata(&path)
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(
        fs::read(&foreign_path).unwrap(),
        b"foreign bytes must survive"
    );
    fs::remove_file(&path).unwrap();
    fs::rename(backup, &path).unwrap();
    drop(runtime);
    let reopened = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    assert!(!reopened.delete(input).unwrap().replayed());
    assert!(!path.exists());
    assert_eq!(
        fs::read(foreign_path).unwrap(),
        b"foreign bytes must survive"
    );
}

fn assert_assets_referenced(runtime: &DesktopAssetOriginalDeletionRuntime, asset: &AssetId, documents: u64, canvases: u64) {
    use cabinet_desktop_shell::asset_original_deletion_presentation::{
        DesktopOriginalDeletionPreviewRequest, DesktopOriginalDeletionCommandRequest,
    };
    let preview = runtime.preview_for_assets(DesktopOriginalDeletionPreviewRequest {
        workspace_id: "workspace-1".into(), asset_id: asset.as_str().into(),
    });
    assert!(preview.ok && preview.status == "BlockedReferenced");
    let data = preview.data.unwrap();
    assert!(!data.can_delete);
    assert_eq!(data.document_references, documents);
    assert_eq!(data.canvas_references, canvases);
    let blocked = runtime.delete_for_assets(DesktopOriginalDeletionCommandRequest {
        workspace_id: "workspace-1".into(), asset_id: asset.as_str().into(),
        expected_asset_version: data.expected_asset_version, operation_id: "assets-blocked".into(),
    });
    assert!(!blocked.ok && !blocked.retryable && !blocked.replayed);
    assert_eq!(blocked.status, "BlockedReferenced");
}

fn assert_original_preserved(root: &PathBuf, asset: &AssetId) {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    assert_eq!(
        fs::read(object_path(root, asset)).unwrap(),
        b"isolated original deletion fixture"
    );
    assert!(DurableAssetMetadataCatalog::new(root.clone())
        .get(&workspace, asset)
        .unwrap()
        .is_some());
    assert!(
        Fts5SearchIndex::open_read_only(&root.join("search-projection.sqlite"))
            .unwrap()
            .contains_asset_projection(&workspace, asset)
            .unwrap()
    );
}

fn document_snapshot(root: &PathBuf) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fn visit(
        root: &PathBuf,
        path: &PathBuf,
        files: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>,
    ) {
        if !path.exists() {
            return;
        }
        let metadata = fs::symlink_metadata(path).unwrap();
        assert!(!metadata.file_type().is_symlink());
        if metadata.is_dir() {
            for entry in fs::read_dir(path).unwrap() {
                visit(root, &entry.unwrap().path(), files);
            }
        } else {
            assert!(metadata.is_file());
            files.insert(
                path.strip_prefix(root).unwrap().to_path_buf(),
                fs::read(path).unwrap(),
            );
        }
    }
    let mut files = std::collections::BTreeMap::new();
    for namespace in [
        "authoring-current",
        "authoring-versions",
        "authoring-current-version",
        "document-versions",
        "document-current-pointers",
    ] {
        visit(root, &root.join(namespace), &mut files);
    }
    files
}

fn seed_asset(root: &PathBuf) -> AssetId {
    seed_asset_bytes(root, b"isolated original deletion fixture")
}

#[test]
fn workspace_recovery_resumes_multiple_interrupted_operations_without_manual_retry() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    use cabinet_usecases::recover_original_asset_deletions::RecoverOriginalAssetDeletionsInput;
    let temp = TempRoot::new();
    let assets = [
        seed_asset_bytes(&temp.0, b"workspace recovery original A"),
        seed_asset_bytes(&temp.0, b"workspace recovery original B"),
    ];
    let path = temp.0.join("search-projection.sqlite");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER batch_recovery_failure BEFORE DELETE ON asset_projection_keys
         BEGIN SELECT RAISE(ABORT, 'synthetic interrupted batch'); END;",
        )
        .unwrap();
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    for (index, asset) in assets.iter().enumerate() {
        assert_eq!(
            runtime
                .delete(
                    DeleteOriginalAssetInput::new(
                        "workspace-1",
                        asset.as_str(),
                        1,
                        &format!("batch-delete-{index}")
                    )
                    .unwrap()
                )
                .unwrap_err(),
            "asset_original_delete.recovery_required"
        );
    }
    drop(runtime);
    let interrupted = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let pending = interrupted.recover_workspace(
        RecoverOriginalAssetDeletionsInput::new("workspace-1", 100).unwrap()).unwrap();
    assert_eq!(pending.completed(), 0);
    assert_eq!(pending.deferred(), 2);
    assert!(!pending.all_operations_completed(), "effect failure is not recovered success");
    assert_eq!(DurableAssetOriginalDeletionOperationRepository::new(temp.0.clone())
        .list_active(&WorkspaceId::new("workspace-1").unwrap(), 100).unwrap().len(), 2);
    drop(interrupted);
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch("DROP TRIGGER batch_recovery_failure")
        .unwrap();
    let reopened = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let result = reopened
        .recover_workspace(RecoverOriginalAssetDeletionsInput::new("workspace-1", 100).unwrap())
        .expect("automatic workspace recovery");
    assert_eq!(result.completed(), 2);
    assert_eq!(result.deferred(), 0);
    assert!(result.all_operations_completed());
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let journal = DurableAssetOriginalDeletionOperationRepository::new(temp.0.clone());
    assert!(journal.list_active(&workspace, 100).unwrap().is_empty());
    let catalog = DurableAssetMetadataCatalog::new(temp.0.clone());
    let search = Fts5SearchIndex::open_read_only(&path).unwrap();
    for asset in &assets {
        assert!(!object_path(&temp.0, asset).exists());
        assert!(catalog.get(&workspace, asset).unwrap().is_none());
        assert!(!search.contains_asset_projection(&workspace, asset).unwrap());
    }
    let repeated = reopened
        .recover_workspace(RecoverOriginalAssetDeletionsInput::new("workspace-1", 100).unwrap())
        .unwrap();
    assert_eq!(repeated.completed(), 0);
    assert!(repeated.all_operations_completed());
}

fn seed_asset_bytes(root: &PathBuf, bytes: &[u8]) -> AssetId {
    seed_workspace_asset(root, "workspace-1", bytes)
}

fn seed_workspace_asset(root: &PathBuf, workspace_name: &str, bytes: &[u8]) -> AssetId {
    let asset = AssetId::from_sha256_hex(&format!("{:x}", Sha256::digest(bytes))).unwrap();
    let metadata = AssetMetadata::new(
        asset.clone(),
        AssetFileName::new("fixture.txt").unwrap(),
        AssetMediaType::new("text/plain").unwrap(),
        bytes.len() as u64,
    )
    .unwrap();
    let record = AssetCatalogRecord::new(
        metadata,
        1,
        AssetPreviewCapability::Text,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap();
    let workspace = WorkspaceId::new(workspace_name).unwrap();
    DurableAssetMetadataCatalog::new(root.clone())
        .put(&workspace, record.clone())
        .unwrap();
    let path = workspace_object_path(root, workspace_name, &asset);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
    Fts5SearchIndex::open(&root.join("search-projection.sqlite"))
        .unwrap()
        .upsert_asset_projection(&workspace, record)
        .unwrap();
    asset
}

#[test]
fn workspace_recovery_limit_and_corrupt_journal_preserve_all_canonical_assets() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_domain::asset_original_deletion_operation::{AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState};
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    use cabinet_usecases::recover_original_asset_deletions::RecoverOriginalAssetDeletionsInput;
    let temp = TempRoot::new();
    let first = seed_asset(&temp.0);
    let second = seed_asset_bytes(&temp.0, b"independent recovery asset");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let mut journal = DurableAssetOriginalDeletionOperationRepository::new(temp.0.clone());
    for (asset, id) in [(&first, "limited-first"), (&second, "limited-second")] {
        journal.reserve(AssetOriginalDeletionOperation::restore(
            AssetOriginalDeletionOperationId::new(id).unwrap(), workspace.clone(),
            asset.clone(), 1, AssetOriginalDeletionState::Reserving, None,
        ).unwrap()).unwrap();
    }
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    assert_eq!(runtime.recover_workspace(
        RecoverOriginalAssetDeletionsInput::new("workspace-1", 1).unwrap()).unwrap_err(),
        "asset_original_deletion_repository.limit_exceeded");
    assert_eq!(runtime.recover_startup(1).unwrap_err(),
        "asset_original_deletion_repository.limit_exceeded");
    assert_original_preserved(&temp.0, &first);
    assert!(object_path(&temp.0, &second).is_file());
    assert_eq!(journal.list_active(&workspace, 100).unwrap().len(), 2);
    let record = temp.0.join("operations/asset-original-deletion/records")
        .join(format!("{:x}", Sha256::digest(b"workspace-1")))
        .join(format!("{:x}.delete", Sha256::digest(b"limited-second")));
    assert!(record.is_file(), "actual operation record");
    fs::write(&record, b"synthetic malformed journal").unwrap();
    assert_eq!(runtime.recover_workspace(
        RecoverOriginalAssetDeletionsInput::new("workspace-1", 100).unwrap()).unwrap_err(),
        "asset_original_deletion_repository.corrupted");
    assert_eq!(runtime.recover_startup(100).unwrap_err(),
        "asset_original_deletion_repository.corrupted");
    assert_original_preserved(&temp.0, &first);
    assert!(object_path(&temp.0, &second).is_file());
    assert!(DurableAssetMetadataCatalog::new(temp.0.clone()).get(&workspace, &second).unwrap().is_some());
    assert!(Fts5SearchIndex::open_read_only(&temp.0.join("search-projection.sqlite")).unwrap()
        .contains_asset_projection(&workspace, &second).unwrap());
    assert_eq!(fs::read(record).unwrap(), b"synthetic malformed journal");
}

#[test]
fn workspace_recovery_busy_admission_precedes_missing_search_index() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    use cabinet_usecases::recover_original_asset_deletions::RecoverOriginalAssetDeletionsInput;
    let temp = TempRoot::new();
    let claims = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let lease = claims.acquire(&WorkspaceId::new("workspace-1").unwrap()).unwrap();
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    assert_eq!(runtime.recover_workspace(
        RecoverOriginalAssetDeletionsInput::new("workspace-1", 100).unwrap()).unwrap_err(),
        "workspace_mutation_claim.conflict");
    assert_eq!(runtime.recover_startup(100).unwrap_err(), "workspace_mutation_claim.conflict");
    assert!(!temp.0.join("search-projection.sqlite").exists());
    drop(lease);
}

fn object_path(root: &PathBuf, asset: &AssetId) -> PathBuf {
    workspace_object_path(root, "workspace-1", asset)
}

fn workspace_object_path(root: &PathBuf, workspace_name: &str, asset: &AssetId) -> PathBuf {
    let workspace: String = workspace_name.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    root.join("assets/objects")
        .join(workspace)
        .join(&asset.as_str()[..2])
        .join(format!("{}.bin", asset.as_str()))
}

#[test]
fn startup_recovery_discovers_all_journal_only_workspaces_after_originals_are_removed() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    let temp = TempRoot::new();
    let originals = [
        ("workspace-1", seed_workspace_asset(&temp.0, "workspace-1", b"startup workspace A")),
        ("workspace-2", seed_workspace_asset(&temp.0, "workspace-2", b"startup workspace B")),
    ];
    let path = temp.0.join("search-projection.sqlite");
    rusqlite::Connection::open(&path).unwrap().execute_batch(
        "CREATE TRIGGER startup_recovery_failure BEFORE DELETE ON asset_projection_keys
         BEGIN SELECT RAISE(ABORT, 'synthetic startup interruption'); END;",
    ).unwrap();
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    for (index, (workspace_name, asset)) in originals.iter().enumerate() {
        assert_eq!(runtime.delete(DeleteOriginalAssetInput::new(
            workspace_name, asset.as_str(), 1, &format!("startup-delete-{index}"),
        ).unwrap()).unwrap_err(), "asset_original_delete.recovery_required");
        assert!(!workspace_object_path(&temp.0, workspace_name, asset).exists());
        assert!(DurableAssetMetadataCatalog::new(temp.0.clone())
            .get(&WorkspaceId::new(*workspace_name).unwrap(), asset).unwrap().is_none());
    }
    drop(runtime);
    let interrupted = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let incomplete = interrupted.recover_startup(100).unwrap();
    assert_eq!(incomplete.completed(), 0);
    assert_eq!(incomplete.deferred(), 2);
    assert!(!incomplete.all_operations_completed());
    drop(interrupted);
    rusqlite::Connection::open(&path).unwrap()
        .execute_batch("DROP TRIGGER startup_recovery_failure").unwrap();
    let reopened = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let result = reopened.recover_startup(100).expect("all journal-only workspaces recover");
    assert_eq!(result.completed(), 2);
    assert_eq!(result.deferred(), 0);
    assert!(result.all_operations_completed());
    let search = Fts5SearchIndex::open_read_only(&path).unwrap();
    for (workspace_name, asset) in &originals {
        let workspace = WorkspaceId::new(*workspace_name).unwrap();
        assert!(DurableAssetOriginalDeletionOperationRepository::new(temp.0.clone())
            .list_active(&workspace, 100).unwrap().is_empty());
        assert!(!search.contains_asset_projection(&workspace, asset).unwrap());
    }
    assert_eq!(reopened.recover_startup(100).unwrap().completed(), 0);
}

#[test]
fn empty_startup_is_complete_without_initializing_search_and_rejects_invalid_limit() {
    let temp = TempRoot::new();
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    assert_eq!(runtime.recover_startup(0).unwrap_err(), "asset_original_deletion_repository.invalid_limit");
    let empty = runtime.recover_startup(100).unwrap();
    assert_eq!(empty.completed(), 0);
    assert!(empty.all_operations_completed());
    assert!(!temp.0.join("search-projection.sqlite").exists());
}

#[cfg(unix)]
#[test]
fn startup_recovery_rejects_redirected_journal_without_touching_foreign_bytes() {
    let temp = TempRoot::new();
    let foreign = TempRoot::new();
    let asset = seed_asset(&temp.0);
    fs::write(foreign.0.join("preserved"), b"foreign bytes").unwrap();
    let operation_root = temp.0.join("operations/asset-original-deletion");
    fs::create_dir_all(&operation_root).unwrap();
    std::os::unix::fs::symlink(&foreign.0, operation_root.join("records")).unwrap();
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    assert_eq!(runtime.recover_startup(100).unwrap_err(), "asset_original_deletion_repository.corrupted");
    assert_original_preserved(&temp.0, &asset);
    assert_eq!(fs::read(foreign.0.join("preserved")).unwrap(), b"foreign bytes");
    assert_eq!(fs::read_dir(&foreign.0).unwrap().count(), 1);
}

#[test]
fn main_bootstrap_calls_original_recovery_before_migration_and_projection() {
    let source = include_str!("../src/main.rs");
    let bootstrap = &source[source.find("fn run_tauri_app(").unwrap()..];
    let recovery = bootstrap.find(".recover_startup(DEFAULT_ASSET_ORIGINAL_DELETION_RECOVERY_LIMIT)").unwrap();
    assert!(recovery < bootstrap.find("LocalDocumentStoreMigration::new(app_data_dir.clone()").unwrap());
    assert!(recovery < bootstrap.find("DesktopProjectionRuntime::open_or_recover(").unwrap());
    assert!(bootstrap.contains("if !original_recovery.all_operations_completed()"));
    assert!(bootstrap.contains("ASSET_ORIGINAL_DELETION_STARTUP_RECOVERY_REQUIRED"));
}

#[test]
fn deleted_original_blocks_historical_attachment_restore_without_current_or_history_writes() {
    use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
    use cabinet_domain::document::DocumentId;
    use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
    use cabinet_desktop_shell::{DesktopDocumentAttachmentMutationRuntime,
        DesktopDocumentAttachmentMutationRequestDto, DesktopDocumentAuthoringRuntime,
        DesktopDocumentAuthoringRequestDto};
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let initial = create_deletion_document(&temp.0);
    let attachments = DesktopDocumentAttachmentMutationRuntime::new(temp.0.clone(), 4096).unwrap();
    let linked = attachments.execute(DesktopDocumentAttachmentMutationRequestDto::Link {
        operation_id: "d1-link".into(), workspace_id: "workspace-1".into(),
        document_id: "doc-life".into(), expected_current_version_token: initial,
        asset_id: asset.as_str().into(), label: "자료".into(),
    });
    assert!(linked.ok, "actual revisioned link: {linked:?}");
    let target = deletion_document_version(&temp.0);
    let unlinked = attachments.execute(DesktopDocumentAttachmentMutationRequestDto::Unlink {
        operation_id: "d1-unlink".into(), workspace_id: "workspace-1".into(),
        document_id: "doc-life".into(), expected_current_version_token: target.clone(),
        asset_id: asset.as_str().into(),
    });
    assert!(unlinked.ok, "actual revisioned unlink: {unlinked:?}");
    let current = deletion_document_version(&temp.0);
    let before = document_snapshot(&temp.0);
    let deletion = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    assert!(deletion.preview(PreviewOriginalAssetDeletionInput::new("workspace-1", asset.as_str()).unwrap())
        .unwrap().deletion_allowed());
    deletion.delete(DeleteOriginalAssetInput::new("workspace-1", asset.as_str(), 1, "d1-delete").unwrap()).unwrap();
    assert!(!object_path(&temp.0, &asset).exists());
    assert_eq!(document_snapshot(&temp.0), before, "original deletion preserves current/history");
    drop(attachments);
    for _ in 0..2 {
        let authoring = DesktopDocumentAuthoringRuntime::new(temp.0.clone(), 4096).unwrap();
        let preview = authoring.execute(DesktopDocumentAuthoringRequestDto::PreviewRestore {
            workspace_id: "workspace-1".into(), document_id: "doc-life".into(),
            target_version_id: target.clone(),
        });
        assert!(preview.ok, "advisory blocked preview: {preview:?}");
        let data = preview.data.unwrap();
        assert_eq!(data.can_restore, Some(false));
        assert_eq!(data.missing_asset_labels, vec!["자료"]);
        let blocked = authoring.execute(DesktopDocumentAuthoringRequestDto::Restore {
            operation_id: "d1-blocked-restore".into(), workspace_id: "workspace-1".into(),
            document_id: "doc-life".into(), target_version_id: target.clone(),
            expected_current_version_id: current.clone(), author: "local-user".into(), summary: "Restore".into(),
        });
        assert!(!blocked.ok);
        assert_eq!(blocked.error_code.as_deref(), Some("DOCUMENT_RESTORE_MISSING_DEPENDENCY"));
        assert!(!blocked.retryable);
        assert_eq!(document_snapshot(&temp.0), before, "blocked restore appends no version and changes no current bytes");
        assert_eq!(deletion_document_version(&temp.0), current);
        assert!(DurableAssetAssociationCatalog::new(temp.0.clone()).list_assets(
            &WorkspaceId::new("workspace-1").unwrap(), &DocumentId::new("doc-life").unwrap(), 100,
        ).unwrap().is_empty());
    }
}

#[test]
fn backup_after_original_deletion_excludes_bytes_and_preserves_old_export_and_independent_asset() {
    use cabinet_desktop_shell::{DesktopBackupRecoveryRuntime, DesktopBackupPackageRequestDto};
    use cabinet_desktop_shell::{DesktopDocumentAttachmentMutationRuntime, DesktopDocumentAttachmentMutationRequestDto};
    let temp = TempRoot::new();
    let deleted_bytes = b"D1 original that must leave future backup";
    let kept_bytes = b"D1 independent original that must remain";
    let deleted = seed_asset_bytes(&temp.0, deleted_bytes);
    let kept = seed_asset_bytes(&temp.0, kept_bytes);
    let initial = create_deletion_document(&temp.0);
    let associations = DesktopDocumentAttachmentMutationRuntime::new(temp.0.clone(), 4096).unwrap();
    assert!(associations.execute(DesktopDocumentAttachmentMutationRequestDto::Link {
        operation_id: "backup-link".into(), workspace_id: "workspace-1".into(), document_id: "doc-life".into(),
        expected_current_version_token: initial, asset_id: deleted.as_str().into(), label: "이력 자료".into(),
    }).ok);
    let historical_attachment_version = deletion_document_version(&temp.0);
    assert!(associations.execute(DesktopDocumentAttachmentMutationRequestDto::Unlink {
        operation_id: "backup-unlink".into(), workspace_id: "workspace-1".into(), document_id: "doc-life".into(),
        expected_current_version_token: historical_attachment_version.clone(), asset_id: deleted.as_str().into(),
    }).ok);
    drop(associations);
    let backup = DesktopBackupRecoveryRuntime::new(temp.0.clone(), 10_000, 1024 * 1024 * 1024).unwrap();
    let old = backup.create(DesktopBackupPackageRequestDto { workspace_id: "workspace-1".into(), package_id: "d1-before".into() });
    assert!(old.ok, "old backup: {old:?}");
    let package_path = |id: &str| temp.0.join("backup-packages")
        .join(hex_fixture("workspace-1")).join(hex_fixture(id));
    let old_path = package_path("d1-before");
    let old_files = fixture_files(&old_path);
    assert!(old_files.values().any(|bytes| bytes == deleted_bytes), "old backup really contains original bytes");
    assert!(old_files.values().any(|bytes| bytes == kept_bytes));
    let documents = document_snapshot(&temp.0);
    DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap().delete(
        DeleteOriginalAssetInput::new("workspace-1", deleted.as_str(), 1, "d1-backup-delete").unwrap(),
    ).unwrap();
    drop(backup);
    let reopened = DesktopBackupRecoveryRuntime::new(temp.0.clone(), 10_000, 1024 * 1024 * 1024).unwrap();
    let fresh = reopened.create(DesktopBackupPackageRequestDto { workspace_id: "workspace-1".into(), package_id: "d1-after".into() });
    assert!(fresh.ok, "future backup: {fresh:?}");
    let new_files = fixture_files(&package_path("d1-after"));
    assert!(!new_files.keys().any(|path| path.file_name().and_then(|n| n.to_str()) == Some(&format!("{}.bin", deleted.as_str()))));
    assert!(!new_files.values().any(|bytes| bytes == deleted_bytes));
    assert!(new_files.values().any(|bytes| bytes == kept_bytes));
    assert!(new_files.values().any(|bytes| std::str::from_utf8(bytes)
        .is_ok_and(|text| text.contains(deleted.as_str()))),
        "history still refers to the deleted asset; excluding bytes must not erase retained history");
    assert_eq!(fixture_files(&old_path), old_files, "old export remains byte-stable");
    assert_eq!(fs::read(object_path(&temp.0, &kept)).unwrap(), kept_bytes);
    assert_eq!(document_snapshot(&temp.0), documents);
    assert!(!object_path(&temp.0, &deleted).exists());
    assert!(Fts5SearchIndex::open_read_only(&temp.0.join("search-projection.sqlite")).unwrap()
        .contains_asset_projection(&WorkspaceId::new("workspace-1").unwrap(), &kept).unwrap());
}

fn create_deletion_document(root: &PathBuf) -> String {
    use cabinet_desktop_shell::{DesktopDocumentMutationRuntime, DesktopDocumentMutationRequestDto};
    let created = DesktopDocumentMutationRuntime::new(root.clone(), 4096).unwrap().execute(
        DesktopDocumentMutationRequestDto::Create {
            operation_id: "d1-create".into(), workspace_id: "workspace-1".into(), document_id: "doc-life".into(),
            body: "# D1 문서\n보존할 본문\n".into(), author: "local-user".into(), summary: "Create".into(),
        },
    );
    assert!(created.ok, "create: {created:?}");
    created.data.unwrap().current_version_id
}

fn deletion_document_version(root: &PathBuf) -> String {
    use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
    use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
    LocalCurrentDocumentVersionPointer::new(root.join("document-current-pointers"))
        .load_current_version(&WorkspaceId::new("workspace-1").unwrap(),
            &cabinet_domain::document::DocumentId::new("doc-life").unwrap()).unwrap().unwrap().as_str().into()
}

fn hex_fixture(value: &str) -> String { value.as_bytes().iter().map(|b| format!("{b:02x}")).collect() }

fn fixture_files(root: &PathBuf) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fn collect(root: &PathBuf, path: &PathBuf, files: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
        let metadata = fs::symlink_metadata(path).unwrap();
        assert!(!metadata.file_type().is_symlink());
        if metadata.is_dir() {
            for entry in fs::read_dir(path).unwrap() { collect(root, &entry.unwrap().path(), files); }
        } else {
            assert!(metadata.is_file());
            files.insert(path.strip_prefix(root).unwrap().into(), fs::read(path).unwrap());
        }
    }
    let mut files = std::collections::BTreeMap::new();
    collect(root, root, &mut files);
    files
}

#[test]
fn assets_preview_exposes_backend_eligibility_without_internal_identity_or_paths() {
    use cabinet_desktop_shell::asset_original_deletion_presentation::DesktopOriginalDeletionPreviewRequest;
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let result = runtime.preview_for_assets(DesktopOriginalDeletionPreviewRequest {
        workspace_id: "workspace-1".into(), asset_id: asset.as_str().into(),
    });
    assert!(result.ok, "Assets advisory preview: {result:?}");
    assert_eq!(result.status, "PreviewReady");
    let data = result.data.as_ref().unwrap();
    assert_eq!(data.file_name, "fixture.txt");
    assert_eq!(data.expected_asset_version, 1);
    assert!(data.can_delete);
    assert_eq!(data.document_references, 0);
    assert_eq!(data.canvas_references, 0);
    let wire = serde_json::to_string(&result).unwrap();
    assert!(!wire.contains(asset.as_str()));
    assert!(!wire.contains(temp.0.to_str().unwrap()));
    assert!(object_path(&temp.0, &asset).is_file());
}

#[test]
fn assets_command_uses_guarded_runtime_and_reports_replayed_completion() {
    use cabinet_desktop_shell::asset_original_deletion_presentation::DesktopOriginalDeletionCommandRequest;
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let request = DesktopOriginalDeletionCommandRequest { workspace_id: "workspace-1".into(),
        asset_id: asset.as_str().into(), expected_asset_version: 1, operation_id: "assets-delete".into() };
    let result = runtime.delete_for_assets(request.clone());
    assert!(result.ok, "Assets guarded command: {result:?}");
    assert_eq!(result.status, "Completed");
    assert!(!result.replayed);
    assert!(!object_path(&temp.0, &asset).exists());
    assert!(runtime.delete_for_assets(request).replayed);
    let wire = serde_json::to_string(&result).unwrap();
    assert!(!wire.contains(asset.as_str()));
    assert!(!wire.contains("assets-delete"));
}

#[test]
fn assets_failure_responses_preserve_guards_and_resume_partial_failure() {
    use cabinet_desktop_shell::asset_original_deletion_presentation::{
        DesktopOriginalDeletionCommandRequest as Command, DesktopOriginalDeletionPreviewRequest as Preview,
    };
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let temp = TempRoot::new();
    let asset = seed_asset(&temp.0);
    let runtime = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let request = Command { workspace_id: "workspace-1".into(), asset_id: asset.as_str().into(),
        expected_asset_version: 1, operation_id: "assets-failure".into() };
    let mut stale = request.clone();
    stale.expected_asset_version = 2;
    let conflict = runtime.delete_for_assets(stale);
    assert!(!conflict.ok && !conflict.retryable && !conflict.replayed);
    assert_eq!(conflict.status, "Conflict");
    assert_original_preserved(&temp.0, &asset);
    let claims = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let lease = claims.acquire(&WorkspaceId::new("workspace-1").unwrap()).unwrap();
    let busy = runtime.delete_for_assets(request.clone());
    assert!(!busy.ok && busy.retryable);
    assert_eq!(busy.status, "Busy");
    let busy_preview = runtime.preview_for_assets(Preview { workspace_id: "workspace-1".into(), asset_id: asset.as_str().into() });
    assert!(!busy_preview.ok && busy_preview.data.is_none() && busy_preview.retryable);
    assert_eq!(busy_preview.status, "Busy");
    let mut invalid = request.clone();
    invalid.expected_asset_version = 0;
    let invalid = runtime.delete_for_assets(invalid);
    assert!(!invalid.ok && !invalid.retryable);
    assert_eq!(invalid.error_code, Some("asset_original_delete.invalid_input"));
    drop(lease);
    assert_original_preserved(&temp.0, &asset);
    assert!(serde_json::from_value::<Command>(serde_json::json!({
        "workspaceId": "workspace-1", "assetId": asset.as_str(), "expectedAssetVersion": 1,
        "operationId": "assets-failure", "confirmed": true,
    })).is_err(), "unknown fields do not bypass boundary validation");
    let path = temp.0.join("search-projection.sqlite");
    rusqlite::Connection::open(&path).unwrap().execute_batch(
        "CREATE TRIGGER assets_failure BEFORE DELETE ON asset_projection_keys
         BEGIN SELECT RAISE(ABORT, 'synthetic Assets failure'); END;",
    ).unwrap();
    let interrupted = runtime.delete_for_assets(request.clone());
    assert!(!interrupted.ok && interrupted.retryable && !interrupted.replayed);
    assert_eq!(interrupted.status, "RecoveryRequired");
    assert!(!object_path(&temp.0, &asset).exists());
    let wire = serde_json::to_string(&interrupted).unwrap();
    assert!(!wire.contains(asset.as_str()) && !wire.contains("assets-failure") && !wire.contains(temp.0.to_str().unwrap()));
    rusqlite::Connection::open(path).unwrap().execute_batch("DROP TRIGGER assets_failure").unwrap();
    let reopened = DesktopAssetOriginalDeletionRuntime::new(temp.0.clone()).unwrap();
    let resumed = reopened.delete_for_assets(request.clone());
    assert!(resumed.ok && resumed.status == "Completed" && !resumed.replayed);
    assert!(reopened.delete_for_assets(request).replayed);
}

#[test]
fn assets_tauri_commands_are_registered_with_bootstrap_owned_runtime() {
    let source = include_str!("../src/main.rs");
    assert!(source.contains("fn preview_desktop_asset_original_deletion("));
    assert!(source.contains("fn delete_desktop_asset_original("));
    let handlers = &source[source.find(".invoke_handler(tauri::generate_handler![").unwrap()..];
    assert!(handlers.contains("preview_desktop_asset_original_deletion,"));
    assert!(handlers.contains("delete_desktop_asset_original,"));
    assert!(source.contains("app.manage(original_deletion_runtime)"));
}

struct TempRoot(PathBuf);
impl TempRoot {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "cabinet-original-deletion-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
