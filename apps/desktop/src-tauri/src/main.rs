use cabinet_adapters::local_asset_external_opener::{
    ExternalPathLauncher, LocalAssetExternalOpener,
};
use cabinet_adapters::durable_backup_package_store::{
    DEFAULT_BACKUP_MAX_FILE_COUNT, DEFAULT_BACKUP_MAX_TOTAL_BYTES,
};
use cabinet_adapters::local_document_store_migration::{
    LocalDocumentStoreMigration, LocalDocumentStoreMigrationError,
};
use cabinet_desktop_shell::document_backlinks_runtime::{
    DesktopDocumentBacklinksRequest, DesktopDocumentBacklinksResponse,
    DesktopDocumentBacklinksRuntime,
};
use cabinet_desktop_shell::asset_original_deletion_runtime::DesktopAssetOriginalDeletionRuntime;
use cabinet_desktop_shell::asset_original_deletion_presentation::{
    DesktopOriginalDeletionPreviewRequest, DesktopOriginalDeletionPreviewResponse,
    DesktopOriginalDeletionCommandRequest, DesktopOriginalDeletionCommandResponse,
};
use cabinet_adapters::{
    durable_knowledge_access_audit::DurableKnowledgeAccessAudit,
    in_memory_knowledge_access_rate_limit::{
        InMemoryKnowledgeAccessRateLimit, KnowledgeAccessRateLimitClock,
        KnowledgeAccessRateLimitPolicy,
    },
    macos_keychain_bearer_credential_store::MacosKeychainBearerCredentialStore,
    os_local_bearer_generator::OsLocalBearerGenerator,
};
use cabinet_desktop_shell::{
    DesktopAssetDetailRequestDto, DesktopAssetDetailResponse, DesktopAssetExternalOpenResponse,
    DesktopAssetImportOperationRequestDto, DesktopAssetImportResponse,
    DesktopAssetImportSelectionResponse, DesktopAssetImportSelectionRuntime,
    DesktopAssetPreviewResponse, DesktopAssetSearchRequestDto, DesktopAssetSearchResponse,
    DesktopAssetSearchRuntime, DesktopBackupCatalogRequestDto, DesktopBackupCatalogResponse,
    DesktopBackupOperationRequestDto, DesktopBackupOperationResponse,
    DesktopBackupPackageRequestDto, DesktopBackupRecoveryRequestDto, DesktopBackupRecoveryResponse,
    DesktopBackupRecoveryRuntime, DesktopCanvasCatalogQueryRequestDto,
    DesktopCanvasCatalogResponse, DesktopCanvasCatalogRuntime,
    DesktopCanvasCatalogSelectRequestDto, DesktopCanvasRequestDto, DesktopCanvasResponse,
    DesktopCanvasRuntime, DesktopDocumentAssetsCommandResponse, DesktopDocumentAssetsRuntime,
    DesktopDocumentAttachmentMutationRequestDto, DesktopDocumentAttachmentMutationResponse,
    DesktopDocumentAttachmentMutationRuntime, DesktopDocumentAuthoringCommandResponse,
    DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime,
    DesktopDocumentDiffOperationRequestDto, DesktopDocumentDiffOperationResponse,
    DesktopDocumentDiffOperationRuntime, DesktopDocumentDiffOperationTokenRequestDto,
    DesktopDocumentDiffRequestDto, DesktopDocumentDiffResponse, DesktopDocumentDiffRuntime,
    DesktopDocumentMutationRequestDto, DesktopDocumentMutationRuntime,
    DesktopDocumentNavigatorCommandResponse, DesktopDocumentNavigatorRequestDto,
    DesktopDocumentNavigatorRuntime, DesktopDocumentQueryRequestDto, DesktopDocumentQueryResponse,
    DesktopDocumentQueryRuntime, DesktopDocumentSearchCommandResponse,
    DesktopDocumentSearchRequestDto, DesktopDocumentSearchRuntime,
    DesktopGlobalKnowledgeGraphCommandResponse, DesktopGlobalKnowledgeGraphRequestDto,
    DesktopGlobalKnowledgeGraphRuntime, DesktopGraphPreferenceLoadRequestDto,
    DesktopGraphPreferenceLoadResponse, DesktopGraphPreferenceRuntime,
    DesktopGraphPreferenceSaveRequestDto, DesktopGraphPreferenceSaveResponse,
    DesktopInboxCompletionRequestDto, DesktopInboxCompletionResponse, DesktopInboxQueryRequestDto,
    DesktopInboxQueryResponse, DesktopInboxRuntime, DesktopInboxOpenResponse, DesktopInlineImageAssetImportRequestDto,
    DesktopKnowledgeGraphCommandResponse, DesktopKnowledgeGraphRuntime,
    DesktopLocalCommandRequestDto, DesktopLocalCommandRuntimeResponse,
    DesktopProjectionFreshnessResponse, DesktopProjectionIdentityRequestDto,
    DesktopProjectionReindexResponse, DesktopProjectionRepairOperationRequestDto,
    DesktopProjectionRepairOperationResponse, DesktopProjectionRepairOperationRuntime,
    DesktopProjectionRepairStartRequestDto, DesktopProjectionRunResponse, DesktopProjectionRuntime,
    DesktopQuickCaptureRequestDto, DesktopQuickCaptureResponse, DesktopQuickCaptureRuntime,
    DesktopQuickCaptureDraftPrivateResponse,
    DesktopQuickCaptureOpenPrivateResponse,
    DesktopRestoreCancelRequestDto, DesktopRestoreConfirmRequestDto,
    DesktopRevisionGuardedAssetImportRequestDto, DesktopShellRequest,
    DesktopV2KnowledgeAccessResponse, DesktopV2KnowledgeAccessRuntime,
    DesktopV2KnowledgeReadRequestDto, DesktopV2KnowledgeRelatedRequestDto,
    DesktopV2KnowledgeSearchCommandResponse, DesktopV2KnowledgeSearchRequestDto,
    DesktopV2KnowledgeSearchRuntime, DesktopWorkspaceAssetsRequestDto,
    DesktopLocalRestLifecycleCommand, DesktopLocalRestLifecycleCommandResult,
    DesktopLocalRestLifecycleStatus, DesktopPersonalLocalRestWorker,
    DesktopWorkspaceAssetsResponse, DesktopWorkspaceHomeCommandResponse,
    DesktopWorkspaceHomeRuntime, PackagedTopologyScaleCompletionRequest,
    PackagedTopologyScaleIdentity, PackagedTopologyScaleIdentityResponse,
    PackagedTopologyScaleMemoryProvider, PackagedTopologyScaleMemoryResponse,
    PackagedUiSmokeAssetFixture, PackagedUiSmokeCanvasFixture, PackagedUiSmokeMode,
    PackagedUiSmokeModeResponse, PackagedUiSmokeReport, PackagedUiSmokeRestartReport,
    PackagedUiSmokeStage, create_desktop_package_smoke_report, quick_capture_host,
    read_packaged_topology_scale_memory, route_desktop_command,
    route_local_desktop_command_request, route_tauri_command,
    validate_packaged_topology_scale_completion, validate_packaged_ui_smoke_initial_report,
    validate_packaged_ui_smoke_restart_report,
};
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    document::{DocumentBody, DocumentBodyPolicy, DocumentId, DocumentPath, DocumentTitle},
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_server::personal_local_rest_lifecycle_composition::PersonalLocalRestLifecycleEffects;
use cabinet_platform::personal_local_knowledge_ports::PersonalLocalKnowledgePorts;
use cabinet_ports::asset_external_open::AssetExternalOpener;
use cabinet_ports::local_bearer_credential::{
    LocalBearerCredentialPortError, LocalBearerCredentialStore, LocalBearerSecret,
    PresentedLocalBearer,
};
use cabinet_ports::search_index::{SearchDocumentRecord, SearchIndex};
use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_usecases::capture_note_execution::CAPTURE_NOTE_MAX_BODY_BYTES;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{Emitter, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;
#[cfg(target_os = "macos")]
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[cfg(test)]
mod bounded_child_process;
mod packaged_asset_deletion_fault;
mod packaged_data_preservation_smoke;
mod local_acceptance_profile;
use local_acceptance_profile::{ACCEPTANCE_FLAG, DesktopDataRoot, OwnedAcceptanceProfile};

struct NativeLocalAcceptanceSession;

const ASSET_DRAG_STATE_EVENT: &str = "cabinet-asset-drag-state";
const ASSET_DROP_SELECTION_EVENT: &str = "cabinet-asset-drop-selection";
const QUICK_CAPTURE_WINDOW_LABEL: &str = quick_capture_host::QUICK_CAPTURE_WINDOW_LABEL;

#[derive(Debug, Clone, Copy)]
struct NativeQuickCaptureCapability {
    shortcut_state: quick_capture_host::QuickCaptureHostState,
}

impl NativeQuickCaptureCapability {
    const fn unavailable() -> Self {
        Self {
            shortcut_state: quick_capture_host::QuickCaptureHostState::ShortcutUnavailable,
        }
    }

    const fn running() -> Self {
        Self {
            shortcut_state: quick_capture_host::QuickCaptureHostState::Running,
        }
    }
}

fn request_quick_capture_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window(QUICK_CAPTURE_WINDOW_LABEL) {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    if let Ok(window) = WebviewWindowBuilder::new(
        app,
        QUICK_CAPTURE_WINDOW_LABEL,
        WebviewUrl::App("index.html?quick-capture=1".into()),
    )
    .title("빠른 입력")
    .incognito(app.try_state::<NativeLocalAcceptanceSession>().is_some())
    .inner_size(520.0, 520.0)
    .resizable(false)
    .visible(false)
    .build()
    {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg(target_os = "macos")]
fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = quick_capture_host::restore_main_window(
            || window.show().map_err(|_| ()),
            || window.set_focus().map_err(|_| ()),
        );
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopAssetDragStateEvent {
    state: &'static str,
    file_count: usize,
}

#[derive(Debug)]
struct PackagedUiSmokeVisualFixture {
    root: Option<PathBuf>,
    summary: Mutex<Option<PackagedUiSmokeVisualSummary>>,
    failure_code: Mutex<Option<String>>,
    failure_stage: Mutex<Option<String>>,
}

impl PackagedUiSmokeVisualFixture {
    fn new(root: Option<PathBuf>) -> Self {
        Self {
            root,
            summary: Mutex::new(None),
            failure_code: Mutex::new(None),
            failure_stage: Mutex::new(None),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackagedUiSmokeViewportRequest {
    width: u32,
    height: u32,
    zoom_percent: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackagedUiSmokeCaptureRequest {
    artifact_key: String,
    sample_bounds: Option<PackagedUiSmokeVisualRect>,
    viewport_width: u32,
    viewport_height: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackagedUiSmokeVisualRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PackagedUiSmokeCaptureResponse {
    digest: String,
    byte_count: u64,
    sampled_pixel_count: u64,
    non_background_pixel_count: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackagedUiSmokeVisualSummary {
    route_viewport_count: u32,
    renderer_viewport_count: u32,
    artifact_count: u32,
    screenshot_count: u32,
    screenshot_aggregate_digest: String,
    accessibility_route_focus_count: u32,
    accessibility_keyboard_journey_count: u32,
    accessibility_focus_restoration_count: u32,
    accessibility_visible_control_count: u32,
    accessibility_named_control_count: u32,
    accessibility_text_zoom_percent: u32,
    accessibility_keyboard_error_count: u32,
    accessibility_focus_error_count: u32,
    accessibility_internal_exposure_count: u32,
}

const DEFAULT_DOCUMENT_BODY_MAX_BYTES: usize = 10 * 1024 * 1024;
const DEFAULT_DOCUMENT_DIFF_OPERATION_CAPACITY: usize = 32;
const DEFAULT_PROJECTION_BATCH_LIMIT: usize = 64;
// Same complete journal-member budget as the existing migration reservation scan.
const DEFAULT_ASSET_ORIGINAL_DELETION_RECOVERY_LIMIT: usize = 10_000;
const DEFAULT_PROJECTION_MAX_ATTEMPTS: u32 = 3;
const DEFAULT_PROJECTION_RECONCILE_DOCUMENT_LIMIT: usize = 100_000;
const DEFAULT_ASSET_IMPORT_CHUNK_BYTES: usize = 256 * 1024;
const DEFAULT_ASSET_PREVIEW_MAX_BYTES: usize = 2 * 1024 * 1024;
const DEFAULT_CANVAS_CATALOG_LIMIT: usize = 100;
const PACKAGED_UPGRADE_DOCUMENT_ID: &str = "packaged-upgrade-document";
const PACKAGED_UPGRADE_DOCUMENT_TITLE: &str = "이전 버전 문서";
const PACKAGED_UPGRADE_DOCUMENT_BODY: &str = "# 이전 버전 문서\n\n업그레이드 보존 검증\n";

/// Startup-owned monotonic-enough clock for the personal-local REST rate bucket.
struct SystemLocalRestRateLimitClock;

impl KnowledgeAccessRateLimitClock for SystemLocalRestRateLimitClock {
    fn now_seconds(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopLocalRestConnectionResponse {
    state: &'static str,
    endpoint: Option<String>,
    error: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    token: Option<String>,
}

impl DesktopLocalRestConnectionResponse {
    fn from_result(mut result: DesktopLocalRestLifecycleCommandResult) -> Self {
        let status = result.status();
        Self {
            state: status.state(),
            endpoint: status.endpoint().map(str::to_string),
            error: status.error(),
            token: result
                .take_reveal()
                .map(|reveal| reveal.expose_for_explicit_copy().to_string()),
        }
    }
}

#[tauri::command]
fn enable_desktop_local_rest(
    worker: tauri::State<'_, DesktopPersonalLocalRestWorker>,
) -> DesktopLocalRestConnectionResponse {
    DesktopLocalRestConnectionResponse::from_result(
        worker.execute_with_reveal(DesktopLocalRestLifecycleCommand::Enable),
    )
}

#[tauri::command]
fn rotate_desktop_local_rest(
    worker: tauri::State<'_, DesktopPersonalLocalRestWorker>,
) -> DesktopLocalRestConnectionResponse {
    DesktopLocalRestConnectionResponse::from_result(
        worker.execute_with_reveal(DesktopLocalRestLifecycleCommand::Rotate),
    )
}

#[tauri::command]
fn disable_desktop_local_rest(
    worker: tauri::State<'_, DesktopPersonalLocalRestWorker>,
) -> DesktopLocalRestConnectionResponse {
    DesktopLocalRestConnectionResponse::from_result(
        worker.execute_with_reveal(DesktopLocalRestLifecycleCommand::Disable),
    )
}

#[tauri::command]
fn desktop_local_rest_status(
    worker: tauri::State<'_, DesktopPersonalLocalRestWorker>,
) -> DesktopLocalRestConnectionResponse {
    let status = worker.status();
    DesktopLocalRestConnectionResponse {
        state: status.state(),
        endpoint: status.endpoint().map(str::to_string),
        error: status.error(),
        token: None,
    }
}

#[derive(Debug, Clone, Copy)]
struct PackagedSmokeExternalPathLauncher;

impl ExternalPathLauncher for PackagedSmokeExternalPathLauncher {
    fn launch(&self, path: &Path) -> Result<(), ()> {
        path.is_file().then_some(()).ok_or(())
    }
}

#[derive(Debug, Clone, Copy)]
struct NativePackagedTopologyScaleMemoryProvider;

impl PackagedTopologyScaleMemoryProvider for NativePackagedTopologyScaleMemoryProvider {
    fn resident_bytes(&self) -> Result<u64, ()> {
        native_process_resident_bytes()
    }
}

#[cfg(target_os = "macos")]
fn native_process_resident_bytes() -> Result<u64, ()> {
    #[repr(C)]
    struct TimeValue {
        seconds: i32,
        microseconds: i32,
    }
    #[repr(C)]
    struct MachTaskBasicInfo {
        virtual_size: u64,
        resident_size: u64,
        resident_size_max: u64,
        user_time: TimeValue,
        system_time: TimeValue,
        policy: i32,
        suspend_count: i32,
    }
    unsafe extern "C" {
        fn mach_task_self() -> u32;
        fn task_info(
            target_task: u32,
            flavor: i32,
            task_info_out: *mut i32,
            task_info_count: *mut u32,
        ) -> i32;
    }
    const MACH_TASK_BASIC_INFO: i32 = 20;
    let mut info = std::mem::MaybeUninit::<MachTaskBasicInfo>::zeroed();
    let mut count = (std::mem::size_of::<MachTaskBasicInfo>() / std::mem::size_of::<i32>()) as u32;
    let result = unsafe {
        task_info(
            mach_task_self(),
            MACH_TASK_BASIC_INFO,
            info.as_mut_ptr().cast(),
            &mut count,
        )
    };
    if result != 0 {
        return Err(());
    }
    let resident_size = unsafe { info.assume_init() }.resident_size;
    (resident_size > 0).then_some(resident_size).ok_or(())
}

#[cfg(not(target_os = "macos"))]
fn native_process_resident_bytes() -> Result<u64, ()> {
    Err(())
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();

    if args.first().is_some_and(|arg| arg == ACCEPTANCE_FLAG) {
        let temporary_root = std::env::temp_dir();
        let profile = match OwnedAcceptanceProfile::from_args(&args, &temporary_root) {
            Ok(profile) => profile,
            Err(error) => {
                eprintln!("local_acceptance=failed error_code={}", error.code());
                std::process::exit(1);
            }
        };
        run_tauri_app_with_data_root(DesktopDataRoot::LocalAcceptance(profile), None, None);
        return;
    }

    if args.first().is_some_and(|arg| arg == "--shell-smoke") {
        run_shell_smoke(args.get(1).cloned());
        return;
    }

    if args.first().is_some_and(|arg| arg == "--packaged-smoke") {
        run_packaged_smoke();
        return;
    }

    if args
        .first()
        .is_some_and(|arg| arg == "--packaged-local-rest-smoke")
    {
        let Some(root) = args.get(1).map(PathBuf::from) else {
            print_packaged_local_rest_smoke_failure("PROFILE_MISSING");
            std::process::exit(1);
        };
        run_packaged_local_rest_smoke(root);
        return;
    }

    if args
        .first()
        .is_some_and(|arg| arg == "--packaged-data-preservation-smoke")
    {
        let Some(profile) = args.get(1).map(PathBuf::from) else {
            println!(
                "packaged_data_preservation=failed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 error_code=PACKAGED_DATA_PRESERVATION_PROFILE_MISSING"
            );
            let _ = std::io::stdout().flush();
            std::process::exit(1);
        };
        if let Err(code) = packaged_data_preservation_smoke::run_initial(&profile) {
            println!(
                "packaged_data_preservation=failed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 error_code=PACKAGED_DATA_PRESERVATION_{code}"
            );
            let _ = std::io::stdout().flush();
            std::process::exit(1);
        }
        return;
    }

    if args
        .first()
        .is_some_and(|arg| arg == "--packaged-data-preservation-smoke-restart")
    {
        let Some(profile) = args.get(1).map(PathBuf::from) else {
            println!(
                "packaged_data_preservation_restart=failed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 error_code=PACKAGED_DATA_PRESERVATION_RESTART_PROFILE_MISSING"
            );
            let _ = std::io::stdout().flush();
            std::process::exit(1);
        };
        if let Err(code) = packaged_data_preservation_smoke::verify_restart(&profile) {
            println!(
                "packaged_data_preservation_restart=failed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 error_code=PACKAGED_DATA_PRESERVATION_RESTART_{code}"
            );
            let _ = std::io::stdout().flush();
            std::process::exit(1);
        }
        return;
    }

    if args.first().is_some_and(|arg| arg == "--packaged-ui-smoke") {
        let Some(root) = args.get(1).map(PathBuf::from) else {
            println!("phase012_packaged_ui_smoke=failed");
            println!("error_code=PHASE012_PACKAGED_UI_PROFILE_MISSING");
            std::process::exit(1);
        };
        run_tauri_app(Some(root), Some(PackagedUiSmokeStage::Initial), None);
        return;
    }

    if args
        .first()
        .is_some_and(|arg| arg == "--packaged-ui-smoke-upgrade")
    {
        let Some(root) = args.get(1).map(PathBuf::from) else {
            println!("phase015_packaged_ui_smoke_initial=failed");
            println!("upgrade_existing_document_readback_verified=false");
            println!("error_code=PHASE016_PACKAGED_UI_UPGRADE_PROFILE_MISSING");
            std::process::exit(1);
        };
        if let Err(error_code) = seed_packaged_upgrade_profile(&root) {
            println!("phase015_packaged_ui_smoke_initial=failed");
            println!("upgrade_existing_document_readback_verified=false");
            println!("error_code={error_code}");
            std::process::exit(1);
        }
        run_tauri_app(
            Some(root),
            Some(PackagedUiSmokeStage::UpgradeVerification),
            None,
        );
        return;
    }

    if args
        .first()
        .is_some_and(|arg| arg == "--packaged-ui-smoke-restart")
    {
        let Some(root) = args.get(1).map(PathBuf::from) else {
            println!("phase015_packaged_ui_smoke_restart=failed");
            println!("error_code=PHASE015_PACKAGED_UI_PROFILE_MISSING");
            std::process::exit(1);
        };
        run_tauri_app(
            Some(root),
            Some(PackagedUiSmokeStage::RestartVerification),
            None,
        );
        return;
    }

    if args
        .first()
        .is_some_and(|arg| arg == "--packaged-ui-visual-smoke")
    {
        let Some(root) = args.get(1).map(PathBuf::from) else {
            println!("phase016_packaged_ui_visual_smoke=failed");
            println!("error_code=PHASE016_PACKAGED_UI_PROFILE_MISSING");
            std::process::exit(1);
        };
        run_tauri_app(Some(root), Some(PackagedUiSmokeStage::VisualEvidence), None);
        return;
    }

    if args
        .first()
        .is_some_and(|arg| arg == "--packaged-ui-scale-smoke")
    {
        let Some(root) = args.get(1).map(PathBuf::from) else {
            println!("topology_scale_budget=failed");
            println!("error_code=PACKAGED_TOPOLOGY_SCALE_PROFILE_MISSING");
            std::process::exit(1);
        };
        let identity = args.get(2).zip(args.get(3)).and_then(|(source, app)| {
            PackagedTopologyScaleIdentity::enabled(source.clone(), app.clone()).ok()
        });
        let Some(identity) = identity else {
            println!("topology_scale_budget=failed");
            println!("error_code=PACKAGED_TOPOLOGY_SCALE_FINGERPRINT_INVALID");
            std::process::exit(1);
        };
        run_tauri_app(
            Some(root),
            Some(PackagedUiSmokeStage::ScaleEvidence),
            Some(identity),
        );
        return;
    }

    run_tauri_app(None, None, None);
}

fn run_shell_smoke(command: Option<String>) {
    let command = command.unwrap_or_else(|| "open_workspace".to_string());
    let response = route_desktop_command(DesktopShellRequest { command });

    println!("Sponzey Cabinet desktop shell");
    println!("boundary={}", response.boundary);
    println!("command={}", response.command);
}

fn run_packaged_smoke() {
    let report = create_desktop_package_smoke_report();

    println!("Sponzey Cabinet packaged desktop smoke");
    println!("boundary={}", report.boundary);
    println!("dist_dir={}", report.dist_dir.display());
    println!("index_html_exists={}", report.index_html_exists);
    println!("app_bundle_exists={}", report.app_bundle_exists);
    println!("styles_css_exists={}", report.styles_css_exists);
    println!("node_runtime_required={}", report.node_runtime_required);

    if !report.index_html_exists || !report.app_bundle_exists || !report.styles_css_exists {
        std::process::exit(1);
    }
}

const PACKAGED_LOCAL_REST_SMOKE_FIXTURE: &str = "packaged-local-rest-current-v1";
const PACKAGED_LOCAL_REST_SMOKE_DOCUMENT_ID: &str = "package-rest-smoke-document";
const PACKAGED_LOCAL_REST_SMOKE_MARKER: &str = "packaged-local-rest-needle";

/// Keeps the explicit packaged REST smoke isolated from a user's persistent macOS Keychain.
#[derive(Default)]
struct PackagedLocalRestSmokeCredentialStore {
    current: Option<LocalBearerSecret>,
}

fn use_ephemeral_rest_credentials(local_acceptance: bool) -> bool {
    local_acceptance
}

impl LocalBearerCredentialStore for PackagedLocalRestSmokeCredentialStore {
    fn replace(&mut self, secret: LocalBearerSecret) -> Result<(), LocalBearerCredentialPortError> {
        self.current = Some(secret);
        Ok(())
    }

    fn matches(
        &self,
        presented: &PresentedLocalBearer,
    ) -> Result<bool, LocalBearerCredentialPortError> {
        Ok(self.current.as_ref().is_some_and(|stored| {
            constant_time_secret_match(
                stored.expose_for_secure_boundary().as_bytes(),
                presented.expose_for_secure_boundary().as_bytes(),
            )
        }))
    }

    fn revoke(&mut self) -> Result<(), LocalBearerCredentialPortError> {
        self.current = None;
        Ok(())
    }
}

fn constant_time_secret_match(left: &[u8], right: &[u8]) -> bool {
    let mut difference = left.len() ^ right.len();
    for index in 0..left.len().max(right.len()) {
        difference |= usize::from(*left.get(index).unwrap_or(&0) ^ *right.get(index).unwrap_or(&0));
    }
    difference == 0
}

fn run_packaged_local_rest_smoke(root: PathBuf) {
    let result = (|| {
        let policy = DocumentBodyPolicy::new(DEFAULT_DOCUMENT_BODY_MAX_BYTES)
            .map_err(|_| "BODY_POLICY_INVALID")?;
        LocalDocumentStoreMigration::new(root.clone(), policy)
            .execute()
            .map_err(|_| "WORKSPACE_INIT_FAILED")?;
        let authoring =
            DesktopDocumentAuthoringRuntime::new(root.clone(), DEFAULT_DOCUMENT_BODY_MAX_BYTES)
                .map_err(|_| "AUTHORING_INIT_FAILED")?;
        let created = authoring.execute(DesktopDocumentAuthoringRequestDto::Create {
            workspace_id: "workspace-1".to_string(),
            document_id: PACKAGED_LOCAL_REST_SMOKE_DOCUMENT_ID.to_string(),
            path: "smoke/rest.md".to_string(),
            body: format!("# Local REST smoke\n{PACKAGED_LOCAL_REST_SMOKE_MARKER}"),
            version_id: "package-rest-smoke-version".to_string(),
            snapshot_ref: "package-rest-smoke-snapshot".to_string(),
            author: "local-user".to_string(),
            summary: "Created".to_string(),
        });
        if !created.ok {
            return Err("DOCUMENT_CREATE_FAILED");
        }
        let workspace = WorkspaceId::new("workspace-1").map_err(|_| "WORKSPACE_INVALID")?;
        let document_id = DocumentId::new(PACKAGED_LOCAL_REST_SMOKE_DOCUMENT_ID)
            .map_err(|_| "DOCUMENT_INVALID")?;
        let title = DocumentTitle::new("Local REST smoke").map_err(|_| "TITLE_INVALID")?;
        let path = DocumentPath::new("smoke/rest.md").map_err(|_| "PATH_INVALID")?;
        let body = DocumentBody::new(
            &format!("# Local REST smoke\n{PACKAGED_LOCAL_REST_SMOKE_MARKER}"),
            policy,
        )
        .map_err(|_| "BODY_INVALID")?;
        let mut search = Fts5SearchIndex::open(&root.join("search-projection.sqlite"))
            .map_err(|_| "SEARCH_INIT_FAILED")?;
        search
            .upsert_document(
                &workspace,
                SearchDocumentRecord::new(document_id.clone(), title, path, body),
            )
            .map_err(|_| "SEARCH_INDEX_FAILED")?;
        let handle = search
            .resource_for_document(&workspace, &document_id)
            .map_err(|_| "RESOURCE_LOOKUP_FAILED")?
            .ok_or("RESOURCE_MISSING")?;
        let document_uri =
            V2PublicResourceUri::from_handle(V2PublicResourceKind::Document, &handle)
                .as_str()
                .to_string();
        let ports = Arc::new(
            PersonalLocalKnowledgePorts::open(&root, policy)
                .map_err(|_| "KNOWLEDGE_PORTS_FAILED")?,
        );
        let context = TrustedAccessContext::new(
            UserId::new("desktop-local-user").map_err(|_| "ACTOR_INVALID")?,
            workspace,
            AccessAudience::new("cabinet-server").map_err(|_| "AUDIENCE_INVALID")?,
            vec![ToolScope::Search, ToolScope::Read, ToolScope::Query],
        )
        .map_err(|_| "CONTEXT_INVALID")?;
        let rate_limit = InMemoryKnowledgeAccessRateLimit::new(
            KnowledgeAccessRateLimitPolicy::new(8, 60, 1).map_err(|_| "RATE_POLICY_INVALID")?,
            SystemLocalRestRateLimitClock,
        );
        let worker = DesktopPersonalLocalRestWorker::spawn(
            context,
            ports,
            PersonalLocalRestLifecycleEffects::new(
                OsLocalBearerGenerator::new(),
                PackagedLocalRestSmokeCredentialStore::default(),
            ),
            rate_limit,
            DurableKnowledgeAccessAudit::new(root),
        );
        let mut enabled = worker.execute_with_reveal(DesktopLocalRestLifecycleCommand::Enable);
        let endpoint = enabled
            .status()
            .endpoint()
            .ok_or_else(|| packaged_local_rest_enable_failure_code(enabled.status()))?
            .to_string();
        let bearer = enabled
            .take_reveal()
            .ok_or("REST_BEARER_UNAVAILABLE")?
            .expose_for_explicit_copy()
            .to_string();
        assert_packaged_local_rest_success(
            &endpoint,
            &bearer,
            "/api/v2/knowledge/search",
            &format!(
                r#"{{"text":"{PACKAGED_LOCAL_REST_SMOKE_MARKER}","sources":["document"],"limit":10}}"#
            ),
            PACKAGED_LOCAL_REST_SMOKE_MARKER,
        )?;
        assert_packaged_local_rest_success(
            &endpoint,
            &bearer,
            "/api/v2/knowledge/documents/read",
            &format!(r#"{{"uri":"{document_uri}"}}"#),
            PACKAGED_LOCAL_REST_SMOKE_MARKER,
        )?;
        if worker
            .execute(DesktopLocalRestLifecycleCommand::Disable)
            .state()
            != "disabled"
        {
            return Err("REST_DISABLE_FAILED");
        }
        Ok(())
    })();

    match result {
        Ok(()) => {
            println!(
                "packaged_local_rest_smoke=passed fixture_fingerprint={PACKAGED_LOCAL_REST_SMOKE_FIXTURE} operations=enable,search,read,disable external_runtime_required=false"
            );
        }
        Err(code) => {
            print_packaged_local_rest_smoke_failure(code);
            std::process::exit(1);
        }
    }
}

fn packaged_local_rest_enable_failure_code(
    status: &DesktopLocalRestLifecycleStatus,
) -> &'static str {
    match status.error() {
        Some("credential_preparation_failed") => "REST_CREDENTIAL_PREPARATION_FAILED",
        Some("bind_failed") => "REST_BIND_FAILED",
        Some("start_rollback_failed") => "REST_START_ROLLBACK_FAILED",
        Some("invalid_transition") => "REST_INVALID_TRANSITION",
        _ => "REST_ENABLE_FAILED",
    }
}

fn assert_packaged_local_rest_success(
    endpoint: &str,
    bearer: &str,
    route: &str,
    body: &str,
    expected_fixture: &str,
) -> Result<(), &'static str> {
    let address = endpoint
        .strip_prefix("http://")
        .ok_or("ENDPOINT_INVALID")?
        .to_string();
    let host = address.clone();
    let request = format!(
        "POST {route} HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {bearer}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len(),
    );
    let client = thread::spawn(move || -> Result<Vec<u8>, &'static str> {
        let mut stream = TcpStream::connect(address).map_err(|_| "CLIENT_CONNECT_FAILED")?;
        stream
            .set_read_timeout(Some(Duration::from_secs(1)))
            .map_err(|_| "CLIENT_TIMEOUT_CONFIG_FAILED")?;
        stream
            .write_all(request.as_bytes())
            .map_err(|_| "CLIENT_WRITE_FAILED")?;
        read_complete_packaged_local_rest_response(&mut stream)
    });
    let response = client.join().map_err(|_| "CLIENT_THREAD_FAILED")??;
    if !response.starts_with(b"HTTP/1.1 200") {
        return Err("REST_REQUEST_FAILED");
    }
    packaged_local_rest_response_contains_fixture(&response, expected_fixture)
        .then_some(())
        .ok_or("REST_RESPONSE_READBACK_FAILED")
}

fn read_complete_packaged_local_rest_response(
    stream: &mut TcpStream,
) -> Result<Vec<u8>, &'static str> {
    let mut response = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let read = stream.read(&mut chunk).map_err(|_| "CLIENT_READ_FAILED")?;
        if read == 0 {
            return response_is_complete(&response)
                .then_some(response)
                .ok_or("CLIENT_RESPONSE_INCOMPLETE");
        }
        response.extend_from_slice(&chunk[..read]);
        if response_is_complete(&response) {
            return Ok(response);
        }
    }
}

fn response_is_complete(response: &[u8]) -> bool {
    let Some(header_end) = response.windows(4).position(|window| window == b"\r\n\r\n") else {
        return false;
    };
    let Ok(headers) = std::str::from_utf8(&response[..header_end]) else {
        return false;
    };
    headers
        .lines()
        .find_map(|line| line.strip_prefix("content-length: "))
        .and_then(|value| value.parse::<usize>().ok())
        .is_some_and(|content_length| response.len() >= header_end + 4 + content_length)
}

/// Validates only the complete success body and synthetic marker; it never exposes response text.
fn packaged_local_rest_response_contains_fixture(response: &[u8], fixture: &str) -> bool {
    if fixture.is_empty()
        || !response.starts_with(b"HTTP/1.1 200")
        || !response_is_complete(response)
    {
        return false;
    }
    let Some(header_end) = response.windows(4).position(|window| window == b"\r\n\r\n") else {
        return false;
    };
    response[header_end + 4..]
        .windows(fixture.len())
        .any(|window| window == fixture.as_bytes())
}

fn print_packaged_local_rest_smoke_failure(code: &str) {
    println!(
        "packaged_local_rest_smoke=failed fixture_fingerprint={PACKAGED_LOCAL_REST_SMOKE_FIXTURE} error_code={code}"
    );
}

#[tauri::command]
fn route_desktop_shell_command(
    command: String,
) -> cabinet_desktop_shell::DesktopShellCommandResponse {
    route_tauri_command(command)
}

#[tauri::command]
fn route_desktop_local_command(
    request: DesktopLocalCommandRequestDto,
) -> DesktopLocalCommandRuntimeResponse {
    route_local_desktop_command_request(request)
}

#[tauri::command]
fn get_desktop_workspace_home(
    request: DesktopLocalCommandRequestDto,
    runtime: tauri::State<'_, DesktopWorkspaceHomeRuntime>,
) -> DesktopWorkspaceHomeCommandResponse {
    runtime.execute(request)
}

#[tauri::command]
fn get_desktop_document_navigator(
    request: DesktopDocumentNavigatorRequestDto,
    runtime: tauri::State<'_, DesktopDocumentNavigatorRuntime>,
) -> DesktopDocumentNavigatorCommandResponse {
    runtime.execute(request)
}

#[tauri::command]
fn search_desktop_documents(
    request: DesktopDocumentSearchRequestDto,
    runtime: tauri::State<'_, DesktopDocumentSearchRuntime>,
) -> DesktopDocumentSearchCommandResponse {
    runtime.execute(request)
}

#[tauri::command]
fn get_desktop_document_backlinks(
    request: DesktopDocumentBacklinksRequest,
    runtime: tauri::State<'_, DesktopDocumentBacklinksRuntime>,
) -> DesktopDocumentBacklinksResponse {
    runtime.execute(request)
}

#[tauri::command]
fn search_desktop_v2_knowledge(
    request: DesktopV2KnowledgeSearchRequestDto,
    runtime: tauri::State<'_, DesktopV2KnowledgeSearchRuntime>,
) -> DesktopV2KnowledgeSearchCommandResponse {
    runtime.execute(request)
}

#[tauri::command]
fn read_desktop_v2_knowledge(
    request: DesktopV2KnowledgeReadRequestDto,
    runtime: tauri::State<'_, DesktopV2KnowledgeAccessRuntime>,
) -> DesktopV2KnowledgeAccessResponse {
    runtime.read_current(request)
}

#[tauri::command]
fn list_desktop_v2_knowledge_related(
    request: DesktopV2KnowledgeRelatedRequestDto,
    runtime: tauri::State<'_, DesktopV2KnowledgeAccessRuntime>,
) -> DesktopV2KnowledgeAccessResponse {
    runtime.list_related(request)
}

#[tauri::command]
fn search_desktop_assets(
    request: DesktopAssetSearchRequestDto,
    runtime: tauri::State<'_, DesktopAssetSearchRuntime>,
) -> DesktopAssetSearchResponse {
    runtime.execute(request)
}

#[tauri::command]
fn execute_desktop_document_authoring(
    request: DesktopDocumentAuthoringRequestDto,
    runtime: tauri::State<'_, DesktopDocumentAuthoringRuntime>,
) -> DesktopDocumentAuthoringCommandResponse {
    runtime.execute(request)
}

#[tauri::command]
fn execute_desktop_quick_capture(
    app: tauri::AppHandle,
    request: DesktopQuickCaptureRequestDto,
    runtime: tauri::State<'_, DesktopQuickCaptureRuntime>,
) -> DesktopQuickCaptureResponse {
    runtime.execute_with_publication(request, |workspace, document| {
        let app = app.clone();
        let workspace_id = workspace.as_str().to_string();
        let document_id = document.as_str().to_string();
        tauri::async_runtime::spawn_blocking(move || {
            let projection = app.state::<DesktopProjectionRuntime>();
            let _ = projection.run_once();
            let freshness = projection.get_freshness(&workspace_id, &document_id);
            let projection_ready = freshness.ok && freshness.state.as_deref() == Some("ready");
            let _ = app.emit_to("main", "cabinet-quick-capture-saved", serde_json::json!({
                "workspaceId": workspace_id,
                "documentId": document_id,
                "projectionReady": projection_ready,
            }));
        });
    })
}

#[tauri::command]
fn load_desktop_quick_capture_draft(
    runtime: tauri::State<'_, DesktopQuickCaptureRuntime>,
) -> DesktopQuickCaptureDraftPrivateResponse {
    runtime.load_private_draft()
}

#[tauri::command]
fn save_desktop_quick_capture_draft(
    request: DesktopQuickCaptureRequestDto,
    runtime: tauri::State<'_, DesktopQuickCaptureRuntime>,
) -> DesktopQuickCaptureResponse {
    runtime.save_private_draft(request)
}

#[tauri::command]
fn discard_desktop_quick_capture_draft(
    runtime: tauri::State<'_, DesktopQuickCaptureRuntime>,
) -> DesktopQuickCaptureResponse {
    runtime.discard_draft()
}

#[tauri::command]
fn dismiss_desktop_quick_capture_window(
    window: tauri::WebviewWindow,
) -> DesktopQuickCaptureResponse {
    struct CaptureWindow(tauri::WebviewWindow);
    impl quick_capture_host::QuickCaptureDismissWindow for CaptureWindow {
        fn label(&self) -> &str { self.0.label() }
        fn hide(&self) -> Result<(), quick_capture_host::QuickCaptureDismissError> {
            self.0.hide().map_err(|_| quick_capture_host::QuickCaptureDismissError::HideFailed)
        }
        fn is_visible(&self) -> Result<bool, quick_capture_host::QuickCaptureDismissError> {
            self.0.is_visible().map_err(|_| quick_capture_host::QuickCaptureDismissError::HideFailed)
        }
    }
    match quick_capture_host::dismiss_quick_capture_window(&CaptureWindow(window)) {
        Ok(()) => DesktopQuickCaptureResponse { ok: true, error_code: None, retryable: false },
        Err(quick_capture_host::QuickCaptureDismissError::UnexpectedWindow) => DesktopQuickCaptureResponse {
            ok: false, error_code: Some("QUICK_CAPTURE_WINDOW_INVALID".into()), retryable: false,
        },
        Err(quick_capture_host::QuickCaptureDismissError::HideFailed) => DesktopQuickCaptureResponse {
            ok: false, error_code: Some("QUICK_CAPTURE_WINDOW_DISMISS_FAILED".into()), retryable: true,
        },
    }
}

#[tauri::command]
fn open_desktop_quick_capture_document(
    app: tauri::AppHandle,
    runtime: tauri::State<'_, DesktopQuickCaptureRuntime>,
) -> DesktopQuickCaptureResponse {
    if !runtime.has_completed_document_to_open() {
        return DesktopQuickCaptureResponse { ok: false, error_code: Some("QUICK_CAPTURE_DOCUMENT_UNAVAILABLE".to_string()), retryable: false };
    }
    let Some(window) = app.get_webview_window("main") else {
        return DesktopQuickCaptureResponse { ok: false, error_code: Some("QUICK_CAPTURE_DOCUMENT_UNAVAILABLE".to_string()), retryable: true };
    };
    if window.show().is_err() || window.set_focus().is_err() || app.emit_to("main", "cabinet-quick-capture-open", ()).is_err() {
        return DesktopQuickCaptureResponse { ok: false, error_code: Some("QUICK_CAPTURE_DOCUMENT_UNAVAILABLE".to_string()), retryable: true };
    }
    DesktopQuickCaptureResponse { ok: true, error_code: None, retryable: false }
}

#[tauri::command]
fn take_desktop_quick_capture_document(
    runtime: tauri::State<'_, DesktopQuickCaptureRuntime>,
) -> DesktopQuickCaptureOpenPrivateResponse {
    runtime.take_private_completed_document()
}

#[tauri::command]
fn get_desktop_inbox(
    request: DesktopInboxQueryRequestDto,
    runtime: tauri::State<'_, DesktopInboxRuntime>,
) -> DesktopInboxQueryResponse {
    runtime.execute(request)
}

#[tauri::command]
fn resolve_desktop_inbox_document(
    request: DesktopInboxCompletionRequestDto,
    runtime: tauri::State<'_, DesktopInboxRuntime>,
) -> DesktopInboxOpenResponse {
    runtime.open(request)
}

#[tauri::command]
fn complete_desktop_inbox_item(
    request: DesktopInboxCompletionRequestDto,
    runtime: tauri::State<'_, DesktopInboxRuntime>,
) -> DesktopInboxCompletionResponse {
    runtime.complete(request)
}

#[tauri::command]
fn execute_desktop_document_mutation(
    request: DesktopDocumentMutationRequestDto,
    runtime: tauri::State<'_, DesktopDocumentMutationRuntime>,
) -> DesktopDocumentAuthoringCommandResponse {
    runtime.execute(request)
}

#[tauri::command]
fn execute_desktop_document_query(
    request: DesktopDocumentQueryRequestDto,
    runtime: tauri::State<'_, DesktopDocumentQueryRuntime>,
) -> DesktopDocumentQueryResponse {
    runtime.execute(request)
}

#[tauri::command]
fn execute_desktop_document_diff(
    request: DesktopDocumentDiffRequestDto,
    runtime: tauri::State<'_, DesktopDocumentDiffRuntime>,
) -> DesktopDocumentDiffResponse {
    runtime.execute(request)
}

#[tauri::command]
fn start_desktop_document_diff_operation(
    request: DesktopDocumentDiffOperationRequestDto,
    runtime: tauri::State<'_, DesktopDocumentDiffOperationRuntime>,
) -> DesktopDocumentDiffOperationResponse {
    runtime.start(request)
}

#[tauri::command]
fn get_desktop_document_diff_operation_status(
    request: DesktopDocumentDiffOperationTokenRequestDto,
    runtime: tauri::State<'_, DesktopDocumentDiffOperationRuntime>,
) -> DesktopDocumentDiffOperationResponse {
    runtime.status(request)
}

#[tauri::command]
fn cancel_desktop_document_diff_operation(
    request: DesktopDocumentDiffOperationTokenRequestDto,
    runtime: tauri::State<'_, DesktopDocumentDiffOperationRuntime>,
) -> DesktopDocumentDiffOperationResponse {
    runtime.cancel(request)
}

fn packaged_canvas_command_diagnostic(
    mode: PackagedUiSmokeMode,
    response: &DesktopCanvasResponse,
) -> Option<String> {
    if !mode.is_enabled() {
        return None;
    }
    let error_code = if response.ok {
        "none"
    } else {
        match response.error_code.as_deref() {
            Some(code @ ("workspace_mutation_claim.conflict"
                | "workspace_mutation_claim.storage_unavailable"
                | "workspace_mutation_claim.corrupted"
                | "CANVAS_INVALID_INPUT" | "CANVAS_NOT_FOUND"
                | "CANVAS_ALREADY_EXISTS" | "CANVAS_PERMISSION_DENIED"
                | "CANVAS_NODE_NOT_FOUND" | "CANVAS_NODE_TARGET_MISMATCH"
                | "CANVAS_EDGE_NOT_FOUND" | "CANVAS_DOCUMENT_TARGET_NOT_FOUND"
                | "CANVAS_ASSET_TARGET_NOT_FOUND" | "CANVAS_VERSION_CONFLICT"
                | "CANVAS_INVALID_STATE" | "CANVAS_INVALID_GRAPH"
                | "CANVAS_INVALID_GEOMETRY" | "CANVAS_NODE_LIMIT_EXCEEDED"
                | "CANVAS_EDGE_LIMIT_EXCEEDED" | "CANVAS_STORAGE_UNAVAILABLE"
                | "CANVAS_RECOVERY_REQUIRED" | "CANVAS_MUTATION_INVALID_AUTHORITY"
                | "CANVAS_ASSET_SCOPE_UNAVAILABLE" | "CANVAS_BLOCKED_MISSING_ASSETS"
                | "CANVAS_GRAPH_PROJECTION_INVALID" | "CANVAS_GRAPH_PROJECTION_LIMIT_EXCEEDED"
                | "CANVAS_GRAPH_PROJECTION_RECOVERY_REQUIRED" | "CANVAS_GRAPH_PROJECTION_CORRUPTED"
                | "CANVAS_TARGET_RECOVERY_REQUIRED" | "CANVAS_TARGET_INVALID_INPUT"
                | "CANVAS_TARGET_STORAGE_UNAVAILABLE" | "CANVAS_PROJECTION_STALE")) => code,
            _ => "CANVAS_UNKNOWN_FAILURE",
        }
    };
    Some(format!(
        "packaged_canvas_command_result ok={} error_code={} retryable={} recovery_required={}",
        response.ok, error_code, response.retryable, response.recovery_required,
    ))
}

#[tauri::command]
fn execute_desktop_canvas(
    request: DesktopCanvasRequestDto,
    runtime: tauri::State<'_, DesktopCanvasRuntime>,
    mode: tauri::State<'_, PackagedUiSmokeMode>,
) -> DesktopCanvasResponse {
    let response = runtime.execute(request);
    if let Some(line) = packaged_canvas_command_diagnostic(*mode, &response) {
        println!("{line}");
    }
    response
}

#[tauri::command]
fn get_desktop_canvas_catalog(
    request: DesktopCanvasCatalogQueryRequestDto,
    runtime: tauri::State<'_, DesktopCanvasCatalogRuntime>,
) -> DesktopCanvasCatalogResponse {
    runtime.query(request)
}

#[tauri::command]
fn select_desktop_canvas(
    request: DesktopCanvasCatalogSelectRequestDto,
    runtime: tauri::State<'_, DesktopCanvasCatalogRuntime>,
) -> DesktopCanvasCatalogResponse {
    runtime.select(request)
}

#[tauri::command]
fn get_desktop_knowledge_graph(
    request: DesktopLocalCommandRequestDto,
    runtime: tauri::State<'_, DesktopKnowledgeGraphRuntime>,
) -> DesktopKnowledgeGraphCommandResponse {
    runtime.execute(request)
}

#[tauri::command]
fn get_desktop_global_knowledge_graph(
    request: DesktopGlobalKnowledgeGraphRequestDto,
    runtime: tauri::State<'_, DesktopGlobalKnowledgeGraphRuntime>,
) -> DesktopGlobalKnowledgeGraphCommandResponse {
    runtime.execute(request)
}

#[tauri::command]
fn get_desktop_graph_preference(
    request: DesktopGraphPreferenceLoadRequestDto,
    runtime: tauri::State<'_, DesktopGraphPreferenceRuntime>,
) -> DesktopGraphPreferenceLoadResponse {
    runtime.load(request)
}

#[tauri::command]
fn save_desktop_graph_preference(
    request: DesktopGraphPreferenceSaveRequestDto,
    runtime: tauri::State<'_, DesktopGraphPreferenceRuntime>,
) -> DesktopGraphPreferenceSaveResponse {
    runtime.save(request)
}

#[tauri::command]
fn get_desktop_document_assets(
    request: DesktopLocalCommandRequestDto,
    runtime: tauri::State<'_, DesktopDocumentAssetsRuntime>,
) -> DesktopDocumentAssetsCommandResponse {
    runtime.execute(request)
}

#[tauri::command]
fn get_desktop_asset_detail(
    request: DesktopAssetDetailRequestDto,
    runtime: tauri::State<'_, DesktopDocumentAssetsRuntime>,
) -> DesktopAssetDetailResponse {
    runtime.detail(request)
}

#[tauri::command]
fn get_desktop_asset_preview(
    request: DesktopAssetDetailRequestDto,
    runtime: tauri::State<'_, DesktopDocumentAssetsRuntime>,
) -> DesktopAssetPreviewResponse {
    runtime.preview(request)
}

#[tauri::command]
async fn preview_desktop_asset_original_deletion(
    request: DesktopOriginalDeletionPreviewRequest,
    runtime: tauri::State<'_, DesktopAssetOriginalDeletionRuntime>,
) -> Result<DesktopOriginalDeletionPreviewResponse, &'static str> {
    let owned = runtime.inner().clone();
    Ok(tauri::async_runtime::spawn_blocking(move || owned.preview_for_assets(request))
        .await.unwrap_or(DesktopOriginalDeletionPreviewResponse {
            ok: false, status: "Failed", data: None, error_code: Some("COMMAND_BRIDGE_FAILED"), retryable: true,
        }))
}

#[tauri::command]
async fn delete_desktop_asset_original(
    request: DesktopOriginalDeletionCommandRequest,
    runtime: tauri::State<'_, DesktopAssetOriginalDeletionRuntime>,
) -> Result<DesktopOriginalDeletionCommandResponse, &'static str> {
    let owned = runtime.inner().clone();
    Ok(tauri::async_runtime::spawn_blocking(move || owned.delete_for_assets(request))
        .await.unwrap_or(DesktopOriginalDeletionCommandResponse {
            ok: false, status: "RecoveryRequired", replayed: false,
            error_code: Some("COMMAND_BRIDGE_FAILED"), retryable: true,
        }))
}

#[tauri::command]
async fn open_desktop_asset_externally(
    request: DesktopAssetDetailRequestDto,
    runtime: tauri::State<'_, DesktopDocumentAssetsRuntime>,
) -> Result<DesktopAssetExternalOpenResponse, &'static str> {
    let owned = runtime.inner().clone();
    Ok(tauri::async_runtime::spawn_blocking(move || owned.open_external(request))
        .await
        .unwrap_or_else(|_| DesktopAssetExternalOpenResponse {
            ok: false,
            opened: false,
            error_code: Some("COMMAND_BRIDGE_FAILED".to_owned()),
            retryable: true,
        }))
}

#[tauri::command]
fn get_desktop_workspace_assets(
    request: DesktopWorkspaceAssetsRequestDto,
    runtime: tauri::State<'_, DesktopDocumentAssetsRuntime>,
) -> DesktopWorkspaceAssetsResponse {
    runtime.list_workspace(request)
}

#[tauri::command]
fn link_desktop_asset(
    request: DesktopDocumentAttachmentMutationRequestDto,
    runtime: tauri::State<'_, DesktopDocumentAttachmentMutationRuntime>,
) -> DesktopDocumentAttachmentMutationResponse {
    runtime.execute(request)
}

#[tauri::command]
fn unlink_desktop_asset(
    request: DesktopDocumentAttachmentMutationRequestDto,
    runtime: tauri::State<'_, DesktopDocumentAttachmentMutationRuntime>,
) -> DesktopDocumentAttachmentMutationResponse {
    runtime.execute(request)
}

#[tauri::command]
async fn select_desktop_asset_import_files(
    app: tauri::AppHandle,
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    fixture: tauri::State<'_, PackagedUiSmokeAssetFixture>,
) -> Result<DesktopAssetImportSelectionResponse, ()> {
    let paths = if mode.is_enabled() {
        Ok(fixture.selected_paths().unwrap_or_default())
    } else {
        app.dialog()
            .file()
            .blocking_pick_files()
            .unwrap_or_default()
            .into_iter()
            .map(|file| file.into_path())
            .collect::<Result<Vec<_>, _>>()
    };
    let response = match paths {
        Ok(paths) => app
            .state::<DesktopAssetImportSelectionRuntime>()
            .register_selected_paths(paths),
        Err(_) => DesktopAssetImportSelectionResponse::failure("asset_import.unsafe_source"),
    };
    Ok(response)
}

#[tauri::command]
async fn import_desktop_asset(
    request: DesktopRevisionGuardedAssetImportRequestDto,
    runtime: tauri::State<'_, DesktopAssetImportSelectionRuntime>,
) -> Result<DesktopAssetImportResponse, ()> {
    let runtime = runtime.inner().clone();
    let started = runtime.start_revision_guarded(&request);
    if started.state.as_deref() == Some("selected") {
        if let Some(operation_id) = started.operation_id.clone() {
            tauri::async_runtime::spawn(async move {
                let _ = tauri::async_runtime::spawn_blocking(move || {
                    runtime.run_started_revision_guarded(request, &operation_id)
                })
                .await;
            });
        }
    }
    Ok(started)
}

#[tauri::command]
async fn import_desktop_inline_image_asset(
    request: DesktopInlineImageAssetImportRequestDto,
    runtime: tauri::State<'_, DesktopAssetImportSelectionRuntime>,
) -> Result<DesktopAssetImportResponse, ()> {
    let runtime = runtime.inner().clone();
    let request = match runtime.prepare_inline_image_import(request) {
        Ok(request) => request,
        Err(response) => return Ok(response),
    };
    let started = runtime.start_revision_guarded(&request);
    if started.state.as_deref() == Some("selected") {
        if let Some(operation_id) = started.operation_id.clone() {
            tauri::async_runtime::spawn(async move {
                let _ = tauri::async_runtime::spawn_blocking(move || {
                    runtime.run_started_revision_guarded(request, &operation_id)
                })
                .await;
            });
        }
    }
    Ok(started)
}

#[tauri::command]
fn get_desktop_asset_import_status(
    request: DesktopAssetImportOperationRequestDto,
    runtime: tauri::State<'_, DesktopAssetImportSelectionRuntime>,
) -> DesktopAssetImportResponse {
    runtime.status(&request.workspace_id, &request.operation_id)
}

#[tauri::command]
fn cancel_desktop_asset_import(
    request: DesktopAssetImportOperationRequestDto,
    runtime: tauri::State<'_, DesktopAssetImportSelectionRuntime>,
) -> DesktopAssetImportResponse {
    runtime.cancel(&request.workspace_id, &request.operation_id)
}

#[tauri::command]
fn run_desktop_projection_worker(
    runtime: tauri::State<'_, DesktopProjectionRuntime>,
) -> DesktopProjectionRunResponse {
    runtime.run_once()
}

#[tauri::command]
fn get_desktop_projection_freshness(
    request: DesktopProjectionIdentityRequestDto,
    runtime: tauri::State<'_, DesktopProjectionRuntime>,
) -> DesktopProjectionFreshnessResponse {
    runtime.get_freshness(&request.workspace_id, &request.document_id)
}

#[tauri::command]
fn request_desktop_projection_reindex(
    request: DesktopProjectionIdentityRequestDto,
    runtime: tauri::State<'_, DesktopProjectionRuntime>,
) -> DesktopProjectionReindexResponse {
    runtime.request_reindex(&request.workspace_id, &request.document_id)
}

#[tauri::command]
fn start_desktop_projection_repair(
    request: DesktopProjectionRepairStartRequestDto,
    runtime: tauri::State<'_, DesktopProjectionRepairOperationRuntime>,
) -> DesktopProjectionRepairOperationResponse {
    runtime.start(&request.workspace_id, &request.document_id)
}

#[tauri::command]
fn get_desktop_projection_repair_status(
    request: DesktopProjectionRepairOperationRequestDto,
    runtime: tauri::State<'_, DesktopProjectionRepairOperationRuntime>,
) -> DesktopProjectionRepairOperationResponse {
    runtime.status(&request.workspace_id, &request.operation_id)
}

#[tauri::command]
fn cancel_desktop_projection_repair(
    request: DesktopProjectionRepairOperationRequestDto,
    runtime: tauri::State<'_, DesktopProjectionRepairOperationRuntime>,
) -> DesktopProjectionRepairOperationResponse {
    runtime.cancel(&request.workspace_id, &request.operation_id)
}

#[tauri::command]
fn create_desktop_backup_package(
    request: DesktopBackupPackageRequestDto,
    runtime: tauri::State<'_, DesktopBackupRecoveryRuntime>,
) -> DesktopBackupRecoveryResponse {
    runtime.create(request)
}

#[tauri::command]
fn list_desktop_backup_catalog(
    request: DesktopBackupCatalogRequestDto,
    runtime: tauri::State<'_, DesktopBackupRecoveryRuntime>,
) -> DesktopBackupCatalogResponse {
    runtime.list_catalog(request)
}

#[tauri::command]
fn preview_desktop_backup_restore(
    request: DesktopBackupPackageRequestDto,
    runtime: tauri::State<'_, DesktopBackupRecoveryRuntime>,
) -> DesktopBackupRecoveryResponse {
    runtime.preview(request)
}

#[tauri::command]
fn confirm_desktop_backup_restore(
    request: DesktopRestoreConfirmRequestDto,
    runtime: tauri::State<'_, DesktopBackupRecoveryRuntime>,
) -> DesktopBackupRecoveryResponse {
    runtime.confirm(request)
}

#[tauri::command]
fn cancel_desktop_backup_restore(
    request: DesktopRestoreCancelRequestDto,
    runtime: tauri::State<'_, DesktopBackupRecoveryRuntime>,
) -> DesktopBackupRecoveryResponse {
    runtime.cancel(request)
}

#[tauri::command]
fn recover_desktop_backup_startup(
    request: DesktopBackupRecoveryRequestDto,
    runtime: tauri::State<'_, DesktopBackupRecoveryRuntime>,
) -> DesktopBackupRecoveryResponse {
    runtime.recover_startup(request)
}

#[tauri::command]
async fn start_desktop_backup_operation(
    request: DesktopBackupOperationRequestDto,
    runtime: tauri::State<'_, DesktopBackupRecoveryRuntime>,
) -> Result<DesktopBackupOperationResponse, ()> {
    let runtime = runtime.inner().clone();
    let started = runtime.start_operation(request.clone());
    if started.ok {
        tauri::async_runtime::spawn(async move {
            let _ =
                tauri::async_runtime::spawn_blocking(move || runtime.run_operation(request)).await;
        });
    }
    Ok(started)
}

#[tauri::command]
fn get_desktop_backup_operation_status(
    request: DesktopBackupOperationRequestDto,
    runtime: tauri::State<'_, DesktopBackupRecoveryRuntime>,
) -> DesktopBackupOperationResponse {
    runtime.operation_status(request)
}

#[tauri::command]
fn cancel_desktop_backup_operation(
    request: DesktopBackupOperationRequestDto,
    runtime: tauri::State<'_, DesktopBackupRecoveryRuntime>,
) -> DesktopBackupOperationResponse {
    runtime.cancel_operation(request)
}

#[tauri::command]
async fn start_desktop_restore_operation(
    request: DesktopRestoreConfirmRequestDto,
    runtime: tauri::State<'_, DesktopBackupRecoveryRuntime>,
) -> Result<DesktopBackupRecoveryResponse, ()> {
    let runtime = runtime.inner().clone();
    let started = runtime.start_restore_operation(request.clone());
    if started.ok {
        tauri::async_runtime::spawn(async move {
            let _ = tauri::async_runtime::spawn_blocking(move || {
                runtime.run_restore_operation(request)
            })
            .await;
        });
    }
    Ok(started)
}

#[tauri::command]
fn get_desktop_restore_operation_status(
    request: DesktopRestoreCancelRequestDto,
    runtime: tauri::State<'_, DesktopBackupRecoveryRuntime>,
) -> DesktopBackupRecoveryResponse {
    runtime.restore_operation_status(request)
}

#[tauri::command]
fn retry_desktop_projection_repair(
    request: DesktopProjectionRepairOperationRequestDto,
    runtime: tauri::State<'_, DesktopProjectionRepairOperationRuntime>,
) -> DesktopProjectionRepairOperationResponse {
    runtime.retry(&request.workspace_id, &request.operation_id)
}

#[tauri::command]
fn run_desktop_projection_repair_operation(
    request: DesktopProjectionRepairOperationRequestDto,
    runtime: tauri::State<'_, DesktopProjectionRepairOperationRuntime>,
    projection: tauri::State<'_, DesktopProjectionRuntime>,
) -> DesktopProjectionRepairOperationResponse {
    runtime.run(&request.workspace_id, &request.operation_id, &projection)
}

#[tauri::command]
fn get_packaged_ui_smoke_mode(
    mode: tauri::State<'_, PackagedUiSmokeMode>,
) -> PackagedUiSmokeModeResponse {
    mode.public_response()
}

#[tauri::command]
fn start_packaged_ui_quick_capture_smoke(
    app: tauri::AppHandle,
    mode: tauri::State<'_, PackagedUiSmokeMode>,
) -> Result<(), String> {
    if !mode.allows_quick_capture_smoke() {
        return Err("PACKAGED_UI_QUICK_CAPTURE_SMOKE_DISABLED".to_owned());
    }
    request_quick_capture_window(&app);
    if app.get_webview_window(QUICK_CAPTURE_WINDOW_LABEL).is_some() {
        Ok(())
    } else {
        Err("PACKAGED_UI_QUICK_CAPTURE_WINDOW_UNAVAILABLE".to_owned())
    }
}

#[tauri::command]
fn get_packaged_topology_scale_identity(
    identity: tauri::State<'_, PackagedTopologyScaleIdentity>,
) -> PackagedTopologyScaleIdentityResponse {
    identity.public_response()
}

#[tauri::command]
fn complete_packaged_topology_scale_smoke(
    app: tauri::AppHandle,
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    identity: tauri::State<'_, PackagedTopologyScaleIdentity>,
    report: PackagedTopologyScaleCompletionRequest,
) {
    if !mode.is_enabled() {
        return;
    }
    let validation = validate_packaged_topology_scale_completion(*mode, &identity, &report);
    let passed = validation.is_ok();
    println!(
        "topology_scale_budget={}",
        if passed { "passed" } else { "failed" }
    );
    println!("source_fingerprint={}", report.source_fingerprint);
    println!("app_fingerprint={}", report.app_fingerprint);
    println!("profile_count={}", report.profile_count);
    println!("finding_count={}", report.finding_ids.len());
    if passed {
        println!("topology_metric_columns=node_count,edge_count,sample_count,mapping_p50_ms,mapping_p95_ms,mapping_max_ms,browser_ready_ms,editor_input_delay_ms,renderer_canvas_count,browser_error_count,unhandled_rejection_count,route_cycle_count,resize_sample_count,blank_stage_count,position_drift_count,camera_drift_count,pending_timer_count,active_layout_count,active_renderer_count,query_p95_ms,initial_layout_p95_ms,hover_p95_ms,pan_p95_ms,settings_p95_ms,resize_max_task_ms,heap_sample_count,peak_heap_delta_bytes,retained_heap_delta_bytes");
        for row in &report.metric_rows { println!("topology_metric_row={row}"); }
    }
    if !report.finding_ids.is_empty() {
        println!("finding_ids={}", report.finding_ids.join(","));
    }
    if let Err(error_code) = validation {
        println!("error_code={error_code}");
    }
    let _ = std::io::stdout().flush();
    let exit_code = if passed { 0 } else { 1 };
    app.exit(exit_code);
    std::process::exit(exit_code);
}

#[tauri::command]
fn get_packaged_topology_scale_memory(
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    provider: tauri::State<'_, NativePackagedTopologyScaleMemoryProvider>,
) -> Result<PackagedTopologyScaleMemoryResponse, String> {
    read_packaged_topology_scale_memory(*mode, &*provider).map_err(str::to_owned)
}

#[tauri::command]
fn corrupt_packaged_ui_smoke_canvas(
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    fixture: tauri::State<'_, PackagedUiSmokeCanvasFixture>,
) -> Result<(), String> {
    if !mode.is_enabled() {
        return Err("PACKAGED_UI_FIXTURE_DISABLED".to_owned());
    }
    fixture.corrupt_current_pointer().map_err(str::to_owned)
}

#[tauri::command]
fn configure_packaged_ui_smoke_viewport(
    window: tauri::WebviewWindow,
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    request: PackagedUiSmokeViewportRequest,
) -> Result<(), String> {
    if !mode.is_enabled() {
        return Err("PACKAGED_UI_FIXTURE_DISABLED".to_owned());
    }
    let supported = matches!(
        (request.width, request.height, request.zoom_percent),
        (1440, 900, 100) | (1180, 800, 100) | (960, 720, 100) | (760, 640, 100) | (760, 640, 200)
    );
    if !supported {
        return Err("PACKAGED_UI_VISUAL_VIEWPORT_UNSUPPORTED".to_owned());
    }
    // The fixture measures WebView client dimensions. On macOS, native titlebar
    // chrome can make a requested 1440x900 client viewport exceed the desktop
    // work area and silently clamp its height. Only the explicit smoke process
    // reaches this command, so remove chrome for deterministic viewport capture.
    #[cfg(target_os = "macos")]
    window
        .set_decorations(false)
        .map_err(|_| "PACKAGED_UI_VISUAL_DECORATIONS_FAILED".to_owned())?;
    window
        .set_size(LogicalSize::new(request.width, request.height))
        .map_err(|_| "PACKAGED_UI_VISUAL_VIEWPORT_FAILED".to_owned())
}

#[tauri::command]
async fn capture_packaged_ui_smoke_window(
    window: tauri::WebviewWindow,
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    fixture: tauri::State<'_, PackagedUiSmokeVisualFixture>,
    request: PackagedUiSmokeCaptureRequest,
) -> Result<PackagedUiSmokeCaptureResponse, String> {
    if !mode.is_enabled() {
        return Err("PACKAGED_UI_FIXTURE_DISABLED".to_owned());
    }
    if request.artifact_key.is_empty()
        || request.artifact_key.len() > 80
        || !request
            .artifact_key
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err("PACKAGED_UI_VISUAL_ARTIFACT_KEY_INVALID".to_owned());
    }
    #[cfg(target_os = "macos")]
    {
        window
            .unminimize()
            .map_err(|_| "PACKAGED_UI_VISUAL_WINDOW_RESTORE_FAILED".to_owned())?;
        window
            .show()
            .map_err(|_| "PACKAGED_UI_VISUAL_WINDOW_SHOW_FAILED".to_owned())?;
        window
            .set_focus()
            .map_err(|_| "PACKAGED_UI_VISUAL_WINDOW_FOCUS_FAILED".to_owned())?;
    }
    let root = fixture
        .root
        .as_ref()
        .ok_or_else(|| "PACKAGED_UI_FIXTURE_DISABLED".to_owned())?
        .join("smoke-visual");
    fs::create_dir_all(&root)
        .map_err(|_| "PACKAGED_UI_VISUAL_ARTIFACT_DIRECTORY_FAILED".to_owned())?;
    let path = root.join(format!("{}.png", request.artifact_key));

    #[cfg(target_os = "macos")]
    let bytes = {
        use objc2_app_kit::NSImage;
        use objc2_foundation::NSError;
        use objc2_web_kit::WKWebView;

        let (sender, receiver) = std::sync::mpsc::channel();
        window
            .with_webview(move |platform_webview| {
                let webview = unsafe {
                    &*platform_webview.inner().cast::<WKWebView>()
                };
                let completion = block2::RcBlock::new(
                    move |image: *mut NSImage, _error: *mut NSError| {
                        let _ = sender.send(encode_packaged_webview_snapshot(image));
                    },
                );
                unsafe {
                    webview.takeSnapshotWithConfiguration_completionHandler(None, &completion);
                }
            })
            .map_err(|_| "PACKAGED_UI_VISUAL_WEBVIEW_ACCESS_FAILED".to_owned())?;
        receiver
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| "PACKAGED_UI_VISUAL_CAPTURE_TIMEOUT".to_owned())?
            .map_err(str::to_owned)?
    };
    #[cfg(not(target_os = "macos"))]
    let bytes: Vec<u8> = {
        let _ = window;
        return Err("PACKAGED_UI_VISUAL_PLATFORM_UNSUPPORTED".to_owned());
    };

    fs::write(&path, &bytes).map_err(|_| "PACKAGED_UI_VISUAL_CAPTURE_WRITE_FAILED".to_owned())?;
    if bytes.is_empty() {
        return Err("PACKAGED_UI_VISUAL_CAPTURE_EMPTY".to_owned());
    }
    let (sampled_pixel_count, non_background_pixel_count) = sample_visual_capture(
        &bytes,
        request.sample_bounds.as_ref(),
        request.viewport_width,
        request.viewport_height,
    )?;
    Ok(PackagedUiSmokeCaptureResponse {
        digest: format!("{:x}", Sha256::digest(&bytes)),
        byte_count: bytes.len() as u64,
        sampled_pixel_count,
        non_background_pixel_count,
    })
}

#[cfg(target_os = "macos")]
fn encode_packaged_webview_snapshot(
    image: *mut objc2_app_kit::NSImage,
) -> Result<Vec<u8>, &'static str> {
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep};
    use objc2_foundation::NSDictionary;
    use std::ptr::NonNull;

    let image = NonNull::new(image).ok_or("PACKAGED_UI_VISUAL_SNAPSHOT_IMAGE_MISSING")?;
    let tiff = unsafe { image.as_ref().TIFFRepresentation() }
        .ok_or("PACKAGED_UI_VISUAL_SNAPSHOT_ENCODING_FAILED")?;
    let bitmap = NSBitmapImageRep::imageRepWithData(&tiff)
        .ok_or("PACKAGED_UI_VISUAL_SNAPSHOT_BITMAP_FAILED")?;
    let properties = NSDictionary::new();
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &properties)
    }
    .ok_or("PACKAGED_UI_VISUAL_SNAPSHOT_PNG_FAILED")?;
    let byte_count = png.length() as usize;
    if byte_count == 0 {
        return Err("PACKAGED_UI_VISUAL_CAPTURE_EMPTY");
    }
    let mut bytes = vec![0_u8; byte_count];
    let output = NonNull::new(bytes.as_mut_ptr().cast())
        .ok_or("PACKAGED_UI_VISUAL_SNAPSHOT_BUFFER_FAILED")?;
    unsafe { png.getBytes_length(output, byte_count as _) };
    Ok(bytes)
}

