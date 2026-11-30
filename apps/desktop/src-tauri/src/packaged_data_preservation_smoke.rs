use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use cabinet_adapters::durable_local_graph_projection::DurableLocalGraphProjectionStore;
use cabinet_desktop_shell::{
    DesktopAssetDetailRequestDto, DesktopAssetImportRequestDto, DesktopAssetImportSelectionRuntime,
    DesktopBackupOperationRequestDto, DesktopBackupPackageRequestDto, DesktopBackupRecoveryRuntime,
    DesktopCanvasNodeDto, DesktopCanvasRequestDto, DesktopCanvasRuntime, DesktopDocumentAssetsRuntime,
    DesktopDocumentAttachmentMutationRequestDto, DesktopDocumentAttachmentMutationRuntime,
    DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime,
    DesktopDocumentMutationRequestDto, DesktopDocumentMutationRuntime,
    DesktopDocumentQueryRequestDto, DesktopDocumentQueryRuntime, DesktopDocumentSearchRequestDto,
    DesktopDocumentSearchRuntime, DesktopLocalCommandPayloadDto, DesktopLocalCommandRequestDto,
    DesktopProjectionRuntime, DesktopRestoreConfirmRequestDto,
    DesktopRevisionGuardedAssetImportRequestDto,
};
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId};
use cabinet_domain::graph::GraphEdgeKind;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::graph_projection::GraphProjectionStore;

const WORKSPACE: &str = "packaged-preservation-workspace";
const DOCUMENT_ONE: &str = "packaged-preservation-document-one";
const DOCUMENT_TWO: &str = "packaged-preservation-document-two";
const BODY_LIMIT: usize = 4 * 1024 * 1024;
const ASSET_BYTES: &[u8] = b"%PDF-1.4\nsynthetic packaged shared asset\n";
const FIXTURE_FINGERPRINT: &str = "shared-attachment-delete-restore-backup-v2";
const PROFILE_PREFIX: &str = "cabinet-package-preservation-";

type SmokeResult<T = ()> = Result<T, &'static str>;

