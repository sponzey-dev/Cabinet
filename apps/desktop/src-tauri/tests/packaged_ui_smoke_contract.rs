use cabinet_desktop_shell::{
    PackagedTopologyScaleCompletionRequest, PackagedTopologyScaleIdentity,
    PackagedTopologyScaleMemoryProvider, PackagedUiSmokeAssetFixture, PackagedUiSmokeCanvasFixture,
    PackagedUiSmokeErrorCode, PackagedUiSmokeFailureStage, PackagedUiSmokeMode,
    PackagedUiSmokeReport, PackagedUiSmokeRestartFailureStage, PackagedUiSmokeRestartReport,
    PackagedUiSmokeStage, read_packaged_topology_scale_memory,
    validate_packaged_topology_scale_completion, validate_packaged_ui_smoke_initial_report,
    validate_packaged_ui_smoke_report, validate_packaged_ui_smoke_restart_report,
};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn packaged_visual_viewport_removes_native_chrome_only_in_fixture_mode() {
    let source = include_str!("../src/main.rs");
    let function_start = source
        .find("fn configure_packaged_ui_smoke_viewport(")
        .expect("viewport configuration command");
    let function_end = source[function_start..]
        .find("\n#[tauri::command]")
        .map(|offset| function_start + offset)
        .expect("next command boundary");
    let function = &source[function_start..function_end];

    let fixture_guard = function
        .find("if !mode.is_enabled()")
        .expect("fixture-only guard");
    let undecorated_window = function
        .find(".set_decorations(false)")
        .expect("deterministic WebView viewport without native chrome");
    let resize = function
        .find(".set_size(LogicalSize::new(request.width, request.height))")
        .expect("requested client viewport size");

    assert!(fixture_guard < undecorated_window);
    assert!(undecorated_window < resize);
}

#[test]
fn packaged_visual_capture_prepares_the_fixture_window_before_snapshot() {
    let source = include_str!("../src/main.rs");
    let function_start = source
        .find("async fn capture_packaged_ui_smoke_window(")
        .expect("window capture command");
    let function_end = source[function_start..]
        .find("\n#[tauri::command]")
        .map(|offset| function_start + offset)
        .expect("next command boundary");
    let function = &source[function_start..function_end];
    let unminimize = function
        .find(".unminimize()")
        .expect("restore minimized fixture window");
    let show = function.find(".show()").expect("show fixture window");
    let focus = function
        .find(".set_focus()")
        .expect("focus fixture window for capture");
    let capture = function
        .find(".with_webview(")
        .expect("snapshot only the fixture window");

    assert!(unminimize < show);
    assert!(show < focus);
    assert!(focus < capture);
}

#[test]
fn packaged_visual_capture_reads_only_its_own_webview() {
    let source = include_str!("../src/main.rs");
    let function_start = source
        .find("async fn capture_packaged_ui_smoke_window(")
        .expect("window capture command");
    let function_end = source[function_start..]
        .find("\n#[tauri::command]")
        .map(|offset| function_start + offset)
        .expect("next command boundary");
    let function = &source[function_start..function_end];

    assert!(function.contains(".with_webview("));
    assert!(function.contains("takeSnapshotWithConfiguration_completionHandler("));
    assert!(!function.contains("/usr/sbin/screencapture"));
}

#[test]
fn packaged_rest_enable_failure_reports_only_allowlisted_lifecycle_codes() {
    let source = include_str!("../src/main.rs");
    let smoke_start = source
        .find("fn run_packaged_local_rest_smoke(")
        .expect("packaged REST smoke command");
    let smoke_end = source[smoke_start..]
        .find("\nfn assert_packaged_local_rest_success(")
        .map(|offset| smoke_start + offset)
        .expect("next REST smoke boundary");
    let smoke = &source[smoke_start..smoke_end];

    assert!(smoke.contains("packaged_local_rest_enable_failure_code(enabled.status())"));
    for code in [
        "REST_CREDENTIAL_PREPARATION_FAILED",
        "REST_BIND_FAILED",
        "REST_START_ROLLBACK_FAILED",
        "REST_INVALID_TRANSITION",
        "REST_ENABLE_FAILED",
    ] {
        assert!(source.contains(code), "missing safe REST failure code: {code}");
    }
}

#[test]
fn packaged_local_rest_smoke_uses_an_in_memory_credential_store_only() {
    let source = include_str!("../src/main.rs");
    let smoke_start = source
        .find("fn run_packaged_local_rest_smoke(")
        .expect("packaged REST smoke command");
    let smoke_end = source[smoke_start..]
        .find("\nfn packaged_local_rest_enable_failure_code(")
        .map(|offset| smoke_start + offset)
        .expect("next REST smoke boundary");
    let smoke = &source[smoke_start..smoke_end];

    assert!(smoke.contains("PackagedLocalRestSmokeCredentialStore::default()"));
    assert!(!smoke.contains("MacosKeychainBearerCredentialStore"));

    let production_start = source
        .find("let local_rest_worker = if use_ephemeral_rest_credentials(local_acceptance) {")
        .expect("production REST worker composition");
    let composition_end = source[production_start..]
        .find("app.manage(local_rest_worker);")
        .map(|offset| production_start + offset)
        .expect("REST worker is managed by the app");
    let composition = &source[production_start..composition_end];
    let (acceptance, production) = composition.split_once("} else {")
        .expect("acceptance and production credential branches");
    assert!(acceptance.contains("PackagedLocalRestSmokeCredentialStore::default()"));
    assert!(!acceptance.contains("MacosKeychainBearerCredentialStore::new()"));
    assert!(production.contains("MacosKeychainBearerCredentialStore::new()"));
    assert!(!production.contains("PackagedLocalRestSmokeCredentialStore::default()"));
}

#[test]
fn packaged_local_rest_smoke_requires_fixture_content_readback() {
    let source = include_str!("../src/main.rs");
    let smoke_start = source
        .find("fn run_packaged_local_rest_smoke(")
        .expect("packaged REST smoke command");
    let smoke_end = source[smoke_start..]
        .find("\nfn packaged_local_rest_enable_failure_code(")
        .map(|offset| smoke_start + offset)
        .expect("next REST smoke boundary");
    let smoke = &source[smoke_start..smoke_end];

    assert_eq!(
        smoke.matches("PACKAGED_LOCAL_REST_SMOKE_MARKER,").count(),
        2
    );
    assert!(source.contains(
        "packaged_local_rest_response_contains_fixture(&response, expected_fixture)"
    ));
    assert!(source.contains("REST_RESPONSE_READBACK_FAILED"));
}