fn sample_visual_capture(
    bytes: &[u8],
    bounds: Option<&PackagedUiSmokeVisualRect>,
    viewport_width: u32,
    viewport_height: u32,
) -> Result<(u64, u64), String> {
    let Some(bounds) = bounds else {
        return Ok((0, 0));
    };
    if viewport_width == 0
        || viewport_height == 0
        || ![bounds.x, bounds.y, bounds.width, bounds.height]
            .into_iter()
            .all(f64::is_finite)
        || bounds.width <= 0.0
        || bounds.height <= 0.0
    {
        return Err("PACKAGED_UI_VISUAL_SAMPLE_BOUNDS_INVALID".to_owned());
    }
    let image = image::load_from_memory(bytes)
        .map_err(|_| "PACKAGED_UI_VISUAL_CAPTURE_DECODE_FAILED".to_owned())?
        .to_rgba8();
    let scale = image.width() as f64 / viewport_width as f64;
    let webview_height = viewport_height as f64 * scale;
    let webview_offset_y = (image.height() as f64 - webview_height).max(0.0);
    let left = (bounds.x * scale).floor().clamp(0.0, image.width() as f64) as u32;
    let top = (webview_offset_y + bounds.y * scale)
        .floor()
        .clamp(0.0, image.height() as f64) as u32;
    let right = ((bounds.x + bounds.width) * scale)
        .ceil()
        .clamp(0.0, image.width() as f64) as u32;
    let bottom = (webview_offset_y + (bounds.y + bounds.height) * scale)
        .ceil()
        .clamp(0.0, image.height() as f64) as u32;
    if right <= left || bottom <= top {
        return Err("PACKAGED_UI_VISUAL_SAMPLE_BOUNDS_INVALID".to_owned());
    }
    let mut colors = std::collections::HashMap::<[u8; 4], u64>::new();
    let mut sampled = 0_u64;
    for y in (top..bottom).step_by(8) {
        for x in (left..right).step_by(8) {
            let pixel = image.get_pixel(x, y).0;
            *colors.entry(pixel).or_default() += 1;
            sampled += 1;
        }
    }
    let background = colors.values().copied().max().unwrap_or(0);
    Ok((sampled, sampled.saturating_sub(background)))
}