pub fn run_initial(profile: &Path) -> SmokeResult {
    validate_profile(profile)?;
    if fs::read_dir(profile)
        .map_err(|_| "PROFILE_UNAVAILABLE")?
        .next()
        .is_some()
    {
        return Err("PROFILE_NOT_EMPTY");
    }

    let app_data = profile.join("app-data");
    fs::create_dir_all(&app_data).map_err(|_| "PROFILE_UNAVAILABLE")?;
    let documents = DesktopDocumentMutationRuntime::new(app_data.clone(), BODY_LIMIT)
        .map_err(|_| "DOCUMENT_RUNTIME_UNAVAILABLE")?;
    let first_initial = create_document(
        &documents,
        DOCUMENT_ONE,
        "# Packaged first document\nShared attachment history.\n",
        "packaged-preservation-create-first",
    )?;
    let second_initial = create_document(
        &documents,
        DOCUMENT_TWO,
        "# Packaged second document\nKeeps the shared attachment.\n",
        "packaged-preservation-create-second",
    )?;

    let source = SmokeSource::new(profile)?;
    let import_runtime = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        app_data.clone(),
        WORKSPACE,
        4,
        DocumentBodyPolicy::new(BODY_LIMIT).map_err(|_| "BODY_POLICY_INVALID")?,
    )
    .map_err(|_| "ASSET_IMPORT_RUNTIME_UNAVAILABLE")?;
    let selected = import_runtime.register_selected_paths(vec![source.path.clone()]);
    let handle = selected
        .data
        .and_then(|selection| selection.files.into_iter().next())
        .map(|file| file.handle)
        .ok_or("ASSET_SELECTION_FAILED")?;
    let imported =
        import_runtime.import_revision_guarded(DesktopRevisionGuardedAssetImportRequestDto {
            import: DesktopAssetImportRequestDto {
                workspace_id: WORKSPACE.into(),
                document_id: DOCUMENT_ONE.into(),
                handle,
                label: "Shared specification".into(),
            },
            attachment_operation_id: "packaged-preservation-import-link".into(),
            expected_current_version_token: first_initial,
        });
    if !imported.ok || imported.state.as_deref() != Some("completed") {
        return Err("ASSET_IMPORT_FAILED");
    }
    let asset_id = imported.asset_id.ok_or("ASSET_ID_MISSING")?;
    let attached_version = current_version(&app_data, DOCUMENT_ONE)?;

    let attachments = DesktopDocumentAttachmentMutationRuntime::new(app_data.clone(), BODY_LIMIT)
        .map_err(|_| "ATTACHMENT_RUNTIME_UNAVAILABLE")?;
    let linked = attachments.execute(DesktopDocumentAttachmentMutationRequestDto::Link {
        operation_id: "packaged-preservation-link-second".into(),
        workspace_id: WORKSPACE.into(),
        document_id: DOCUMENT_TWO.into(),
        expected_current_version_token: second_initial,
        asset_id: asset_id.clone(),
        label: "Shared specification".into(),
    });
    if !linked.ok {
        return Err("SECOND_DOCUMENT_LINK_FAILED");
    }

    create_canvas(&app_data, &asset_id)?;
    let unlinked = attachments.execute(DesktopDocumentAttachmentMutationRequestDto::Unlink {
        operation_id: "packaged-preservation-unlink-first".into(),
        workspace_id: WORKSPACE.into(),
        document_id: DOCUMENT_ONE.into(),
        expected_current_version_token: current_version(&app_data, DOCUMENT_ONE)?,
        asset_id,
    });
    if !unlinked.ok {
        return Err("FIRST_DOCUMENT_UNLINK_FAILED");
    }

    let authoring = DesktopDocumentAuthoringRuntime::new(app_data.clone(), BODY_LIMIT)
        .map_err(|_| "AUTHORING_RUNTIME_UNAVAILABLE")?;
    let unlinked_version = current_version(&app_data, DOCUMENT_ONE)?;
    let restored = authoring.execute(DesktopDocumentAuthoringRequestDto::Restore {
        operation_id: "packaged-preservation-restore-first".into(),
        workspace_id: WORKSPACE.into(),
        document_id: DOCUMENT_ONE.into(),
        target_version_id: attached_version,
        expected_current_version_id: unlinked_version,
        author: "local-user".into(),
        summary: "Packaged shared attachment restore".into(),
    });
    if !restored.ok {
        return Err("DOCUMENT_RESTORE_FAILED");
    }

    DesktopProjectionRuntime::new(app_data.clone(), BODY_LIMIT, 20, 3)
        .map_err(|_| "PROJECTION_RUNTIME_UNAVAILABLE")?
        .run_once()
        .ok
        .then_some(())
        .ok_or("PROJECTION_HANDOFF_FAILED")?;

    let backup = DesktopBackupRecoveryRuntime::new(app_data.clone(), 100_000, 1024 * 1024 * 1024)
        .map_err(|_| "BACKUP_RUNTIME_UNAVAILABLE")?;
    let backup_request = DesktopBackupOperationRequestDto {
        workspace_id: WORKSPACE.into(),
        operation_id: "packaged-preservation-backup".into(),
    };
    if backup.start_operation(backup_request.clone()).state != "Queued"
        || backup.run_operation(backup_request).state != "Completed"
    {
        return Err("WORKSPACE_BACKUP_FAILED");
    }
    let preview = backup.preview(DesktopBackupPackageRequestDto {
        workspace_id: WORKSPACE.into(),
        package_id: "packaged-preservation-backup".into(),
    });
    if !preview.ok || preview.confirmation_ready != Some(true) {
        return Err("BACKUP_PACKAGE_INVALID");
    }

    drop(backup);
    drop(authoring);
    drop(attachments);
    drop(import_runtime);
    drop(documents);
    remove_authoritative_workspace_data(&app_data)?;

    let reopened_backup =
        DesktopBackupRecoveryRuntime::new(app_data.clone(), 100_000, 1024 * 1024 * 1024)
            .map_err(|_| "BACKUP_RUNTIME_UNAVAILABLE")?;
    let restore_request = DesktopRestoreConfirmRequestDto {
        workspace_id: WORKSPACE.into(),
        package_id: "packaged-preservation-backup".into(),
        operation_id: "packaged-preservation-workspace-restore".into(),
        confirmed: true,
    };
    if reopened_backup
        .start_restore_operation(restore_request.clone())
        .state
        != "Staging"
    {
        return Err("WORKSPACE_RESTORE_NOT_STARTED");
    }
    let restored_workspace = reopened_backup.run_restore_operation(restore_request);
    if !restored_workspace.ok || restored_workspace.state != "Completed" {
        return Err("WORKSPACE_RESTORE_FAILED");
    }
    drop(reopened_backup);

    verify_preserved_state(&app_data)?;
    delete_first_document_and_drain_projections(&app_data)?;
    drop(source);

    println!("packaged_data_preservation=passed fixture_fingerprint={FIXTURE_FINGERPRINT} delete_current_absent=true history_preserved=true shared_asset_preserved=true projection_drained=true");
    Ok(())
}