#[test]
fn document_workflow_failures_have_stable_non_sensitive_substage_codes() {
    assert_eq!(
        PackagedUiSmokeFailureStage::DocumentCreate.error_code(),
        "PHASE012_PACKAGED_UI_DOCUMENT_CREATE_FAILED"
    );
    assert_eq!(
        PackagedUiSmokeFailureStage::DocumentCreateAction.error_code(),
        "PHASE012_PACKAGED_UI_DOCUMENT_CREATE_ACTION_FAILED"
    );
    assert_eq!(
        PackagedUiSmokeFailureStage::DocumentCreateFocus.error_code(),
        "PHASE012_PACKAGED_UI_DOCUMENT_CREATE_FOCUS_FAILED"
    );
    assert_eq!(
        PackagedUiSmokeFailureStage::DocumentCreateReadback.error_code(),
        "PHASE012_PACKAGED_UI_DOCUMENT_CREATE_READBACK_FAILED"
    );
    assert_eq!(
        PackagedUiSmokeFailureStage::DocumentEdit.error_code(),
        "PHASE012_PACKAGED_UI_DOCUMENT_EDIT_FAILED"
    );
    assert_eq!(
        PackagedUiSmokeFailureStage::DocumentSave.error_code(),
        "PHASE012_PACKAGED_UI_DOCUMENT_SAVE_FAILED"
    );
    assert_eq!(
        PackagedUiSmokeFailureStage::DocumentReopen.error_code(),
        "PHASE012_PACKAGED_UI_DOCUMENT_REOPEN_FAILED"
    );
}

#[test]
fn quick_capture_inbox_failures_have_stable_non_sensitive_substage_codes() {
    let cases = [
        (
            PackagedUiSmokeFailureStage::QuickCaptureInboxInitialEmpty,
            "PHASE024_PACKAGED_UI_QUICK_CAPTURE_INITIAL_INBOX_NOT_EMPTY",
        ),
        (
            PackagedUiSmokeFailureStage::QuickCaptureWindowOpen,
            "PHASE024_PACKAGED_UI_QUICK_CAPTURE_WINDOW_OPEN_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::QuickCaptureHandoff,
            "PHASE024_PACKAGED_UI_QUICK_CAPTURE_HANDOFF_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::QuickCaptureInboxPending,
            "PHASE024_PACKAGED_UI_INBOX_PENDING_READBACK_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::QuickCaptureInboxComplete,
            "PHASE024_PACKAGED_UI_INBOX_COMPLETE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::QuickCaptureInboxReadback,
            "PHASE024_PACKAGED_UI_INBOX_EMPTY_READBACK_FAILED",
        ),
    ];
    for (stage, expected) in cases {
        assert_eq!(stage.error_code(), expected);
    }
}

#[test]
fn graph_workflow_failures_have_stable_non_sensitive_action_codes() {
    let cases = [
        (
            PackagedUiSmokeFailureStage::GraphTargetSave,
            "PHASE015_PACKAGED_UI_GRAPH_TARGET_SAVE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphSourceSave,
            "PHASE015_PACKAGED_UI_GRAPH_SOURCE_SAVE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphProjection,
            "PHASE015_PACKAGED_UI_GRAPH_PROJECTION_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphLocalEdge,
            "PHASE015_PACKAGED_UI_GRAPH_LOCAL_EDGE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphGlobalEdge,
            "PHASE015_PACKAGED_UI_GRAPH_GLOBAL_EDGE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphSafeLabels,
            "PHASE015_PACKAGED_UI_GRAPH_SAFE_LABELS_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphOpen,
            "PHASE012_PACKAGED_UI_GRAPH_OPEN_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphScopeGlobal,
            "PHASE012_PACKAGED_UI_GRAPH_SCOPE_GLOBAL_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphScopeLocal,
            "PHASE012_PACKAGED_UI_GRAPH_SCOPE_LOCAL_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphDepth,
            "PHASE012_PACKAGED_UI_GRAPH_DEPTH_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphDirection,
            "PHASE012_PACKAGED_UI_GRAPH_DIRECTION_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphUnresolved,
            "PHASE012_PACKAGED_UI_GRAPH_UNRESOLVED_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphAssets,
            "PHASE012_PACKAGED_UI_GRAPH_ASSETS_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphZoomIn,
            "PHASE012_PACKAGED_UI_GRAPH_ZOOM_IN_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphFitView,
            "PHASE012_PACKAGED_UI_GRAPH_FIT_VIEW_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphNode,
            "PHASE012_PACKAGED_UI_GRAPH_NODE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphDocumentRoute,
            "PHASE012_PACKAGED_UI_GRAPH_DOCUMENT_ROUTE_FAILED",
        ),
    ];
    for (stage, code) in cases {
        assert_eq!(stage.error_code(), code);
    }
}

#[test]
fn graph_attachment_failures_have_stable_non_sensitive_action_codes() {
    let cases = [
        (
            PackagedUiSmokeFailureStage::GraphAttachmentOpen,
            "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_OPEN_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphAttachmentLocalEdge,
            "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_LOCAL_EDGE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphAttachmentLocalFilter,
            "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_LOCAL_FILTER_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphAttachmentLocalNode,
            "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_LOCAL_NODE_MISSING",
        ),
        (
            PackagedUiSmokeFailureStage::GraphAttachmentLocalIdentity,
            "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_LOCAL_IDENTITY_MISMATCH",
        ),
        (
            PackagedUiSmokeFailureStage::GraphAttachmentLocalLabel,
            "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_LOCAL_LABEL_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphAttachmentGlobalEdge,
            "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_GLOBAL_EDGE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::GraphAttachmentRoute,
            "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_ROUTE_FAILED",
        ),
    ];
    for (stage, code) in cases {
        assert_eq!(stage.error_code(), code);
    }
}