#[tauri::command]
fn report_packaged_ui_smoke_visual_evidence(
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    fixture: tauri::State<'_, PackagedUiSmokeVisualFixture>,
    summary: PackagedUiSmokeVisualSummary,
) -> Result<(), String> {
    if !mode.is_enabled() {
        return Err("PACKAGED_UI_FIXTURE_DISABLED".to_owned());
    }
    validate_packaged_ui_smoke_visual_summary(&summary)?;
    *fixture
        .summary
        .lock()
        .map_err(|_| "PACKAGED_UI_VISUAL_EVIDENCE_STATE_FAILED".to_owned())? = Some(summary);
    Ok(())
}

fn validate_packaged_ui_smoke_visual_summary(
    summary: &PackagedUiSmokeVisualSummary,
) -> Result<(), String> {
    if summary.route_viewport_count != 30
        || summary.renderer_viewport_count != 10
        || summary.artifact_count != 40
        || summary.screenshot_count != 30
        || summary.screenshot_aggregate_digest.len() != 64
        || !summary
            .screenshot_aggregate_digest
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        || summary.accessibility_route_focus_count != 6
        || summary.accessibility_keyboard_journey_count != 6
        || summary.accessibility_focus_restoration_count < 6
        || summary.accessibility_visible_control_count == 0
        || summary.accessibility_named_control_count != summary.accessibility_visible_control_count
        || summary.accessibility_text_zoom_percent != 200
        || summary.accessibility_keyboard_error_count != 0
        || summary.accessibility_focus_error_count != 0
        || summary.accessibility_internal_exposure_count != 0
    {
        return Err("PACKAGED_UI_VISUAL_EVIDENCE_INVALID".to_owned());
    }
    Ok(())
}