pub fn verify_restart(profile: &Path) -> SmokeResult {
    validate_profile(profile)?;
    let app_data = profile.join("app-data");
    verify_deleted_state(&app_data)?;
    println!("packaged_data_preservation_restart=passed fixture_fingerprint={FIXTURE_FINGERPRINT} delete_current_absent=true history_preserved=true shared_asset_preserved=true projection_drained=true");
    Ok(())
}

fn delete_first_document_and_drain_projections(app_data: &Path) -> SmokeResult {
    let mutations = DesktopDocumentMutationRuntime::new(app_data.to_path_buf(), BODY_LIMIT)
        .map_err(|_| "DOCUMENT_RUNTIME_UNAVAILABLE")?;
    let deleted = mutations.execute(DesktopDocumentMutationRequestDto::Delete {
        workspace_id: WORKSPACE.into(),
        document_id: DOCUMENT_ONE.into(),
        expected_current_version_id: current_version(app_data, DOCUMENT_ONE)?,
    });
    if !deleted.ok || deleted.data.as_ref().map(|data| data.kind.as_str()) != Some("deleted") {
        return Err("DOCUMENT_DELETE_FAILED");
    }
    drop(mutations);

    let projections = DesktopProjectionRuntime::new(app_data.to_path_buf(), BODY_LIMIT, 20, 3)
        .map_err(|_| "PROJECTION_RUNTIME_UNAVAILABLE")?;
    let mut processed = 0;
    let mut drained = false;
    for _ in 0..10 {
        let result = projections.run_once();
        if !result.ok || result.failed_count != 0 || result.retry_scheduled_count != 0 {
            return Err("DELETE_PROJECTION_DRAIN_FAILED");
        }
        processed += result.ready_count;
        if result.ready_count == 0 {
            drained = true;
            break;
        }
    }
    if !drained || processed == 0 {
        return Err("DELETE_PROJECTION_DRAIN_INCOMPLETE");
    }
    drop(projections);

    verify_deleted_state(app_data)
}