#[test]
fn asset_workflow_failures_have_stable_non_sensitive_action_codes() {
    let cases = [
        (
            PackagedUiSmokeFailureStage::AssetOpen,
            "PHASE012_PACKAGED_UI_ASSET_OPEN_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetImport,
            "PHASE012_PACKAGED_UI_ASSET_IMPORT_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetImportReadback,
            "PHASE015_PACKAGED_UI_ASSET_IMPORT_READBACK_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetImportOperation,
            "PHASE015_PACKAGED_UI_ASSET_IMPORT_OPERATION_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetImportScope,
            "PHASE015_PACKAGED_UI_ASSET_IMPORT_SCOPE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetImportPresentation,
            "PHASE015_PACKAGED_UI_ASSET_IMPORT_PRESENTATION_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetDetail,
            "PHASE012_PACKAGED_UI_ASSET_DETAIL_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreview,
            "PHASE012_PACKAGED_UI_ASSET_PREVIEW_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewViewport,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_VIEWPORT_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewImageLoad,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_IMAGE_LOAD_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewGeometryInvalid,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_GEOMETRY_INVALID",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewViewportWidthMismatch,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_VIEWPORT_WIDTH_MISMATCH",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewViewportHeightMismatch,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_VIEWPORT_HEIGHT_MISMATCH",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewInspectorContentOverflow,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_INSPECTOR_CONTENT_OVERFLOW",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewNotVisible,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_NOT_VISIBLE",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewFrameHorizontalOverflow,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_FRAME_HORIZONTAL_OVERFLOW",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewFrameVerticalOverflow,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_FRAME_VERTICAL_OVERFLOW",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewImageOverflow,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_IMAGE_OVERFLOW",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewActionOverflow,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_ACTION_OVERFLOW",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewImageNotReady,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_IMAGE_NOT_READY",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewImageFit,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_IMAGE_FIT_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewHeadingOverlap,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_HEADING_OVERLAP",
        ),
        (
            PackagedUiSmokeFailureStage::AssetPreviewRefreshActionMiss,
            "PHASE018_PACKAGED_UI_ASSET_PREVIEW_REFRESH_ACTION_MISS",
        ),
        (
            PackagedUiSmokeFailureStage::AssetUnlink,
            "PHASE012_PACKAGED_UI_ASSET_UNLINK_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetLibrary,
            "PHASE012_PACKAGED_UI_ASSET_LIBRARY_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetDetachedDetail,
            "PHASE012_PACKAGED_UI_ASSET_DETACHED_DETAIL_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetRelink,
            "PHASE012_PACKAGED_UI_ASSET_RELINK_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetFilters,
            "PHASE012_PACKAGED_UI_ASSET_FILTERS_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasAsset,
            "PHASE012_PACKAGED_UI_CANVAS_ASSET_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasAssetRoute,
            "PHASE012_PACKAGED_UI_CANVAS_ASSET_ROUTE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::AssetDocumentRoute,
            "PHASE012_PACKAGED_UI_ASSET_DOCUMENT_ROUTE_FAILED",
        ),
    ];
    for (stage, code) in cases {
        assert_eq!(stage.error_code(), code);
    }
}

#[test]
fn backup_restore_failures_have_stable_non_sensitive_action_codes() {
    let cases = [
        (
            PackagedUiSmokeFailureStage::BackupOpen,
            "PHASE012_PACKAGED_UI_BACKUP_OPEN_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::BackupCreate,
            "PHASE012_PACKAGED_UI_BACKUP_CREATE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::RestorePreview,
            "PHASE012_PACKAGED_UI_RESTORE_PREVIEW_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::RestoreConfirm,
            "PHASE012_PACKAGED_UI_RESTORE_CONFIRM_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::RestoreReopen,
            "PHASE012_PACKAGED_UI_RESTORE_REOPEN_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::RestoreHome,
            "PHASE016_PACKAGED_UI_RESTORE_HOME_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::RestoreDocument,
            "PHASE016_PACKAGED_UI_RESTORE_DOCUMENT_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::RestoreSearch,
            "PHASE016_PACKAGED_UI_RESTORE_SEARCH_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::RestoreGraph,
            "PHASE016_PACKAGED_UI_RESTORE_GRAPH_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::RestoreCanvas,
            "PHASE016_PACKAGED_UI_RESTORE_CANVAS_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::RestoreAssets,
            "PHASE016_PACKAGED_UI_RESTORE_ASSETS_FAILED",
        ),
    ];
    for (stage, code) in cases {
        assert_eq!(stage.error_code(), code);
    }
}

#[test]
fn canvas_workflow_failures_have_stable_non_sensitive_action_codes() {
    let cases = [
        (
            PackagedUiSmokeFailureStage::CanvasOpen,
            "PHASE012_PACKAGED_UI_CANVAS_OPEN_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasCreate,
            "PHASE012_PACKAGED_UI_CANVAS_CREATE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasNote,
            "PHASE012_PACKAGED_UI_CANVAS_NOTE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasTextEdit,
            "PHASE017_PACKAGED_UI_CANVAS_TEXT_EDIT_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasPan,
            "PHASE012_PACKAGED_UI_CANVAS_PAN_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasZoom,
            "PHASE012_PACKAGED_UI_CANVAS_ZOOM_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasArrange,
            "PHASE012_PACKAGED_UI_CANVAS_ARRANGE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasDocument,
            "PHASE012_PACKAGED_UI_CANVAS_DOCUMENT_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasEdge,
            "PHASE012_PACKAGED_UI_CANVAS_EDGE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasDrag,
            "PHASE012_PACKAGED_UI_CANVAS_DRAG_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasResize,
            "PHASE012_PACKAGED_UI_CANVAS_RESIZE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasReopen,
            "PHASE012_PACKAGED_UI_CANVAS_REOPEN_FAILED",
        ),
    ];
    for (stage, code) in cases {
        assert_eq!(stage.error_code(), code);
    }
}

#[test]
fn canvas_note_failure_substages_have_stable_non_sensitive_codes() {
    let cases = [
        (
            PackagedUiSmokeFailureStage::CanvasNoteAction,
            "PHASE024_PACKAGED_UI_CANVAS_NOTE_ACTION_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasNoteRevision,
            "PHASE024_PACKAGED_UI_CANVAS_NOTE_REVISION_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasNoteReadback,
            "PHASE024_PACKAGED_UI_CANVAS_NOTE_READBACK_FAILED",
        ),
    ];
    for (stage, expected) in cases {
        assert_eq!(stage.error_code(), expected);
    }
}