#[tauri::command]
fn report_packaged_ui_smoke_visual_failure(
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    fixture: tauri::State<'_, PackagedUiSmokeVisualFixture>,
    error_code: String,
    failure_stage: String,
) -> Result<(), String> {
    if !mode.is_enabled() {
        return Err("PACKAGED_UI_FIXTURE_DISABLED".to_owned());
    }
    if !(error_code.starts_with("PACKAGED_VISUAL_") || error_code.starts_with("VISUAL_"))
        || error_code.len() > 80
        || !error_code
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
    {
        return Err("PACKAGED_UI_VISUAL_FAILURE_CODE_INVALID".to_owned());
    }
    if failure_stage.is_empty()
        || failure_stage.len() > 160
        || !failure_stage.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'x' | b'@' | b'-' | b'_')
        })
    {
        return Err("PACKAGED_UI_VISUAL_FAILURE_STAGE_INVALID".to_owned());
    }
    *fixture
        .failure_code
        .lock()
        .map_err(|_| "PACKAGED_UI_VISUAL_EVIDENCE_STATE_FAILED".to_owned())? = Some(error_code);
    *fixture
        .failure_stage
        .lock()
        .map_err(|_| "PACKAGED_UI_VISUAL_EVIDENCE_STATE_FAILED".to_owned())? = Some(failure_stage);
    Ok(())
}