fn verify_deleted_state(app_data: &Path) -> SmokeResult {
    let query = DesktopDocumentQueryRuntime::new(app_data.to_path_buf(), BODY_LIMIT)
        .map_err(|_| "DOCUMENT_QUERY_UNAVAILABLE")?;
    let deleted_current = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: WORKSPACE.into(),
        document_id: DOCUMENT_ONE.into(),
    });
    if deleted_current.ok
        || deleted_current.error_code.as_deref() != Some("DOCUMENT_QUERY_NOT_FOUND")
    {
        return Err("DELETED_DOCUMENT_CURRENT_REAPPEARED");
    }
    let first_history = history(&query, DOCUMENT_ONE)?;
    if first_history.len() != 4 {
        return Err("DELETED_DOCUMENT_HISTORY_MISMATCH");
    }

    let second = current(&query, DOCUMENT_TWO)?;
    if second.body.as_deref()
        != Some("# Packaged second document\nKeeps the shared attachment.\n")
        || second.current_version_token.is_none()
        || history(&query, DOCUMENT_TWO)?.len() != 2
    {
        return Err("SURVIVING_DOCUMENT_MISMATCH");
    }
    let search = DesktopDocumentSearchRuntime::new(
        app_data.to_path_buf(),
        DocumentBodyPolicy::new(BODY_LIMIT).map_err(|_| "SEARCH_BODY_POLICY_INVALID")?,
    )
    .map_err(|_| "DOCUMENT_SEARCH_UNAVAILABLE")?;
    let surviving_search = search.execute(DesktopDocumentSearchRequestDto {
        workspace_id: WORKSPACE.into(),
        text: "Keeps".into(),
        limit: 20,
    });
    let deleted_search = search.execute(DesktopDocumentSearchRequestDto {
        workspace_id: WORKSPACE.into(),
        text: "First".into(),
        limit: 20,
    });
    if !surviving_search.ok {
        return Err("RESTARTED_SURVIVING_SEARCH_UNAVAILABLE");
    }
    if !surviving_search.data.is_some_and(|data| {
        data.results
            .iter()
            .any(|result| result.document_id == DOCUMENT_TWO)
    }) {
        return Err("RESTARTED_SURVIVING_SEARCH_MISSING");
    }
    if !deleted_search.ok {
        return Err("RESTARTED_DELETED_SEARCH_UNAVAILABLE");
    }
    if deleted_search.data.is_some_and(|data| {
        data.results
            .iter()
            .any(|result| result.document_id == DOCUMENT_ONE)
    }) {
        return Err("DELETED_DOCUMENT_SEARCH_REAPPEARED");
    }

    let asset_runtime = DesktopDocumentAssetsRuntime::new(app_data.to_path_buf(), BODY_LIMIT)
        .map_err(|_| "DOCUMENT_ASSETS_UNAVAILABLE")?;
    let second_assets = document_assets(&asset_runtime, DOCUMENT_TWO)?;
    if second_assets.len() != 1 {
        return Err("SHARED_ASSET_ASSOCIATION_MISSING");
    }
    let asset_id = second_assets.first().ok_or("SHARED_ASSET_ASSOCIATION_MISSING")?;
    let detail_response = asset_runtime.detail(DesktopAssetDetailRequestDto {
        workspace_id: WORKSPACE.into(),
        asset_id: asset_id.clone(),
    });
    let detail = detail_response.data.ok_or("SHARED_ASSET_METADATA_MISSING")?;
    if !detail_response.ok
        || detail.byte_size != ASSET_BYTES.len() as u64
        || !detail.linked_document_ids.iter().any(|id| id == DOCUMENT_TWO)
        || !detail.linked_documents.iter().any(|document| {
            document.document_id == DOCUMENT_TWO && document.state == "available"
        })
        || !fs::read(asset_object_path(app_data, asset_id))
            .is_ok_and(|bytes| bytes.as_slice() == ASSET_BYTES)
    {
        return Err("SHARED_ASSET_NOT_PRESERVED");
    }

    let canvas = DesktopCanvasRuntime::new(app_data.to_path_buf())
        .map_err(|_| "CANVAS_RUNTIME_UNAVAILABLE")?
        .execute(DesktopCanvasRequestDto::Get {
            workspace_id: WORKSPACE.into(),
            canvas_id: "packaged-preservation-canvas".into(),
        });
    let nodes = canvas.data.ok_or("CANVAS_READBACK_MISSING")?.nodes;
    if !canvas.ok || !nodes.iter().any(|node| node.target_id == *asset_id) {
        return Err("SHARED_ASSET_CANVAS_REFERENCE_MISSING");
    }
    verify_canvas_geometry(&nodes, false)?;

    let workspace = WorkspaceId::new(WORKSPACE).map_err(|_| "WORKSPACE_ID_INVALID")?;
    let first = DocumentId::new(DOCUMENT_ONE).map_err(|_| "DOCUMENT_ID_INVALID")?;
    if DurableLocalGraphProjectionStore::new(app_data.to_path_buf())
        .get_projection(&workspace, &first)
        .map_err(|_| "GRAPH_PROJECTION_READ_FAILED")?
        .is_some()
    {
        return Err("DELETED_DOCUMENT_GRAPH_REAPPEARED");
    }
    Ok(())
}

