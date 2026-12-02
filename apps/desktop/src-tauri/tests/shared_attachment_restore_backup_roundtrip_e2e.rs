use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_local_graph_projection::DurableLocalGraphProjectionStore;
use cabinet_desktop_shell::{
    DesktopAssetDetailRequestDto, DesktopAssetImportRequestDto, DesktopAssetImportSelectionRuntime,
    DesktopBackupOperationRequestDto, DesktopBackupPackageRequestDto, DesktopBackupRecoveryRuntime,
    DesktopCanvasRequestDto, DesktopCanvasRuntime, DesktopDocumentAssetsRuntime,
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

const WORKSPACE: &str = "workspace-shared";
const DOCUMENT_ONE: &str = "document-one";
const DOCUMENT_TWO: &str = "document-two";
const BODY_LIMIT: usize = 4 * 1024 * 1024;
const ASSET_BYTES: &[u8] = b"%PDF-1.4\nsynthetic shared attachment\n";

#[test]
fn shared_attachment_survives_unlink_restore_backup_restore_and_restart() {
    let app = TempRoot::new("shared-attachment-roundtrip");
    let selected_file = TempRoot::new("shared-attachment-source");
    let source_path = selected_file.path.join("shared-spec.pdf");
    fs::write(&source_path, ASSET_BYTES).expect("selected asset fixture");

    let documents = DesktopDocumentMutationRuntime::new(app.path.clone(), BODY_LIMIT)
        .expect("document runtime");
    let first_initial_version = create_document(
        &documents,
        DOCUMENT_ONE,
        "# First document\nShared attachment history.\n",
        "create-first",
    );
    let second_initial_version = create_document(
        &documents,
        DOCUMENT_TWO,
        "# Second document\nRetains the shared attachment.\n",
        "create-second",
    );
    let assets = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        app.path.clone(),
        WORKSPACE,
        4,
        DocumentBodyPolicy::new(BODY_LIMIT).expect("body policy"),
    )
    .expect("asset import runtime");
    let selection = assets.register_selected_paths(vec![source_path]);
    let selected = selection.data.expect("selected file").files[0]
        .handle
        .clone();
    let imported = assets.import_revision_guarded(DesktopRevisionGuardedAssetImportRequestDto {
        import: DesktopAssetImportRequestDto {
            workspace_id: WORKSPACE.into(),
            document_id: DOCUMENT_ONE.into(),
            handle: selected,
            label: "Shared specification".into(),
        },
        attachment_operation_id: "import-shared-asset".into(),
        expected_current_version_token: first_initial_version,
    });
    assert!(imported.ok, "import={imported:?}");
    assert_eq!(imported.state.as_deref(), Some("completed"));
    let asset_id = imported.asset_id.expect("imported asset id");
    let attached_version = current_version(&app.path, DOCUMENT_ONE);

    let attachments = DesktopDocumentAttachmentMutationRuntime::new(app.path.clone(), BODY_LIMIT)
        .expect("attachment mutation runtime");
    let linked_second = attachments.execute(DesktopDocumentAttachmentMutationRequestDto::Link {
        operation_id: "link-shared-asset-to-second".into(),
        workspace_id: WORKSPACE.into(),
        document_id: DOCUMENT_TWO.into(),
        expected_current_version_token: second_initial_version.clone(),
        asset_id: asset_id.clone(),
        label: "Shared specification".into(),
    });
    assert!(linked_second.ok, "linked_second={linked_second:?}");

    let canvas = DesktopCanvasRuntime::new(app.path.clone()).expect("canvas runtime");
    assert!(
        canvas
            .execute(DesktopCanvasRequestDto::Create {
                workspace_id: WORKSPACE.into(),
                canvas_id: "shared-asset-map".into(),
                title: "Shared asset references".into(),
            })
            .ok
    );
    assert!(
        canvas
            .execute(DesktopCanvasRequestDto::AddDocumentNode {
                workspace_id: WORKSPACE.into(),
                canvas_id: "shared-asset-map".into(),
                expected_revision: 1,
                node_id: "first-document-node".into(),
                document_id: DOCUMENT_ONE.into(),
                x: 0,
                y: 0,
                width: 300,
                height: 180,
                operation_id: "canvas-first-document".into(),
            })
            .ok
    );
    assert!(
        canvas
            .execute(DesktopCanvasRequestDto::AddDocumentNode {
                workspace_id: WORKSPACE.into(),
                canvas_id: "shared-asset-map".into(),
                expected_revision: 2,
                node_id: "second-document-node".into(),
                document_id: DOCUMENT_TWO.into(),
                x: 340,
                y: 0,
                width: 300,
                height: 180,
                operation_id: "canvas-second-document".into(),
            })
            .ok
    );
    assert!(
        canvas
            .execute(DesktopCanvasRequestDto::AddAssetNode {
                workspace_id: WORKSPACE.into(),
                canvas_id: "shared-asset-map".into(),
                expected_revision: 3,
                node_id: "shared-asset-node".into(),
                asset_id: asset_id.clone(),
                x: 170,
                y: 220,
                width: 300,
                height: 180,
                operation_id: "canvas-shared-asset".into(),
            })
            .ok
    );

    let unlinked = attachments.execute(DesktopDocumentAttachmentMutationRequestDto::Unlink {
        operation_id: "unlink-first-document".into(),
        workspace_id: WORKSPACE.into(),
        document_id: DOCUMENT_ONE.into(),
        expected_current_version_token: current_version(&app.path, DOCUMENT_ONE),
        asset_id: asset_id.clone(),
    });
    assert!(unlinked.ok, "unlinked={unlinked:?}");

    let authoring = DesktopDocumentAuthoringRuntime::new(app.path.clone(), BODY_LIMIT)
        .expect("authoring runtime");
    let unlinked_version = current_version(&app.path, DOCUMENT_ONE);
    let restored = authoring.execute(DesktopDocumentAuthoringRequestDto::Restore {
        operation_id: "restore-first-with-shared-asset".into(),
        workspace_id: WORKSPACE.into(),
        document_id: DOCUMENT_ONE.into(),
        target_version_id: attached_version.clone(),
        expected_current_version_id: unlinked_version.clone(),
        author: "local-user".into(),
        summary: "Restore shared attachment".into(),
    });
    assert!(restored.ok, "restored={restored:?}");
    let restored_version = restored
        .data
        .as_ref()
        .expect("restore data")
        .current_version_id
        .clone();
    assert_ne!(restored_version, attached_version);

    let projections = DesktopProjectionRuntime::new(app.path.clone(), BODY_LIMIT, 20, 3)
        .expect("projection runtime");
    let projection_run = projections.run_once();
    assert!(projection_run.ok, "projection_run={projection_run:?}");

    let backup = DesktopBackupRecoveryRuntime::new(app.path.clone(), 100_000, 1024 * 1024 * 1024)
        .expect("backup runtime");
    let backup_request = DesktopBackupOperationRequestDto {
        workspace_id: WORKSPACE.into(),
        operation_id: "shared-roundtrip-backup".into(),
    };
    assert_eq!(
        backup.start_operation(backup_request.clone()).state,
        "Queued"
    );
    assert_eq!(backup.run_operation(backup_request).state, "Completed");
    let preview = backup.preview(DesktopBackupPackageRequestDto {
        workspace_id: WORKSPACE.into(),
        package_id: "shared-roundtrip-backup".into(),
    });
    assert!(preview.ok && preview.confirmation_ready == Some(true));

    drop(projections);
    drop(authoring);
    drop(attachments);
    drop(assets);
    drop(documents);
    drop(canvas);
    drop(backup);
    remove_authoritative_workspace_data(&app.path);

    let reopened_backup =
        DesktopBackupRecoveryRuntime::new(app.path.clone(), 100_000, 1024 * 1024 * 1024)
            .expect("reopened backup runtime");
    let restore = DesktopRestoreConfirmRequestDto {
        workspace_id: WORKSPACE.into(),
        package_id: "shared-roundtrip-backup".into(),
        operation_id: "shared-roundtrip-restore".into(),
        confirmed: true,
    };
    assert_eq!(
        reopened_backup
            .start_restore_operation(restore.clone())
            .state,
        "Staging"
    );
    let restored_workspace = reopened_backup.run_restore_operation(restore);
    assert!(
        restored_workspace.ok,
        "workspace restore={restored_workspace:?}"
    );
    assert_eq!(restored_workspace.state, "Completed");
    drop(reopened_backup);

    let reopened_search = DesktopDocumentSearchRuntime::new(
        app.path.clone(),
        DocumentBodyPolicy::new(BODY_LIMIT).expect("search body policy"),
    )
    .expect("reopened search runtime");
    let search = reopened_search.execute(DesktopDocumentSearchRequestDto {
        workspace_id: WORKSPACE.into(),
        text: "history".into(),
        limit: 20,
    });
    assert!(search.ok, "restored search={search:?}");
    let search_results = search.data.expect("restored search data").results;
    assert_eq!(search_results.len(), 1);
    assert_eq!(search_results[0].document_id, DOCUMENT_ONE);
    assert_eq!(search_results[0].title, "First document");

    let reopened_query = DesktopDocumentQueryRuntime::new(app.path.clone(), BODY_LIMIT)
        .expect("reopened query runtime");
    let first_current = current(&reopened_query, DOCUMENT_ONE);
    let second_current = current(&reopened_query, DOCUMENT_TWO);
    assert_eq!(
        first_current.body.as_deref(),
        Some("# First document\nShared attachment history.\n")
    );
    assert_eq!(
        second_current.body.as_deref(),
        Some("# Second document\nRetains the shared attachment.\n")
    );
    assert_ne!(
        second_current.current_version_token.as_deref(),
        Some(second_initial_version.as_str())
    );
    assert_ne!(
        first_current.current_version_token.as_deref(),
        Some(attached_version.as_str())
    );
    assert_eq!(
        first_current.current_version_token.as_deref(),
        Some(restored_version.as_str())
    );
    let first_history = history(&reopened_query, DOCUMENT_ONE);
    assert_eq!(first_history.len(), 4);
    assert_unique_history(&first_history);
    for expected in [&attached_version, &unlinked_version, &restored_version] {
        assert!(
            first_history
                .iter()
                .any(|entry| entry.version_token == *expected),
            "missing document-one history version {expected}"
        );
    }
    let second_history = history(&reopened_query, DOCUMENT_TWO);
    assert_eq!(second_history.len(), 2);
    assert!(
        second_history
            .iter()
            .any(|entry| entry.version_token == second_initial_version)
    );
    assert!(second_history.iter().any(|entry| {
        Some(entry.version_token.as_str()) == second_current.current_version_token.as_deref()
    }));

    let reopened_assets = DesktopDocumentAssetsRuntime::new(app.path.clone(), BODY_LIMIT)
        .expect("reopened document-assets runtime");
    assert_eq!(
        document_assets(&reopened_assets, DOCUMENT_ONE),
        vec![asset_id.clone()]
    );
    assert_eq!(
        document_assets(&reopened_assets, DOCUMENT_TWO),
        vec![asset_id.clone()]
    );
    let detail = reopened_assets.detail(DesktopAssetDetailRequestDto {
        workspace_id: WORKSPACE.into(),
        asset_id: asset_id.clone(),
    });
    assert!(detail.ok, "detail={detail:?}");
    let detail = detail.data.expect("asset detail");
    assert_eq!(detail.byte_size, ASSET_BYTES.len() as u64);
    assert_eq!(detail.reference_count, 2);
    assert_eq!(
        detail
            .linked_documents
            .iter()
            .map(|document| document.document_id.as_str())
            .collect::<Vec<_>>(),
        vec![DOCUMENT_ONE, DOCUMENT_TWO]
    );
    assert_eq!(
        detail
            .linked_documents
            .iter()
            .map(|document| document.title.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("First document"), Some("Second document")]
    );
    assert!(
        detail
            .linked_documents
            .iter()
            .all(|document| document.state == "available")
    );
    assert_eq!(
        detail.linked_document_ids,
        vec![DOCUMENT_ONE.to_string(), DOCUMENT_TWO.to_string()]
    );
    assert_eq!(
        fs::read(asset_object_path(&app.path, &asset_id)).expect("restored object"),
        ASSET_BYTES
    );

    let reopened_canvas = DesktopCanvasRuntime::new(app.path.clone())
        .expect("reopened canvas runtime")
        .execute(DesktopCanvasRequestDto::Get {
            workspace_id: WORKSPACE.into(),
            canvas_id: "shared-asset-map".into(),
        });
    assert!(reopened_canvas.ok, "canvas={reopened_canvas:?}");
    let nodes = reopened_canvas.data.expect("canvas data").nodes;
    assert!(nodes.iter().any(|node| node.target_id == DOCUMENT_ONE));
    assert!(nodes.iter().any(|node| node.target_id == DOCUMENT_TWO));
    assert!(nodes.iter().any(|node| node.target_id == asset_id));

    let workspace = WorkspaceId::new(WORKSPACE).expect("workspace id");
    assert_eq!(
        attachment_edge_count(&app.path, DOCUMENT_ONE, &workspace),
        1
    );
    assert_eq!(
        attachment_edge_count(&app.path, DOCUMENT_TWO, &workspace),
        1
    );
}