#[test]
fn canvas_lifecycle_failures_have_stable_non_sensitive_action_codes() {
    let cases = [
        (
            PackagedUiSmokeFailureStage::CanvasRename,
            "PHASE012_PACKAGED_UI_CANVAS_RENAME_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasArchive,
            "PHASE012_PACKAGED_UI_CANVAS_ARCHIVE_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::CanvasArchiveReopen,
            "PHASE012_PACKAGED_UI_CANVAS_ARCHIVE_REOPEN_FAILED",
        ),
    ];
    for (stage, code) in cases {
        assert_eq!(stage.error_code(), code);
    }
}

#[test]
fn disabled_mode_is_the_default_and_does_not_expose_a_profile_path() {
    let mode = PackagedUiSmokeMode::disabled();

    assert!(!mode.is_enabled());
    assert_eq!(mode.public_response().enabled, false);
    assert_eq!(mode.public_response().stage, None);
}

#[test]
fn enabled_smoke_mode_exposes_only_the_immutable_process_stage() {
    let initial = PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::Initial);
    let restart = PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::RestartVerification);
    let upgrade = PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::UpgradeVerification);
    let scale = PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::ScaleEvidence);

    assert_eq!(
        initial.public_response().stage,
        Some(PackagedUiSmokeStage::Initial)
    );
    assert_eq!(
        restart.public_response().stage,
        Some(PackagedUiSmokeStage::RestartVerification)
    );
    assert_ne!(
        initial.public_response().stage,
        restart.public_response().stage
    );
    assert_eq!(
        upgrade.public_response().stage,
        Some(PackagedUiSmokeStage::UpgradeVerification)
    );
    assert_eq!(
        scale.public_response().stage,
        Some(PackagedUiSmokeStage::ScaleEvidence)
    );
}

#[test]
fn quick_capture_smoke_can_only_open_in_initial_or_upgrade_verification_modes() {
    assert!(!PackagedUiSmokeMode::disabled().allows_quick_capture_smoke());
    assert!(PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::Initial)
        .allows_quick_capture_smoke());
    assert!(PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::UpgradeVerification)
        .allows_quick_capture_smoke());
    assert!(!PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::RestartVerification)
        .allows_quick_capture_smoke());
    assert!(!PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::VisualEvidence)
        .allows_quick_capture_smoke());
    assert!(!PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::ScaleEvidence)
        .allows_quick_capture_smoke());
}

#[test]
fn packaged_scale_identity_is_disabled_by_default_and_rejects_non_sha256_input() {
    let disabled = PackagedTopologyScaleIdentity::disabled().public_response();
    assert!(!disabled.enabled);
    assert_eq!(disabled.source_fingerprint, None);
    assert_eq!(disabled.app_fingerprint, None);

    assert_eq!(
        PackagedTopologyScaleIdentity::enabled("not-a-hash".into(), "b".repeat(64)),
        Err("PACKAGED_TOPOLOGY_SCALE_FINGERPRINT_INVALID")
    );
    let enabled = PackagedTopologyScaleIdentity::enabled("a".repeat(64), "b".repeat(64)).unwrap();
    let response = enabled.public_response();
    assert!(response.enabled);
    assert_eq!(response.source_fingerprint, Some("a".repeat(64)));
    assert_eq!(response.app_fingerprint, Some("b".repeat(64)));
}

#[test]
fn packaged_scale_completion_requires_the_current_scale_stage_and_identity() {
    let identity = PackagedTopologyScaleIdentity::enabled("a".repeat(64), "b".repeat(64)).unwrap();
    let request = valid_packaged_scale_completion_request();

    assert_eq!(
        validate_packaged_topology_scale_completion(
            PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::Initial),
            &identity,
            &request,
        ),
        Err("PACKAGED_TOPOLOGY_SCALE_STAGE_MISMATCH")
    );
    assert_eq!(
        validate_packaged_topology_scale_completion(
            PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::ScaleEvidence),
            &PackagedTopologyScaleIdentity::disabled(),
            &request,
        ),
        Err("PACKAGED_TOPOLOGY_SCALE_IDENTITY_MISSING")
    );
}

#[test]
fn packaged_scale_completion_rejects_stale_incomplete_or_failed_reports() {
    let mode = PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::ScaleEvidence);
    let identity = PackagedTopologyScaleIdentity::enabled("a".repeat(64), "b".repeat(64)).unwrap();

    let mut stale = valid_packaged_scale_completion_request();
    stale.source_fingerprint = "c".repeat(64);
    assert_eq!(
        validate_packaged_topology_scale_completion(mode, &identity, &stale),
        Err("PACKAGED_TOPOLOGY_SCALE_FINGERPRINT_MISMATCH")
    );

    let mut incomplete = valid_packaged_scale_completion_request();
    incomplete.profile_count = 2;
    assert_eq!(
        validate_packaged_topology_scale_completion(mode, &identity, &incomplete),
        Err("PACKAGED_TOPOLOGY_SCALE_PROFILE_INCOMPLETE")
    );

    let mut failed = valid_packaged_scale_completion_request();
    failed.finding_ids = vec!["query_p95_10000".into()];
    assert_eq!(
        validate_packaged_topology_scale_completion(mode, &identity, &failed),
        Err("PACKAGED_TOPOLOGY_SCALE_BUDGET_FAILED")
    );
    let mut unsafe_finding = valid_packaged_scale_completion_request();
    unsafe_finding.finding_ids = vec!["raw path /Users/private".into()];
    assert_eq!(
        validate_packaged_topology_scale_completion(mode, &identity, &unsafe_finding),
        Err("PACKAGED_TOPOLOGY_SCALE_FINDING_INVALID")
    );
    assert_eq!(
        validate_packaged_topology_scale_completion(
            mode,
            &identity,
            &valid_packaged_scale_completion_request(),
        ),
        Ok(())
    );
}