fn verify_preserved_state(app_data: &Path) -> SmokeResult {
    let query = DesktopDocumentQueryRuntime::new(app_data.to_path_buf(), BODY_LIMIT)
        .map_err(|_| "DOCUMENT_QUERY_UNAVAILABLE")?;
    let first = current(&query, DOCUMENT_ONE)?;
    let second = current(&query, DOCUMENT_TWO)?;
    if first.body.as_deref() != Some("# Packaged first document\nShared attachment history.\n")
        || second.body.as_deref()
            != Some("# Packaged second document\nKeeps the shared attachment.\n")
    {
        return Err("DOCUMENT_BODY_MISMATCH");
    }
    if first.current_version_token.is_none() || second.current_version_token.is_none() {
        return Err("CURRENT_VERSION_MISSING");
    }
    let first_history = history(&query, DOCUMENT_ONE)?;
    let second_history = history(&query, DOCUMENT_TWO)?;
    if first_history.len() != 4 || second_history.len() != 2 {
        return Err("DOCUMENT_HISTORY_MISMATCH");
    }
    for entries in [&first_history, &second_history] {
        let unique = entries
            .iter()
            .map(|entry| entry.version_token.as_str())
            .collect::<HashSet<_>>();
        if unique.len() != entries.len() {
            return Err("DOCUMENT_HISTORY_DUPLICATED");
        }
    }
    if !first_history
        .iter()
        .any(|entry| Some(entry.version_token.as_str()) == first.current_version_token.as_deref())
        || !second_history.iter().any(|entry| {
            Some(entry.version_token.as_str()) == second.current_version_token.as_deref()
        })
    {
        return Err("CURRENT_HISTORY_MISMATCH");
    }

    let search = DesktopDocumentSearchRuntime::new(
        app_data.to_path_buf(),
        DocumentBodyPolicy::new(BODY_LIMIT).map_err(|_| "SEARCH_BODY_POLICY_INVALID")?,
    )
    .map_err(|_| "DOCUMENT_SEARCH_UNAVAILABLE")?
    .execute(DesktopDocumentSearchRequestDto {
        workspace_id: WORKSPACE.into(),
        text: "history".into(),
        limit: 20,
    });
    if !search.ok
        || !search.data.is_some_and(|data| {
            data.results.len() == 1 && data.results[0].document_id == DOCUMENT_ONE
        })
    {
        return Err("RESTORED_SEARCH_PROJECTION_MISMATCH");
    }

    let asset_runtime = DesktopDocumentAssetsRuntime::new(app_data.to_path_buf(), BODY_LIMIT)
        .map_err(|_| "DOCUMENT_ASSETS_UNAVAILABLE")?;
    let first_assets = document_assets(&asset_runtime, DOCUMENT_ONE)?;
    let second_assets = document_assets(&asset_runtime, DOCUMENT_TWO)?;
    if first_assets.len() != 1 || first_assets != second_assets {
        return Err("SHARED_ASSOCIATION_MISMATCH");
    }
    let asset_id = first_assets.first().ok_or("ASSET_ASSOCIATION_MISSING")?;
    let detail_response = asset_runtime.detail(DesktopAssetDetailRequestDto {
        workspace_id: WORKSPACE.into(),
        asset_id: asset_id.clone(),
    });
    if !detail_response.ok {
        return Err("ASSET_METADATA_MISSING");
    }
    let detail = detail_response.data.ok_or("ASSET_METADATA_MISSING")?;
    if detail.byte_size != ASSET_BYTES.len() as u64
        || detail.reference_count != 2
        || detail.linked_document_ids != vec![DOCUMENT_ONE.to_string(), DOCUMENT_TWO.to_string()]
    {
        return Err("ASSET_METADATA_MISMATCH");
    }
    if detail
        .linked_documents
        .iter()
        .map(|document| document.document_id.as_str())
        .collect::<Vec<_>>()
        != vec![DOCUMENT_ONE, DOCUMENT_TWO]
        || detail
            .linked_documents
            .iter()
            .map(|document| document.title.as_deref())
            .collect::<Vec<_>>()
            != vec![
                Some("Packaged first document"),
                Some("Packaged second document"),
            ]
        || detail
            .linked_documents
            .iter()
            .any(|document| document.state != "available")
    {
        return Err("ASSET_LINKED_DOCUMENT_TITLES_MISMATCH");
    }
    if !fs::read(asset_object_path(app_data, asset_id))
        .is_ok_and(|bytes| bytes.as_slice() == ASSET_BYTES)
    {
        return Err("ASSET_OBJECT_MISMATCH");
    }

    let canvas = DesktopCanvasRuntime::new(app_data.to_path_buf())
        .map_err(|_| "CANVAS_RUNTIME_UNAVAILABLE")?
        .execute(DesktopCanvasRequestDto::Get {
            workspace_id: WORKSPACE.into(),
            canvas_id: "packaged-preservation-canvas".into(),
        });
    let nodes = canvas.data.ok_or("CANVAS_READBACK_MISSING")?.nodes;
    if !canvas.ok
        || !nodes.iter().any(|node| node.target_id == DOCUMENT_ONE)
        || !nodes.iter().any(|node| node.target_id == DOCUMENT_TWO)
        || !nodes.iter().any(|node| node.target_id == *asset_id)
    {
        return Err("CANVAS_TARGET_MISMATCH");
    }
    verify_canvas_geometry(&nodes, true)?;

    let workspace = WorkspaceId::new(WORKSPACE).map_err(|_| "WORKSPACE_ID_INVALID")?;
    for document_id in [DOCUMENT_ONE, DOCUMENT_TWO] {
        if attachment_edge_count(app_data, document_id, &workspace) != 1 {
            return Err("GRAPH_ATTACHMENT_EDGE_MISMATCH");
        }
    }
    Ok(())
}