fn create_document(
    runtime: &DesktopDocumentMutationRuntime,
    document_id: &str,
    body: &str,
    operation_id: &str,
) -> String {
    let created = runtime.execute(DesktopDocumentMutationRequestDto::Create {
        operation_id: operation_id.into(),
        workspace_id: WORKSPACE.into(),
        document_id: document_id.into(),
        body: body.into(),
        author: "local-user".into(),
        summary: "Created test document".into(),
    });
    assert!(created.ok, "created={created:?}");
    created.data.expect("created data").current_version_id
}

fn current_version(root: &Path, document_id: &str) -> String {
    current(
        &DesktopDocumentQueryRuntime::new(root.to_path_buf(), BODY_LIMIT).expect("query runtime"),
        document_id,
    )
    .current_version_token
    .expect("current version")
}

fn current(
    query: &DesktopDocumentQueryRuntime,
    document_id: &str,
) -> cabinet_desktop_shell::DesktopDocumentQueryDataDto {
    let response = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: WORKSPACE.into(),
        document_id: document_id.into(),
    });
    assert!(response.ok, "current query={response:?}");
    response.data.expect("current data")
}

fn history(
    query: &DesktopDocumentQueryRuntime,
    document_id: &str,
) -> Vec<cabinet_desktop_shell::DesktopDocumentQueryHistoryEntryDto> {
    let response = query.execute(DesktopDocumentQueryRequestDto::History {
        workspace_id: WORKSPACE.into(),
        document_id: document_id.into(),
        cursor: None,
        limit: 20,
    });
    assert!(response.ok, "history query={response:?}");
    let data = response.data.expect("history data");
    assert!(!data.has_more);
    data.entries
}