#[test]
fn packaged_scale_memory_requires_scale_stage_and_a_positive_native_measurement() {
    let provider = FixedMemoryProvider(42_000);
    assert_eq!(
        read_packaged_topology_scale_memory(
            PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::Initial),
            &provider,
        ),
        Err("PACKAGED_TOPOLOGY_SCALE_MEMORY_STAGE_MISMATCH")
    );
    assert_eq!(
        read_packaged_topology_scale_memory(
            PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::ScaleEvidence),
            &FixedMemoryProvider(0),
        ),
        Err("PACKAGED_TOPOLOGY_SCALE_MEMORY_INVALID")
    );
    let response = read_packaged_topology_scale_memory(
        PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::ScaleEvidence),
        &provider,
    )
    .unwrap();
    assert_eq!(response.resident_bytes, 42_000);
}

struct FixedMemoryProvider(u64);

impl PackagedTopologyScaleMemoryProvider for FixedMemoryProvider {
    fn resident_bytes(&self) -> Result<u64, ()> {
        Ok(self.0)
    }
}

fn valid_packaged_scale_completion_request() -> PackagedTopologyScaleCompletionRequest {
    PackagedTopologyScaleCompletionRequest {
        marker: "topology_scale_budget=passed".into(),
        source_fingerprint: "a".repeat(64),
        app_fingerprint: "b".repeat(64),
        profile_count: 3,
        finding_ids: Vec::new(),
        metric_rows: [1000, 5000, 10000].iter().map(|n| format!("{n},{}", vec!["0"; 27].join(","))).collect(),
    }
}

#[test]
fn packaged_scale_metrics_reject_unbounded_or_sensitive_rows() {
    let mode = PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::ScaleEvidence);
    let identity = PackagedTopologyScaleIdentity::enabled("a".repeat(64), "b".repeat(64)).unwrap();
    let mut request = valid_packaged_scale_completion_request();
    request.metric_rows[0] = "/private/sensitive".into();
    assert_eq!(validate_packaged_topology_scale_completion(mode, &identity, &request), Err("PACKAGED_TOPOLOGY_SCALE_METRICS_INVALID"));
}

#[test]
fn asset_fixture_is_available_only_when_explicitly_enabled() {
    assert_eq!(
        PackagedUiSmokeAssetFixture::disabled().selected_paths(),
        None
    );

    let path = PathBuf::from("sanitized-smoke-asset.txt");
    assert_eq!(
        PackagedUiSmokeAssetFixture::enabled(path.clone()).selected_paths(),
        Some(vec![path])
    );
}

#[test]
fn canvas_corruption_fixture_is_fail_closed_and_changes_only_the_discovered_current_pointer() {
    assert_eq!(
        PackagedUiSmokeCanvasFixture::disabled().corrupt_current_pointer(),
        Err("PACKAGED_UI_FIXTURE_DISABLED")
    );

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "cabinet-packaged-canvas-fixture-{}-{nonce}",
        std::process::id()
    ));
    let current = root
        .join("canvases")
        .join("776f726b73706163652d31")
        .join("64656661756c742d63616e766173")
        .join("current.canvas");
    fs::create_dir_all(current.parent().expect("current parent")).expect("canvas fixture dir");
    fs::write(&current, "valid pointer placeholder").expect("seed current pointer");
    let unrelated = root.join("unrelated");
    fs::write(&unrelated, "preserve").expect("seed unrelated file");

    PackagedUiSmokeCanvasFixture::enabled(root.clone())
        .corrupt_current_pointer()
        .expect("corrupt pointer");
    assert_eq!(
        fs::read_to_string(&current).expect("corrupt pointer read"),
        "corrupt packaged smoke pointer\n"
    );
    assert_eq!(
        fs::read_to_string(unrelated).expect("unrelated read"),
        "preserve"
    );
    fs::remove_dir_all(root).expect("fixture cleanup");
}

#[test]
fn canvas_recovery_failure_has_stable_non_sensitive_action_code() {
    assert_eq!(
        PackagedUiSmokeFailureStage::CanvasRecovery,
        PackagedUiSmokeFailureStage::CanvasRecovery
    );
    assert_eq!(
        PackagedUiSmokeFailureStage::CanvasRecovery.error_code(),
        "PHASE012_PACKAGED_UI_CANVAS_RECOVERY_FAILED"
    );
    assert_eq!(
        PackagedUiSmokeFailureStage::CanvasRecoveryOpen.error_code(),
        "PHASE017_PACKAGED_UI_CANVAS_RECOVERY_OPEN_FAILED"
    );
    assert_eq!(
        PackagedUiSmokeFailureStage::CanvasRecoveryDetect.error_code(),
        "PHASE017_PACKAGED_UI_CANVAS_RECOVERY_DETECT_FAILED"
    );
    assert_eq!(
        PackagedUiSmokeFailureStage::CanvasRecoveryApply.error_code(),
        "PHASE017_PACKAGED_UI_CANVAS_RECOVERY_APPLY_FAILED"
    );
}

#[test]
fn valid_report_requires_all_real_surfaces_and_the_full_sample_count() {
    let report = PackagedUiSmokeReport {
        home_ready: true,
        graph_ready: true,
        graph_link_fixture_saved: true,
        graph_local_edge_verified: true,
        graph_global_edge_verified: true,
        graph_safe_labels_verified: true,
        canvas_ready: true,
        canvas_text_edit_readback_verified: true,
        assets_ready: true,
        document_version_workflow_verified: true,
        document_attachment_workflow_verified: true,
        attachment_import_completed: true,
        attachment_current_readback_verified: true,
        attachment_document_readback_verified: true,
        attachment_restart_readback_verified: true,
        keyboard_document_workflow_verified: true,
        quick_capture_inbox_workflow_verified: true,
        sample_count: 200,
        p95_ms: 299,
        error_count: 0,
        failure_stage: None,
        action_count: 91,
        durable_readback_count: 33,
    };

    assert!(validate_packaged_ui_smoke_report(report).is_ok());
    assert_eq!(
        validate_packaged_ui_smoke_initial_report(PackagedUiSmokeReport {
            quick_capture_inbox_workflow_verified: false,
            ..report
        }),
        Err(PackagedUiSmokeErrorCode::QuickCaptureInboxWorkflowMissing)
    );
}