fn verify_canvas_geometry(nodes: &[DesktopCanvasNodeDto], require_first: bool) -> SmokeResult {
    let has = |id: &str, x: i32, y: i32| nodes.iter().any(|node| {
        node.node_id == id && node.x == x && node.y == y && node.width == 300 && node.height == 180
    });
    if !has("packaged-second-document", 340, 0)
        || !has("packaged-shared-asset", 170, 220)
        || (require_first && !has("packaged-first-document", 0, 0)) {
        return Err("CANVAS_GEOMETRY_MISMATCH");
    }
    Ok(())
}

fn create_document(
    runtime: &DesktopDocumentMutationRuntime,
    document_id: &str,
    body: &str,
    operation_id: &str,
) -> SmokeResult<String> {
    let created = runtime.execute(DesktopDocumentMutationRequestDto::Create {
        operation_id: operation_id.into(),
        workspace_id: WORKSPACE.into(),
        document_id: document_id.into(),
        body: body.into(),
        author: "local-user".into(),
        summary: "Packaged data preservation fixture".into(),
    });
    if !created.ok {
        return Err("DOCUMENT_CREATE_FAILED");
    }
    created
        .data
        .map(|data| data.current_version_id)
        .ok_or("DOCUMENT_CREATE_READBACK_MISSING")
}