#[tauri::command]
fn report_packaged_ui_smoke_progress(
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    fixture: tauri::State<'_, PackagedUiSmokeVisualFixture>,
    stage: String,
) -> Result<(), String> {
    if !mode.is_enabled() {
        return Err("PACKAGED_UI_FIXTURE_DISABLED".to_owned());
    }
    if stage.is_empty()
        || stage.len() > 64
        || !stage
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return Err("PACKAGED_UI_PROGRESS_STAGE_INVALID".to_owned());
    }
    let root = fixture
        .root
        .as_ref()
        .ok_or_else(|| "PACKAGED_UI_FIXTURE_DISABLED".to_owned())?;
    packaged_asset_deletion_fault::apply_deletion_fault_stage(
        mode.stage() == Some(PackagedUiSmokeStage::Initial), Some(root), &stage,
    ).map_err(str::to_owned)?;
    fs::write(root.join("smoke-progress.stage"), stage)
        .map_err(|_| "PACKAGED_UI_PROGRESS_WRITE_FAILED".to_owned())
}

#[tauri::command]
fn complete_packaged_ui_visual_smoke(
    app: tauri::AppHandle,
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    fixture: tauri::State<'_, PackagedUiSmokeVisualFixture>,
) {
    if mode.stage() != Some(PackagedUiSmokeStage::VisualEvidence) {
        println!("phase016_packaged_ui_visual_smoke=failed");
        println!("error_code=PHASE016_PACKAGED_UI_STAGE_MISMATCH");
        let _ = std::io::stdout().flush();
        app.exit(1);
        std::process::exit(1);
    }
    let summary = fixture.summary.lock().ok().and_then(|value| value.clone());
    let failure_code = fixture
        .failure_code
        .lock()
        .ok()
        .and_then(|value| value.clone());
    let failure_stage = fixture
        .failure_stage
        .lock()
        .ok()
        .and_then(|value| value.clone());
    let passed = summary.is_some() && failure_code.is_none();
    println!(
        "phase016_packaged_ui_visual_smoke={}",
        if passed { "passed" } else { "failed" }
    );
    if let Some(summary) = summary {
        println!(
            "visual_route_viewport_count={}",
            summary.route_viewport_count
        );
        println!(
            "visual_renderer_viewport_count={}",
            summary.renderer_viewport_count
        );
        println!("visual_artifact_count={}", summary.artifact_count);
        println!("visual_screenshot_count={}", summary.screenshot_count);
        println!(
            "visual_screenshot_aggregate_digest={}",
            summary.screenshot_aggregate_digest
        );
        print_packaged_accessibility_summary(&summary);
    }
    if let Some(code) = failure_code {
        println!("visual_failure_code={code}");
    }
    if let Some(stage) = failure_stage {
        println!("visual_failure_stage={stage}");
    }
    if !passed {
        println!("error_code=PHASE016_PACKAGED_UI_VISUAL_EVIDENCE_FAILED");
    }
    let _ = std::io::stdout().flush();
    let exit_code = if passed { 0 } else { 1 };
    app.exit(exit_code);
    std::process::exit(exit_code);
}