#[test]
fn attachment_evidence_cannot_be_replaced_by_aggregate_readback_counts() {
    let result = validate_packaged_ui_smoke_report(PackagedUiSmokeReport {
        home_ready: true,
        graph_ready: true,
        graph_link_fixture_saved: true,
        graph_local_edge_verified: true,
        graph_global_edge_verified: true,
        graph_safe_labels_verified: true,
        canvas_ready: true,
        canvas_text_edit_readback_verified: true,
        assets_ready: true,
        document_version_workflow_verified: true,
        document_attachment_workflow_verified: true,
        attachment_import_completed: true,
        attachment_current_readback_verified: true,
        attachment_document_readback_verified: true,
        attachment_restart_readback_verified: false,
        keyboard_document_workflow_verified: true,
        quick_capture_inbox_workflow_verified: true,
        sample_count: 200,
        p95_ms: 20,
        error_count: 0,
        failure_stage: None,
        action_count: 999,
        durable_readback_count: 999,
    });

    assert_eq!(
        result,
        Err(PackagedUiSmokeErrorCode::AttachmentRestartReadbackMissing)
    );
}

#[test]
fn initial_report_requires_current_evidence_but_defers_restart_evidence() {
    let report = PackagedUiSmokeReport {
        home_ready: true,
        graph_ready: true,
        graph_link_fixture_saved: true,
        graph_local_edge_verified: true,
        graph_global_edge_verified: true,
        graph_safe_labels_verified: true,
        canvas_ready: true,
        canvas_text_edit_readback_verified: true,
        assets_ready: true,
        document_version_workflow_verified: true,
        document_attachment_workflow_verified: true,
        attachment_import_completed: true,
        attachment_current_readback_verified: true,
        attachment_document_readback_verified: true,
        attachment_restart_readback_verified: false,
        keyboard_document_workflow_verified: true,
        quick_capture_inbox_workflow_verified: true,
        sample_count: 200,
        p95_ms: 20,
        error_count: 0,
        failure_stage: None,
        action_count: 999,
        durable_readback_count: 999,
    };

    assert!(validate_packaged_ui_smoke_initial_report(report).is_ok());
    assert_eq!(
        validate_packaged_ui_smoke_report(report),
        Err(PackagedUiSmokeErrorCode::AttachmentRestartReadbackMissing)
    );
}

#[test]
fn restart_report_requires_independent_readback_and_zero_errors() {
    assert!(
        validate_packaged_ui_smoke_restart_report(PackagedUiSmokeRestartReport {
            attachment_restart_readback_verified: true,
            canvas_text_restart_readback_verified: true,
            quick_capture_document_restart_readback_verified: true,
            inbox_empty_restart_readback_verified: true,
            error_count: 0,
            failure_stage: None,
        })
        .is_ok()
    );
    assert_eq!(
        validate_packaged_ui_smoke_restart_report(PackagedUiSmokeRestartReport {
            quick_capture_document_restart_readback_verified: false,
            attachment_restart_readback_verified: true,
            canvas_text_restart_readback_verified: true,
            inbox_empty_restart_readback_verified: true,
            error_count: 0,
            failure_stage: Some(PackagedUiSmokeRestartFailureStage::QuickCaptureDocument),
        }),
        Err(PackagedUiSmokeErrorCode::QuickCaptureDocumentRestartReadbackMissing)
    );
    assert_eq!(
        validate_packaged_ui_smoke_restart_report(PackagedUiSmokeRestartReport {
            quick_capture_document_restart_readback_verified: true,
            attachment_restart_readback_verified: true,
            canvas_text_restart_readback_verified: true,
            inbox_empty_restart_readback_verified: false,
            error_count: 0,
            failure_stage: Some(PackagedUiSmokeRestartFailureStage::QuickCaptureInboxEmpty),
        }),
        Err(PackagedUiSmokeErrorCode::InboxEmptyRestartReadbackMissing)
    );
    assert_eq!(
        validate_packaged_ui_smoke_restart_report(PackagedUiSmokeRestartReport {
            attachment_restart_readback_verified: false,
            canvas_text_restart_readback_verified: true,
            quick_capture_document_restart_readback_verified: true,
            inbox_empty_restart_readback_verified: true,
            error_count: 0,
            failure_stage: Some(PackagedUiSmokeRestartFailureStage::AttachmentDetail),
        }),
        Err(PackagedUiSmokeErrorCode::AttachmentRestartReadbackMissing)
    );
    assert_eq!(
        validate_packaged_ui_smoke_restart_report(PackagedUiSmokeRestartReport {
            attachment_restart_readback_verified: true,
            canvas_text_restart_readback_verified: true,
            quick_capture_document_restart_readback_verified: true,
            inbox_empty_restart_readback_verified: true,
            error_count: 1,
            failure_stage: Some(PackagedUiSmokeRestartFailureStage::Home),
        }),
        Err(PackagedUiSmokeErrorCode::UiErrorReported)
    );
    assert_eq!(
        validate_packaged_ui_smoke_restart_report(PackagedUiSmokeRestartReport {
            attachment_restart_readback_verified: true,
            canvas_text_restart_readback_verified: false,
            quick_capture_document_restart_readback_verified: true,
            inbox_empty_restart_readback_verified: true,
            error_count: 0,
            failure_stage: Some(PackagedUiSmokeRestartFailureStage::CanvasTextReadback),
        }),
        Err(PackagedUiSmokeErrorCode::CanvasTextRestartReadbackMissing)
    );
}