fn create_canvas(app_data: &Path, asset_id: &str) -> SmokeResult {
    let canvas = DesktopCanvasRuntime::new(app_data.to_path_buf())
        .map_err(|_| "CANVAS_RUNTIME_UNAVAILABLE")?;
    let created = canvas.execute(DesktopCanvasRequestDto::Create {
        workspace_id: WORKSPACE.into(),
        canvas_id: "packaged-preservation-canvas".into(),
        title: "Shared attachment fixture".into(),
    });
    if !created.ok {
        return Err("CANVAS_CREATE_FAILED");
    }
    for request in [
        DesktopCanvasRequestDto::AddDocumentNode {
            workspace_id: WORKSPACE.into(),
            canvas_id: "packaged-preservation-canvas".into(),
            expected_revision: 1,
            node_id: "packaged-first-document".into(),
            document_id: DOCUMENT_ONE.into(),
            x: 0,
            y: 0,
            width: 300,
            height: 180,
            operation_id: "packaged-canvas-first-document".into(),
        },
        DesktopCanvasRequestDto::AddDocumentNode {
            workspace_id: WORKSPACE.into(),
            canvas_id: "packaged-preservation-canvas".into(),
            expected_revision: 2,
            node_id: "packaged-second-document".into(),
            document_id: DOCUMENT_TWO.into(),
            x: 340,
            y: 0,
            width: 300,
            height: 180,
            operation_id: "packaged-canvas-second-document".into(),
        },
        DesktopCanvasRequestDto::AddAssetNode {
            workspace_id: WORKSPACE.into(),
            canvas_id: "packaged-preservation-canvas".into(),
            expected_revision: 3,
            node_id: "packaged-shared-asset".into(),
            asset_id: asset_id.into(),
            x: 170,
            y: 220,
            width: 300,
            height: 180,
            operation_id: "packaged-canvas-shared-asset".into(),
        },
    ] {
        if !canvas.execute(request).ok {
            return Err("CANVAS_NODE_CREATE_FAILED");
        }
    }
    Ok(())
}

fn current_version(app_data: &Path, document_id: &str) -> SmokeResult<String> {
    current(
        &DesktopDocumentQueryRuntime::new(app_data.to_path_buf(), BODY_LIMIT)
            .map_err(|_| "DOCUMENT_QUERY_UNAVAILABLE")?,
        document_id,
    )?
    .current_version_token
    .ok_or("CURRENT_VERSION_MISSING")
}

fn current(
    query: &DesktopDocumentQueryRuntime,
    document_id: &str,
) -> SmokeResult<cabinet_desktop_shell::DesktopDocumentQueryDataDto> {
    let response = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: WORKSPACE.into(),
        document_id: document_id.into(),
    });
    if !response.ok {
        return Err("DOCUMENT_CURRENT_READ_FAILED");
    }
    response.data.ok_or("DOCUMENT_CURRENT_MISSING")
}

fn history(
    query: &DesktopDocumentQueryRuntime,
    document_id: &str,
) -> SmokeResult<Vec<cabinet_desktop_shell::DesktopDocumentQueryHistoryEntryDto>> {
    let response = query.execute(DesktopDocumentQueryRequestDto::History {
        workspace_id: WORKSPACE.into(),
        document_id: document_id.into(),
        cursor: None,
        limit: 20,
    });
    if !response.ok {
        return Err("DOCUMENT_HISTORY_READ_FAILED");
    }
    let data = response.data.ok_or("DOCUMENT_HISTORY_MISSING")?;
    if data.has_more {
        return Err("DOCUMENT_HISTORY_UNBOUNDED");
    }
    Ok(data.entries)
}