fn print_packaged_accessibility_summary(summary: &PackagedUiSmokeVisualSummary) {
    println!(
        "accessibility_route_focus_count={}",
        summary.accessibility_route_focus_count
    );
    println!(
        "accessibility_keyboard_journey_count={}",
        summary.accessibility_keyboard_journey_count
    );
    println!(
        "accessibility_focus_restoration_count={}",
        summary.accessibility_focus_restoration_count
    );
    println!(
        "accessibility_visible_control_count={}",
        summary.accessibility_visible_control_count
    );
    println!(
        "accessibility_named_control_count={}",
        summary.accessibility_named_control_count
    );
    println!(
        "accessibility_text_zoom_percent={}",
        summary.accessibility_text_zoom_percent
    );
    println!(
        "accessibility_keyboard_error_count={}",
        summary.accessibility_keyboard_error_count
    );
    println!(
        "accessibility_focus_error_count={}",
        summary.accessibility_focus_error_count
    );
    println!(
        "accessibility_internal_exposure_count={}",
        summary.accessibility_internal_exposure_count
    );
}

#[tauri::command]
fn complete_packaged_ui_smoke(
    app: tauri::AppHandle,
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    visual_fixture: tauri::State<'_, PackagedUiSmokeVisualFixture>,
    document_query: tauri::State<'_, DesktopDocumentQueryRuntime>,
    report: PackagedUiSmokeReport,
) {
    if !mode.is_enabled() {
        return;
    }
    if !matches!(
        mode.stage(),
        Some(PackagedUiSmokeStage::Initial | PackagedUiSmokeStage::UpgradeVerification)
    ) {
        println!("phase015_packaged_ui_smoke_initial=failed");
        println!("error_code=PHASE015_PACKAGED_UI_STAGE_MISMATCH");
        let _ = std::io::stdout().flush();
        app.exit(1);
        std::process::exit(1);
    }
    let visual_summary = visual_fixture
        .summary
        .lock()
        .ok()
        .and_then(|summary| summary.clone());
    let validation = validate_packaged_ui_smoke_initial_report(report).and_then(|()| {
        visual_summary
            .as_ref()
            .map(|_| ())
            .ok_or(cabinet_desktop_shell::PackagedUiSmokeErrorCode::VisualEvidenceMissing)
    });
    let upgrade_readback_verified = mode.stage() != Some(PackagedUiSmokeStage::UpgradeVerification)
        || upgraded_profile_readback_verified(&document_query);
    let passed = validation.is_ok() && upgrade_readback_verified;
    println!(
        "phase015_packaged_ui_smoke_initial={}",
        if passed { "passed" } else { "failed" }
    );
    println!("sample_count={}", report.sample_count);
    println!("p95_ms={}", report.p95_ms);
    println!("error_count={}", report.error_count);
    println!("action_count={}", report.action_count);
    println!("durable_readback_count={}", report.durable_readback_count);
    if mode.stage() == Some(PackagedUiSmokeStage::UpgradeVerification) {
        println!("upgrade_existing_document_readback_verified={upgrade_readback_verified}");
    }
    if let Some(summary) = visual_summary {
        println!(
            "visual_route_viewport_count={}",
            summary.route_viewport_count
        );
        println!(
            "visual_renderer_viewport_count={}",
            summary.renderer_viewport_count
        );
        println!("visual_artifact_count={}", summary.artifact_count);
        println!("visual_screenshot_count={}", summary.screenshot_count);
        println!(
            "visual_screenshot_aggregate_digest={}",
            summary.screenshot_aggregate_digest
        );
        print_packaged_accessibility_summary(&summary);
    }
    if let Ok(failure_code) = visual_fixture.failure_code.lock()
        && let Some(failure_code) = failure_code.as_ref()
    {
        println!("visual_failure_code={failure_code}");
    }
    if let Ok(failure_stage) = visual_fixture.failure_stage.lock()
        && let Some(failure_stage) = failure_stage.as_ref()
    {
        println!("visual_failure_stage={failure_stage}");
    }
    println!(
        "document_version_workflow_verified={}",
        report.document_version_workflow_verified
    );
    println!(
        "document_attachment_workflow_verified={}",
        report.document_attachment_workflow_verified
    );
    println!(
        "quick_capture_inbox_workflow_verified={}",
        report.quick_capture_inbox_workflow_verified
    );
    println!(
        "attachment_import_completed={}",
        report.attachment_import_completed
    );
    println!(
        "attachment_current_readback_verified={}",
        report.attachment_current_readback_verified
    );
    println!(
        "attachment_document_readback_verified={}",
        report.attachment_document_readback_verified
    );
    println!(
        "attachment_restart_readback_verified={}",
        report.attachment_restart_readback_verified
    );
    println!(
        "canvas_text_edit_readback_verified={}",
        report.canvas_text_edit_readback_verified
    );
    println!(
        "keyboard_document_workflow_verified={}",
        report.keyboard_document_workflow_verified
    );
    println!(
        "graph_link_fixture_saved={}",
        report.graph_link_fixture_saved
    );
    println!(
        "graph_local_edge_verified={}",
        report.graph_local_edge_verified
    );
    println!(
        "graph_global_edge_verified={}",
        report.graph_global_edge_verified
    );
    println!(
        "graph_safe_labels_verified={}",
        report.graph_safe_labels_verified
    );
    if let Some(stage) = report.failure_stage {
        println!("failure_stage={stage:?}");
    }
    if !upgrade_readback_verified {
        println!("error_code=PHASE016_PACKAGED_UI_UPGRADE_READBACK_MISSING");
    } else if let Err(error) = validation {
        println!(
            "error_code={}",
            report
                .failure_stage
                .map_or_else(|| error.as_str(), |stage| stage.error_code())
        );
    }
    let _ = std::io::stdout().flush();
    let exit_code = if passed { 0 } else { 1 };
    app.exit(exit_code);
    std::process::exit(exit_code);
}

#[tauri::command]
fn complete_packaged_ui_smoke_restart(
    app: tauri::AppHandle,
    mode: tauri::State<'_, PackagedUiSmokeMode>,
    report: PackagedUiSmokeRestartReport,
) {
    if !mode.is_enabled() {
        return;
    }
    if mode.stage() != Some(PackagedUiSmokeStage::RestartVerification) {
        println!("phase015_packaged_ui_smoke_restart=failed");
        println!("error_code=PHASE015_PACKAGED_UI_STAGE_MISMATCH");
        let _ = std::io::stdout().flush();
        app.exit(1);
        std::process::exit(1);
    }
    let validation = validate_packaged_ui_smoke_restart_report(report);
    println!(
        "phase015_packaged_ui_smoke_restart={}",
        if validation.is_ok() {
            "passed"
        } else {
            "failed"
        }
    );
    println!(
        "attachment_restart_readback_verified={}",
        report.attachment_restart_readback_verified
    );
    println!(
        "canvas_text_restart_readback_verified={}",
        report.canvas_text_restart_readback_verified
    );
    println!(
        "quick_capture_document_restart_readback_verified={}",
        report.quick_capture_document_restart_readback_verified
    );
    println!(
        "inbox_empty_restart_readback_verified={}",
        report.inbox_empty_restart_readback_verified
    );
    println!("error_count={}", report.error_count);
    if let Err(error) = validation {
        println!(
            "error_code={}",
            report
                .failure_stage
                .map_or_else(|| error.as_str(), |stage| stage.error_code())
        );
    }
    let _ = std::io::stdout().flush();
    let exit_code = if validation.is_ok() { 0 } else { 1 };
    app.exit(exit_code);
    std::process::exit(exit_code);
}

fn apply_local_acceptance_window_policy(config: &mut tauri::utils::config::Config, acceptance: bool) {
    if acceptance {
        for window in &mut config.app.windows {
            window.incognito = true;
        }
    }
}

fn run_tauri_app(
    packaged_ui_smoke_root: Option<PathBuf>,
    packaged_ui_smoke_stage: Option<PackagedUiSmokeStage>,
    packaged_topology_scale_identity: Option<PackagedTopologyScaleIdentity>,
) {
    let data_root = packaged_ui_smoke_root.map_or(DesktopDataRoot::Default, DesktopDataRoot::PackagedSmoke);
    run_tauri_app_with_data_root(data_root, packaged_ui_smoke_stage, packaged_topology_scale_identity);
}

struct DocumentHistoryStartupBlocked;

fn show_document_history_startup_notice(app: &tauri::AppHandle) -> tauri::Result<()> {
    use tauri_plugin_dialog::{MessageDialogButtons, MessageDialogKind};

    // A parent gives macOS an app-owned sheet instead of a system notification.
    // This empty WebView never loads the workspace or its frontend commands.
    let window = tauri::WebviewWindowBuilder::new(
        app,
        "startup-recovery",
        tauri::WebviewUrl::External("about:blank".parse().expect("valid empty WebView URL")),
    )
    .title("캐비닛을 열 수 없음")
    .inner_size(520.0, 260.0)
    .center()
    .resizable(false)
    .minimizable(false)
    .closable(false)
    .build()?;
    let exit_handle = app.clone();
    app.dialog()
        .message("문서 이력을 확인할 수 없어 캐비닛을 열지 못했습니다. 앱을 종료한 뒤 기존 저장소를 별도로 보관하고, 정상적으로 열렸던 백업이 있는지 확인해 주세요.")
        .title("캐비닛을 열 수 없음")
        .kind(MessageDialogKind::Error)
        .buttons(MessageDialogButtons::OkCustom("앱 종료".to_owned()))
        .parent(&window)
        .show(move |_| exit_handle.exit(1));
    Ok(())
}