#[test]
fn restart_failure_stages_have_stable_non_sensitive_codes() {
    let cases = [
        (
            PackagedUiSmokeRestartFailureStage::Home,
            "PHASE015_PACKAGED_UI_RESTART_HOME_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::Document,
            "PHASE015_PACKAGED_UI_RESTART_DOCUMENT_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::QuickCaptureDocumentSearch,
            "PHASE024_PACKAGED_UI_RESTART_CAPTURE_DOCUMENT_SEARCH_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::QuickCaptureHomeRecent,
            "PHASE027_PACKAGED_UI_RESTART_CAPTURE_HOME_RECENT_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::QuickCaptureDocumentResult,
            "PHASE024_PACKAGED_UI_RESTART_CAPTURE_DOCUMENT_RESULT_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::QuickCaptureDocumentReadback,
            "PHASE024_PACKAGED_UI_RESTART_CAPTURE_DOCUMENT_READBACK_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::AttachmentTab,
            "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_TAB_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::AttachmentList,
            "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_LIST_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::AttachmentListLoading,
            "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_LIST_LOADING",
        ),
        (
            PackagedUiSmokeRestartFailureStage::AttachmentListEmpty,
            "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_LIST_EMPTY",
        ),
        (
            PackagedUiSmokeRestartFailureStage::AttachmentListFailed,
            "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_LIST_QUERY_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::AttachmentListMissing,
            "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_PANEL_MISSING",
        ),
        (
            PackagedUiSmokeRestartFailureStage::AttachmentDetail,
            "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_DETAIL_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::CanvasOpen,
            "PHASE017_PACKAGED_UI_RESTART_CANVAS_OPEN_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::CanvasCatalogSelect,
            "PHASE017_PACKAGED_UI_RESTART_CANVAS_CATALOG_SELECT_FAILED",
        ),
        (
            PackagedUiSmokeRestartFailureStage::CanvasTextReadback,
            "PHASE017_PACKAGED_UI_RESTART_CANVAS_TEXT_READBACK_FAILED",
        ),
    ];
    for (stage, expected) in cases {
        assert_eq!(stage.error_code(), expected);
    }
}

#[test]
fn every_structured_attachment_evidence_stage_has_a_stable_error() {
    let complete = PackagedUiSmokeReport {
        home_ready: true,
        graph_ready: true,
        graph_link_fixture_saved: true,
        graph_local_edge_verified: true,
        graph_global_edge_verified: true,
        graph_safe_labels_verified: true,
        canvas_ready: true,
        canvas_text_edit_readback_verified: true,
        assets_ready: true,
        document_version_workflow_verified: true,
        document_attachment_workflow_verified: true,
        attachment_import_completed: true,
        attachment_current_readback_verified: true,
        attachment_document_readback_verified: true,
        attachment_restart_readback_verified: true,
        keyboard_document_workflow_verified: true,
        quick_capture_inbox_workflow_verified: true,
        sample_count: 200,
        p95_ms: 20,
        error_count: 0,
        failure_stage: None,
        action_count: 999,
        durable_readback_count: 999,
    };
    let cases = [
        (
            PackagedUiSmokeReport {
                attachment_import_completed: false,
                ..complete
            },
            PackagedUiSmokeErrorCode::AttachmentImportEvidenceMissing,
        ),
        (
            PackagedUiSmokeReport {
                attachment_current_readback_verified: false,
                ..complete
            },
            PackagedUiSmokeErrorCode::AttachmentCurrentReadbackMissing,
        ),
        (
            PackagedUiSmokeReport {
                attachment_document_readback_verified: false,
                ..complete
            },
            PackagedUiSmokeErrorCode::AttachmentDocumentReadbackMissing,
        ),
        (
            PackagedUiSmokeReport {
                attachment_restart_readback_verified: false,
                ..complete
            },
            PackagedUiSmokeErrorCode::AttachmentRestartReadbackMissing,
        ),
    ];

    for (report, expected) in cases {
        assert_eq!(validate_packaged_ui_smoke_report(report), Err(expected));
        assert!(
            expected
                .as_str()
                .starts_with("PHASE015_PACKAGED_UI_ATTACHMENT_")
        );
    }
}

#[test]
fn every_structured_topology_evidence_stage_has_a_stable_error() {
    let complete = PackagedUiSmokeReport {
        home_ready: true,
        graph_ready: true,
        graph_link_fixture_saved: true,
        graph_local_edge_verified: true,
        graph_global_edge_verified: true,
        graph_safe_labels_verified: true,
        canvas_ready: true,
        canvas_text_edit_readback_verified: true,
        assets_ready: true,
        document_version_workflow_verified: true,
        document_attachment_workflow_verified: true,
        attachment_import_completed: true,
        attachment_current_readback_verified: true,
        attachment_document_readback_verified: true,
        attachment_restart_readback_verified: true,
        keyboard_document_workflow_verified: true,
        quick_capture_inbox_workflow_verified: true,
        sample_count: 200,
        p95_ms: 20,
        error_count: 0,
        failure_stage: None,
        action_count: 999,
        durable_readback_count: 999,
    };
    let cases = [
        (
            PackagedUiSmokeReport {
                graph_link_fixture_saved: false,
                ..complete
            },
            PackagedUiSmokeErrorCode::GraphLinkFixtureEvidenceMissing,
        ),
        (
            PackagedUiSmokeReport {
                graph_local_edge_verified: false,
                ..complete
            },
            PackagedUiSmokeErrorCode::GraphLocalEdgeEvidenceMissing,
        ),
        (
            PackagedUiSmokeReport {
                graph_global_edge_verified: false,
                ..complete
            },
            PackagedUiSmokeErrorCode::GraphGlobalEdgeEvidenceMissing,
        ),
        (
            PackagedUiSmokeReport {
                graph_safe_labels_verified: false,
                ..complete
            },
            PackagedUiSmokeErrorCode::GraphSafeLabelsEvidenceMissing,
        ),
    ];

    for (report, expected) in cases {
        assert_eq!(validate_packaged_ui_smoke_report(report), Err(expected));
        assert!(expected.as_str().starts_with("PHASE015_PACKAGED_UI_GRAPH_"));
    }
}