fn assert_unique_history(entries: &[cabinet_desktop_shell::DesktopDocumentQueryHistoryEntryDto]) {
    let unique = entries
        .iter()
        .map(|entry| entry.version_token.as_str())
        .collect::<HashSet<_>>();
    assert_eq!(unique.len(), entries.len());
}

fn document_assets(runtime: &DesktopDocumentAssetsRuntime, document_id: &str) -> Vec<String> {
    let response = runtime.execute(DesktopLocalCommandRequestDto {
        command_name: "list_document_assets".into(),
        payload: DesktopLocalCommandPayloadDto::DocumentIdentity {
            workspace_id: WORKSPACE.into(),
            document_id: document_id.into(),
        },
    });
    assert!(response.ok, "document assets={response:?}");
    response
        .data
        .expect("document assets data")
        .assets
        .into_iter()
        .map(|asset| asset.asset_id)
        .collect()
}

fn attachment_edge_count(root: &Path, document_id: &str, workspace: &WorkspaceId) -> usize {
    let document = DocumentId::new(document_id).expect("document id");
    DurableLocalGraphProjectionStore::new(root.to_path_buf())
        .get_projection(workspace, &document)
        .expect("graph projection")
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

fn asset_object_path(root: &Path, asset_id: &str) -> PathBuf {
    root.join("assets/objects")
        .join(hex(WORKSPACE))
        .join(&asset_id[..2])
        .join(format!("{asset_id}.bin"))
}

fn remove_authoritative_workspace_data(root: &Path) {
    for path in [
        root.join("authoring-current").join(WORKSPACE),
        root.join("document-current-pointers").join(hex(WORKSPACE)),
        root.join("document-versions").join(WORKSPACE),
        root.join("canvases").join(hex(WORKSPACE)),
        root.join("assets/metadata").join(WORKSPACE),
        root.join("assets/objects").join(hex(WORKSPACE)),
        root.join("assets/associations").join(WORKSPACE),
    ] {
        if path.exists() {
            fs::remove_dir_all(path).expect("destructive mutation of disposable fixture");
        }
    }
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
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
        let path =
            std::env::temp_dir().join(format!("sponzey-{label}-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&path).expect("temporary root");
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