fn run_tauri_app_with_data_root(
    data_root: DesktopDataRoot,
    packaged_ui_smoke_stage: Option<PackagedUiSmokeStage>,
    packaged_topology_scale_identity: Option<PackagedTopologyScaleIdentity>,
) {
    let local_acceptance = data_root.is_local_acceptance();
    let packaged_ui_smoke_root = data_root.smoke_root().map(Path::to_path_buf);
    let mut context = tauri::generate_context!();
    apply_local_acceptance_window_policy(context.config_mut(), local_acceptance);
    // Only admit the workspace WebView once storage startup succeeds.
    let mut startup_windows = Vec::new();
    for window in &mut context.config_mut().app.windows {
        if window.create {
            startup_windows.push(window.clone());
            window.create = false;
        }
    }
    let smoke_mode = packaged_ui_smoke_stage
        .map_or_else(PackagedUiSmokeMode::disabled, PackagedUiSmokeMode::enabled);
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            if local_acceptance {
                app.manage(NativeLocalAcceptanceSession);
            }
            let app_data_dir = match data_root.explicit_root() {
                Some(root) => root.to_path_buf(),
                None => app.path().app_data_dir()?,
            };
            let original_deletion_runtime = DesktopAssetOriginalDeletionRuntime::new(app_data_dir.clone())
                .map_err(std::io::Error::other)?;
            let original_recovery = original_deletion_runtime
                .recover_startup(DEFAULT_ASSET_ORIGINAL_DELETION_RECOVERY_LIMIT)
                .map_err(std::io::Error::other)?;
            if !original_recovery.all_operations_completed() {
                return Err(std::io::Error::other("ASSET_ORIGINAL_DELETION_STARTUP_RECOVERY_REQUIRED").into());
            }
            app.manage(original_deletion_runtime);
            let migration_policy = DocumentBodyPolicy::new(DEFAULT_DOCUMENT_BODY_MAX_BYTES)
                .map_err(|_| std::io::Error::other("DOCUMENT_STORE_MIGRATION_INVALID_POLICY"))?;
            match LocalDocumentStoreMigration::new(app_data_dir.clone(), migration_policy).execute() {
                Ok(_) => {}
                Err(LocalDocumentStoreMigrationError::CorruptedLegacy) => {
                    app.manage(DocumentHistoryStartupBlocked);
                    return Ok(());
                }
                Err(error) => return Err(std::io::Error::other(error.code()).into()),
            }
            let asset_fixture = if packaged_ui_smoke_root.is_some() {
                let fixture_path = app_data_dir
                    .join("smoke-fixtures")
                    .join("sanitized-smoke-portrait.png");
                let parent = fixture_path
                    .parent()
                    .ok_or_else(|| std::io::Error::other("invalid smoke fixture path"))?;
                fs::create_dir_all(parent)?;
                let portrait = image::RgbaImage::from_fn(64, 256, |x, y| {
                    let stripe = (x / 8 + y / 16) % 2 == 0;
                    let color = if stripe {
                        image::Rgba([42, 51, 66, 255])
                    } else {
                        image::Rgba([172, 105, 72, 255])
                    };
                    color
                });
                portrait.save(&fixture_path)?;
                PackagedUiSmokeAssetFixture::enabled(fixture_path)
            } else {
                PackagedUiSmokeAssetFixture::disabled()
            };
            app.manage(smoke_mode);
            app.manage(NativePackagedTopologyScaleMemoryProvider);
            app.manage(
                packaged_topology_scale_identity
                    .clone()
                    .unwrap_or_else(PackagedTopologyScaleIdentity::disabled),
            );
            app.manage(asset_fixture);
            app.manage(PackagedUiSmokeVisualFixture::new(
                packaged_ui_smoke_root.clone(),
            ));
            app.manage(match packaged_ui_smoke_root.as_ref() {
                Some(_) => PackagedUiSmokeCanvasFixture::enabled(app_data_dir.clone()),
                None => PackagedUiSmokeCanvasFixture::disabled(),
            });
            app.manage(DesktopWorkspaceHomeRuntime::new(app_data_dir.clone()));
            app.manage(DesktopGraphPreferenceRuntime::new(app_data_dir.clone()));
            app.manage(
                DesktopBackupRecoveryRuntime::new_with_projection_policy(
                    app_data_dir.clone(),
                    DEFAULT_BACKUP_MAX_FILE_COUNT,
                    DEFAULT_BACKUP_MAX_TOTAL_BYTES,
                    DEFAULT_DOCUMENT_BODY_MAX_BYTES,
                    DEFAULT_PROJECTION_BATCH_LIMIT,
                    DEFAULT_PROJECTION_MAX_ATTEMPTS,
                )
                .map_err(std::io::Error::other)?,
            );
            app.manage(DesktopKnowledgeGraphRuntime::new(app_data_dir.clone()));
            app.manage(DesktopDocumentBacklinksRuntime::new(app_data_dir.clone()));
            app.manage(DesktopGlobalKnowledgeGraphRuntime::new(
                app_data_dir.clone(),
            ));
            app.manage(
                DesktopCanvasRuntime::new(app_data_dir.clone()).map_err(std::io::Error::other)?,
            );
            app.manage(
                DesktopCanvasCatalogRuntime::new(
                    app_data_dir.clone(),
                    DEFAULT_CANVAS_CATALOG_LIMIT,
                )
                .map_err(std::io::Error::other)?,
            );
            let projection = match DesktopProjectionRuntime::open_or_recover(
                app_data_dir.clone(),
                DEFAULT_DOCUMENT_BODY_MAX_BYTES,
                DEFAULT_PROJECTION_BATCH_LIMIT,
                DEFAULT_PROJECTION_MAX_ATTEMPTS,
            ) {
                Ok(runtime) => runtime,
                Err("PROJECTION_REVISION_MIGRATION_FAILED") => {
                    app.manage(DocumentHistoryStartupBlocked);
                    return Ok(());
                }
                Err(error) => return Err(std::io::Error::other(error).into()),
            };
            let reconciled = projection
                .reconcile_current("workspace-1", DEFAULT_PROJECTION_RECONCILE_DOCUMENT_LIMIT);
            if !reconciled.ok {
                return Err(std::io::Error::other(
                    reconciled
                        .error_code
                        .as_deref()
                        .unwrap_or("projection_reconcile.unknown_failure"),
                )
                .into());
            }
            if reconciled.enqueued_count > 0
                || reconciled.reset_count > 0
                || reconciled.already_active_count > 0
            {
                let processed = projection.run_once();
                if !processed.ok {
                    return Err(std::io::Error::other(
                        processed
                            .error_code
                            .as_deref()
                            .unwrap_or("PROJECTION_STARTUP_PROCESSING_FAILED"),
                    )
                    .into());
                }
            }
            app.manage(projection);
            app.manage(DesktopProjectionRepairOperationRuntime::new(
                app_data_dir.clone(),
            ));
            let external_opener: Arc<dyn AssetExternalOpener> = if packaged_ui_smoke_root.is_some()
            {
                Arc::new(LocalAssetExternalOpener::with_launcher(
                    app_data_dir.clone(),
                    PackagedSmokeExternalPathLauncher,
                ))
            } else {
                Arc::new(LocalAssetExternalOpener::new(app_data_dir.clone()))
            };
            let assets = DesktopDocumentAssetsRuntime::with_preview_limit_and_opener(
                app_data_dir.clone(),
                DEFAULT_DOCUMENT_BODY_MAX_BYTES,
                DEFAULT_ASSET_PREVIEW_MAX_BYTES,
                external_opener,
            )
            .map_err(std::io::Error::other)?;
            app.manage(assets);
            app.manage(
                DesktopDocumentAttachmentMutationRuntime::new(
                    app_data_dir.clone(),
                    DEFAULT_DOCUMENT_BODY_MAX_BYTES,
                )
                .map_err(std::io::Error::other)?,
            );
            app.manage(
                DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
                    app_data_dir.clone(),
                    "workspace-1",
                    DEFAULT_ASSET_IMPORT_CHUNK_BYTES,
                    DocumentBodyPolicy::new(DEFAULT_DOCUMENT_BODY_MAX_BYTES)
                        .map_err(|_| std::io::Error::other("invalid document body policy"))?,
                )
                .map_err(std::io::Error::other)?,
            );
            let navigator = DesktopDocumentNavigatorRuntime::new(app_data_dir.clone(), 10_000)
                .map_err(std::io::Error::other)?;
            app.manage(navigator);
            app.manage(
                DesktopDocumentSearchRuntime::new(
                    app_data_dir.clone(),
                    DocumentBodyPolicy::new(DEFAULT_DOCUMENT_BODY_MAX_BYTES)
                        .map_err(|_| std::io::Error::other("invalid document body policy"))?,
                )
                .map_err(std::io::Error::other)?,
            );
            let current_knowledge_ports = Arc::new(
                PersonalLocalKnowledgePorts::open(
                    &app_data_dir,
                    DocumentBodyPolicy::new(DEFAULT_DOCUMENT_BODY_MAX_BYTES)
                        .map_err(|_| std::io::Error::other("invalid document body policy"))?,
                )
                .map_err(|_| std::io::Error::other("current knowledge ports unavailable"))?,
            );
            app.manage(current_knowledge_ports.clone());
            let local_rest_context = TrustedAccessContext::new(
                UserId::new("desktop-local-user")
                    .map_err(|_| std::io::Error::other("invalid local REST actor"))?,
                WorkspaceId::new("workspace-1")
                    .map_err(|_| std::io::Error::other("invalid local REST workspace"))?,
                AccessAudience::new("cabinet-server")
                    .map_err(|_| std::io::Error::other("invalid local REST audience"))?,
                vec![ToolScope::Search, ToolScope::Read, ToolScope::Query],
            )
            .map_err(|_| std::io::Error::other("invalid local REST scopes"))?;
            let local_rest_rate_limit = InMemoryKnowledgeAccessRateLimit::new(
                KnowledgeAccessRateLimitPolicy::new(120, 60, 1)
                    .map_err(|_| std::io::Error::other("invalid local REST rate policy"))?,
                SystemLocalRestRateLimitClock,
            );
            let local_rest_worker = if use_ephemeral_rest_credentials(local_acceptance) {
                DesktopPersonalLocalRestWorker::spawn(
                    local_rest_context,
                    current_knowledge_ports.clone(),
                    PersonalLocalRestLifecycleEffects::new(
                        OsLocalBearerGenerator::new(),
                        PackagedLocalRestSmokeCredentialStore::default(),
                    ),
                    local_rest_rate_limit,
                    DurableKnowledgeAccessAudit::new(app_data_dir.clone()),
                )
            } else {
                DesktopPersonalLocalRestWorker::spawn(
                    local_rest_context,
                    current_knowledge_ports.clone(),
                    PersonalLocalRestLifecycleEffects::new(
                        OsLocalBearerGenerator::new(),
                        MacosKeychainBearerCredentialStore::new(),
                    ),
                    local_rest_rate_limit,
                    DurableKnowledgeAccessAudit::new(app_data_dir.clone()),
                )
            };
            app.manage(local_rest_worker);
            app.manage(
                DesktopV2KnowledgeSearchRuntime::with_ports(
                    current_knowledge_ports.clone(),
                    "workspace-1",
                    "desktop-local-user",
                )
                .map_err(|_| {
                    std::io::Error::other("invalid desktop v2 knowledge search configuration")
                })?,
            );
            app.manage(
                DesktopV2KnowledgeAccessRuntime::with_ports(
                    current_knowledge_ports,
                    "workspace-1",
                    "desktop-local-user",
                )
                .map_err(|_| {
                    std::io::Error::other("invalid desktop v2 knowledge access configuration")
                })?,
            );
            app.manage(
                DesktopAssetSearchRuntime::new(app_data_dir.clone())
                    .map_err(std::io::Error::other)?,
            );
            let authoring = match DesktopDocumentAuthoringRuntime::new(
                app_data_dir.clone(),
                DEFAULT_DOCUMENT_BODY_MAX_BYTES,
            ) {
                Ok(runtime) => runtime,
                Err("DOCUMENT_AUTHORING_REVISION_MIGRATION_FAILED") => {
                    app.manage(DocumentHistoryStartupBlocked);
                    return Ok(());
                }
                Err(error) => return Err(std::io::Error::other(error).into()),
            };
            app.manage(authoring);
            app.manage(
                DesktopQuickCaptureRuntime::new(app_data_dir.clone(), CAPTURE_NOTE_MAX_BODY_BYTES)
                    .map_err(std::io::Error::other)?,
            );
            app.manage(DesktopInboxRuntime::new(app_data_dir.clone()));
            app.manage(
                DesktopDocumentMutationRuntime::new(
                    app_data_dir.clone(),
                    DEFAULT_DOCUMENT_BODY_MAX_BYTES,
                )
                .map_err(std::io::Error::other)?,
            );
            app.manage(
                DesktopDocumentQueryRuntime::new(
                    app_data_dir.clone(),
                    DEFAULT_DOCUMENT_BODY_MAX_BYTES,
                )
                .map_err(std::io::Error::other)?,
            );
            app.manage(
                DesktopDocumentDiffRuntime::new(
                    app_data_dir.clone(),
                    DEFAULT_DOCUMENT_BODY_MAX_BYTES,
                )
                .map_err(std::io::Error::other)?,
            );
            app.manage(
                DesktopDocumentDiffOperationRuntime::new(
                    app_data_dir,
                    DEFAULT_DOCUMENT_BODY_MAX_BYTES,
                    DEFAULT_DOCUMENT_DIFF_OPERATION_CAPACITY,
                )
                .map_err(std::io::Error::other)?,
            );
            #[cfg(target_os = "macos")]
            let quick_capture_capability = {
                let plugin_registered = app
                    .handle()
                    .plugin(
                        tauri_plugin_global_shortcut::Builder::new()
                            .with_handler(|app, _, event| {
                                if event.state == ShortcutState::Pressed {
                                    request_quick_capture_window(app);
                                }
                            })
                            .build(),
                    )
                    .is_ok();
                let shortcut = Shortcut::new(Some(Modifiers::ALT | Modifiers::SUPER), Code::KeyN);
                if plugin_registered && app.global_shortcut().register(shortcut).is_ok() {
                    NativeQuickCaptureCapability::running()
                } else {
                    NativeQuickCaptureCapability::unavailable()
                }
            };
            #[cfg(not(target_os = "macos"))]
            let quick_capture_capability = NativeQuickCaptureCapability::unavailable();
            let _ = quick_capture_capability.shortcut_state;
            app.manage(quick_capture_capability);
            #[cfg(target_os = "macos")]
            if let Some(icon) = app.default_window_icon() {
                let show_main = tauri::menu::MenuItem::with_id(
                    app,
                    "cabinet-show-main",
                    "캐비닛 열기",
                    true,
                    None::<&str>,
                )
                .ok();
                let open = tauri::menu::MenuItem::with_id(
                    app,
                    "quick-capture-open",
                    "빠른 입력",
                    true,
                    None::<&str>,
                )
                .ok();
                let quit = tauri::menu::MenuItem::with_id(
                    app,
                    "quick-capture-quit",
                    "종료",
                    true,
                    None::<&str>,
                )
                .ok();
                if let (Some(show_main), Some(open), Some(quit)) = (show_main, open, quit) {
                    if let Ok(menu) = tauri::menu::Menu::with_items(app, &[&show_main, &open, &quit]) {
                        let _ = tauri::tray::TrayIconBuilder::with_id("quick-capture-status")
                            .icon(icon.clone())
                            .menu(&menu)
                            .on_menu_event(|app, event: tauri::menu::MenuEvent| {
                                match event.id().as_ref() {
                                    "cabinet-show-main" => show_main_window(app),
                                    "quick-capture-open" => request_quick_capture_window(app),
                                    "quick-capture-quit" => app.exit(0),
                                    _ => {}
                                }
                            })
                            .build(app);
                    }
                }
            }
            let focus_main = should_focus_packaged_smoke_window(smoke_mode);
            let mut focused_main = false;
            for config in &startup_windows {
                let window = tauri::WebviewWindowBuilder::from_config(app.handle(), config)?.build()?;
                if focus_main && config.label == "main" {
                    window.show().map_err(|_| std::io::Error::other("PACKAGED_UI_SMOKE_WINDOW_SHOW_FAILED"))?;
                    window.set_focus().map_err(|_| std::io::Error::other("PACKAGED_UI_SMOKE_WINDOW_FOCUS_FAILED"))?;
                    focused_main = true;
                }
            }
            if focus_main && !focused_main {
                return Err(std::io::Error::other("PACKAGED_UI_SMOKE_WINDOW_MISSING").into());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .on_webview_event(|webview, event| {
            let tauri::WebviewEvent::DragDrop(event) = event else {
                return;
            };
            match event {
                tauri::DragDropEvent::Enter { paths, .. } => {
                    let _ = webview.emit(
                        ASSET_DRAG_STATE_EVENT,
                        DesktopAssetDragStateEvent {
                            state: "entered",
                            file_count: paths.len(),
                        },
                    );
                }
                tauri::DragDropEvent::Leave => {
                    let _ = webview.emit(
                        ASSET_DRAG_STATE_EVENT,
                        DesktopAssetDragStateEvent {
                            state: "left",
                            file_count: 0,
                        },
                    );
                }
                tauri::DragDropEvent::Drop { paths, .. } => {
                    let response = webview
                        .state::<DesktopAssetImportSelectionRuntime>()
                        .register_selected_paths(paths.clone());
                    let _ = webview.emit(ASSET_DROP_SELECTION_EVENT, response);
                    let _ = webview.emit(
                        ASSET_DRAG_STATE_EVENT,
                        DesktopAssetDragStateEvent {
                            state: "dropped",
                            file_count: paths.len(),
                        },
                    );
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            route_desktop_shell_command,
            route_desktop_local_command,
            get_desktop_workspace_home,
            get_desktop_document_navigator,
            search_desktop_documents,
            search_desktop_v2_knowledge,
            read_desktop_v2_knowledge,
            list_desktop_v2_knowledge_related,
            enable_desktop_local_rest,
            rotate_desktop_local_rest,
            disable_desktop_local_rest,
            desktop_local_rest_status,
            search_desktop_assets,
            execute_desktop_document_authoring,
            execute_desktop_quick_capture,
            load_desktop_quick_capture_draft,
            save_desktop_quick_capture_draft,
            discard_desktop_quick_capture_draft,
            dismiss_desktop_quick_capture_window,
            open_desktop_quick_capture_document,
            take_desktop_quick_capture_document,
            get_desktop_inbox,
            resolve_desktop_inbox_document,
            complete_desktop_inbox_item,
            execute_desktop_document_mutation,
            execute_desktop_document_query,
            execute_desktop_document_diff,
            start_desktop_document_diff_operation,
            get_desktop_document_diff_operation_status,
            cancel_desktop_document_diff_operation,
            execute_desktop_canvas,
            get_desktop_canvas_catalog,
            select_desktop_canvas,
            get_desktop_knowledge_graph,
            get_desktop_document_backlinks,
            get_desktop_global_knowledge_graph,
            get_desktop_graph_preference,
            save_desktop_graph_preference,
            get_desktop_document_assets,
            get_desktop_workspace_assets,
            get_desktop_asset_detail,
            preview_desktop_asset_original_deletion,
            delete_desktop_asset_original,
            get_desktop_asset_preview,
            open_desktop_asset_externally,
            link_desktop_asset,
            unlink_desktop_asset,
            select_desktop_asset_import_files,
            import_desktop_asset,
            import_desktop_inline_image_asset,
            get_desktop_asset_import_status,
            cancel_desktop_asset_import,
            run_desktop_projection_worker,
            get_desktop_projection_freshness,
            request_desktop_projection_reindex,
            start_desktop_projection_repair,
            get_desktop_projection_repair_status,
            cancel_desktop_projection_repair,
            retry_desktop_projection_repair,
            run_desktop_projection_repair_operation,
            create_desktop_backup_package,
            list_desktop_backup_catalog,
            preview_desktop_backup_restore,
            confirm_desktop_backup_restore,
            cancel_desktop_backup_restore,
            recover_desktop_backup_startup,
            start_desktop_backup_operation,
            get_desktop_backup_operation_status,
            cancel_desktop_backup_operation,
            start_desktop_restore_operation,
            get_desktop_restore_operation_status,
            get_packaged_ui_smoke_mode,
            start_packaged_ui_quick_capture_smoke,
            get_packaged_topology_scale_identity,
            complete_packaged_topology_scale_smoke,
            get_packaged_topology_scale_memory,
            corrupt_packaged_ui_smoke_canvas,
            configure_packaged_ui_smoke_viewport,
            capture_packaged_ui_smoke_window,
            report_packaged_ui_smoke_visual_evidence,
            report_packaged_ui_smoke_visual_failure,
            report_packaged_ui_smoke_progress,
            complete_packaged_ui_visual_smoke,
            complete_packaged_ui_smoke,
            complete_packaged_ui_smoke_restart
        ])
        .build(context)
        .expect("error while building Sponzey Cabinet desktop app")
        .run(move |app, event| {
            if app.try_state::<DocumentHistoryStartupBlocked>().is_some() {
                if matches!(event, tauri::RunEvent::Ready) {
                    eprintln!("cabinet.startup.failed error_code=DOCUMENT_HISTORY_UNAVAILABLE");
                    if smoke_mode.is_enabled() {
                        app.exit(1);
                    } else if show_document_history_startup_notice(app).is_err() {
                        eprintln!("cabinet.startup.failed error_code=DOCUMENT_HISTORY_NOTICE_UNAVAILABLE");
                        app.exit(1);
                    }
                }
                return;
            }
            #[cfg(target_os = "macos")]
            match event {
                tauri::RunEvent::Reopen { .. } => {
                    show_main_window(app);
                }
                tauri::RunEvent::ExitRequested { .. } => {
                    let _ = app.global_shortcut().unregister_all();
                }
                _ => {}
            }
        });
}

const fn should_focus_packaged_smoke_window(mode: PackagedUiSmokeMode) -> bool {
    mode.is_enabled()
}

fn seed_packaged_upgrade_profile(root: &Path) -> Result<(), &'static str> {
    use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
    use cabinet_adapters::local_document_repository::LocalDocumentRepository;
    use cabinet_adapters::local_version_store::LocalVersionStore;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_domain::document::{DocumentBody, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle};
    use cabinet_domain::version::{CurrentDocumentSnapshot, DocumentSnapshotRef, VersionAuthor, VersionEntry, VersionId, VersionSummary};
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
    use cabinet_ports::document_repository::{CurrentDocumentRecord, DocumentRepository};
    use cabinet_ports::version_store::{VersionRecord, VersionSnapshot, VersionStore};
    fs::create_dir_all(root).map_err(|_| "PHASE016_PACKAGED_UI_UPGRADE_PROFILE_UNAVAILABLE")?;
    let claims = LocalWorkspaceMutationClaim::new(root.to_path_buf());
    let _guard = claims.acquire_store_exclusive()
        .map_err(|_| "PHASE016_PACKAGED_UI_UPGRADE_SEED_FAILED")?;
    // Smoke-only old-layout input, not new canonical API writes. Never replace an existing store.
    for name in ["authoring-current", "authoring-versions", "authoring-current-version",
        "document-versions", "document-current-pointers", "document-store-migration-v1.complete"] {
        if !matches!(fs::symlink_metadata(root.join(name)), Err(error) if error.kind() == std::io::ErrorKind::NotFound) {
            return Err("PHASE016_PACKAGED_UI_UPGRADE_SEED_FAILED");
        }
    }
    let seeded = (|| -> Result<(), ()> {
        let workspace = WorkspaceId::new("workspace-1").map_err(|_| ())?;
        let document = DocumentId::new(PACKAGED_UPGRADE_DOCUMENT_ID).map_err(|_| ())?;
        let version = VersionId::new("packaged-upgrade-v1").map_err(|_| ())?;
        let reference = DocumentSnapshotRef::new("snapshot:packaged-upgrade-v1").map_err(|_| ())?;
        let body = DocumentBody::new(PACKAGED_UPGRADE_DOCUMENT_BODY,
            DocumentBodyPolicy::new(DEFAULT_DOCUMENT_BODY_MAX_BYTES).map_err(|_| ())?).map_err(|_| ())?;
        let entry = VersionEntry::new(version.clone(), document.clone(), reference.clone(),
            VersionAuthor::new("local-user").map_err(|_| ())?,
            VersionSummary::new("Upgrade fixture").map_err(|_| ())?).map_err(|_| ())?;
        LocalVersionStore::new(root.join("authoring-versions")).append_version(&workspace,
            VersionRecord::new(entry, VersionSnapshot::new(document.clone(), reference, body.clone()))
                .map_err(|_| ())?).map_err(|_| ())?;
        LocalCurrentDocumentVersionPointer::new(root.join("authoring-current-version"))
            .compare_and_set_current_version(&workspace, &document, None, version).map_err(|_| ())?;
        LocalDocumentRepository::new(root.join("authoring-current")).put_current(&workspace,
            CurrentDocumentRecord::new(DocumentMetadata::new(document.clone(),
                DocumentTitle::from_markdown_body(&body), DocumentPath::new("notes/upgrade.md").map_err(|_| ())?)
                .map_err(|_| ())?, CurrentDocumentSnapshot::new(document, body)).map_err(|_| ())?)
                .map_err(|_| ())?;
        Ok(())
    })();
    seeded.map_err(|_| "PHASE016_PACKAGED_UI_UPGRADE_SEED_FAILED")
}

fn upgraded_profile_readback_verified(runtime: &DesktopDocumentQueryRuntime) -> bool {
    let response = runtime.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: "workspace-1".into(),
        document_id: PACKAGED_UPGRADE_DOCUMENT_ID.into(),
    });
    response.ok
        && response.data.is_some_and(|data| {
            data.title.as_deref() == Some(PACKAGED_UPGRADE_DOCUMENT_TITLE)
                && data.body.as_deref() == Some(PACKAGED_UPGRADE_DOCUMENT_BODY)
                && data.revision_number == Some(1)
        })
}