fn document_assets(
    runtime: &DesktopDocumentAssetsRuntime,
    document_id: &str,
) -> SmokeResult<Vec<String>> {
    let response = runtime.execute(DesktopLocalCommandRequestDto {
        command_name: "list_document_assets".into(),
        payload: DesktopLocalCommandPayloadDto::DocumentIdentity {
            workspace_id: WORKSPACE.into(),
            document_id: document_id.into(),
        },
    });
    if !response.ok {
        return Err("DOCUMENT_ASSETS_READ_FAILED");
    }
    response
        .data
        .map(|data| {
            data.assets
                .into_iter()
                .map(|asset| asset.asset_id)
                .collect()
        })
        .ok_or("DOCUMENT_ASSETS_MISSING")
}

fn attachment_edge_count(root: &Path, document_id: &str, workspace: &WorkspaceId) -> usize {
    let Ok(document) = DocumentId::new(document_id) else {
        return 0;
    };
    DurableLocalGraphProjectionStore::new(root.to_path_buf())
        .get_projection(workspace, &document)
        .ok()
        .flatten()
        .map(|projection| {
            projection
                .graph()
                .edges()
                .iter()
                .filter(|edge| edge.kind() == GraphEdgeKind::AttachmentReference)
                .count()
        })
        .unwrap_or_default()
}

fn remove_authoritative_workspace_data(app_data: &Path) -> SmokeResult {
    for path in [
        app_data.join("authoring-current").join(WORKSPACE),
        app_data
            .join("document-current-pointers")
            .join(hex(WORKSPACE)),
        app_data.join("document-versions").join(WORKSPACE),
        app_data.join("canvases").join(hex(WORKSPACE)),
        app_data.join("assets/metadata").join(WORKSPACE),
        app_data.join("assets/objects").join(hex(WORKSPACE)),
        app_data.join("assets/associations").join(WORKSPACE),
    ] {
        if path.exists() {
            fs::remove_dir_all(path).map_err(|_| "FIXTURE_RESET_FAILED")?;
        }
    }
    Ok(())
}

fn asset_object_path(app_data: &Path, asset_id: &str) -> PathBuf {
    app_data
        .join("assets/objects")
        .join(hex(WORKSPACE))
        .join(&asset_id[..2])
        .join(format!("{asset_id}.bin"))
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn validate_profile(profile: &Path) -> SmokeResult {
    let metadata = fs::symlink_metadata(profile).map_err(|_| "PROFILE_UNAVAILABLE")?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err("PROFILE_INVALID");
    }
    let canonical_profile = profile.canonicalize().map_err(|_| "PROFILE_UNAVAILABLE")?;
    let canonical_temp = std::env::temp_dir()
        .canonicalize()
        .map_err(|_| "TEMP_ROOT_UNAVAILABLE")?;
    let is_synthetic = canonical_profile.parent() == Some(canonical_temp.as_path())
        && canonical_profile
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(PROFILE_PREFIX));
    if !is_synthetic {
        return Err("PROFILE_OUTSIDE_TEMP_ROOT");
    }
    Ok(())
}

struct SmokeSource {
    directory: PathBuf,
    path: PathBuf,
}

impl SmokeSource {
    fn new(profile: &Path) -> SmokeResult<Self> {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "CLOCK_UNAVAILABLE")?
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "cabinet-package-preservation-source-{}-{nonce}",
            std::process::id()
        ));
        if directory == profile || directory.starts_with(profile) {
            return Err("SOURCE_FIXTURE_INVALID");
        }
        fs::create_dir(&directory).map_err(|_| "SOURCE_FIXTURE_CREATE_FAILED")?;
        let path = directory.join("shared-spec.pdf");
        fs::write(&path, ASSET_BYTES).map_err(|_| "SOURCE_FIXTURE_WRITE_FAILED")?;
        Ok(Self { directory, path })
    }
}

impl Drop for SmokeSource {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}