#[test]
fn invalid_report_returns_stable_non_sensitive_error_codes() {
    let missing = validate_packaged_ui_smoke_report(PackagedUiSmokeReport {
        home_ready: true,
        graph_ready: false,
        graph_link_fixture_saved: true,
        graph_local_edge_verified: true,
        graph_global_edge_verified: true,
        graph_safe_labels_verified: true,
        canvas_ready: true,
        canvas_text_edit_readback_verified: true,
        assets_ready: true,
        document_version_workflow_verified: true,
        document_attachment_workflow_verified: true,
        attachment_import_completed: true,
        attachment_current_readback_verified: true,
        attachment_document_readback_verified: true,
        attachment_restart_readback_verified: true,
        keyboard_document_workflow_verified: true,
        quick_capture_inbox_workflow_verified: true,
        sample_count: 200,
        p95_ms: 20,
        error_count: 0,
        failure_stage: None,
        action_count: 15,
        durable_readback_count: 4,
    });
    assert_eq!(missing, Err(PackagedUiSmokeErrorCode::SurfaceMissing));

    let slow = validate_packaged_ui_smoke_report(PackagedUiSmokeReport {
        home_ready: true,
        graph_ready: true,
        graph_link_fixture_saved: true,
        graph_local_edge_verified: true,
        graph_global_edge_verified: true,
        graph_safe_labels_verified: true,
        canvas_ready: true,
        canvas_text_edit_readback_verified: true,
        assets_ready: true,
        document_version_workflow_verified: true,
        document_attachment_workflow_verified: true,
        attachment_import_completed: true,
        attachment_current_readback_verified: true,
        attachment_document_readback_verified: true,
        attachment_restart_readback_verified: true,
        keyboard_document_workflow_verified: true,
        quick_capture_inbox_workflow_verified: true,
        sample_count: 200,
        p95_ms: 301,
        error_count: 0,
        failure_stage: None,
        action_count: 91,
        durable_readback_count: 33,
    });
    assert_eq!(
        slow,
        Err(PackagedUiSmokeErrorCode::PerformanceBudgetExceeded)
    );
}

#[test]
fn report_rejects_route_only_coverage_without_mutation_readbacks() {
    let result = validate_packaged_ui_smoke_report(PackagedUiSmokeReport {
        home_ready: true,
        graph_ready: true,
        graph_link_fixture_saved: true,
        graph_local_edge_verified: true,
        graph_global_edge_verified: true,
        graph_safe_labels_verified: true,
        canvas_ready: true,
        canvas_text_edit_readback_verified: true,
        assets_ready: true,
        document_version_workflow_verified: true,
        document_attachment_workflow_verified: true,
        attachment_import_completed: true,
        attachment_current_readback_verified: true,
        attachment_document_readback_verified: true,
        attachment_restart_readback_verified: true,
        keyboard_document_workflow_verified: true,
        quick_capture_inbox_workflow_verified: true,
        sample_count: 200,
        p95_ms: 20,
        error_count: 0,
        failure_stage: None,
        action_count: 4,
        durable_readback_count: 0,
    });

    assert_eq!(
        result,
        Err(PackagedUiSmokeErrorCode::ActionCoverageIncomplete)
    );
}

#[test]
fn report_requires_document_version_workflow_evidence() {
    let result = validate_packaged_ui_smoke_report(PackagedUiSmokeReport {
        home_ready: true,
        graph_ready: true,
        graph_link_fixture_saved: true,
        graph_local_edge_verified: true,
        graph_global_edge_verified: true,
        graph_safe_labels_verified: true,
        canvas_ready: true,
        canvas_text_edit_readback_verified: true,
        assets_ready: true,
        document_version_workflow_verified: false,
        document_attachment_workflow_verified: true,
        attachment_import_completed: true,
        attachment_current_readback_verified: true,
        attachment_document_readback_verified: true,
        attachment_restart_readback_verified: true,
        keyboard_document_workflow_verified: true,
        quick_capture_inbox_workflow_verified: true,
        sample_count: 200,
        p95_ms: 20,
        error_count: 0,
        failure_stage: None,
        action_count: 91,
        durable_readback_count: 33,
    });

    assert_eq!(
        result,
        Err(PackagedUiSmokeErrorCode::DocumentVersionWorkflowMissing)
    );
}

#[test]
fn report_requires_document_attachment_workflow_evidence() {
    let result = validate_packaged_ui_smoke_report(PackagedUiSmokeReport {
        home_ready: true,
        graph_ready: true,
        graph_link_fixture_saved: true,
        graph_local_edge_verified: true,
        graph_global_edge_verified: true,
        graph_safe_labels_verified: true,
        canvas_ready: true,
        canvas_text_edit_readback_verified: true,
        assets_ready: true,
        document_version_workflow_verified: true,
        document_attachment_workflow_verified: false,
        attachment_import_completed: true,
        attachment_current_readback_verified: true,
        attachment_document_readback_verified: true,
        attachment_restart_readback_verified: true,
        keyboard_document_workflow_verified: true,
        quick_capture_inbox_workflow_verified: true,
        sample_count: 200,
        p95_ms: 20,
        error_count: 0,
        failure_stage: None,
        action_count: 97,
        durable_readback_count: 35,
    });

    assert_eq!(
        result,
        Err(PackagedUiSmokeErrorCode::DocumentAttachmentWorkflowMissing)
    );
}

#[test]
fn report_requires_keyboard_document_workflow_evidence() {
    let result = validate_packaged_ui_smoke_report(PackagedUiSmokeReport {
        home_ready: true,
        graph_ready: true,
        graph_link_fixture_saved: true,
        graph_local_edge_verified: true,
        graph_global_edge_verified: true,
        graph_safe_labels_verified: true,
        canvas_ready: true,
        canvas_text_edit_readback_verified: true,
        assets_ready: true,
        document_version_workflow_verified: true,
        document_attachment_workflow_verified: true,
        attachment_import_completed: true,
        attachment_current_readback_verified: true,
        attachment_document_readback_verified: true,
        attachment_restart_readback_verified: true,
        keyboard_document_workflow_verified: false,
        quick_capture_inbox_workflow_verified: true,
        sample_count: 200,
        p95_ms: 20,
        error_count: 0,
        failure_stage: None,
        action_count: 97,
        durable_readback_count: 35,
    });

    assert_eq!(
        result,
        Err(PackagedUiSmokeErrorCode::KeyboardDocumentWorkflowMissing)
    );
}

#[test]
fn document_attachment_failures_have_stable_non_sensitive_codes() {
    let cases = [
        (
            PackagedUiSmokeFailureStage::DocumentAttachmentTab,
            "PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_TAB_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::DocumentAttachmentOpen,
            "PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_OPEN_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::DocumentAttachmentExternalOpen,
            "PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_EXTERNAL_OPEN_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::DocumentAttachmentUnlinkRequest,
            "PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_UNLINK_REQUEST_FAILED",
        ),
        (
            PackagedUiSmokeFailureStage::DocumentAttachmentUnlinkCancel,
            "PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_UNLINK_CANCEL_FAILED",
        ),
    ];
    for (stage, code) in cases {
        assert_eq!(stage.error_code(), code);
    }
}