#[cfg(test)]
mod tests {
    #[test]
    fn local_acceptance_uses_ephemeral_rest_credentials_only() {
        assert!(super::use_ephemeral_rest_credentials(true));
        assert!(!super::use_ephemeral_rest_credentials(false));
    }
    #[test]
    fn canvas_command_diagnostic_is_opt_in_and_contains_no_private_fields() {
        use super::*;
        let response = DesktopCanvasResponse {
            ok: false, data: None,
            error_code: Some("workspace_mutation_claim.conflict".into()),
            retryable: true, recovery_required: false,
            operation_id: Some("private-operation-identity".into()),
        };
        assert_eq!(packaged_canvas_command_diagnostic(PackagedUiSmokeMode::disabled(), &response), None);
        let line = packaged_canvas_command_diagnostic(PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::Initial), &response).unwrap();
        assert!(line.contains("ok=false"));
        assert!(line.contains("error_code=workspace_mutation_claim.conflict"));
        assert!(!line.contains("private-operation-identity"));
        let unsafe_response = DesktopCanvasResponse { error_code: Some("/private/sensitive/path".into()), ..response };
        let line = packaged_canvas_command_diagnostic(PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::Initial), &unsafe_response).unwrap();
        assert!(line.contains("error_code=CANVAS_UNKNOWN_FAILURE"));
        assert!(!line.contains("sensitive"));
        let success = DesktopCanvasResponse { ok: true, ..unsafe_response };
        let line = packaged_canvas_command_diagnostic(PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::Initial), &success).unwrap();
        assert!(line.contains("ok=true error_code=none"));
        assert!(!line.contains("sensitive"));
        assert_eq!(packaged_canvas_command_diagnostic(PackagedUiSmokeMode::disabled(), &success), None);
    }
    #[cfg(target_os = "macos")]
    use super::native_process_resident_bytes;
    use super::{
        apply_local_acceptance_window_policy,
        PACKAGED_LOCAL_REST_SMOKE_MARKER, PackagedUiSmokeMode, PackagedUiSmokeStage,
        PackagedUiSmokeVisualSummary, packaged_local_rest_response_contains_fixture,
        response_is_complete, seed_packaged_upgrade_profile, should_focus_packaged_smoke_window,
        upgraded_profile_readback_verified, validate_packaged_ui_smoke_visual_summary,
    };
    use cabinet_adapters::local_document_store_migration::LocalDocumentStoreMigration;
    use cabinet_domain::document::DocumentBodyPolicy;
    use std::{fs, time::SystemTime};

    fn valid_visual_summary() -> PackagedUiSmokeVisualSummary {
        PackagedUiSmokeVisualSummary {
            route_viewport_count: 30,
            renderer_viewport_count: 10,
            artifact_count: 40,
            screenshot_count: 30,
            screenshot_aggregate_digest: "a".repeat(64),
            accessibility_route_focus_count: 6,
            accessibility_keyboard_journey_count: 6,
            accessibility_focus_restoration_count: 6,
            accessibility_visible_control_count: 84,
            accessibility_named_control_count: 84,
            accessibility_text_zoom_percent: 200,
            accessibility_keyboard_error_count: 0,
            accessibility_focus_error_count: 0,
            accessibility_internal_exposure_count: 0,
        }
    }

    #[test]
    fn local_acceptance_windows_use_nonpersistent_webview_storage() {
        let mut config = tauri::utils::config::Config::default();
        config.app.windows.push(tauri::utils::config::WindowConfig::default());
        config.app.windows.push(tauri::utils::config::WindowConfig::default());
        apply_local_acceptance_window_policy(&mut config, true);
        assert!(config.app.windows.iter().all(|window| window.incognito));
    }

    #[test]
    fn local_acceptance_policy_does_not_change_default_or_smoke_windows() {
        let mut config = tauri::utils::config::Config::default();
        config.app.windows.push(tauri::utils::config::WindowConfig::default());
        apply_local_acceptance_window_policy(&mut config, false);
        assert!(!config.app.windows[0].incognito);
    }

    #[test]
    fn packaged_visual_summary_accepts_complete_accessibility_evidence() {
        assert!(validate_packaged_ui_smoke_visual_summary(&valid_visual_summary()).is_ok());
    }

    #[test]
    fn packaged_visual_summary_rejects_incomplete_accessibility_evidence() {
        let invalid_summaries = [
            PackagedUiSmokeVisualSummary {
                accessibility_route_focus_count: 5,
                ..valid_visual_summary()
            },
            PackagedUiSmokeVisualSummary {
                accessibility_keyboard_journey_count: 5,
                ..valid_visual_summary()
            },
            PackagedUiSmokeVisualSummary {
                accessibility_named_control_count: 83,
                ..valid_visual_summary()
            },
            PackagedUiSmokeVisualSummary {
                accessibility_text_zoom_percent: 100,
                ..valid_visual_summary()
            },
            PackagedUiSmokeVisualSummary {
                accessibility_internal_exposure_count: 1,
                ..valid_visual_summary()
            },
        ];

        for summary in invalid_summaries {
            assert_eq!(
                validate_packaged_ui_smoke_visual_summary(&summary),
                Err("PACKAGED_UI_VISUAL_EVIDENCE_INVALID".to_owned())
            );
        }
    }

    #[test]
    fn only_packaged_smoke_mode_requests_native_window_focus() {
        assert!(!should_focus_packaged_smoke_window(
            PackagedUiSmokeMode::disabled()
        ));
        assert!(should_focus_packaged_smoke_window(
            PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::Initial)
        ));
        assert!(should_focus_packaged_smoke_window(
            PackagedUiSmokeMode::enabled(PackagedUiSmokeStage::RestartVerification)
        ));
    }

    #[test]
    fn packaged_local_rest_response_reader_requires_the_declared_body_only() {
        let complete = b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\n{}";
        let incomplete = b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\n{";
        assert!(response_is_complete(complete));
        assert!(!response_is_complete(incomplete));
    }

    #[test]
    fn packaged_local_rest_success_requires_complete_fixture_content() {
        let body = r#"{"items":[{"snippet":"packaged-local-rest-needle"}]}"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n{body}",
            body.len()
        );
        assert!(packaged_local_rest_response_contains_fixture(
            response.as_bytes(),
            PACKAGED_LOCAL_REST_SMOKE_MARKER
        ));
        assert!(!packaged_local_rest_response_contains_fixture(
            response.as_bytes(),
            "missing-fixture-marker"
        ));

        let incomplete = &response[..response.len() - 1];
        assert!(!packaged_local_rest_response_contains_fixture(
            incomplete.as_bytes(),
            PACKAGED_LOCAL_REST_SMOKE_MARKER
        ));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn native_scale_memory_provider_reads_positive_resident_bytes() {
        assert!(native_process_resident_bytes().is_ok_and(|bytes| bytes > 0));
    }

    #[test]
    fn packaged_upgrade_fixture_migrates_and_preserves_current_document() {
        let root = std::env::temp_dir().join(format!(
            "sponzey-packaged-upgrade-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        seed_packaged_upgrade_profile(&root).unwrap();
        assert!(root.join("authoring-versions").is_dir());
        assert!(!root.join("document-store-migration-v1.complete").exists());

        LocalDocumentStoreMigration::new(
            root.clone(),
            DocumentBodyPolicy::new(4 * 1024 * 1024).unwrap(),
        )
        .execute()
        .unwrap();
        let query = super::DesktopDocumentQueryRuntime::new(root.clone(), 4 * 1024 * 1024).unwrap();
        assert!(upgraded_profile_readback_verified(&query));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn packaged_upgrade_fixture_rejects_existing_store_without_replacement() {
        let root = std::env::temp_dir().join(format!(
            "sponzey-packaged-upgrade-existing-{}-{}", std::process::id(),
            SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos(),
        ));
        fs::create_dir_all(root.join("document-versions")).unwrap();
        let sentinel = root.join("document-versions/preserved");
        fs::write(&sentinel, b"existing canonical fixture bytes").unwrap();
        assert_eq!(seed_packaged_upgrade_profile(&root), Err("PHASE016_PACKAGED_UI_UPGRADE_SEED_FAILED"));
        assert_eq!(fs::read(sentinel).unwrap(), b"existing canonical fixture bytes");
        assert!(!root.join("authoring-versions").exists());
        assert!(!root.join("authoring-current-version").exists());
        assert!(!root.join("authoring-current").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
