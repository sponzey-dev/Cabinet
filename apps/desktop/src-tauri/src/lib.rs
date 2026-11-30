//! Desktop shell boundary.
//!
//! This crate is intentionally thin. Future Tauri commands should map request
//! DTOs into platform boundary calls without embedding business rules.

pub mod quick_capture_host;
pub mod document_backlinks_runtime;
pub mod asset_original_deletion_runtime;
pub mod asset_original_deletion_presentation;
mod selected_search_projection_writer;
use selected_search_projection_writer::SelectedSearchProjectionWriter;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use cabinet_adapters::composite_graph_projection::CompositeGraphProjectionStore;
use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use cabinet_adapters::durable_asset_import_operation_repository::DurableAssetImportOperationRepository;
use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
use cabinet_adapters::local_document_store_migration::{LocalDocumentStoreMigration, LocalDocumentStoreMigrationError};
use cabinet_adapters::local_workspace_mutation_claim::{LocalWorkspaceMutationClaim, LocalWorkspaceMutationOrigin, LocalStoreMutationGuard};
use cabinet_adapters::durable_asset_original_deletion_operation_repository::NoActiveAssetDeletionSnapshot;
use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
use cabinet_adapters::durable_asset_search_projection_recovery_repository::DurableAssetSearchProjectionRecoveryRepository;
use cabinet_adapters::durable_asset_search_projection_work_repository::DurableAssetSearchProjectionWorkRepository;
use cabinet_adapters::durable_backup_package_store::{
    LocalBackupPackagePolicy, LocalBackupPackageStore,
};
use cabinet_adapters::durable_canvas_graph_projection::DurableCanvasGraphRelationProjectionStore;
use cabinet_adapters::durable_canvas_repository::DurableCanvasRepository;
use cabinet_adapters::durable_document_link_catalog::DurableDocumentLinkCatalog;
use cabinet_adapters::durable_last_canvas_selection::DurableLastCanvasSelection;
use cabinet_adapters::durable_local_graph_projection::DurableLocalGraphProjectionStore;
use cabinet_adapters::durable_local_link_index::DurableLocalLinkIndex;
use cabinet_adapters::durable_projection_repair_repository::DurableProjectionRepairRepository;
use cabinet_adapters::durable_projection_work_repository::DurableProjectionWorkRepository;
use cabinet_adapters::durable_search_projection_generation_repository::DurableSearchProjectionGenerationRepository;
use cabinet_adapters::global_graph_continuation_token::{
    GlobalGraphContinuationTokenCodec, GlobalGraphContinuationTokenError,
};
use cabinet_adapters::local_asset_availability_resolver::LocalAssetAvailabilityResolver;
use cabinet_adapters::local_asset_external_opener::LocalAssetExternalOpener;
use cabinet_adapters::local_asset_import_source::{
    LocalAssetImportSource, LocalAssetImportSourceConfig,
};
use cabinet_adapters::local_asset_preview_reader::LocalAssetPreviewReader;
use cabinet_adapters::local_asset_staging_writer::LocalAssetStagingWriter;
use cabinet_adapters::local_backup_restore_store::LocalBackupRestoreStore;
use cabinet_adapters::local_backup_store::LocalBackupStore;
use cabinet_adapters::local_capture_note_execution_runtime::LocalCaptureNoteExecutionRuntime;
use cabinet_adapters::local_capture_note_store::LocalCaptureNoteStore;
use cabinet_adapters::local_content_addressed_asset_publisher::LocalContentAddressedAssetPublisher;
use cabinet_adapters::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT, LocalCreateDocumentRevisionRuntime,
};
use cabinet_adapters::local_current_document_projection_catalog::LocalCurrentDocumentProjectionCatalog;
use cabinet_adapters::local_current_document_revision_projection::LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT;
use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use cabinet_adapters::local_legacy_document_mutation_authority::{
    AuthorizedLegacyDocumentMutation, CanonicalLegacyRevisionInput,
    LegacyDocumentMutationAuthorityError, LocalLegacyDocumentMutationAuthority,
};
use cabinet_adapters::local_current_document_deletion_authority::{
    CurrentDocumentDeletionAuthorityError, LocalCurrentDocumentDeletionAuthority,
};
use cabinet_adapters::local_current_workspace_catalog::LocalSearchRecoveryWorkspaceCatalog;
use cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock;
use cabinet_adapters::local_document_navigator_projection::LocalDocumentNavigatorProjectionStore;
use cabinet_adapters::local_document_repository::LocalDocumentRepository;
use cabinet_adapters::local_imported_asset_document_revision_linker::LocalImportedAssetDocumentRevisionLinker;
use cabinet_adapters::local_markdown_parser::LocalMarkdownParser;
use cabinet_adapters::local_mutate_document_attachments_runtime::LocalMutateDocumentAttachmentsRuntime;
use cabinet_adapters::local_restore_document_revision_runtime::LocalRestoreDocumentRevisionRuntime;
use cabinet_adapters::local_restore_projection_recovery_runtime::LocalRestoreProjectionRecoveryRuntime;
use cabinet_adapters::local_update_document_revision_runtime::LocalUpdateDocumentRevisionRuntime;
use cabinet_adapters::local_version_store::LocalVersionStore;
use cabinet_adapters::local_workspace_graph_snapshot::{
    DurableWorkspaceGraphRevisionSource, LocalWorkspaceGraphSnapshotAdapter,
};
use cabinet_adapters::local_workspace_home_projection::LocalWorkspaceHomeProjectionStore;
use cabinet_adapters::local_workspace_home_query::LocalWorkspaceHomeQueryStore;
use cabinet_adapters::local_workspace_reopener::LocalWorkspaceReopener;
use cabinet_adapters::process_local_document_diff_operation_registry::ProcessLocalDocumentDiffOperationRegistry;
use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::asset::{AssetId, AssetImportHandle};
use cabinet_domain::asset_import_operation::{
    AssetImportOperation, AssetImportOperationId, AssetImportState,
};
use cabinet_domain::attachment_snapshot_mutation::AttachmentSnapshotDelta;
use cabinet_domain::backup::{BackupDataClass, BackupJobId, BackupJobState, RestoreState};
use cabinet_domain::canvas::{CanvasGeometryPolicy, CanvasNodeTarget};
use cabinet_domain::capture_note::{
    CaptureFacts, CaptureInboxStatus, CaptureOrigin, CaptureTimestamp,
};
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId, DocumentTitle};
use cabinet_domain::document_diff_operation::DocumentDiffOperationState;
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_domain::graph::{GraphEdgeKind, GraphNode, GraphNodeKind, GraphProjectionStatus};
use cabinet_domain::projection_repair::{ProjectionRepairEvent, ProjectionRepairOperationId};
use cabinet_domain::projection_work::{ProjectionChangeKind, ProjectionKind, ProjectionWorkIdentity};
use cabinet_domain::tool::ToolScope;
use cabinet_domain::user::UserId;
use cabinet_domain::version::VersionId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_platform::asset_search_command::{
    AssetSearchCommandFailure, AssetSearchCommandRequest, execute_asset_search_command,
};
use cabinet_platform::document_authoring_command::{
    DocumentAuthoringCommandExecutor, DocumentAuthoringCommandFailure,
    DocumentAuthoringCommandRequest, DocumentAuthoringCommandResult,
};
use cabinet_platform::document_navigator_command::{
    DocumentNavigatorCommandFailure, DocumentNavigatorCommandLoadState,
    DocumentNavigatorCommandRequest, DocumentNavigatorCommandResult, DocumentNavigatorCommandView,
    execute_document_navigator_command,
};
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_platform::local_desktop_runtime::{
    LocalDesktopCommandErrorCode, LocalDesktopCommandPayload, LocalDesktopRuntimeCommandRequest,
    LocalDesktopUsecaseInput, map_core_local_desktop_command_request,
    summarize_local_desktop_command_for_product_log,
};
use cabinet_platform::personal_local_knowledge_ports::PersonalLocalKnowledgePorts;
use cabinet_platform::workspace_home_command::{
    WorkspaceHomeCommandFailure, WorkspaceHomeCommandLoadState, WorkspaceHomeCommandResult,
    execute_workspace_home_command,
};
use cabinet_ports::asset_external_open::AssetExternalOpener;
use cabinet_ports::asset_import_operation_repository::{
    AssetImportOperationCreateOutcome, AssetImportOperationRepository,
};
use cabinet_ports::asset_import_source::AssetImportSource;
use cabinet_ports::asset_metadata_catalog::AssetMetadataCatalog;
use cabinet_ports::backup_restore::{WorkspaceRestoreHandoff, WorkspaceRestoreHandoffError};
use cabinet_ports::canvas_graph_projection::CanvasGraphRelationProjectionError;
use cabinet_ports::capture_note_draft::{CaptureNoteDraft, CaptureNoteDraftPort};
use cabinet_ports::current_document_projection_catalog::CurrentDocumentProjectionCatalog;
use cabinet_ports::current_document_version::{
    CurrentDocumentVersionPointerDeletionPort, CurrentDocumentVersionPointerPort,
};
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_ports::document_title_reader::DocumentTitleReader;
use cabinet_ports::imported_asset_document_link::ImportedAssetDocumentLinkPort;
use cabinet_ports::knowledge_search::{
    KnowledgeResourceHandle, KnowledgeSearchCursor, KnowledgeSearchQuery, KnowledgeSourceKind,
};
use cabinet_ports::markdown_parser::MarkdownParser;
use cabinet_ports::projection_repair::ProjectionRepairRepository;
use cabinet_ports::projection_work::ProjectionWorkRepository;
use cabinet_ports::projection_work_clock::{ProjectionWorkClock, ProjectionWorkClockError};
use cabinet_ports::search_projection_generation::SearchProjectionGeneration;
use cabinet_ports::search_projection_generation_repository::SearchProjectionGenerationRepository;
use cabinet_ports::search_projection_recovery::{
    SearchProjectionRecoveryRunner, SearchProjectionRecoveryRunnerError,
};
use cabinet_ports::version_store::{HistoryPage, HistoryPageRequest, VersionStore, VersionStoreError};
use cabinet_ports::{
    knowledge_access_audit::KnowledgeAccessAuditPort,
    knowledge_access_rate_limit::KnowledgeAccessRateLimitPort,
    local_bearer_credential::{
        LocalBearerCredentialStore, LocalBearerGenerator, LocalBearerReveal,
    },
};
use cabinet_server::{
    personal_local_rest_executor::PersonalLocalRestKnowledgePorts,
    personal_local_rest_lifecycle_composition::PersonalLocalRestLifecycleEffects,
};
use cabinet_usecases::asset_external_open::{
    AssetExternalOpenProductEvent, AssetExternalOpenProductLogger, OpenAssetExternallyError,
    OpenAssetExternallyInput, OpenAssetExternallyUsecase,
};
use cabinet_usecases::asset_import::{
    CancelAssetImportInput, CancelAssetImportUsecase, ImportAssetError, ImportAssetInput,
    ImportAssetProductEvent, ImportAssetProductLogger, ImportAssetWithSearchProjectionUsecase,
    ListCatalogDocumentAssetsError, ListCatalogDocumentAssetsInput,
    ListCatalogDocumentAssetsUsecase, RecoverAssetImportsInput, RecoverAssetImportsUsecase,
};
use cabinet_usecases::asset_lifecycle::{
    AssetLifecycleError, AssetLifecycleProductEvent, AssetLifecycleProductLogger,
    GetAssetDetailInput, GetAssetDetailUsecase, LinkAssetInput,
    ListWorkspaceAssetsInput, ListWorkspaceAssetsUsecase, UnlinkAssetInput,
};
use cabinet_usecases::asset_preview::{
    AssetPreviewError, AssetPreviewResult, GetAssetPreviewInput, GetAssetPreviewUsecase,
};
use cabinet_usecases::workspace_asset_mutation_guard::{
    AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationGuardError,
    WorkspaceAssetMutationGuard, WorkspaceAssetMutationScope,
};
use cabinet_usecases::asset_search_projection_worker::{AssetSearchProjectionWorkerPolicy, RunAssetSearchProjectionWorkerUsecase};
use cabinet_usecases::authoritative_document_diff::{
    CompareAuthoritativeDocumentRevisionsError, CompareAuthoritativeDocumentRevisionsInput,
    CompareAuthoritativeDocumentRevisionsUsecase,
};
use cabinet_usecases::authoritative_document_query::{
    GetAuthoritativeDocumentRevisionError, GetAuthoritativeDocumentRevisionInput,
    GetAuthoritativeDocumentRevisionUsecase,
};
use cabinet_usecases::authoritative_global_graph::{
    GetAuthoritativeGlobalGraphError, GetAuthoritativeGlobalGraphInput,
    GetAuthoritativeGlobalGraphOutput, GetAuthoritativeGlobalGraphUsecase,
};
use cabinet_usecases::authoritative_restore_preview::{
    PreviewAuthoritativeDocumentRestoreError, PreviewAuthoritativeDocumentRestoreInput,
    PreviewAuthoritativeDocumentRestoreUsecase,
};
use cabinet_usecases::backup_catalog::{
    ListBackupCatalogError, ListBackupCatalogInput, ListBackupCatalogUsecase,
};
use cabinet_usecases::backup_package::{
    BackupPackageProductEvent, BackupPackageSummary, BackupPackageUsecaseLogger,
    CreateBackupPackageInput, CreateBackupPackageUsecase, PreviewBackupRestoreInput,
    PreviewBackupRestoreUsecase,
};
use cabinet_usecases::backup_package_operation::{
    BackupPackageOperationEvent, BackupPackageOperationLogger, BackupPackageOperationOutput,
    CancelBackupPackageOperationInput, CancelBackupPackageOperationUsecase,
    GetBackupPackageOperationInput, GetBackupPackageOperationUsecase,
    RunBackupPackageOperationInput, RunBackupPackageOperationUsecase,
    StartBackupPackageOperationInput, StartBackupPackageOperationUsecase,
};
use cabinet_usecases::backup_recovery::{
    BackupRecoveryProductEvent, BackupRecoveryUsecaseLogger, RecoverBackupStartupInput,
    RecoverBackupStartupUsecase,
};
use cabinet_usecases::backup_restore::{
    BackupRestoreProductEvent, BackupRestoreUsecaseLogger, CancelBackupRestoreInput,
    CancelBackupRestoreUsecase, ConfirmBackupRestoreInput, ConfirmBackupRestoreUsecase,
    GetBackupRestoreOperationInput, GetBackupRestoreOperationUsecase,
    StartBackupRestoreOperationInput, StartBackupRestoreOperationUsecase,
};
use cabinet_usecases::canvas_catalog::{
    ResolveInitialCanvasInput, ResolveInitialCanvasUsecase, ResolvedCanvasSelectionSource,
    SelectCanvasError, SelectCanvasInput, SelectCanvasUsecase,
};
use cabinet_usecases::canvas_graph_projection::{
    CanvasGraphProjectionPolicy, ProjectCanvasGraphRelationsInput,
    ProjectCanvasGraphRelationsUsecase,
};
use cabinet_usecases::canvas_lifecycle::{
    ArchiveCanvasInput, ArchiveCanvasUsecase, CanvasLifecycleProductEvent,
    CanvasLifecycleProductLogger, CanvasLifecycleUsecaseError, CreateCanvasRecordInput,
    CreateCanvasRecordUsecase, GetCanvasRecordInput, GetCanvasRecordUsecase, RenameCanvasInput,
    RenameCanvasUsecase,
};
use cabinet_usecases::canvas_mutation::{
    AddCanvasNodeMutationInput, AddCanvasNodeMutationUsecase, AddValidatedCanvasNodeUsecase,
    AutoArrangeCanvasInput, AutoArrangeCanvasUsecase, CanvasAutoArrangePolicy, CanvasMutationError,
    CanvasMutationPolicy, CanvasMutationProductEvent, CanvasMutationProductLogger,
    CanvasNodeTargetInput, ConnectCanvasEdgeInput, ConnectCanvasEdgeUsecase,
    PreviewAutoArrangeCanvasUsecase, RemoveCanvasEdgeInput, RemoveCanvasEdgeUsecase,
    RemoveCanvasNodeInput, RemoveCanvasNodeUsecase, UpdateCanvasNodeGeometryInput,
    UpdateCanvasNodeGeometryUsecase, UpdateCanvasTextCardInput, UpdateCanvasTextCardUsecase,
    UpdateCanvasViewportInput, UpdateCanvasViewportUsecase,
};
use cabinet_usecases::canvas_recovery::{
    CanvasRecoveryError, CanvasRecoveryEvent, CanvasRecoveryLogger, RecoverCanvasInput,
    RecoverCanvasUsecase,
};
use cabinet_usecases::canvas_target_presentation::{
    CanvasTargetPresentation, ResolveCanvasTargetPresentationsError,
    ResolveCanvasTargetPresentationsInput, ResolveCanvasTargetPresentationsUsecase,
};
use cabinet_usecases::canvas_viewport::{
    GetCanvasViewportError, GetCanvasViewportInput, GetCanvasViewportUsecase,
};
use cabinet_usecases::capture_note_execution::{
    CAPTURE_NOTE_MAX_BODY_BYTES, CaptureNoteError, CaptureNoteInput, CaptureNoteUsecase,
};
use cabinet_usecases::cleanup_deleted_capture_inbox_metadata::{
    CleanupDeletedCaptureInboxMetadataInput, CleanupDeletedCaptureInboxMetadataUsecase,
};
use cabinet_usecases::complete_inbox_item::{
    CompleteInboxItemError, CompleteInboxItemInput, CompleteInboxItemUsecase,
};
use cabinet_usecases::create_document_revision::{
    CreateDocumentRevisionError, CreateDocumentRevisionInput,
};
use cabinet_usecases::document::{
    CreateDocumentProductEvent, DeleteDocumentError, DeleteDocumentInput, DeleteDocumentUsecase,
    DocumentChangeEvent, DocumentChangeEventPublisher, DocumentProductLogger,
    GetDocumentHistoryInput, GetDocumentHistoryUsecase, GetDocumentVersionInput,
    GetDocumentVersionUsecase, LineDiff, LineDiffKind, RenameDocumentInput, RenameDocumentUsecase,
};
use cabinet_usecases::document_diff::{
    DiffComputation as AuthoritativeDiffComputation,
    DiffLimitReason as AuthoritativeDiffLimitReason, DiffPolicy as AuthoritativeDiffPolicy,
    DocumentTitleDelta as AuthoritativeDocumentTitleDelta,
    LineDiffKind as AuthoritativeLineDiffKind,
};
use cabinet_usecases::document_diff_operation::{
    CancelDocumentDiffOperationError, CancelDocumentDiffOperationInput,
    CancelDocumentDiffOperationUsecase, DocumentDiffOperationIdGenerator,
    GetDocumentDiffOperationStatusError, GetDocumentDiffOperationStatusInput,
    GetDocumentDiffOperationStatusUsecase, RunDocumentDiffOperationInput,
    RunDocumentDiffOperationUsecase, StartDocumentDiffOperationError,
    StartDocumentDiffOperationInput, StartDocumentDiffOperationUsecase,
};
use cabinet_usecases::document_link_catalog_projection::ApplyDocumentLinkCatalogChangeUsecase;
use cabinet_usecases::graph::{
    GetLocalKnowledgeGraphError, GetLocalKnowledgeGraphInput, GetLocalKnowledgeGraphUsecase,
    LocalGraphDirection,
};
use cabinet_usecases::list_inbox::ListInboxInput;
use cabinet_usecases::current_inbox::{CurrentInboxError, CurrentInboxDocumentInput,
    ListCurrentInboxUsecase, ReadCurrentInboxDocumentUsecase};
use cabinet_usecases::list_related_knowledge::{
    ListRelatedKnowledgeInput, ListRelatedKnowledgeUsecase,
};
use cabinet_usecases::local_listener_lifecycle::{
    BoundLocalEndpoint, LocalListenerLifecycleEffect, LocalListenerLifecycleError,
    LocalListenerLifecycleEvent, LocalListenerLifecycleState, transition,
};
use cabinet_usecases::local_listener_lifecycle_executor::{
    LocalListenerLifecycleEffectExecutor, execute_effect,
};
use cabinet_usecases::mutate_document_attachments::{
    MutateDocumentAttachmentsError, MutateDocumentAttachmentsInput,
    MutateDocumentAttachmentsOutcomeKind,
};
use cabinet_usecases::projection_freshness::{
    GetCurrentProjectionFreshnessInput, GetCurrentProjectionFreshnessUsecase,
    ProjectionFreshnessState,
};
use cabinet_usecases::projection_kind_writer_router::ProjectionKindWriterRouter;
use cabinet_usecases::projection_repair_operation::{
    CancelProjectionRepairInput, CancelProjectionRepairUsecase, GetProjectionRepairStatusInput,
    GetProjectionRepairStatusUsecase, ProjectionRepairOperationIdGenerator,
    ProjectionRepairUsecaseError, RetryProjectionRepairInput, RetryProjectionRepairUsecase,
    StartProjectionRepairInput, StartProjectionRepairUsecase,
};
use cabinet_usecases::projection_work::EnqueueProjectionWorkUsecase;
use cabinet_usecases::projection_worker::{
    ProjectionWorkerError, ProjectionWorkerPolicy, RunProjectionWorkerUsecase,
};
use cabinet_usecases::read_current_knowledge::{
    ReadCurrentKnowledgeInput, ReadCurrentKnowledgeUsecase,
};
use cabinet_usecases::reconcile_current_projections::{
    ReconcileCurrentProjectionsInput, ReconcileCurrentProjectionsUsecase,
};
use cabinet_usecases::reference_projection_fanout::ReindexReferenceDependentsUsecase;
use cabinet_usecases::reindex_asset_graph_projection::{
    ReindexAssetGraphProjectionError, ReindexAssetGraphProjectionInput,
    ReindexAssetGraphProjectionUsecase,
};
use cabinet_usecases::reindex_projection::{
    ReindexCurrentProjectionInput, ReindexCurrentProjectionUsecase,
};
use cabinet_usecases::resolve_attachment_diff_availability::{
    ResolveAttachmentDiffAvailabilityError, ResolveAttachmentDiffAvailabilityInput,
    ResolveAttachmentDiffAvailabilityUsecase, ResolvedAttachmentDiff,
};
use cabinet_usecases::resolved_link_graph_writer::{
    AssetGraphProjectionPolicy, ResolvedLinkGraphProjectionWriter,
};
use cabinet_usecases::restore_document_revision::{
    RestoreDocumentRevisionError, RestoreDocumentRevisionInput,
};
use cabinet_usecases::restore_product_log::{RestoreProductEvent, RestoreProductLogger};
use cabinet_usecases::restore_projection_rebuild::{
    RebuildRestoreProjectionsInput, RebuildRestoreProjectionsUsecase,
};
use cabinet_usecases::restore_target_asset_preflight::{
    RestoreTargetAssetPreflightError, RestoreTargetAssetPreflightInput,
    RestoreTargetAssetPreflightOutcome, RestoreTargetAssetPreflightUsecase,
};
use cabinet_usecases::search::{
    SearchDocumentsError, SearchDocumentsInput, SearchDocumentsUsecase,
};
use cabinet_usecases::search_knowledge::{
    SearchKnowledgeError, SearchKnowledgeInput, SearchKnowledgeUsecase,
};
use cabinet_usecases::search_projection_recovery_bootstrap::{
    BootstrapSearchProjectionRecoveryInput, BootstrapSearchProjectionRecoveryUsecase,
};
use cabinet_usecases::search_projection_writer::SearchProjectionWriter;
use cabinet_usecases::update_document_revision::{
    UpdateDocumentRevisionError, UpdateDocumentRevisionInput,
};
use cabinet_usecases::versioned_projection_processor::VersionedMarkdownProjectionProcessor;
use cabinet_usecases::workspace_home_update::UpdateWorkspaceHomeProjectionUsecase;
use serde::{Deserialize, Serialize};

const SELECTED_SEARCH_PROJECTION_FILE: &str = "search-projection.sqlite";

fn open_selected_search_projection(root: &Path) -> Result<SelectedSearchProjectionWriter, &'static str> {
    validate_selected_search_namespace(root)?;
    let path = root.join(SELECTED_SEARCH_PROJECTION_FILE);
    let reader = match Fts5SearchIndex::open_read_only(&path) {
        Ok(reader) if !reader.needs_key_backfill().map_err(|_| "SEARCH_INDEX_UNAVAILABLE")? => reader,
        _ => with_selected_search_store_authority(root, || {
            validate_selected_search_initialization(root)?;
            drop(Fts5SearchIndex::open(&path).map_err(|_| "SEARCH_INDEX_UNAVAILABLE")?);
            let reader = Fts5SearchIndex::open_read_only(&path).map_err(|_| "SEARCH_INDEX_UNAVAILABLE")?;
            if reader.needs_key_backfill().map_err(|_| "SEARCH_INDEX_UNAVAILABLE")? {
                return Err("SEARCH_INDEX_UNAVAILABLE");
            }
            Ok(reader)
        })?,
    };
    Ok(SelectedSearchProjectionWriter::new(path, reader))
}

/// Query-only constructors never repair schema/backfill outside retained store authority.
fn open_selected_search_reader(root: &Path) -> Result<Fts5SearchIndex, &'static str> {
    validate_selected_search_namespace(root)?;
    let path = root.join(SELECTED_SEARCH_PROJECTION_FILE);
    if let Ok(reader) = Fts5SearchIndex::open_read_only(&path) {
        return Ok(reader);
    }
    with_selected_search_store_authority(root, || {
        validate_selected_search_initialization(root)?;
        if let Ok(metadata) = fs::symlink_metadata(&path) {
            if !metadata.is_file() || metadata.file_type().is_symlink() {
                return Err("SEARCH_INDEX_UNAVAILABLE");
            }
        }
        drop(Fts5SearchIndex::open(&path).map_err(|_| "SEARCH_INDEX_UNAVAILABLE")?);
        Fts5SearchIndex::open_read_only(&path).map_err(|_| "SEARCH_INDEX_UNAVAILABLE")
    })
}

/// Retains same-root store and complete reservation-journal exclusion through effects/readback.
fn with_selected_search_store_authority<T>(
    root: &Path,
    effect: impl FnOnce() -> Result<T, &'static str>,
) -> Result<T, &'static str> {
    if root.as_os_str().is_empty() {
        return Err("SEARCH_INDEX_UNAVAILABLE");
    }
    let claims = LocalWorkspaceMutationClaim::new(root.to_path_buf());
    let store = claims.acquire_store_exclusive().map_err(|_| "SEARCH_INDEX_UNAVAILABLE")?;
    let reservations = DurableAssetOriginalDeletionOperationRepository::new(root.to_path_buf());
    let _journal = reservations.acquire_store_snapshot_guard(&store, 10_000)
        .map_err(|_| "SEARCH_INDEX_UNAVAILABLE")?;
    validate_selected_search_namespace(root)?;
    effect()
}

fn validate_selected_search_namespace(root: &Path) -> Result<(), &'static str> {
    match fs::symlink_metadata(root) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => (),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound && !root.as_os_str().is_empty() => (),
        _ => return Err("SEARCH_INDEX_UNAVAILABLE"),
    }
    for suffix in ["", "-journal", "-wal", "-shm"] {
        match fs::symlink_metadata(root.join(format!("{SELECTED_SEARCH_PROJECTION_FILE}{suffix}"))) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => (),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            _ => return Err("SEARCH_INDEX_UNAVAILABLE"),
        }
    }
    Ok(())
}

/// General initialization must not discard unresolved SQLite recovery evidence.
/// The caller retains whole-store/journal authority before this preflight and effects.
fn validate_selected_search_initialization(root: &Path) -> Result<(), &'static str> {
    for suffix in ["-journal", "-wal", "-shm"] {
        if !matches!(fs::symlink_metadata(root.join(format!("{SELECTED_SEARCH_PROJECTION_FILE}{suffix}"))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound) {
            return Err("SEARCH_INDEX_UNAVAILABLE");
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagedUiSmokeModeResponse {
    pub enabled: bool,
    pub stage: Option<PackagedUiSmokeStage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PackagedUiSmokeStage {
    Initial,
    UpgradeVerification,
    RestartVerification,
    VisualEvidence,
    ScaleEvidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackagedUiSmokeMode {
    stage: Option<PackagedUiSmokeStage>,
}

impl PackagedUiSmokeMode {
    pub const fn disabled() -> Self {
        Self { stage: None }
    }

    pub const fn enabled(stage: PackagedUiSmokeStage) -> Self {
        Self { stage: Some(stage) }
    }

    pub const fn is_enabled(self) -> bool {
        self.stage.is_some()
    }

    pub const fn stage(self) -> Option<PackagedUiSmokeStage> {
        self.stage
    }

    pub const fn allows_quick_capture_smoke(self) -> bool {
        matches!(
            self.stage,
            Some(PackagedUiSmokeStage::Initial | PackagedUiSmokeStage::UpgradeVerification)
        )
    }

    pub const fn public_response(self) -> PackagedUiSmokeModeResponse {
        PackagedUiSmokeModeResponse {
            enabled: self.is_enabled(),
            stage: self.stage,
        }
    }
}

impl Default for PackagedUiSmokeMode {
    fn default() -> Self {
        Self::disabled()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagedTopologyScaleIdentityResponse {
    pub enabled: bool,
    pub source_fingerprint: Option<String>,
    pub app_fingerprint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagedTopologyScaleIdentity {
    source_fingerprint: Option<String>,
    app_fingerprint: Option<String>,
}

impl PackagedTopologyScaleIdentity {
    pub const fn disabled() -> Self {
        Self {
            source_fingerprint: None,
            app_fingerprint: None,
        }
    }

    pub fn enabled(
        source_fingerprint: String,
        app_fingerprint: String,
    ) -> Result<Self, &'static str> {
        if !is_lowercase_sha256(&source_fingerprint) || !is_lowercase_sha256(&app_fingerprint) {
            return Err("PACKAGED_TOPOLOGY_SCALE_FINGERPRINT_INVALID");
        }
        Ok(Self {
            source_fingerprint: Some(source_fingerprint),
            app_fingerprint: Some(app_fingerprint),
        })
    }

    pub fn public_response(&self) -> PackagedTopologyScaleIdentityResponse {
        PackagedTopologyScaleIdentityResponse {
            enabled: self.source_fingerprint.is_some() && self.app_fingerprint.is_some(),
            source_fingerprint: self.source_fingerprint.clone(),
            app_fingerprint: self.app_fingerprint.clone(),
        }
    }
}

impl Default for PackagedTopologyScaleIdentity {
    fn default() -> Self {
        Self::disabled()
    }
}

fn is_lowercase_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagedTopologyScaleCompletionRequest {
    pub marker: String,
    pub source_fingerprint: String,
    pub app_fingerprint: String,
    pub profile_count: u32,
    pub finding_ids: Vec<String>,
    #[serde(default)]
    pub metric_rows: Vec<String>,
}

pub fn validate_packaged_topology_scale_completion(
    mode: PackagedUiSmokeMode,
    identity: &PackagedTopologyScaleIdentity,
    request: &PackagedTopologyScaleCompletionRequest,
) -> Result<(), &'static str> {
    if mode.stage() != Some(PackagedUiSmokeStage::ScaleEvidence) {
        return Err("PACKAGED_TOPOLOGY_SCALE_STAGE_MISMATCH");
    }
    let expected = identity.public_response();
    let (Some(source_fingerprint), Some(app_fingerprint)) =
        (expected.source_fingerprint, expected.app_fingerprint)
    else {
        return Err("PACKAGED_TOPOLOGY_SCALE_IDENTITY_MISSING");
    };
    if request.source_fingerprint != source_fingerprint
        || request.app_fingerprint != app_fingerprint
    {
        return Err("PACKAGED_TOPOLOGY_SCALE_FINGERPRINT_MISMATCH");
    }
    if request.finding_ids.iter().any(|finding| {
        finding.is_empty()
            || finding.len() > 80
            || !finding
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
    }) {
        return Err("PACKAGED_TOPOLOGY_SCALE_FINDING_INVALID");
    }
    if request.profile_count != 3 {
        return Err("PACKAGED_TOPOLOGY_SCALE_PROFILE_INCOMPLETE");
    }
    if request.marker != "topology_scale_budget=passed" || !request.finding_ids.is_empty() {
        return Err("PACKAGED_TOPOLOGY_SCALE_BUDGET_FAILED");
    }
    if request.metric_rows.len() != 3 || !["1000", "5000", "10000"].iter().all(|expected| {
        request.metric_rows.iter().filter(|row| {
            if row.len() > 512 { return false; }
            let fields: Vec<_> = row.split(',').collect();
            fields.len() == 28 && fields[0] == *expected && fields.iter().all(|value| {
                !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'))
                    && value.parse::<f64>().is_ok_and(|number| number.is_finite() && number >= 0.0)
            })
        }).count() == 1
    }) {
        return Err("PACKAGED_TOPOLOGY_SCALE_METRICS_INVALID");
    }
    Ok(())
}

pub trait PackagedTopologyScaleMemoryProvider {
    fn resident_bytes(&self) -> Result<u64, ()>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagedTopologyScaleMemoryResponse {
    pub resident_bytes: u64,
}

pub fn read_packaged_topology_scale_memory(
    mode: PackagedUiSmokeMode,
    provider: &impl PackagedTopologyScaleMemoryProvider,
) -> Result<PackagedTopologyScaleMemoryResponse, &'static str> {
    if mode.stage() != Some(PackagedUiSmokeStage::ScaleEvidence) {
        return Err("PACKAGED_TOPOLOGY_SCALE_MEMORY_STAGE_MISMATCH");
    }
    let resident_bytes = provider
        .resident_bytes()
        .map_err(|_| "PACKAGED_TOPOLOGY_SCALE_MEMORY_UNAVAILABLE")?;
    if resident_bytes == 0 {
        return Err("PACKAGED_TOPOLOGY_SCALE_MEMORY_INVALID");
    }
    Ok(PackagedTopologyScaleMemoryResponse { resident_bytes })
}

#[derive(Debug, Clone)]
pub struct PackagedUiSmokeAssetFixture {
    selected_path: Option<PathBuf>,
}

impl PackagedUiSmokeAssetFixture {
    pub fn disabled() -> Self {
        Self {
            selected_path: None,
        }
    }

    pub fn enabled(selected_path: PathBuf) -> Self {
        Self {
            selected_path: Some(selected_path),
        }
    }

    pub fn selected_paths(&self) -> Option<Vec<PathBuf>> {
        self.selected_path.clone().map(|path| vec![path])
    }
}

#[derive(Debug, Clone)]
pub struct PackagedUiSmokeCanvasFixture {
    root: Option<PathBuf>,
}

impl PackagedUiSmokeCanvasFixture {
    pub fn disabled() -> Self {
        Self { root: None }
    }

    pub fn enabled(root: PathBuf) -> Self {
        Self { root: Some(root) }
    }

    pub fn corrupt_current_pointer(&self) -> Result<(), &'static str> {
        let root = self.root.as_ref().ok_or("PACKAGED_UI_FIXTURE_DISABLED")?;
        let workspace = root
            .join("canvases")
            .join(hex_fixture_identity("workspace-1"));
        let mut canvases = fs::read_dir(workspace)
            .map_err(|_| "PACKAGED_UI_CANVAS_FIXTURE_MISSING")?
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|entry| entry.path())
            .collect::<Vec<_>>();
        canvases.sort();
        if canvases.len() != 1 {
            return Err("PACKAGED_UI_CANVAS_FIXTURE_AMBIGUOUS");
        }
        let path = canvases[0].join("current.canvas");
        if !path.is_file() {
            return Err("PACKAGED_UI_CANVAS_FIXTURE_MISSING");
        }
        fs::write(path, b"corrupt packaged smoke pointer\n")
            .map_err(|_| "PACKAGED_UI_CANVAS_FIXTURE_WRITE_FAILED")
    }
}

fn hex_fixture_identity(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagedUiSmokeReport {
    pub home_ready: bool,
    pub graph_ready: bool,
    pub graph_link_fixture_saved: bool,
    pub graph_local_edge_verified: bool,
    pub graph_global_edge_verified: bool,
    pub graph_safe_labels_verified: bool,
    pub canvas_ready: bool,
    pub canvas_text_edit_readback_verified: bool,
    pub assets_ready: bool,
    pub document_version_workflow_verified: bool,
    pub document_attachment_workflow_verified: bool,
    pub quick_capture_inbox_workflow_verified: bool,
    pub attachment_import_completed: bool,
    pub attachment_current_readback_verified: bool,
    pub attachment_document_readback_verified: bool,
    pub attachment_restart_readback_verified: bool,
    pub keyboard_document_workflow_verified: bool,
    pub sample_count: u32,
    pub p95_ms: u64,
    pub error_count: u32,
    pub failure_stage: Option<PackagedUiSmokeFailureStage>,
    pub action_count: u32,
    pub durable_readback_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagedUiSmokeRestartReport {
    pub attachment_restart_readback_verified: bool,
    pub canvas_text_restart_readback_verified: bool,
    pub quick_capture_document_restart_readback_verified: bool,
    pub inbox_empty_restart_readback_verified: bool,
    pub error_count: u32,
    pub failure_stage: Option<PackagedUiSmokeRestartFailureStage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PackagedUiSmokeRestartFailureStage {
    Home,
    QuickCaptureInboxEmpty,
    QuickCaptureHomeRecent,
    QuickCaptureDocument,
    QuickCaptureDocumentSearch,
    QuickCaptureDocumentResult,
    QuickCaptureDocumentReadback,
    Document,
    AttachmentTab,
    AttachmentList,
    AttachmentListLoading,
    AttachmentListEmpty,
    AttachmentListFailed,
    AttachmentListMissing,
    AttachmentDetail,
    CanvasOpen,
    CanvasCatalogSelect,
    CanvasTextReadback,
}

impl PackagedUiSmokeRestartFailureStage {
    pub const fn error_code(self) -> &'static str {
        match self {
            Self::Home => "PHASE015_PACKAGED_UI_RESTART_HOME_FAILED",
            Self::QuickCaptureInboxEmpty => "PHASE024_PACKAGED_UI_RESTART_INBOX_NOT_EMPTY",
            Self::QuickCaptureHomeRecent => "PHASE027_PACKAGED_UI_RESTART_CAPTURE_HOME_RECENT_FAILED",
            Self::QuickCaptureDocument => "PHASE024_PACKAGED_UI_RESTART_CAPTURE_DOCUMENT_READBACK_FAILED",
            Self::QuickCaptureDocumentSearch => "PHASE024_PACKAGED_UI_RESTART_CAPTURE_DOCUMENT_SEARCH_FAILED",
            Self::QuickCaptureDocumentResult => "PHASE024_PACKAGED_UI_RESTART_CAPTURE_DOCUMENT_RESULT_FAILED",
            Self::QuickCaptureDocumentReadback => "PHASE024_PACKAGED_UI_RESTART_CAPTURE_DOCUMENT_READBACK_FAILED",
            Self::Document => "PHASE015_PACKAGED_UI_RESTART_DOCUMENT_FAILED",
            Self::AttachmentTab => "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_TAB_FAILED",
            Self::AttachmentList => "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_LIST_FAILED",
            Self::AttachmentListLoading => "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_LIST_LOADING",
            Self::AttachmentListEmpty => "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_LIST_EMPTY",
            Self::AttachmentListFailed => {
                "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_LIST_QUERY_FAILED"
            }
            Self::AttachmentListMissing => "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_PANEL_MISSING",
            Self::AttachmentDetail => "PHASE015_PACKAGED_UI_RESTART_ATTACHMENT_DETAIL_FAILED",
            Self::CanvasOpen => "PHASE017_PACKAGED_UI_RESTART_CANVAS_OPEN_FAILED",
            Self::CanvasCatalogSelect => {
                "PHASE017_PACKAGED_UI_RESTART_CANVAS_CATALOG_SELECT_FAILED"
            }
            Self::CanvasTextReadback => "PHASE017_PACKAGED_UI_RESTART_CANVAS_TEXT_READBACK_FAILED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PackagedUiSmokeFailureStage {
    Home,
    QuickCaptureInboxInitialEmpty,
    QuickCaptureWindowOpen,
    QuickCaptureHandoff,
    QuickCaptureInboxPending,
    QuickCaptureInboxComplete,
    QuickCaptureInboxReadback,
    DocumentCreate,
    DocumentCreateAction,
    DocumentCreateFocus,
    DocumentCreateReadback,
    DocumentEdit,
    DocumentSave,
    DocumentReopen,
    GraphTargetSave,
    GraphSourceSave,
    GraphProjection,
    GraphLocalEdge,
    GraphGlobalEdge,
    GraphSafeLabels,
    DocumentHistoryTab,
    DocumentHistoryLoad,
    DocumentHistoryReadback,
    DocumentDiff,
    DocumentRestorePreviewAction,
    DocumentRestorePreviewReadback,
    DocumentRestoreReview,
    DocumentRestoreCancel,
    DocumentRestoreConfirm,
    DocumentRestoreReadback,
    DocumentAttachmentTab,
    DocumentAttachmentOpen,
    DocumentAttachmentExternalOpen,
    DocumentAttachmentUnlinkRequest,
    DocumentAttachmentUnlinkCancel,
    GraphOpen,
    GraphScopeGlobal,
    GraphScopeLocal,
    GraphDepth,
    GraphDirection,
    GraphUnresolved,
    GraphAssets,
    GraphZoomIn,
    GraphZoomOut,
    GraphFitView,
    GraphNode,
    GraphDocumentRoute,
    GraphAttachmentOpen,
    GraphAttachmentLocalEdge,
    GraphAttachmentLocalFilter,
    GraphAttachmentLocalNode,
    GraphAttachmentLocalIdentity,
    GraphAttachmentLocalLabel,
    GraphAttachmentGlobalEdge,
    GraphAttachmentRoute,
    Canvas,
    CanvasOpen,
    CanvasCreate,
    CanvasNote,
    CanvasNoteAction,
    CanvasNoteRevision,
    CanvasNoteReadback,
    CanvasTextEdit,
    CanvasPan,
    CanvasZoom,
    CanvasArrange,
    CanvasDocument,
    CanvasEdge,
    CanvasDrag,
    CanvasResize,
    CanvasReopen,
    CanvasRename,
    CanvasArchive,
    CanvasArchiveReopen,
    CanvasRecovery,
    CanvasRecoveryOpen,
    CanvasRecoveryDetect,
    CanvasRecoveryApply,
    Assets,
    AssetOpen,
    AssetImport,
    AssetImportReadback,
    AssetImportOperation,
    AssetImportScope,
    AssetImportPresentation,
    AssetDetail,
    AssetPreview,
    AssetPreviewViewport,
    AssetPreviewImageLoad,
    AssetPreviewGeometryInvalid,
    AssetPreviewViewportWidthMismatch,
    AssetPreviewViewportHeightMismatch,
    AssetPreviewInspectorContentOverflow,
    AssetPreviewNotVisible,
    AssetPreviewFrameHorizontalOverflow,
    AssetPreviewFrameVerticalOverflow,
    AssetPreviewImageOverflow,
    AssetPreviewActionOverflow,
    AssetPreviewImageNotReady,
    AssetPreviewImageFit,
    AssetPreviewHeadingOverlap,
    AssetPreviewRefreshActionMiss,
    AssetUnlink,
    AssetLibrary,
    AssetDetachedDetail,
    AssetRelink,
    AssetFilters,
    AssetFilterAll,
    AssetFilterImage,
    AssetFilterPdf,
    AssetFilterDocument,
    AssetFilterOther,
    CanvasAsset,
    CanvasAssetRoute,
    AssetDocumentRoute,
    BackupOpen,
    BackupCreate,
    RestorePreview,
    RestoreConfirm,
    RestoreReopen,
    RestoreHome,
    RestoreDocument,
    RestoreSearch,
    RestoreGraph,
    RestoreCanvas,
    RestoreAssets,
    VisualEvidence,
    Measurement,
}

impl PackagedUiSmokeFailureStage {
    pub const fn error_code(self) -> &'static str {
        match self {
            Self::Home => "PHASE012_PACKAGED_UI_HOME_FAILED",
            Self::QuickCaptureInboxInitialEmpty => {
                "PHASE024_PACKAGED_UI_QUICK_CAPTURE_INITIAL_INBOX_NOT_EMPTY"
            }
            Self::QuickCaptureWindowOpen => "PHASE024_PACKAGED_UI_QUICK_CAPTURE_WINDOW_OPEN_FAILED",
            Self::QuickCaptureHandoff => "PHASE024_PACKAGED_UI_QUICK_CAPTURE_HANDOFF_FAILED",
            Self::QuickCaptureInboxPending => "PHASE024_PACKAGED_UI_INBOX_PENDING_READBACK_FAILED",
            Self::QuickCaptureInboxComplete => "PHASE024_PACKAGED_UI_INBOX_COMPLETE_FAILED",
            Self::QuickCaptureInboxReadback => "PHASE024_PACKAGED_UI_INBOX_EMPTY_READBACK_FAILED",
            Self::DocumentCreate => "PHASE012_PACKAGED_UI_DOCUMENT_CREATE_FAILED",
            Self::DocumentCreateAction => "PHASE012_PACKAGED_UI_DOCUMENT_CREATE_ACTION_FAILED",
            Self::DocumentCreateFocus => "PHASE012_PACKAGED_UI_DOCUMENT_CREATE_FOCUS_FAILED",
            Self::DocumentCreateReadback => "PHASE012_PACKAGED_UI_DOCUMENT_CREATE_READBACK_FAILED",
            Self::DocumentEdit => "PHASE012_PACKAGED_UI_DOCUMENT_EDIT_FAILED",
            Self::DocumentSave => "PHASE012_PACKAGED_UI_DOCUMENT_SAVE_FAILED",
            Self::DocumentReopen => "PHASE012_PACKAGED_UI_DOCUMENT_REOPEN_FAILED",
            Self::GraphTargetSave => "PHASE015_PACKAGED_UI_GRAPH_TARGET_SAVE_FAILED",
            Self::GraphSourceSave => "PHASE015_PACKAGED_UI_GRAPH_SOURCE_SAVE_FAILED",
            Self::GraphProjection => "PHASE015_PACKAGED_UI_GRAPH_PROJECTION_FAILED",
            Self::GraphLocalEdge => "PHASE015_PACKAGED_UI_GRAPH_LOCAL_EDGE_FAILED",
            Self::GraphGlobalEdge => "PHASE015_PACKAGED_UI_GRAPH_GLOBAL_EDGE_FAILED",
            Self::GraphSafeLabels => "PHASE015_PACKAGED_UI_GRAPH_SAFE_LABELS_FAILED",
            Self::DocumentHistoryTab => "PHASE012_PACKAGED_UI_DOCUMENT_HISTORY_TAB_FAILED",
            Self::DocumentHistoryLoad => "PHASE012_PACKAGED_UI_DOCUMENT_HISTORY_LOAD_FAILED",
            Self::DocumentHistoryReadback => {
                "PHASE012_PACKAGED_UI_DOCUMENT_HISTORY_READBACK_FAILED"
            }
            Self::DocumentDiff => "PHASE012_PACKAGED_UI_DOCUMENT_DIFF_FAILED",
            Self::DocumentRestorePreviewAction => {
                "PHASE012_PACKAGED_UI_DOCUMENT_RESTORE_PREVIEW_ACTION_FAILED"
            }
            Self::DocumentRestorePreviewReadback => {
                "PHASE012_PACKAGED_UI_DOCUMENT_RESTORE_PREVIEW_READBACK_FAILED"
            }
            Self::DocumentRestoreReview => "PHASE012_PACKAGED_UI_DOCUMENT_RESTORE_REVIEW_FAILED",
            Self::DocumentRestoreCancel => "PHASE012_PACKAGED_UI_DOCUMENT_RESTORE_CANCEL_FAILED",
            Self::DocumentRestoreConfirm => "PHASE012_PACKAGED_UI_DOCUMENT_RESTORE_CONFIRM_FAILED",
            Self::DocumentRestoreReadback => {
                "PHASE012_PACKAGED_UI_DOCUMENT_RESTORE_READBACK_FAILED"
            }
            Self::DocumentAttachmentTab => "PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_TAB_FAILED",
            Self::DocumentAttachmentOpen => "PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_OPEN_FAILED",
            Self::DocumentAttachmentExternalOpen => {
                "PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_EXTERNAL_OPEN_FAILED"
            }
            Self::DocumentAttachmentUnlinkRequest => {
                "PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_UNLINK_REQUEST_FAILED"
            }
            Self::DocumentAttachmentUnlinkCancel => {
                "PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_UNLINK_CANCEL_FAILED"
            }
            Self::GraphOpen => "PHASE012_PACKAGED_UI_GRAPH_OPEN_FAILED",
            Self::GraphScopeGlobal => "PHASE012_PACKAGED_UI_GRAPH_SCOPE_GLOBAL_FAILED",
            Self::GraphScopeLocal => "PHASE012_PACKAGED_UI_GRAPH_SCOPE_LOCAL_FAILED",
            Self::GraphDepth => "PHASE012_PACKAGED_UI_GRAPH_DEPTH_FAILED",
            Self::GraphDirection => "PHASE012_PACKAGED_UI_GRAPH_DIRECTION_FAILED",
            Self::GraphUnresolved => "PHASE012_PACKAGED_UI_GRAPH_UNRESOLVED_FAILED",
            Self::GraphAssets => "PHASE012_PACKAGED_UI_GRAPH_ASSETS_FAILED",
            Self::GraphZoomIn => "PHASE012_PACKAGED_UI_GRAPH_ZOOM_IN_FAILED",
            Self::GraphZoomOut => "PHASE012_PACKAGED_UI_GRAPH_ZOOM_OUT_FAILED",
            Self::GraphFitView => "PHASE012_PACKAGED_UI_GRAPH_FIT_VIEW_FAILED",
            Self::GraphNode => "PHASE012_PACKAGED_UI_GRAPH_NODE_FAILED",
            Self::GraphDocumentRoute => "PHASE012_PACKAGED_UI_GRAPH_DOCUMENT_ROUTE_FAILED",
            Self::GraphAttachmentOpen => "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_OPEN_FAILED",
            Self::GraphAttachmentLocalEdge => {
                "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_LOCAL_EDGE_FAILED"
            }
            Self::GraphAttachmentLocalFilter => {
                "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_LOCAL_FILTER_FAILED"
            }
            Self::GraphAttachmentLocalNode => {
                "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_LOCAL_NODE_MISSING"
            }
            Self::GraphAttachmentLocalIdentity => {
                "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_LOCAL_IDENTITY_MISMATCH"
            }
            Self::GraphAttachmentLocalLabel => {
                "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_LOCAL_LABEL_FAILED"
            }
            Self::GraphAttachmentGlobalEdge => {
                "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_GLOBAL_EDGE_FAILED"
            }
            Self::GraphAttachmentRoute => "PHASE016_PACKAGED_UI_GRAPH_ATTACHMENT_ROUTE_FAILED",
            Self::Canvas => "PHASE012_PACKAGED_UI_CANVAS_FAILED",
            Self::CanvasOpen => "PHASE012_PACKAGED_UI_CANVAS_OPEN_FAILED",
            Self::CanvasCreate => "PHASE012_PACKAGED_UI_CANVAS_CREATE_FAILED",
            Self::CanvasNote => "PHASE012_PACKAGED_UI_CANVAS_NOTE_FAILED",
            Self::CanvasNoteAction => "PHASE024_PACKAGED_UI_CANVAS_NOTE_ACTION_FAILED",
            Self::CanvasNoteRevision => "PHASE024_PACKAGED_UI_CANVAS_NOTE_REVISION_FAILED",
            Self::CanvasNoteReadback => "PHASE024_PACKAGED_UI_CANVAS_NOTE_READBACK_FAILED",
            Self::CanvasTextEdit => "PHASE017_PACKAGED_UI_CANVAS_TEXT_EDIT_FAILED",
            Self::CanvasPan => "PHASE012_PACKAGED_UI_CANVAS_PAN_FAILED",
            Self::CanvasZoom => "PHASE012_PACKAGED_UI_CANVAS_ZOOM_FAILED",
            Self::CanvasArrange => "PHASE012_PACKAGED_UI_CANVAS_ARRANGE_FAILED",
            Self::CanvasDocument => "PHASE012_PACKAGED_UI_CANVAS_DOCUMENT_FAILED",
            Self::CanvasEdge => "PHASE012_PACKAGED_UI_CANVAS_EDGE_FAILED",
            Self::CanvasDrag => "PHASE012_PACKAGED_UI_CANVAS_DRAG_FAILED",
            Self::CanvasResize => "PHASE012_PACKAGED_UI_CANVAS_RESIZE_FAILED",
            Self::CanvasReopen => "PHASE012_PACKAGED_UI_CANVAS_REOPEN_FAILED",
            Self::CanvasRename => "PHASE012_PACKAGED_UI_CANVAS_RENAME_FAILED",
            Self::CanvasArchive => "PHASE012_PACKAGED_UI_CANVAS_ARCHIVE_FAILED",
            Self::CanvasArchiveReopen => "PHASE012_PACKAGED_UI_CANVAS_ARCHIVE_REOPEN_FAILED",
            Self::CanvasRecovery => "PHASE012_PACKAGED_UI_CANVAS_RECOVERY_FAILED",
            Self::CanvasRecoveryOpen => "PHASE017_PACKAGED_UI_CANVAS_RECOVERY_OPEN_FAILED",
            Self::CanvasRecoveryDetect => "PHASE017_PACKAGED_UI_CANVAS_RECOVERY_DETECT_FAILED",
            Self::CanvasRecoveryApply => "PHASE017_PACKAGED_UI_CANVAS_RECOVERY_APPLY_FAILED",
            Self::Assets => "PHASE012_PACKAGED_UI_ASSETS_FAILED",
            Self::AssetOpen => "PHASE012_PACKAGED_UI_ASSET_OPEN_FAILED",
            Self::AssetImport => "PHASE012_PACKAGED_UI_ASSET_IMPORT_FAILED",
            Self::AssetImportReadback => "PHASE015_PACKAGED_UI_ASSET_IMPORT_READBACK_FAILED",
            Self::AssetImportOperation => "PHASE015_PACKAGED_UI_ASSET_IMPORT_OPERATION_FAILED",
            Self::AssetImportScope => "PHASE015_PACKAGED_UI_ASSET_IMPORT_SCOPE_FAILED",
            Self::AssetImportPresentation => {
                "PHASE015_PACKAGED_UI_ASSET_IMPORT_PRESENTATION_FAILED"
            }
            Self::AssetDetail => "PHASE012_PACKAGED_UI_ASSET_DETAIL_FAILED",
            Self::AssetPreview => "PHASE012_PACKAGED_UI_ASSET_PREVIEW_FAILED",
            Self::AssetPreviewViewport => "PHASE018_PACKAGED_UI_ASSET_PREVIEW_VIEWPORT_FAILED",
            Self::AssetPreviewImageLoad => "PHASE018_PACKAGED_UI_ASSET_PREVIEW_IMAGE_LOAD_FAILED",
            Self::AssetPreviewGeometryInvalid => {
                "PHASE018_PACKAGED_UI_ASSET_PREVIEW_GEOMETRY_INVALID"
            }
            Self::AssetPreviewViewportWidthMismatch => {
                "PHASE018_PACKAGED_UI_ASSET_PREVIEW_VIEWPORT_WIDTH_MISMATCH"
            }
            Self::AssetPreviewViewportHeightMismatch => {
                "PHASE018_PACKAGED_UI_ASSET_PREVIEW_VIEWPORT_HEIGHT_MISMATCH"
            }
            Self::AssetPreviewInspectorContentOverflow => {
                "PHASE018_PACKAGED_UI_ASSET_PREVIEW_INSPECTOR_CONTENT_OVERFLOW"
            }
            Self::AssetPreviewNotVisible => "PHASE018_PACKAGED_UI_ASSET_PREVIEW_NOT_VISIBLE",
            Self::AssetPreviewFrameHorizontalOverflow => {
                "PHASE018_PACKAGED_UI_ASSET_PREVIEW_FRAME_HORIZONTAL_OVERFLOW"
            }
            Self::AssetPreviewFrameVerticalOverflow => {
                "PHASE018_PACKAGED_UI_ASSET_PREVIEW_FRAME_VERTICAL_OVERFLOW"
            }
            Self::AssetPreviewImageOverflow => "PHASE018_PACKAGED_UI_ASSET_PREVIEW_IMAGE_OVERFLOW",
            Self::AssetPreviewActionOverflow => {
                "PHASE018_PACKAGED_UI_ASSET_PREVIEW_ACTION_OVERFLOW"
            }
            Self::AssetPreviewImageNotReady => "PHASE018_PACKAGED_UI_ASSET_PREVIEW_IMAGE_NOT_READY",
            Self::AssetPreviewImageFit => "PHASE018_PACKAGED_UI_ASSET_PREVIEW_IMAGE_FIT_FAILED",
            Self::AssetPreviewHeadingOverlap => {
                "PHASE018_PACKAGED_UI_ASSET_PREVIEW_HEADING_OVERLAP"
            }
            Self::AssetPreviewRefreshActionMiss => {
                "PHASE018_PACKAGED_UI_ASSET_PREVIEW_REFRESH_ACTION_MISS"
            }
            Self::AssetUnlink => "PHASE012_PACKAGED_UI_ASSET_UNLINK_FAILED",
            Self::AssetLibrary => "PHASE012_PACKAGED_UI_ASSET_LIBRARY_FAILED",
            Self::AssetDetachedDetail => "PHASE012_PACKAGED_UI_ASSET_DETACHED_DETAIL_FAILED",
            Self::AssetRelink => "PHASE012_PACKAGED_UI_ASSET_RELINK_FAILED",
            Self::AssetFilters => "PHASE012_PACKAGED_UI_ASSET_FILTERS_FAILED",
            Self::AssetFilterAll => "PHASE012_PACKAGED_UI_ASSET_FILTER_ALL_FAILED",
            Self::AssetFilterImage => "PHASE012_PACKAGED_UI_ASSET_FILTER_IMAGE_FAILED",
            Self::AssetFilterPdf => "PHASE012_PACKAGED_UI_ASSET_FILTER_PDF_FAILED",
            Self::AssetFilterDocument => "PHASE012_PACKAGED_UI_ASSET_FILTER_DOCUMENT_FAILED",
            Self::AssetFilterOther => "PHASE012_PACKAGED_UI_ASSET_FILTER_OTHER_FAILED",
            Self::CanvasAsset => "PHASE012_PACKAGED_UI_CANVAS_ASSET_FAILED",
            Self::CanvasAssetRoute => "PHASE012_PACKAGED_UI_CANVAS_ASSET_ROUTE_FAILED",
            Self::AssetDocumentRoute => "PHASE012_PACKAGED_UI_ASSET_DOCUMENT_ROUTE_FAILED",
            Self::BackupOpen => "PHASE012_PACKAGED_UI_BACKUP_OPEN_FAILED",
            Self::BackupCreate => "PHASE012_PACKAGED_UI_BACKUP_CREATE_FAILED",
            Self::RestorePreview => "PHASE012_PACKAGED_UI_RESTORE_PREVIEW_FAILED",
            Self::RestoreConfirm => "PHASE012_PACKAGED_UI_RESTORE_CONFIRM_FAILED",
            Self::RestoreReopen => "PHASE012_PACKAGED_UI_RESTORE_REOPEN_FAILED",
            Self::RestoreHome => "PHASE016_PACKAGED_UI_RESTORE_HOME_FAILED",
            Self::RestoreDocument => "PHASE016_PACKAGED_UI_RESTORE_DOCUMENT_FAILED",
            Self::RestoreSearch => "PHASE016_PACKAGED_UI_RESTORE_SEARCH_FAILED",
            Self::RestoreGraph => "PHASE016_PACKAGED_UI_RESTORE_GRAPH_FAILED",
            Self::RestoreCanvas => "PHASE016_PACKAGED_UI_RESTORE_CANVAS_FAILED",
            Self::RestoreAssets => "PHASE016_PACKAGED_UI_RESTORE_ASSETS_FAILED",
            Self::VisualEvidence => "PHASE016_PACKAGED_UI_VISUAL_EVIDENCE_FAILED",
            Self::Measurement => "PHASE012_PACKAGED_UI_MEASUREMENT_FAILED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackagedUiSmokeErrorCode {
    SurfaceMissing,
    SampleCountInvalid,
    PerformanceBudgetExceeded,
    UiErrorReported,
    ActionCoverageIncomplete,
    DocumentVersionWorkflowMissing,
    DocumentAttachmentWorkflowMissing,
    QuickCaptureInboxWorkflowMissing,
    AttachmentImportEvidenceMissing,
    AttachmentCurrentReadbackMissing,
    AttachmentDocumentReadbackMissing,
    AttachmentRestartReadbackMissing,
    CanvasTextEditReadbackMissing,
    CanvasTextRestartReadbackMissing,
    QuickCaptureDocumentRestartReadbackMissing,
    InboxEmptyRestartReadbackMissing,
    GraphLinkFixtureEvidenceMissing,
    GraphLocalEdgeEvidenceMissing,
    GraphGlobalEdgeEvidenceMissing,
    GraphSafeLabelsEvidenceMissing,
    KeyboardDocumentWorkflowMissing,
    VisualEvidenceMissing,
}

impl PackagedUiSmokeErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SurfaceMissing => "PHASE012_PACKAGED_UI_SURFACE_MISSING",
            Self::SampleCountInvalid => "PHASE012_PACKAGED_UI_SAMPLE_COUNT_INVALID",
            Self::PerformanceBudgetExceeded => "PHASE012_PACKAGED_UI_PERFORMANCE_BUDGET_EXCEEDED",
            Self::UiErrorReported => "PHASE012_PACKAGED_UI_ERROR_REPORTED",
            Self::ActionCoverageIncomplete => "PHASE012_PACKAGED_UI_ACTION_COVERAGE_INCOMPLETE",
            Self::DocumentVersionWorkflowMissing => {
                "PHASE012_PACKAGED_UI_DOCUMENT_VERSION_WORKFLOW_MISSING"
            }
            Self::DocumentAttachmentWorkflowMissing => {
                "PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_WORKFLOW_MISSING"
            }
            Self::QuickCaptureInboxWorkflowMissing => {
                "PHASE024_PACKAGED_UI_QUICK_CAPTURE_INBOX_WORKFLOW_MISSING"
            }
            Self::AttachmentImportEvidenceMissing => {
                "PHASE015_PACKAGED_UI_ATTACHMENT_IMPORT_EVIDENCE_MISSING"
            }
            Self::AttachmentCurrentReadbackMissing => {
                "PHASE015_PACKAGED_UI_ATTACHMENT_CURRENT_READBACK_MISSING"
            }
            Self::AttachmentDocumentReadbackMissing => {
                "PHASE015_PACKAGED_UI_ATTACHMENT_DOCUMENT_READBACK_MISSING"
            }
            Self::AttachmentRestartReadbackMissing => {
                "PHASE015_PACKAGED_UI_ATTACHMENT_RESTART_READBACK_MISSING"
            }
            Self::CanvasTextEditReadbackMissing => {
                "PHASE017_PACKAGED_UI_CANVAS_TEXT_EDIT_READBACK_MISSING"
            }
            Self::CanvasTextRestartReadbackMissing => {
                "PHASE017_PACKAGED_UI_CANVAS_TEXT_RESTART_READBACK_MISSING"
            }
            Self::QuickCaptureDocumentRestartReadbackMissing => {
                "PHASE024_PACKAGED_UI_QUICK_CAPTURE_DOCUMENT_RESTART_READBACK_MISSING"
            }
            Self::InboxEmptyRestartReadbackMissing => {
                "PHASE024_PACKAGED_UI_INBOX_EMPTY_RESTART_READBACK_MISSING"
            }
            Self::GraphLinkFixtureEvidenceMissing => {
                "PHASE015_PACKAGED_UI_GRAPH_LINK_FIXTURE_EVIDENCE_MISSING"
            }
            Self::GraphLocalEdgeEvidenceMissing => {
                "PHASE015_PACKAGED_UI_GRAPH_LOCAL_EDGE_EVIDENCE_MISSING"
            }
            Self::GraphGlobalEdgeEvidenceMissing => {
                "PHASE015_PACKAGED_UI_GRAPH_GLOBAL_EDGE_EVIDENCE_MISSING"
            }
            Self::GraphSafeLabelsEvidenceMissing => {
                "PHASE015_PACKAGED_UI_GRAPH_SAFE_LABELS_EVIDENCE_MISSING"
            }
            Self::KeyboardDocumentWorkflowMissing => {
                "PHASE012_PACKAGED_UI_KEYBOARD_DOCUMENT_WORKFLOW_MISSING"
            }
            Self::VisualEvidenceMissing => "PHASE016_PACKAGED_UI_VISUAL_EVIDENCE_MISSING",
        }
    }
}

pub fn validate_packaged_ui_smoke_report(
    report: PackagedUiSmokeReport,
) -> Result<(), PackagedUiSmokeErrorCode> {
    validate_packaged_ui_smoke_initial_report(report)?;
    if !report.attachment_restart_readback_verified {
        return Err(PackagedUiSmokeErrorCode::AttachmentRestartReadbackMissing);
    }
    Ok(())
}

pub fn validate_packaged_ui_smoke_initial_report(
    report: PackagedUiSmokeReport,
) -> Result<(), PackagedUiSmokeErrorCode> {
    if !report.home_ready || !report.graph_ready || !report.canvas_ready || !report.assets_ready {
        return Err(PackagedUiSmokeErrorCode::SurfaceMissing);
    }
    if !report.document_version_workflow_verified {
        return Err(PackagedUiSmokeErrorCode::DocumentVersionWorkflowMissing);
    }
    if !report.document_attachment_workflow_verified {
        return Err(PackagedUiSmokeErrorCode::DocumentAttachmentWorkflowMissing);
    }
    if !report.quick_capture_inbox_workflow_verified {
        return Err(PackagedUiSmokeErrorCode::QuickCaptureInboxWorkflowMissing);
    }
    if !report.attachment_import_completed {
        return Err(PackagedUiSmokeErrorCode::AttachmentImportEvidenceMissing);
    }
    if !report.attachment_current_readback_verified {
        return Err(PackagedUiSmokeErrorCode::AttachmentCurrentReadbackMissing);
    }
    if !report.attachment_document_readback_verified {
        return Err(PackagedUiSmokeErrorCode::AttachmentDocumentReadbackMissing);
    }
    if !report.keyboard_document_workflow_verified {
        return Err(PackagedUiSmokeErrorCode::KeyboardDocumentWorkflowMissing);
    }
    if !report.graph_link_fixture_saved {
        return Err(PackagedUiSmokeErrorCode::GraphLinkFixtureEvidenceMissing);
    }
    if !report.graph_local_edge_verified {
        return Err(PackagedUiSmokeErrorCode::GraphLocalEdgeEvidenceMissing);
    }
    if !report.graph_global_edge_verified {
        return Err(PackagedUiSmokeErrorCode::GraphGlobalEdgeEvidenceMissing);
    }
    if !report.graph_safe_labels_verified {
        return Err(PackagedUiSmokeErrorCode::GraphSafeLabelsEvidenceMissing);
    }
    if !report.canvas_text_edit_readback_verified {
        return Err(PackagedUiSmokeErrorCode::CanvasTextEditReadbackMissing);
    }
    if report.sample_count != 200 {
        return Err(PackagedUiSmokeErrorCode::SampleCountInvalid);
    }
    if report.error_count != 0 {
        return Err(PackagedUiSmokeErrorCode::UiErrorReported);
    }
    if report.action_count < 90 || report.durable_readback_count < 33 {
        return Err(PackagedUiSmokeErrorCode::ActionCoverageIncomplete);
    }
    if report.p95_ms > 300 {
        return Err(PackagedUiSmokeErrorCode::PerformanceBudgetExceeded);
    }
    Ok(())
}

pub const fn validate_packaged_ui_smoke_restart_report(
    report: PackagedUiSmokeRestartReport,
) -> Result<(), PackagedUiSmokeErrorCode> {
    if !report.attachment_restart_readback_verified {
        return Err(PackagedUiSmokeErrorCode::AttachmentRestartReadbackMissing);
    }
    if !report.canvas_text_restart_readback_verified {
        return Err(PackagedUiSmokeErrorCode::CanvasTextRestartReadbackMissing);
    }
    if !report.quick_capture_document_restart_readback_verified {
        return Err(PackagedUiSmokeErrorCode::QuickCaptureDocumentRestartReadbackMissing);
    }
    if !report.inbox_empty_restart_readback_verified {
        return Err(PackagedUiSmokeErrorCode::InboxEmptyRestartReadbackMissing);
    }
    if report.error_count != 0 {
        return Err(PackagedUiSmokeErrorCode::UiErrorReported);
    }
    Ok(())
}

/// Explicit repair retains same-root store and complete empty deletion-journal
/// authority across current preflight, admitted reset/publish and exact operation
/// readback. Status only reads the journal; old Ready work is not repair evidence.
pub struct DesktopProjectionRepairOperationRuntime {
    app_data_root: PathBuf,
    repository: Mutex<DurableProjectionRepairRepository>,
    ids: Mutex<DesktopRepairIdSource>,
}

const DESKTOP_CANVAS_GRAPH_STARTUP_RECOVERY_LIMIT: usize = 1_000;

#[derive(Debug, Clone)]
pub struct DesktopCanvasCatalogRuntime {
    root: PathBuf,
    max_limit: usize,
}

impl DesktopCanvasCatalogRuntime {
    pub fn new(root: PathBuf, max_limit: usize) -> Result<Self, &'static str> {
        if max_limit == 0 {
            return Err("CANVAS_CATALOG_INVALID_LIMIT");
        }
        Ok(Self { root, max_limit })
    }

    pub fn query(
        &self,
        request: DesktopCanvasCatalogQueryRequestDto,
    ) -> DesktopCanvasCatalogResponse {
        if request.limit == 0 || request.limit > self.max_limit {
            return DesktopCanvasCatalogResponse::failure("CANVAS_CATALOG_INVALID_LIMIT", false);
        }
        let catalog = DurableCanvasRepository::new(self.root.clone());
        let selection = DurableLastCanvasSelection::new(self.root.clone());
        match ResolveInitialCanvasUsecase::new().execute(
            ResolveInitialCanvasInput::new(
                &request.workspace_id,
                request.limit,
                request.include_archived,
            ),
            &catalog,
            &selection,
        ) {
            Ok(output) => DesktopCanvasCatalogResponse {
                ok: true,
                data: Some(DesktopCanvasCatalogDataDto {
                    entries: output
                        .entries()
                        .iter()
                        .map(|entry| DesktopCanvasCatalogEntryDto {
                            canvas_id: entry.canvas_id().as_str().to_string(),
                            title: entry.title().as_str().to_string(),
                            lifecycle: format!("{:?}", entry.lifecycle()).to_lowercase(),
                            revision: entry.revision().value(),
                        })
                        .collect(),
                    selected_canvas_id: output.selected_canvas_id().map(str::to_string),
                    selection_source: match output.selection_source() {
                        ResolvedCanvasSelectionSource::LastUsed => "last_used",
                        ResolvedCanvasSelectionSource::Fallback => "fallback",
                        ResolvedCanvasSelectionSource::Empty => "empty",
                    }
                    .to_string(),
                }),
                selected_canvas_id: output.selected_canvas_id().map(str::to_string),
                error_code: None,
                retryable: false,
            },
            Err(error) => DesktopCanvasCatalogResponse::failure(error.code(), error.retryable()),
        }
    }

    pub fn select(
        &self,
        request: DesktopCanvasCatalogSelectRequestDto,
    ) -> DesktopCanvasCatalogResponse {
        let catalog = DurableCanvasRepository::new(self.root.clone());
        let mut selection = DurableLastCanvasSelection::new(self.root.clone());
        match SelectCanvasUsecase::new().execute(
            SelectCanvasInput::new(&request.workspace_id, &request.canvas_id, self.max_limit),
            &catalog,
            &mut selection,
        ) {
            Ok(output) => DesktopCanvasCatalogResponse {
                ok: true,
                data: None,
                selected_canvas_id: Some(output.selected_canvas_id().to_string()),
                error_code: None,
                retryable: false,
            },
            Err(error) => DesktopCanvasCatalogResponse::failure(
                error.code(),
                matches!(
                    error,
                    SelectCanvasError::CatalogUnavailable | SelectCanvasError::SelectionUnavailable
                ),
            ),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopCanvasCatalogQueryRequestDto {
    pub workspace_id: String,
    pub limit: usize,
    pub include_archived: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopCanvasCatalogSelectRequestDto {
    pub workspace_id: String,
    pub canvas_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopCanvasCatalogEntryDto {
    pub canvas_id: String,
    pub title: String,
    pub lifecycle: String,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopCanvasCatalogDataDto {
    pub entries: Vec<DesktopCanvasCatalogEntryDto>,
    pub selected_canvas_id: Option<String>,
    pub selection_source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopCanvasCatalogResponse {
    pub ok: bool,
    pub data: Option<DesktopCanvasCatalogDataDto>,
    pub selected_canvas_id: Option<String>,
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopCanvasCatalogResponse {
    fn failure(error_code: &str, retryable: bool) -> Self {
        Self {
            ok: false,
            data: None,
            selected_canvas_id: None,
            error_code: Some(error_code.to_string()),
            retryable,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DesktopCanvasRuntime {
    root: PathBuf,
    policy: CanvasMutationPolicy,
    arrange_policy: CanvasAutoArrangePolicy,
    document_body_policy: DocumentBodyPolicy,
    graph_policy: CanvasGraphProjectionPolicy,
    product_events: Arc<Mutex<Vec<DesktopCanvasProductEvent>>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DesktopCanvasProductEvent {
    Created {
        canvas_id: String,
        revision: u64,
    },
    Archived {
        canvas_id: String,
        revision: u64,
    },
    SaveFailed {
        canvas_id: String,
        error_code: String,
    },
    Recovered {
        canvas_id: String,
        revision: u64,
    },
    RecoveryFailed {
        canvas_id: String,
        error_code: String,
    },
}

impl DesktopCanvasRuntime {
    pub fn new(root: PathBuf) -> Result<Self, &'static str> {
        let geometry = CanvasGeometryPolicy::new(80, 1200, 60, 900, 25, 400)
            .map_err(|_| "CANVAS_INVALID_POLICY")?;
        let policy =
            CanvasMutationPolicy::new(500, 1000, geometry).map_err(|_| "CANVAS_INVALID_POLICY")?;
        let arrange_policy = CanvasAutoArrangePolicy::new(4, 80, 80, 360, 240)
            .map_err(|_| "CANVAS_INVALID_POLICY")?;
        let document_body_policy =
            DocumentBodyPolicy::new(4 * 1024 * 1024).map_err(|_| "CANVAS_INVALID_POLICY")?;
        let graph_policy =
            CanvasGraphProjectionPolicy::new(1000).map_err(|_| "CANVAS_INVALID_POLICY")?;
        let runtime = Self {
            root,
            policy,
            arrange_policy,
            document_body_policy,
            graph_policy,
            product_events: Arc::new(Mutex::new(Vec::new())),
        };
        runtime.recover_graph_relations()?;
        Ok(runtime)
    }

    fn recover_graph_relations(&self) -> Result<(), &'static str> {
        use cabinet_ports::canvas_repository::CanvasRepository;
        let repository = DurableCanvasRepository::new(self.root.clone());
        let candidates = repository
            .discover_canvas_identities(DESKTOP_CANVAS_GRAPH_STARTUP_RECOVERY_LIMIT)
            .map_err(|_| "CANVAS_GRAPH_STARTUP_RECOVERY_FAILED")?;
        let claims = LocalWorkspaceMutationClaim::new(self.root.clone());
        for discovered in candidates {
            let workspace = discovered.workspace_id();
            let lease = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
                workspace,
                WorkspaceAssetMutationScope::Targets(&[]),
                &claims,
                &DurableAssetOriginalDeletionOperationRepository::new(self.root.clone()),
            ) {
                Ok(lease) => lease,
                Err(_) => continue,
            };
            let Ok(Some(current)) = repository.get_canvas(workspace, discovered.canvas_id()) else {
                continue;
            };
            if cabinet_adapters::local_guarded_canvas_repository::authorize_canvas_transition(
                &self.root, workspace, &lease, &claims, Some(&current), &current, false,
            ).is_err() {
                continue;
            }
            self.project_graph_relations(
                workspace.as_str(),
                current.clone(),
            )
            .map_err(|_| "CANVAS_GRAPH_STARTUP_RECOVERY_FAILED")?;
            if repository.get_canvas(workspace, current.canvas().id()).ok().flatten().as_ref() != Some(&current) {
                return Err("CANVAS_GRAPH_STARTUP_RECOVERY_FAILED");
            }
        }
        Ok(())
    }
    pub fn product_events(&self) -> Vec<DesktopCanvasProductEvent> {
        self.product_events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
    /// Mutating commands retain the common same-root workspace lease through durable
    /// publication and Graph handoff. Read-only commands do not acquire this lease.
    pub fn execute(&self, request: DesktopCanvasRequestDto) -> DesktopCanvasResponse {
        let mut logger = DesktopCanvasLogSink {
            events: Arc::clone(&self.product_events),
        };
        let write_canvas_id = request.write_canvas_id().map(str::to_owned);
        let operation_id = request.operation_id().map(str::to_owned);
        let workspace_id = request.workspace_id().to_owned();
        if operation_id
            .as_deref()
            .is_some_and(|value| value.trim().is_empty())
        {
            let error = CanvasRuntimeError::Mutation(CanvasMutationError::InvalidInput);
            if let Some(canvas_id) = write_canvas_id.as_deref() {
                logger.write_failure(canvas_id, error.code());
            }
            return DesktopCanvasResponse::failure(error);
        }
        let claims = LocalWorkspaceMutationClaim::new(self.root.clone());
        let workspace_guard = if write_canvas_id.is_some() {
            if self.root.as_os_str().is_empty() {
                return DesktopCanvasResponse::failure(CanvasRuntimeError::Authority(
                    WorkspaceAssetMutationGuardError::InvalidScope,
                ));
            }
            let workspace = match WorkspaceId::new(&workspace_id) {
                Ok(workspace) => workspace,
                Err(_) => return DesktopCanvasResponse::failure(CanvasRuntimeError::Authority(
                    WorkspaceAssetMutationGuardError::InvalidScope,
                )),
            };
            match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
                &workspace,
                WorkspaceAssetMutationScope::Targets(&[]),
                &claims,
                &DurableAssetOriginalDeletionOperationRepository::new(self.root.clone()),
            ) {
                Ok(guard) => Some(guard),
                Err(error) => return DesktopCanvasResponse::failure(CanvasRuntimeError::Authority(error)),
            }
        } else {
            None
        };
        let mut repository = cabinet_adapters::local_guarded_canvas_repository::LocalGuardedCanvasRepository::new(
            self.root.clone(), workspace_guard.as_ref(), &claims,
        );
        let result = match request {
            DesktopCanvasRequestDto::GetViewport {
                workspace_id,
                canvas_id,
                center_x,
                center_y,
                zoom_percent,
                surface_width,
                surface_height,
                overscan,
                node_limit,
                edge_limit,
            } => {
                return match GetCanvasViewportUsecase::new().execute(
                    GetCanvasViewportInput::new(
                        &workspace_id,
                        &canvas_id,
                        center_x,
                        center_y,
                        zoom_percent,
                        surface_width,
                        surface_height,
                        overscan,
                        node_limit,
                        edge_limit,
                    ),
                    &repository,
                ) {
                    Ok(page) => match self.resolve_target_presentations(&workspace_id, &page.nodes)
                    {
                        Ok(presentations) => {
                            DesktopCanvasResponse::success_viewport(page, &presentations)
                        }
                        Err(error) => DesktopCanvasResponse::failure(
                            CanvasRuntimeError::TargetPresentation(error),
                        ),
                    },
                    Err(error) => DesktopCanvasResponse::failure(CanvasRuntimeError::Query(error)),
                };
            }
            DesktopCanvasRequestDto::PreviewAutoArrange {
                workspace_id,
                canvas_id,
                expected_revision,
            } => PreviewAutoArrangeCanvasUsecase::new()
                .execute(
                    AutoArrangeCanvasInput::new(&workspace_id, &canvas_id, expected_revision),
                    &self.arrange_policy,
                    &repository,
                )
                .map(|value| value.record().clone())
                .map_err(CanvasRuntimeError::Mutation),
            DesktopCanvasRequestDto::Create {
                workspace_id,
                canvas_id,
                title,
            } => CreateCanvasRecordUsecase::new()
                .execute(
                    CreateCanvasRecordInput::new(&workspace_id, &canvas_id, &title),
                    &mut repository,
                    &mut logger,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Lifecycle),
            DesktopCanvasRequestDto::Get {
                workspace_id,
                canvas_id,
            } => GetCanvasRecordUsecase::new()
                .execute(
                    GetCanvasRecordInput::new(&workspace_id, &canvas_id),
                    &repository,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Lifecycle),
            DesktopCanvasRequestDto::Recover {
                workspace_id,
                canvas_id,
                ..
            } => RecoverCanvasUsecase::new(128)
                .expect("fixed Canvas recovery candidate policy")
                .execute(
                    RecoverCanvasInput::new(&workspace_id, &canvas_id),
                    &mut repository,
                    &mut logger,
                )
                .map_err(CanvasRuntimeError::Recovery)
                .and_then(|_| {
                    GetCanvasRecordUsecase::new()
                        .execute(
                            GetCanvasRecordInput::new(&workspace_id, &canvas_id),
                            &repository,
                        )
                        .map(|output| output.record().clone())
                        .map_err(CanvasRuntimeError::Lifecycle)
                }),
            DesktopCanvasRequestDto::Rename {
                workspace_id,
                canvas_id,
                expected_revision,
                title,
                ..
            } => RenameCanvasUsecase::new()
                .execute(
                    RenameCanvasInput::new(&workspace_id, &canvas_id, expected_revision, &title),
                    &mut repository,
                    &mut logger,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Lifecycle),
            DesktopCanvasRequestDto::Archive {
                workspace_id,
                canvas_id,
                expected_revision,
                ..
            } => ArchiveCanvasUsecase::new()
                .execute(
                    ArchiveCanvasInput::new(&workspace_id, &canvas_id, expected_revision),
                    &mut repository,
                    &mut logger,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Lifecycle),
            DesktopCanvasRequestDto::AddDocumentNode {
                workspace_id,
                canvas_id,
                expected_revision,
                node_id,
                document_id,
                x,
                y,
                width,
                height,
                ..
            } => AddValidatedCanvasNodeUsecase::new()
                .execute(
                    AddCanvasNodeMutationInput::new(
                        &workspace_id,
                        &canvas_id,
                        expected_revision,
                        &node_id,
                        CanvasNodeTargetInput::Document(document_id),
                        x,
                        y,
                        width,
                        height,
                    ),
                    &self.policy,
                    &LocalDocumentRepository::with_body_policy(
                        self.root.join("authoring-current"),
                        self.document_body_policy,
                    ),
                    &DurableAssetMetadataCatalog::new(self.root.clone()),
                    &mut repository,
                    &mut logger,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Mutation),
            DesktopCanvasRequestDto::AddAssetNode {
                workspace_id,
                canvas_id,
                expected_revision,
                node_id,
                asset_id,
                x,
                y,
                width,
                height,
                ..
            } => AddValidatedCanvasNodeUsecase::new()
                .execute(
                    AddCanvasNodeMutationInput::new(
                        &workspace_id,
                        &canvas_id,
                        expected_revision,
                        &node_id,
                        CanvasNodeTargetInput::Attachment(asset_id),
                        x,
                        y,
                        width,
                        height,
                    ),
                    &self.policy,
                    &LocalDocumentRepository::with_body_policy(
                        self.root.join("authoring-current"),
                        self.document_body_policy,
                    ),
                    &DurableAssetMetadataCatalog::new(self.root.clone()),
                    &mut repository,
                    &mut logger,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Mutation),
            DesktopCanvasRequestDto::AddTextNode {
                workspace_id,
                canvas_id,
                expected_revision,
                node_id,
                text,
                x,
                y,
                width,
                height,
                ..
            } => AddCanvasNodeMutationUsecase::new()
                .execute(
                    AddCanvasNodeMutationInput::new(
                        &workspace_id,
                        &canvas_id,
                        expected_revision,
                        &node_id,
                        CanvasNodeTargetInput::Text(text),
                        x,
                        y,
                        width,
                        height,
                    ),
                    &self.policy,
                    &mut repository,
                    &mut logger,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Mutation),
            DesktopCanvasRequestDto::ConnectEdge {
                workspace_id,
                canvas_id,
                expected_revision,
                edge_id,
                source_node_id,
                target_node_id,
                ..
            } => ConnectCanvasEdgeUsecase::new()
                .execute(
                    ConnectCanvasEdgeInput::new(
                        &workspace_id,
                        &canvas_id,
                        expected_revision,
                        &edge_id,
                        &source_node_id,
                        &target_node_id,
                    ),
                    &self.policy,
                    &mut repository,
                    &mut logger,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Mutation),
            DesktopCanvasRequestDto::RemoveNode {
                workspace_id,
                canvas_id,
                expected_revision,
                node_id,
                ..
            } => RemoveCanvasNodeUsecase::new()
                .execute(
                    RemoveCanvasNodeInput::new(
                        &workspace_id,
                        &canvas_id,
                        expected_revision,
                        &node_id,
                    ),
                    &mut repository,
                    &mut logger,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Mutation),
            DesktopCanvasRequestDto::RemoveEdge {
                workspace_id,
                canvas_id,
                expected_revision,
                edge_id,
                ..
            } => RemoveCanvasEdgeUsecase::new()
                .execute(
                    RemoveCanvasEdgeInput::new(
                        &workspace_id,
                        &canvas_id,
                        expected_revision,
                        &edge_id,
                    ),
                    &mut repository,
                    &mut logger,
                )
                .map(|value| value.record().clone())
                .map_err(CanvasRuntimeError::Mutation),
            DesktopCanvasRequestDto::UpdateNodeGeometry {
                workspace_id,
                canvas_id,
                expected_revision,
                node_id,
                x,
                y,
                width,
                height,
                ..
            } => UpdateCanvasNodeGeometryUsecase::new()
                .execute(
                    UpdateCanvasNodeGeometryInput::new(
                        &workspace_id,
                        &canvas_id,
                        expected_revision,
                        &node_id,
                        x,
                        y,
                        width,
                        height,
                    ),
                    &self.policy,
                    &mut repository,
                    &mut logger,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Mutation),
            DesktopCanvasRequestDto::UpdateTextCard {
                workspace_id,
                canvas_id,
                expected_revision,
                node_id,
                text,
                ..
            } => UpdateCanvasTextCardUsecase::new()
                .execute(
                    UpdateCanvasTextCardInput::new(
                        &workspace_id,
                        &canvas_id,
                        expected_revision,
                        &node_id,
                        &text,
                    ),
                    &mut repository,
                    &mut logger,
                )
                .map(|value| value.record().clone())
                .map_err(CanvasRuntimeError::Mutation),
            DesktopCanvasRequestDto::UpdateViewport {
                workspace_id,
                canvas_id,
                expected_revision,
                center_x,
                center_y,
                zoom_percent,
                ..
            } => UpdateCanvasViewportUsecase::new()
                .execute(
                    UpdateCanvasViewportInput::new(
                        &workspace_id,
                        &canvas_id,
                        expected_revision,
                        center_x,
                        center_y,
                        zoom_percent,
                    ),
                    &self.policy,
                    &mut repository,
                    &mut logger,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Mutation),
            DesktopCanvasRequestDto::AutoArrange {
                workspace_id,
                canvas_id,
                expected_revision,
                ..
            } => AutoArrangeCanvasUsecase::new()
                .execute(
                    AutoArrangeCanvasInput::new(&workspace_id, &canvas_id, expected_revision),
                    &self.arrange_policy,
                    &mut repository,
                    &mut logger,
                )
                .map(|v| v.record().clone())
                .map_err(CanvasRuntimeError::Mutation),
        };
        if let Some(error) = repository.admission_failure() {
            return DesktopCanvasResponse::failure(CanvasRuntimeError::CanvasAdmission(error));
        }
        match result {
            Ok(record) => {
                if write_canvas_id.is_some()
                    && let Err(error) = self.project_graph_relations(&workspace_id, record.clone())
                {
                    let error = CanvasRuntimeError::GraphProjection(error);
                    if let Some(canvas_id) = write_canvas_id.as_deref() {
                        logger.write_failure(canvas_id, error.code());
                    }
                    return DesktopCanvasResponse::failure(error);
                }
                match self.resolve_target_presentations(&workspace_id, record.canvas().nodes()) {
                    Ok(presentations) => {
                        DesktopCanvasResponse::success(record, operation_id, &presentations)
                    }
                    Err(error) => DesktopCanvasResponse::failure(
                        CanvasRuntimeError::TargetPresentation(error),
                    ),
                }
            }
            Err(error) => {
                if let Some(canvas_id) = write_canvas_id.as_deref() {
                    logger.write_failure(canvas_id, error.code());
                }
                DesktopCanvasResponse::failure(error)
            }
        }
    }

    fn project_graph_relations(
        &self,
        workspace_id: &str,
        record: cabinet_ports::canvas_repository::CanvasRecord,
    ) -> Result<(), CanvasGraphRelationProjectionError> {
        ProjectCanvasGraphRelationsUsecase::new(self.graph_policy)
            .execute(
                ProjectCanvasGraphRelationsInput::new(workspace_id, record),
                &mut DurableCanvasGraphRelationProjectionStore::new(self.root.clone()),
            )
            .map(|_| ())
    }

    fn resolve_target_presentations(
        &self,
        workspace_id: &str,
        nodes: &[cabinet_domain::canvas::CanvasNode],
    ) -> Result<Vec<CanvasTargetPresentation>, ResolveCanvasTargetPresentationsError> {
        ResolveCanvasTargetPresentationsUsecase::new()
            .execute(
                ResolveCanvasTargetPresentationsInput::new(workspace_id, nodes),
                &LocalDocumentRepository::with_body_policy(
                    self.root.join("authoring-current"),
                    self.document_body_policy,
                ),
                &DurableAssetMetadataCatalog::new(self.root.clone()),
            )
            .map(|output| output.presentations().to_vec())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum DesktopCanvasRequestDto {
    Create {
        workspace_id: String,
        canvas_id: String,
        title: String,
    },
    Get {
        workspace_id: String,
        canvas_id: String,
    },
    Recover {
        workspace_id: String,
        canvas_id: String,
        operation_id: String,
    },
    GetViewport {
        workspace_id: String,
        canvas_id: String,
        center_x: Option<i32>,
        center_y: Option<i32>,
        zoom_percent: Option<u16>,
        surface_width: u32,
        surface_height: u32,
        overscan: u32,
        node_limit: usize,
        edge_limit: usize,
    },
    PreviewAutoArrange {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
    },
    Rename {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        title: String,
        operation_id: String,
    },
    Archive {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        operation_id: String,
    },
    AddDocumentNode {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        node_id: String,
        document_id: String,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        operation_id: String,
    },
    AddAssetNode {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        node_id: String,
        asset_id: String,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        operation_id: String,
    },
    AddTextNode {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        node_id: String,
        text: String,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        operation_id: String,
    },
    ConnectEdge {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        edge_id: String,
        source_node_id: String,
        target_node_id: String,
        operation_id: String,
    },
    RemoveNode {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        node_id: String,
        operation_id: String,
    },
    RemoveEdge {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        edge_id: String,
        operation_id: String,
    },
    UpdateNodeGeometry {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        node_id: String,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        operation_id: String,
    },
    UpdateTextCard {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        node_id: String,
        text: String,
        operation_id: String,
    },
    UpdateViewport {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        center_x: i32,
        center_y: i32,
        zoom_percent: u16,
        operation_id: String,
    },
    AutoArrange {
        workspace_id: String,
        canvas_id: String,
        expected_revision: u64,
        operation_id: String,
    },
}
impl DesktopCanvasRequestDto {
    fn workspace_id(&self) -> &str {
        match self {
            Self::Create { workspace_id, .. }
            | Self::Get { workspace_id, .. }
            | Self::Recover { workspace_id, .. }
            | Self::GetViewport { workspace_id, .. }
            | Self::PreviewAutoArrange { workspace_id, .. }
            | Self::Rename { workspace_id, .. }
            | Self::Archive { workspace_id, .. }
            | Self::AddDocumentNode { workspace_id, .. }
            | Self::AddAssetNode { workspace_id, .. }
            | Self::AddTextNode { workspace_id, .. }
            | Self::ConnectEdge { workspace_id, .. }
            | Self::RemoveNode { workspace_id, .. }
            | Self::RemoveEdge { workspace_id, .. }
            | Self::UpdateNodeGeometry { workspace_id, .. }
            | Self::UpdateTextCard { workspace_id, .. }
            | Self::UpdateViewport { workspace_id, .. }
            | Self::AutoArrange { workspace_id, .. } => workspace_id,
        }
    }
    fn operation_id(&self) -> Option<&str> {
        match self {
            Self::Rename { operation_id, .. }
            | Self::Recover { operation_id, .. }
            | Self::Archive { operation_id, .. }
            | Self::AddDocumentNode { operation_id, .. }
            | Self::AddAssetNode { operation_id, .. }
            | Self::AddTextNode { operation_id, .. }
            | Self::ConnectEdge { operation_id, .. }
            | Self::RemoveNode { operation_id, .. }
            | Self::RemoveEdge { operation_id, .. }
            | Self::UpdateNodeGeometry { operation_id, .. }
            | Self::UpdateTextCard { operation_id, .. }
            | Self::UpdateViewport { operation_id, .. }
            | Self::AutoArrange { operation_id, .. } => Some(operation_id),
            Self::Create { .. }
            | Self::Get { .. }
            | Self::GetViewport { .. }
            | Self::PreviewAutoArrange { .. } => None,
        }
    }

    fn write_canvas_id(&self) -> Option<&str> {
        match self {
            Self::Create { canvas_id, .. }
            | Self::Recover { canvas_id, .. }
            | Self::Rename { canvas_id, .. }
            | Self::Archive { canvas_id, .. }
            | Self::AddDocumentNode { canvas_id, .. }
            | Self::AddAssetNode { canvas_id, .. }
            | Self::AddTextNode { canvas_id, .. }
            | Self::ConnectEdge { canvas_id, .. }
            | Self::RemoveNode { canvas_id, .. }
            | Self::RemoveEdge { canvas_id, .. }
            | Self::UpdateNodeGeometry { canvas_id, .. }
            | Self::UpdateTextCard { canvas_id, .. }
            | Self::UpdateViewport { canvas_id, .. }
            | Self::AutoArrange { canvas_id, .. } => Some(canvas_id),
            Self::Get { .. } | Self::GetViewport { .. } | Self::PreviewAutoArrange { .. } => None,
        }
    }
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopCanvasResponse {
    pub ok: bool,
    pub data: Option<DesktopCanvasDataDto>,
    pub error_code: Option<String>,
    pub retryable: bool,
    pub recovery_required: bool,
    pub operation_id: Option<String>,
}
impl DesktopCanvasResponse {
    fn success(
        record: cabinet_ports::canvas_repository::CanvasRecord,
        operation_id: Option<String>,
        presentations: &[CanvasTargetPresentation],
    ) -> Self {
        Self {
            ok: true,
            data: Some(DesktopCanvasDataDto::from_record(record, presentations)),
            error_code: None,
            retryable: false,
            recovery_required: false,
            operation_id,
        }
    }
    fn success_viewport(
        page: cabinet_ports::canvas_viewport_query::CanvasViewportPage,
        presentations: &[CanvasTargetPresentation],
    ) -> Self {
        Self {
            ok: true,
            data: Some(DesktopCanvasDataDto::from_viewport(page, presentations)),
            error_code: None,
            retryable: false,
            recovery_required: false,
            operation_id: None,
        }
    }
    fn failure(error: CanvasRuntimeError) -> Self {
        let code = error.code();
        Self {
            ok: false,
            data: None,
            error_code: Some(code.into()),
            retryable: matches!(error, CanvasRuntimeError::Authority(error) if asset_mutation_guard_retryable(error))
                || matches!(error, CanvasRuntimeError::CanvasAdmission(cabinet_adapters::local_guarded_canvas_repository::CanvasMutationAdmissionError::Guard(error)) if asset_mutation_guard_retryable(error))
                || matches!(error, CanvasRuntimeError::CanvasAdmission(cabinet_adapters::local_guarded_canvas_repository::CanvasMutationAdmissionError::ReadbackRequired)) || matches!(
                error,
                CanvasRuntimeError::Lifecycle(CanvasLifecycleUsecaseError::StorageUnavailable)
                    | CanvasRuntimeError::Mutation(CanvasMutationError::StorageUnavailable)
                    | CanvasRuntimeError::Recovery(CanvasRecoveryError::StorageUnavailable)
                    | CanvasRuntimeError::Query(GetCanvasViewportError::StorageUnavailable)
                    | CanvasRuntimeError::TargetPresentation(
                        ResolveCanvasTargetPresentationsError::StorageUnavailable
                    )
                    | CanvasRuntimeError::GraphProjection(
                        CanvasGraphRelationProjectionError::StorageUnavailable
                    )
            ),
            recovery_required: matches!(error, CanvasRuntimeError::Recovery(_))
                || matches!(error, CanvasRuntimeError::GraphProjection(_))
                || matches!(
                    code,
                    "CANVAS_RECOVERY_REQUIRED" | "CANVAS_TARGET_RECOVERY_REQUIRED"
                ),
            operation_id: None,
        }
    }
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopCanvasDataDto {
    pub canvas_id: String,
    pub title: String,
    pub revision: u64,
    pub lifecycle: String,
    pub viewport: DesktopCanvasViewportDto,
    pub nodes: Vec<DesktopCanvasNodeDto>,
    pub edges: Vec<DesktopCanvasEdgeDto>,
    pub total_node_count: usize,
    pub total_edge_count: usize,
    pub matching_node_count: usize,
    pub matching_edge_count: usize,
    pub truncated: bool,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopCanvasViewportDto {
    pub center_x: i32,
    pub center_y: i32,
    pub zoom_percent: u16,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopCanvasNodeDto {
    pub node_id: String,
    pub target_kind: String,
    pub target_id: String,
    pub display_label: String,
    pub target_status: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopCanvasEdgeDto {
    pub edge_id: String,
    pub source_node_id: String,
    pub target_node_id: String,
}
impl DesktopCanvasDataDto {
    fn from_record(
        record: cabinet_ports::canvas_repository::CanvasRecord,
        presentations: &[CanvasTargetPresentation],
    ) -> Self {
        let v = record.viewport();
        let total_node_count = record.canvas().nodes().len();
        let total_edge_count = record.canvas().edges().len();
        Self {
            canvas_id: record.canvas().id().as_str().into(),
            title: record.title().as_str().into(),
            revision: record.revision().value(),
            lifecycle: format!("{:?}", record.canvas().state()).to_lowercase(),
            viewport: DesktopCanvasViewportDto {
                center_x: v.center_x(),
                center_y: v.center_y(),
                zoom_percent: v.zoom_percent(),
            },
            nodes: record
                .canvas()
                .nodes()
                .iter()
                .map(|n| {
                    let (kind, target) = match n.target() {
                        CanvasNodeTarget::Document(v) => ("document", v.as_str()),
                        CanvasNodeTarget::Attachment(v) => ("attachment", v.as_str()),
                        CanvasNodeTarget::ExternalLink(v) => ("external", v.as_str()),
                        CanvasNodeTarget::TextCard(v) => ("text", v.as_str()),
                    };
                    let g = n.geometry();
                    let presentation = presentation_for(presentations, n.id().as_str());
                    DesktopCanvasNodeDto {
                        node_id: n.id().as_str().into(),
                        target_kind: kind.into(),
                        target_id: target.into(),
                        display_label: presentation.display_label().into(),
                        target_status: presentation.status().as_str().into(),
                        x: g.position().x(),
                        y: g.position().y(),
                        width: g.size().width(),
                        height: g.size().height(),
                    }
                })
                .collect(),
            edges: record
                .canvas()
                .edges()
                .iter()
                .map(|e| DesktopCanvasEdgeDto {
                    edge_id: e.id().as_str().into(),
                    source_node_id: e.source_node_id().as_str().into(),
                    target_node_id: e.target_node_id().as_str().into(),
                })
                .collect(),
            total_node_count,
            total_edge_count,
            matching_node_count: total_node_count,
            matching_edge_count: total_edge_count,
            truncated: false,
        }
    }
    fn from_viewport(
        page: cabinet_ports::canvas_viewport_query::CanvasViewportPage,
        presentations: &[CanvasTargetPresentation],
    ) -> Self {
        let cabinet_ports::canvas_viewport_query::CanvasViewportPage {
            canvas_id,
            title,
            revision,
            lifecycle,
            viewport,
            nodes,
            edges,
            total_node_count,
            total_edge_count,
            matching_node_count,
            matching_edge_count,
            truncated,
        } = page;
        Self {
            canvas_id: canvas_id.as_str().into(),
            title: title.as_str().into(),
            revision: revision.value(),
            lifecycle: format!("{lifecycle:?}").to_lowercase(),
            viewport: DesktopCanvasViewportDto {
                center_x: viewport.center_x(),
                center_y: viewport.center_y(),
                zoom_percent: viewport.zoom_percent(),
            },
            nodes: nodes
                .iter()
                .map(|node| DesktopCanvasNodeDto::from_node(node, presentations))
                .collect(),
            edges: edges
                .iter()
                .map(|edge| DesktopCanvasEdgeDto {
                    edge_id: edge.id().as_str().into(),
                    source_node_id: edge.source_node_id().as_str().into(),
                    target_node_id: edge.target_node_id().as_str().into(),
                })
                .collect(),
            total_node_count,
            total_edge_count,
            matching_node_count,
            matching_edge_count,
            truncated,
        }
    }
}
impl DesktopCanvasNodeDto {
    fn from_node(
        node: &cabinet_domain::canvas::CanvasNode,
        presentations: &[CanvasTargetPresentation],
    ) -> Self {
        let (target_kind, target_id) = match node.target() {
            CanvasNodeTarget::Document(value) => ("document", value.as_str()),
            CanvasNodeTarget::Attachment(value) => ("attachment", value.as_str()),
            CanvasNodeTarget::ExternalLink(value) => ("external", value.as_str()),
            CanvasNodeTarget::TextCard(value) => ("text", value.as_str()),
        };
        let geometry = node.geometry();
        let presentation = presentation_for(presentations, node.id().as_str());
        Self {
            node_id: node.id().as_str().into(),
            target_kind: target_kind.into(),
            target_id: target_id.into(),
            display_label: presentation.display_label().into(),
            target_status: presentation.status().as_str().into(),
            x: geometry.position().x(),
            y: geometry.position().y(),
            width: geometry.size().width(),
            height: geometry.size().height(),
        }
    }
}

fn presentation_for<'a>(
    presentations: &'a [CanvasTargetPresentation],
    node_id: &str,
) -> &'a CanvasTargetPresentation {
    presentations
        .iter()
        .find(|presentation| presentation.node_id() == node_id)
        .expect("presentation usecase must return one value per node")
}
struct DesktopCanvasLogSink {
    events: Arc<Mutex<Vec<DesktopCanvasProductEvent>>>,
}
impl DesktopCanvasLogSink {
    fn push(&self, event: DesktopCanvasProductEvent) {
        self.events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(event);
    }

    fn write_failure(&self, canvas_id: &str, error_code: &str) {
        self.push(DesktopCanvasProductEvent::SaveFailed {
            canvas_id: canvas_id.into(),
            error_code: error_code.into(),
        });
    }
}
impl CanvasLifecycleProductLogger for DesktopCanvasLogSink {
    fn write_product(&mut self, event: CanvasLifecycleProductEvent) {
        match event {
            CanvasLifecycleProductEvent::Created {
                canvas_id,
                revision,
            } => {
                self.push(DesktopCanvasProductEvent::Created {
                    canvas_id,
                    revision,
                });
            }
            CanvasLifecycleProductEvent::Archived {
                canvas_id,
                revision,
            } => {
                self.push(DesktopCanvasProductEvent::Archived {
                    canvas_id,
                    revision,
                });
            }
            CanvasLifecycleProductEvent::Renamed { .. } => {}
        }
    }
}
impl CanvasMutationProductLogger for DesktopCanvasLogSink {
    fn write_product(&mut self, _: CanvasMutationProductEvent) {}
}
impl CanvasRecoveryLogger for DesktopCanvasLogSink {
    fn write_product(&mut self, event: CanvasRecoveryEvent) {
        if let Some(revision) = event.revision() {
            self.push(DesktopCanvasProductEvent::Recovered {
                canvas_id: event.canvas_id().into(),
                revision,
            });
        } else if let Some(error_code) = event.error_code() {
            self.push(DesktopCanvasProductEvent::RecoveryFailed {
                canvas_id: event.canvas_id().into(),
                error_code: error_code.into(),
            });
        }
    }
}
#[derive(Debug, Clone, Copy)]
enum CanvasRuntimeError {
    CanvasAdmission(cabinet_adapters::local_guarded_canvas_repository::CanvasMutationAdmissionError),
    Authority(WorkspaceAssetMutationGuardError),
    Lifecycle(CanvasLifecycleUsecaseError),
    Mutation(CanvasMutationError),
    Recovery(CanvasRecoveryError),
    Query(GetCanvasViewportError),
    TargetPresentation(ResolveCanvasTargetPresentationsError),
    GraphProjection(CanvasGraphRelationProjectionError),
}
impl CanvasRuntimeError {
    fn code(self) -> &'static str {
        match self {
            Self::CanvasAdmission(error) => error.code(),
            Self::Authority(error) => error.code(),
            Self::Lifecycle(v) => v.code(),
            Self::Mutation(v) => v.code(),
            Self::Recovery(v) => v.code(),
            Self::Query(v) => v.code(),
            Self::TargetPresentation(v) => v.code(),
            Self::GraphProjection(error) => match error {
                CanvasGraphRelationProjectionError::InvalidInput => {
                    "CANVAS_GRAPH_PROJECTION_INVALID"
                }
                CanvasGraphRelationProjectionError::RelationLimitExceeded => {
                    "CANVAS_GRAPH_PROJECTION_LIMIT_EXCEEDED"
                }
                CanvasGraphRelationProjectionError::StorageUnavailable => {
                    "CANVAS_GRAPH_PROJECTION_RECOVERY_REQUIRED"
                }
                CanvasGraphRelationProjectionError::CorruptedProjection => {
                    "CANVAS_GRAPH_PROJECTION_CORRUPTED"
                }
            },
        }
    }
}

impl DesktopProjectionRepairOperationRuntime {
    pub fn new(app_data_root: PathBuf) -> Self {
        let prefix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        Self {
            app_data_root: app_data_root.clone(),
            repository: Mutex::new(DurableProjectionRepairRepository::new(app_data_root)),
            ids: Mutex::new(DesktopRepairIdSource { prefix, next: 0 }),
        }
    }

    pub fn start(
        &self,
        workspace_id: &str,
        document_id: &str,
    ) -> DesktopProjectionRepairOperationResponse {
        let (Ok(mut repository), Ok(mut ids)) = (self.repository.lock(), self.ids.lock()) else {
            return DesktopProjectionRepairOperationResponse::failure(
                "projection_repair.runtime_unavailable",
                true,
            );
        };
        match StartProjectionRepairUsecase::new().execute(
            StartProjectionRepairInput::new(workspace_id, document_id),
            &mut *ids,
            &mut *repository,
        ) {
            Ok(output) => DesktopProjectionRepairOperationResponse::operation(output.operation()),
            Err(error) => operation_failure(error),
        }
    }

    pub fn status(
        &self,
        workspace_id: &str,
        operation_id: &str,
    ) -> DesktopProjectionRepairOperationResponse {
        let Ok(repository) = self.repository.lock() else {
            return DesktopProjectionRepairOperationResponse::failure(
                "projection_repair.runtime_unavailable",
                true,
            );
        };
        match GetProjectionRepairStatusUsecase::new().execute(
            GetProjectionRepairStatusInput::new(workspace_id, operation_id),
            &*repository,
        ) {
            Ok(output) => DesktopProjectionRepairOperationResponse {
                ok: true,
                operation_id: Some(operation_id.into()),
                state: Some(repair_state_name(output.state()).into()),
                attempt: output.attempt(),
                completed_units: output.completed_units(),
                total_units: output.total_units(),
                error_code: None,
                retryable: false,
            },
            Err(error) => operation_failure(error),
        }
    }

    pub fn cancel(
        &self,
        workspace_id: &str,
        operation_id: &str,
    ) -> DesktopProjectionRepairOperationResponse {
        let Ok(mut repository) = self.repository.lock() else {
            return DesktopProjectionRepairOperationResponse::failure(
                "projection_repair.runtime_unavailable",
                true,
            );
        };
        match CancelProjectionRepairUsecase::new().execute(
            CancelProjectionRepairInput::new(workspace_id, operation_id),
            &mut *repository,
        ) {
            Ok(output) => DesktopProjectionRepairOperationResponse::operation(output.operation()),
            Err(error) => operation_failure(error),
        }
    }

    pub fn retry(
        &self,
        workspace_id: &str,
        operation_id: &str,
    ) -> DesktopProjectionRepairOperationResponse {
        let Ok(mut repository) = self.repository.lock() else {
            return DesktopProjectionRepairOperationResponse::failure(
                "projection_repair.runtime_unavailable",
                true,
            );
        };
        match RetryProjectionRepairUsecase::new().execute(
            RetryProjectionRepairInput::new(workspace_id, operation_id),
            &mut *repository,
        ) {
            Ok(output) => DesktopProjectionRepairOperationResponse::operation(output.operation()),
            Err(error) => operation_failure(error),
        }
    }

    pub fn run(
        &self,
        workspace_id: &str,
        operation_id: &str,
        projection: &DesktopProjectionRuntime,
    ) -> DesktopProjectionRepairOperationResponse {
        if self.app_data_root != projection.app_data_root {
            return DesktopProjectionRepairOperationResponse::failure("projection_repair.invalid_authority", false);
        }
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let store = match claims.acquire_store_exclusive() {
            Ok(store) => store,
            Err(_) => return DesktopProjectionRepairOperationResponse::failure("projection_repair.store_unavailable", true),
        };
        let reservations = match DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone())
            .acquire_no_active_store_snapshot(&store, 10_000) {
            Ok(snapshot) => snapshot,
            Err(_) => return DesktopProjectionRepairOperationResponse::failure("projection_repair.reservation_unavailable", true),
        };
        let borrowed = match claims.borrow_store_authority(&store) {
            Ok(borrowed) => borrowed,
            Err(_) => return DesktopProjectionRepairOperationResponse::failure("projection_repair.invalid_authority", false),
        };
        let target = match (WorkspaceId::new(workspace_id), ProjectionRepairOperationId::new(operation_id)) {
            (Ok(workspace), Ok(id)) => match self.repository.lock() {
                Ok(repository) => match repository.get(&id) {
                    Ok(Some(operation)) if operation.workspace_id() == &workspace => operation.document_id().clone(),
                    Ok(_) => return DesktopProjectionRepairOperationResponse::failure("projection_repair.not_found", false),
                    Err(error) => return DesktopProjectionRepairOperationResponse::failure(error.code(), true),
                },
                Err(_) => return DesktopProjectionRepairOperationResponse::failure("projection_repair.runtime_unavailable", true),
            },
            _ => return DesktopProjectionRepairOperationResponse::failure("projection_repair.invalid_input", false),
        };
        if !projection.verify_repair_current(workspace_id, &target, &borrowed, &reservations) {
            return DesktopProjectionRepairOperationResponse::failure("projection_repair.current_unavailable", true);
        }
        let running =
            match self.transition(workspace_id, operation_id, ProjectionRepairEvent::Start) {
                Ok(value) => value,
                Err(response) => return response,
            };
        // An explicit repair must publish again; old Ready work can outlive a lost index.
        let mut reindex = projection.request_reindex_with_admission(workspace_id, running.document_id().as_str(), &borrowed, &reservations, Some(&reservations));
        for _ in 1..3 {
            if reindex.ok || !reindex.retryable {
                break;
            }
            thread::sleep(Duration::from_millis(10));
            reindex = projection.request_reindex_with_admission(workspace_id, running.document_id().as_str(), &borrowed, &reservations, Some(&reservations));
        }
        if !reindex.ok {
            let freshness = projection.get_freshness(workspace_id, running.document_id().as_str());
            #[cfg(debug_assertions)]
            eprintln!(
                "DEV projection.repair.reindex_failed error_code={} retryable={} freshness_state={}",
                reindex.error_code.as_deref().unwrap_or("unknown"),
                reindex.retryable,
                freshness.state.as_deref().unwrap_or("unavailable")
            );
            return self.finish_failure(workspace_id, operation_id, reindex.retryable);
        }
        if let Err(response) = self.transition(
            workspace_id,
            operation_id,
            ProjectionRepairEvent::PublishStarted,
        ) {
            return response;
        }
        // Three kinds may require three batches even with no unrelated backlog.
        // Bound this invocation; a larger backlog is retryable, never fatal/success.
        for _ in 0..3 {
            let result = projection.run_once_with_admission(&borrowed, &reservations, Some(&reservations));
            let target_freshness = projection.get_freshness(workspace_id, running.document_id().as_str());
            if !result.ok || !target_freshness.ok {
                return self.finish_failure(workspace_id, operation_id, result.retryable || target_freshness.retryable);
            }
            if target_freshness.state.as_deref() == Some("ready") {
                if !projection.verify_repair_current(workspace_id, &target, &borrowed, &reservations) {
                    return self.finish_failure(workspace_id, operation_id, true);
                }
                return self.transition(workspace_id, operation_id, ProjectionRepairEvent::Succeeded)
                    .map(|operation| DesktopProjectionRepairOperationResponse::operation(&operation))
                    .unwrap_or_else(|response| response);
            }
            if target_freshness.state.as_deref() == Some("failed") {
                return self.finish_failure(workspace_id, operation_id, false);
            }
            if result.ready_count == 0 {
                break;
            }
        }
        self.finish_failure(workspace_id, operation_id, true)
    }

    fn finish_failure(
        &self,
        workspace_id: &str,
        operation_id: &str,
        retryable: bool,
    ) -> DesktopProjectionRepairOperationResponse {
        let event = if retryable {
            ProjectionRepairEvent::FailedRetryable
        } else {
            ProjectionRepairEvent::FailedFatal
        };
        self.transition(workspace_id, operation_id, event)
            .map(|operation| DesktopProjectionRepairOperationResponse::operation(&operation))
            .unwrap_or_else(|response| response)
    }

    fn transition(
        &self,
        workspace_id: &str,
        operation_id: &str,
        event: ProjectionRepairEvent,
    ) -> Result<
        cabinet_domain::projection_repair::ProjectionRepairOperation,
        DesktopProjectionRepairOperationResponse,
    > {
        let workspace = WorkspaceId::new(workspace_id).map_err(|_| {
            DesktopProjectionRepairOperationResponse::failure(
                "projection_repair.invalid_input",
                false,
            )
        })?;
        let id = ProjectionRepairOperationId::new(operation_id).map_err(|_| {
            DesktopProjectionRepairOperationResponse::failure(
                "projection_repair.invalid_input",
                false,
            )
        })?;
        let mut repository = self.repository.lock().map_err(|_| {
            DesktopProjectionRepairOperationResponse::failure(
                "projection_repair.runtime_unavailable",
                true,
            )
        })?;
        let current = repository
            .get(&id)
            .map_err(|error| DesktopProjectionRepairOperationResponse::failure(error.code(), true))?
            .ok_or_else(|| {
                DesktopProjectionRepairOperationResponse::failure(
                    "projection_repair.not_found",
                    false,
                )
            })?;
        if current.workspace_id() != &workspace {
            return Err(DesktopProjectionRepairOperationResponse::failure(
                "projection_repair.not_found",
                false,
            ));
        }
        let expected = current.state();
        let next = current
            .transition(event)
            .map_err(|error| {
                DesktopProjectionRepairOperationResponse::failure(error.code(), false)
            })?
            .into_operation();
        repository.replace(next.clone(), expected).map_err(|error| DesktopProjectionRepairOperationResponse::failure(error.code(), matches!(error, cabinet_ports::projection_repair::ProjectionRepairRepositoryError::Conflict | cabinet_ports::projection_repair::ProjectionRepairRepositoryError::StorageUnavailable)))?;
        if repository.get(&id).map_err(|error| DesktopProjectionRepairOperationResponse::failure(error.code(), true))?.as_ref() != Some(&next) {
            return Err(DesktopProjectionRepairOperationResponse::failure("projection_repair.readback_conflict", true));
        }
        Ok(next)
    }
}

struct DesktopRepairIdSource {
    prefix: u128,
    next: u64,
}
impl ProjectionRepairOperationIdGenerator for DesktopRepairIdSource {
    fn next_id(&mut self) -> Result<String, ()> {
        self.next = self.next.checked_add(1).ok_or(())?;
        Ok(format!("repair-{}-{}", self.prefix, self.next))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopProjectionRepairOperationResponse {
    pub ok: bool,
    pub operation_id: Option<String>,
    pub state: Option<String>,
    pub attempt: u32,
    pub completed_units: u8,
    pub total_units: u8,
    pub error_code: Option<String>,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopProjectionRepairStartRequestDto {
    pub workspace_id: String,
    pub document_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopProjectionRepairOperationRequestDto {
    pub workspace_id: String,
    pub operation_id: String,
}
impl DesktopProjectionRepairOperationResponse {
    fn operation(operation: &cabinet_domain::projection_repair::ProjectionRepairOperation) -> Self {
        let progress = operation.progress();
        Self {
            ok: true,
            operation_id: Some(operation.operation_id().as_str().into()),
            state: Some(repair_state_name(operation.state()).into()),
            attempt: operation.attempt(),
            completed_units: progress.completed_units(),
            total_units: progress.total_units(),
            error_code: None,
            retryable: false,
        }
    }
    fn failure(code: &str, retryable: bool) -> Self {
        Self {
            ok: false,
            operation_id: None,
            state: None,
            attempt: 0,
            completed_units: 0,
            total_units: 0,
            error_code: Some(code.into()),
            retryable,
        }
    }
}
fn operation_failure(
    error: ProjectionRepairUsecaseError,
) -> DesktopProjectionRepairOperationResponse {
    DesktopProjectionRepairOperationResponse::failure(error.code(), error.retryable())
}
const fn repair_state_name(
    state: cabinet_domain::projection_repair::ProjectionRepairState,
) -> &'static str {
    use cabinet_domain::projection_repair::ProjectionRepairState::*;
    match state {
        Queued => "queued",
        Running => "running",
        Publishing => "publishing",
        CancelPending => "cancel_pending",
        Succeeded => "succeeded",
        FailedRetryable => "failed_retryable",
        FailedFatal => "failed_fatal",
        Cancelled => "cancelled",
    }
}

pub struct DesktopProjectionRuntime {
    app_data_root: PathBuf,
    body_policy: DocumentBodyPolicy,
    policy: ProjectionWorkerPolicy,
    asset_policy: AssetSearchProjectionWorkerPolicy,
    state: Mutex<DesktopProjectionState>,
}

struct DesktopProjectionState {
    work: DurableProjectionWorkRepository,
    versions: LocalVersionStore,
    documents: LocalDocumentRepository,
    pointer: LocalCurrentDocumentVersionPointer,
    current_documents: LocalCurrentDocumentProjectionCatalog,
    catalog: DurableDocumentLinkCatalog,
    associations: DurableAssetAssociationCatalog,
    asset_work: DurableAssetSearchProjectionWorkRepository,
    asset_metadata: DurableAssetMetadataCatalog,
    search: SelectedSearchProjectionWriter,
    links: DurableLocalLinkIndex,
    graphs: DurableLocalGraphProjectionStore,
    parser: LocalMarkdownParser,
}

impl DesktopProjectionRuntime {
    /// Under restore's whole-store exclusion, retire queue work for versions no
    /// longer current and remove search rows for documents absent from the
    /// restored current catalog. These effects are idempotent on retry.
    fn prepare_restored_workspace(&self, workspace_id: &str, claims: &impl LocalWorkspaceMutationOrigin,
        reservations: &impl AssetOriginalDeletionOperationRepository) -> Result<(), &'static str> {
        use cabinet_domain::projection_work::{ProjectionWorkEvent, ProjectionWorkState};
        use cabinet_ports::search_index::SearchIndex;
        use cabinet_ports::asset_search_index::{AssetSearchProjectionWriter, AssetSearchProjectionRecordReader};
        use cabinet_domain::asset::AssetLifecycleState;
        let workspace = WorkspaceId::new(workspace_id).map_err(|_| "RESTORE_INVALID_INPUT")?;
        let _guard = AcquireWorkspaceAssetMutationGuardUsecase::new()
            .execute(&workspace, WorkspaceAssetMutationScope::WorkspaceSnapshot, claims, reservations)
            .map_err(|_| "RESTORE_PROJECTION_ADMISSION_FAILED")?;
        let mut state = self.state.lock().map_err(|_| "RESTORE_PROJECTION_RUNTIME_INVALID")?;
        let identities = state.current_documents.list_current_projection_identities(&workspace, 100_000)
            .map_err(|_| "RESTORE_PROJECTION_RECONCILE_FAILED")?;
        let current = identities.into_iter().map(|i| (i.document_id().as_str().to_string(), i.version_id().as_str().to_string()))
            .collect::<std::collections::HashMap<_, _>>();
        let works = state.work.list_resumable(300_001).map_err(|_| "RESTORE_PROJECTION_REPOSITORY_UNAVAILABLE")?;
        if works.len() > 300_000 { return Err("RESTORE_PROJECTION_PROCESSING_INCOMPLETE"); }
        let indexed = state.search.list_projected_documents(&workspace, 100_000)
            .map_err(|_| "RESTORE_SEARCH_READBACK_FAILED")?;
        let assets = state.asset_metadata.list_records_complete(&workspace, 100_000)
            .map_err(|_| "RESTORE_ASSET_SEARCH_READBACK_FAILED")?;
        let indexed_assets = state.search.list_projected_assets(&workspace, 100_000)
            .map_err(|_| "RESTORE_ASSET_SEARCH_READBACK_FAILED")?;
        let current_assets = assets.iter().map(|record| record.metadata().id().as_str().to_string())
            .collect::<std::collections::HashSet<_>>();
        for document in indexed {
            if !current.contains_key(document.as_str()) {
                state.search.delete_document(&workspace, &document).map_err(|_| "RESTORE_SEARCH_CLEANUP_FAILED")?;
            }
        }
        for asset in indexed_assets {
            if !current_assets.contains(asset.as_str()) {
                state.search.delete_asset_projection(&workspace, &asset).map_err(|_| "RESTORE_ASSET_SEARCH_CLEANUP_FAILED")?;
            }
        }
        for record in assets {
            let asset = record.metadata().id().clone();
            let expected = if matches!(record.lifecycle(), AssetLifecycleState::Archived | AssetLifecycleState::Missing) {
                None
            } else { Some(record.metadata().clone()) };
            let actual = state.search.read_asset_projection(&workspace, &asset)
                .map_err(|_| "RESTORE_ASSET_SEARCH_READBACK_FAILED")?;
            if actual != expected {
                state.search.upsert_asset_projection(&workspace, record).map_err(|_| "RESTORE_ASSET_SEARCH_REBUILD_FAILED")?;
                if state.search.read_asset_projection(&workspace, &asset)
                    .map_err(|_| "RESTORE_ASSET_SEARCH_READBACK_FAILED")? != expected {
                    return Err("RESTORE_ASSET_SEARCH_READBACK_FAILED");
                }
            }
        }
        for work in works {
            let id = work.identity();
            if id.workspace_id() != &workspace { continue; }
            let is_current = current.get(id.document_id().as_str()).is_some_and(|v| v == id.version_id().as_str());
            if is_current && id.change_kind() != ProjectionChangeKind::Deleted { continue; }
            let indexing = match work.state() {
                ProjectionWorkState::Indexing => work,
                ProjectionWorkState::Pending | ProjectionWorkState::RetryScheduled => {
                    let next = work.transition(ProjectionWorkEvent::Start).map_err(|_| "RESTORE_PROJECTION_QUEUE_INVALID")?;
                    state.work.replace(next.clone(), work.state()).map_err(|_| "RESTORE_PROJECTION_REPOSITORY_UNAVAILABLE")?;
                    next
                }
                _ => return Err("RESTORE_PROJECTION_QUEUE_INVALID"),
            };
            let failed = indexing.transition(ProjectionWorkEvent::Failed).map_err(|_| "RESTORE_PROJECTION_QUEUE_INVALID")?;
            state.work.replace(failed, ProjectionWorkState::Indexing).map_err(|_| "RESTORE_PROJECTION_REPOSITORY_UNAVAILABLE")?;
        }
        Ok(())
    }
    pub fn open_or_recover(
        app_data_root: PathBuf,
        max_body_bytes: usize,
        batch_limit: usize,
        max_attempts: u32,
    ) -> Result<Self, &'static str> {
        match Self::new(
            app_data_root.clone(),
            max_body_bytes,
            batch_limit,
            max_attempts,
        ) {
            Ok(runtime) => {
                let generations =
                    DurableSearchProjectionGenerationRepository::new(app_data_root.clone());
                match generations
                    .get()
                    .map_err(|_| "PROJECTION_SEARCH_RECOVERY_REQUIRED")?
                {
                    None | Some(SearchProjectionGeneration::Active(_)) => Ok(runtime),
                    Some(
                        SearchProjectionGeneration::Degraded { .. }
                        | SearchProjectionGeneration::RecoveryRequired { .. },
                    ) => {
                        recover_opened_projection(&runtime, app_data_root, batch_limit)?;
                        Ok(runtime)
                    }
                    Some(_) => Err("PROJECTION_SEARCH_RECOVERY_REQUIRED"),
                }
            }
            Err("PROJECTION_SEARCH_INDEX_UNAVAILABLE") => {
                replace_corrupt_selected_search_projection(&app_data_root)?;
                let runtime = Self::new(
                    app_data_root.clone(),
                    max_body_bytes,
                    batch_limit,
                    max_attempts,
                )?;
                recover_opened_projection(&runtime, app_data_root, batch_limit)?;
                Ok(runtime)
            }
            Err(error) => Err(error),
        }
    }

    pub fn new(
        app_data_root: PathBuf,
        max_body_bytes: usize,
        batch_limit: usize,
        max_attempts: u32,
    ) -> Result<Self, &'static str> {
        let body_policy = DocumentBodyPolicy::new(max_body_bytes)
            .map_err(|_| "PROJECTION_INVALID_BODY_POLICY")?;
        let policy = ProjectionWorkerPolicy::new(batch_limit, max_attempts)
            .map_err(|_| "PROJECTION_INVALID_WORKER_POLICY")?;
        let asset_policy = AssetSearchProjectionWorkerPolicy::new(batch_limit, max_attempts)
            .map_err(|_| "PROJECTION_INVALID_WORKER_POLICY")?;
        let uses_authoritative_revision_store = app_data_root
            .join(LOCAL_DOCUMENT_VERSION_ROOT)
            .try_exists()
            .map_err(|_| "PROJECTION_REVISION_STORE_UNAVAILABLE")?;
        let version_root = if uses_authoritative_revision_store {
            LOCAL_DOCUMENT_VERSION_ROOT
        } else {
            "authoring-versions"
        };
        let pointer_root = if uses_authoritative_revision_store {
            LOCAL_DOCUMENT_POINTER_ROOT
        } else {
            "authoring-current-version"
        };
        let versions =
            LocalVersionStore::with_body_policy(app_data_root.join(version_root), body_policy);
        migrate_constructor_revision_metadata(&app_data_root, body_policy, version_root,
            "PROJECTION_REVISION_MIGRATION_FAILED")?;
        Ok(Self {
            app_data_root: app_data_root.clone(),
            body_policy,
            policy,
            asset_policy,
            state: Mutex::new(DesktopProjectionState {
                work: DurableProjectionWorkRepository::new(app_data_root.clone()),
                versions,
                documents: LocalDocumentRepository::with_body_policy(
                    app_data_root.join("authoring-current"),
                    body_policy,
                ),
                pointer: LocalCurrentDocumentVersionPointer::new(app_data_root.join(pointer_root)),
                current_documents: LocalCurrentDocumentProjectionCatalog::with_pointer_root(
                    app_data_root.clone(),
                    pointer_root,
                ),
                catalog: DurableDocumentLinkCatalog::new(app_data_root.clone()),
                associations: DurableAssetAssociationCatalog::new(app_data_root.clone()),
                asset_work: DurableAssetSearchProjectionWorkRepository::new(app_data_root.clone()),
                asset_metadata: DurableAssetMetadataCatalog::new(app_data_root.clone()),
                search: open_selected_search_projection(&app_data_root)
                    .map_err(|_| "PROJECTION_SEARCH_INDEX_UNAVAILABLE")?,
                links: DurableLocalLinkIndex::new(app_data_root.clone()),
                graphs: DurableLocalGraphProjectionStore::new(app_data_root),
                parser: LocalMarkdownParser::new(),
            }),
        })
    }

    // Read-only preflight under the caller's retained whole-store/journal authority.
    // A stale pointer/Ready work cannot certify a removed current document.
    fn verify_repair_current(&self, workspace_id: &str, document: &DocumentId,
        claims: &impl LocalWorkspaceMutationOrigin, reservations: &NoActiveAssetDeletionSnapshot) -> bool {
        (|| {
            let workspace = WorkspaceId::new(workspace_id).ok()?;
            let root = AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
                &workspace, WorkspaceAssetMutationScope::Targets(&[]), claims, reservations).ok()?;
            let locks = LocalDocumentMutationLock::new(self.app_data_root.clone());
            let doc = locks.try_acquire(&workspace, document).ok()??;
            let authority = LocalLegacyDocumentMutationAuthority::new(self.app_data_root.clone(), self.body_policy);
            let state = self.state.lock().ok()?;
            let version = state.pointer.load_current_version(&workspace, document).ok()??;
            let admitted = authority.authorize_maintenance(&workspace, document, Some(&version), &doc, &root, claims, reservations).ok()?;
            admitted.verify_current(&version, None, None).ok()?;
            Some(())
        })().is_some()
    }

    pub fn run_once(&self) -> DesktopProjectionRunResponse {
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone());
        self.run_once_with_admission(&claims, &reservations, None)
    }

    fn run_once_with_admission(&self, claims: &impl LocalWorkspaceMutationOrigin,
        reservations: &impl AssetOriginalDeletionOperationRepository,
        snapshot: Option<&NoActiveAssetDeletionSnapshot>) -> DesktopProjectionRunResponse {
        let Ok(mut state) = self.state.lock() else {
            return DesktopProjectionRunResponse::failure("PROJECTION_RUNTIME_UNAVAILABLE", true);
        };
        let DesktopProjectionState {
            work,
            versions,
            documents,
            pointer,
            current_documents: _,
            catalog,
            associations,
            asset_work,
            asset_metadata,
            search,
            links,
            graphs,
            parser,
        } = &mut *state;
        let document_locks = LocalDocumentMutationLock::new(self.app_data_root.clone());
        let authority = LocalLegacyDocumentMutationAuthority::new(self.app_data_root.clone(), self.body_policy);
        let mut search_writer = SearchProjectionWriter::new(pointer, documents, search);
        let mut relation_writer = ResolvedLinkGraphProjectionWriter::new(
            pointer,
            catalog,
            associations,
            AssetGraphProjectionPolicy::new(500).expect("validated desktop asset graph policy"),
            links,
            graphs,
        );
        let mut router = ProjectionKindWriterRouter::new(&mut search_writer, &mut relation_writer);
        let mut processor =
            VersionedMarkdownProjectionProcessor::new(versions, parser, &mut router);
        let mut deferred = 0;
        let document_output =
            match RunProjectionWorkerUsecase::new(self.policy).execute_guarded(work, &mut processor, |identity| {
                let root = AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
                    identity.workspace_id(), WorkspaceAssetMutationScope::Targets(&[]),
                    claims, reservations).ok()?;
                let doc = document_locks.try_acquire(identity.workspace_id(), identity.document_id()).ok()??;
                match snapshot {
                    Some(snapshot) => authority.authorize_maintenance(identity.workspace_id(), identity.document_id(), None, &doc, &root, claims, snapshot),
                    None => authority.authorize(identity.workspace_id(), identity.document_id(), None, &doc, &root, claims),
                }.ok()?;
                if identity.change_kind() != ProjectionChangeKind::Deleted {
                    // Graph adds Markdown-only asset nodes as well as canonical/physical
                    // associations. Authorize that entire new presentation scope before
                    // any worker transition, using the same exact snapshot and parser.
                    let snapshot = versions.get_version_snapshot(identity.workspace_id(),
                        identity.document_id(), identity.version_id()).ok()??;
                    let parsed = parser.parse(snapshot.body()).ok()?;
                    let assets = parsed.asset_references().iter()
                        .map(|reference| reference.asset_id().clone()).collect::<Vec<_>>();
                    root.authorize_scope(WorkspaceAssetMutationScope::Targets(&assets),
                        reservations).ok()?;
                }
                Some((root, doc))
            }) {
                Ok(output) => {
                    deferred += output.deferred_count();
                    DesktopProjectionRunResponse::success(
                    output.ready_count(),
                    output.retry_scheduled_count(),
                    output.failed_count(),
                )},
                Err(error) => DesktopProjectionRunResponse::failure(
                    projection_worker_error_code(error),
                    matches!(error, ProjectionWorkerError::RepositoryFailure),
                ),
            };
        if !document_output.ok {
            return document_output;
        }
        match RunAssetSearchProjectionWorkerUsecase::new(self.asset_policy).execute_guarded(
            asset_work, asset_metadata, search, |identity| {
                let root = AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
                    identity.workspace_id(),
                    WorkspaceAssetMutationScope::Targets(std::slice::from_ref(identity.asset_id())),
                    claims, reservations).ok()?;
                // Missing is authoritative absence; corrupt/unreadable metadata is not.
                // Validate it before the worker consumes any queue transition/attempt.
                asset_metadata.get(identity.workspace_id(), identity.asset_id()).ok()?;
                Some(root)
            }) {
            Ok(output) => {
                let mut response = DesktopProjectionRunResponse::success(
                document_output.ready_count + output.ready_count(),
                document_output.retry_scheduled_count + output.retry_scheduled_count(),
                document_output.failed_count + output.failed_count(),
            );
                if deferred + output.deferred_count() > 0 {
                    response.ok = false;
                    response.error_code = Some("PROJECTION_WORK_DEFERRED".to_string());
                    response.retryable = true;
                }
                response
            },
            Err(_) => {
                DesktopProjectionRunResponse::failure("ASSET_SEARCH_PROJECTION_UNAVAILABLE", true)
            }
        }
    }

    pub fn get_freshness(
        &self,
        workspace_id: &str,
        document_id: &str,
    ) -> DesktopProjectionFreshnessResponse {
        let Ok(state) = self.state.lock() else {
            return DesktopProjectionFreshnessResponse::failure(
                "projection_freshness.runtime_unavailable",
                true,
            );
        };
        match GetCurrentProjectionFreshnessUsecase::new().execute(
            GetCurrentProjectionFreshnessInput::new(workspace_id, document_id),
            &state.pointer,
            &state.work,
        ) {
            Ok(output) => DesktopProjectionFreshnessResponse {
                ok: true,
                state: Some(freshness_name(output.aggregate_state()).to_string()),
                current_version_id: Some(output.current_version_id().as_str().to_string()),
                projections: output
                    .projections()
                    .iter()
                    .map(|item| DesktopProjectionKindFreshnessDto {
                        kind: item.kind().as_str().to_string(),
                        state: freshness_name(item.state()).to_string(),
                    })
                    .collect(),
                error_code: None,
                retryable: false,
            },
            Err(error) => {
                DesktopProjectionFreshnessResponse::failure(error.code(), error.retryable())
            }
        }
    }

    /// Retains same-root Root→nonblocking Doc admission through current scope checks
    /// and queue effects. All current-version queue kinds/change identities are checked
    /// before any reset, so late corruption preserves earlier records. Related
    /// reservations and unreadable scope reject before reset;
    /// Markdown-only references are included, while unrelated asset reservations are allowed.
    pub fn request_reindex(
        &self,
        workspace_id: &str,
        document_id: &str,
    ) -> DesktopProjectionReindexResponse {
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone());
        self.request_reindex_with_admission(workspace_id, document_id, &claims, &reservations, None)
    }

    fn request_reindex_with_admission(&self, workspace_id: &str, document_id: &str,
        claims: &impl LocalWorkspaceMutationOrigin, reservations: &impl AssetOriginalDeletionOperationRepository,
        snapshot: Option<&NoActiveAssetDeletionSnapshot>) -> DesktopProjectionReindexResponse {
        let (Ok(workspace), Ok(document)) = (WorkspaceId::new(workspace_id), DocumentId::new(document_id)) else {
            return DesktopProjectionReindexResponse::failure("projection_reindex.invalid_input", false);
        };
        let root = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace, WorkspaceAssetMutationScope::Targets(&[]), claims, reservations) {
            Ok(root) => root,
            Err(error) => return DesktopProjectionReindexResponse::failure(error.code(), asset_mutation_guard_retryable(error)),
        };
        let locks = LocalDocumentMutationLock::new(self.app_data_root.clone());
        let doc = match locks.try_acquire(&workspace, &document) {
            Ok(Some(doc)) => doc,
            _ => return DesktopProjectionReindexResponse::failure("projection_reindex.document_busy", true),
        };
        let Ok(mut state) = self.state.lock() else {
            return DesktopProjectionReindexResponse::failure(
                "projection_reindex.runtime_unavailable",
                true,
            );
        };
        let DesktopProjectionState { pointer, work, versions, documents, parser, .. } = &mut *state;
        let version = match pointer.load_current_version(&workspace, &document) {
            Ok(Some(version)) => version,
            Ok(None) => return DesktopProjectionReindexResponse::failure("projection_reindex.current_version_not_found", false),
            Err(_) => return DesktopProjectionReindexResponse::failure("projection_reindex.pointer_unavailable", true),
        };
        let authority = LocalLegacyDocumentMutationAuthority::new(self.app_data_root.clone(), self.body_policy);
        let admitted = match snapshot {
            Some(snapshot) => authority.authorize_maintenance(&workspace, &document, Some(&version), &doc, &root, claims, snapshot),
            None => authority.authorize(&workspace, &document, Some(&version), &doc, &root, claims),
        };
        if admitted.is_err() {
            return DesktopProjectionReindexResponse::failure("projection_reindex.scope_unavailable", true);
        }
        let scope = (|| {
            let current = documents.get_current_by_id(&workspace, &document).ok()??;
            let snapshot = versions.get_version_snapshot(&workspace, &document, &version).ok()??;
            if current.body() != snapshot.body() { return None; }
            let parsed = parser.parse(snapshot.body()).ok()?;
            let targets = parsed.asset_references().iter().map(|asset| asset.asset_id().clone()).collect::<Vec<_>>();
            root.authorize_scope(WorkspaceAssetMutationScope::Targets(&targets), reservations).ok()?;
            Some(())
        })();
        if scope.is_none() {
            return DesktopProjectionReindexResponse::failure("projection_reindex.scope_unavailable", true);
        }
        // Reindex mutates one kind at a time. Validate every current-version record
        // first, under the retained lease, so late corruption cannot leave earlier
        // Search/Links records reset even though the command reports failure.
        for kind in [ProjectionKind::Search, ProjectionKind::Links, ProjectionKind::Graph] {
            for change in [ProjectionChangeKind::Created, ProjectionChangeKind::Updated,
                ProjectionChangeKind::Restored, ProjectionChangeKind::Renamed,
                ProjectionChangeKind::Deleted, ProjectionChangeKind::AssetAttached,
                ProjectionChangeKind::AssetDetached] {
                let identity = ProjectionWorkIdentity::for_change(
                    workspace.clone(), document.clone(), version.clone(), kind, change);
                if let Err(error) = work.get(&identity) {
                    let (code, retryable) = match error {
                        cabinet_ports::projection_work::ProjectionWorkRepositoryError::StorageUnavailable =>
                            ("projection_reindex.repository_unavailable", true),
                        cabinet_ports::projection_work::ProjectionWorkRepositoryError::Conflict =>
                            ("projection_reindex.repository_conflict", true),
                        _ => ("projection_reindex.corrupted_state", false),
                    };
                    return DesktopProjectionReindexResponse::failure(code, retryable);
                }
            }
        }
        match ReindexCurrentProjectionUsecase::new().execute(
            ReindexCurrentProjectionInput::new(workspace_id, document_id),
            pointer,
            work,
        ) {
            Ok(output) => DesktopProjectionReindexResponse {
                ok: true,
                enqueued_count: output.enqueued_count(),
                reset_count: output.reset_count(),
                already_active_count: output.already_active_count(),
                error_code: None,
                retryable: false,
            },
            Err(error) => {
                DesktopProjectionReindexResponse::failure(error.code(), error.retryable())
            }
        }
    }

    /// Workspace-wide queue mutation: any active original-deletion reservation blocks
    /// admission before current catalog reads or queue effects. All bounded current
    /// documents retain nonblocking Doc leases; current body/version and complete
    /// physical/canonical/Markdown scope are checked before any queue mutation.
    /// A late busy or unreadable document rejects the entire batch, not a partial
    /// success. Lock resource exhaustion fails admission; this is not index rebuild.
    pub fn reconcile_current(
        &self,
        workspace_id: &str,
        document_limit: usize,
    ) -> DesktopProjectionReconcileResponse {
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone());
        self.reconcile_current_with_admission(workspace_id, document_limit, &claims, &reservations, None)
    }

    fn reconcile_current_with_admission(&self, workspace_id: &str, document_limit: usize,
        claims: &impl LocalWorkspaceMutationOrigin, reservations: &impl AssetOriginalDeletionOperationRepository,
        snapshot: Option<&NoActiveAssetDeletionSnapshot>) -> DesktopProjectionReconcileResponse {
        let Ok(workspace) = WorkspaceId::new(workspace_id) else {
            return DesktopProjectionReconcileResponse::failure("projection_reconcile.invalid_input", false);
        };
        if document_limit == 0 {
            return DesktopProjectionReconcileResponse::failure("projection_reconcile.invalid_input", false);
        }
        let root = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace, WorkspaceAssetMutationScope::WorkspaceSnapshot, claims, reservations) {
            Ok(root) => root,
            Err(error) => return DesktopProjectionReconcileResponse::failure(error.code(), asset_mutation_guard_retryable(error)),
        };
        let Ok(mut state) = self.state.lock() else {
            return DesktopProjectionReconcileResponse::failure(
                "projection_reconcile.runtime_unavailable",
                true,
            );
        };
        let DesktopProjectionState {
            current_documents,
            pointer,
            work,
            versions,
            documents,
            parser,
            ..
        } = &mut *state;
        let identities = match current_documents.list_current_projection_identities(&workspace, document_limit) {
            Ok(identities) => identities,
            Err(error) => {
                use cabinet_ports::current_document_projection_catalog::CurrentDocumentProjectionCatalogError as Error;
                let (code, retryable) = match error {
                    Error::InvalidLimit => ("projection_reconcile.invalid_input", false),
                    Error::LimitExceeded => ("projection_reconcile.catalog_limit_exceeded", false),
                    Error::StorageUnavailable => ("projection_reconcile.catalog_unavailable", true),
                    Error::CorruptedRecord => ("projection_reconcile.corrupted_state", false),
                };
                return DesktopProjectionReconcileResponse::failure(code, retryable);
            }
        };
        let locks = LocalDocumentMutationLock::new(self.app_data_root.clone());
        let authority = LocalLegacyDocumentMutationAuthority::new(self.app_data_root.clone(), self.body_policy);
        // Retain every admitted document lease through batch effects. A busy or
        // unreadable late document must reject before any earlier queue mutation.
        // Resource exhaustion is an admission error, never a partial snapshot.
        let mut document_leases = Vec::new();
        for identity in &identities {
            let document = identity.document_id();
            let doc = match locks.try_acquire(&workspace, document) {
                Ok(Some(doc)) => doc,
                Ok(None) => return DesktopProjectionReconcileResponse::failure("projection_reconcile.document_busy", true),
                Err(_) => return DesktopProjectionReconcileResponse::failure("projection_reconcile.document_unavailable", true),
            };
            let admitted = match snapshot {
                Some(snapshot) => authority.authorize_maintenance(&workspace, document, Some(identity.version_id()), &doc, &root, claims, snapshot),
                None => authority.authorize(&workspace, document, Some(identity.version_id()), &doc, &root, claims),
            };
            if admitted.is_err() {
                return DesktopProjectionReconcileResponse::failure("projection_reconcile.scope_unavailable", true);
            }
            drop(admitted);
            let scope = (|| {
                let current = documents.get_current_by_id(&workspace, document).ok()??;
                let snapshot = versions.get_version_snapshot(&workspace, document, identity.version_id()).ok()??;
                if current.body() != snapshot.body() { return None; }
                let parsed = parser.parse(snapshot.body()).ok()?;
                let targets = parsed.asset_references().iter().map(|asset| asset.asset_id().clone()).collect::<Vec<_>>();
                root.authorize_scope(WorkspaceAssetMutationScope::Targets(&targets), reservations).ok()?;
                Some(())
            })();
            if scope.is_none() {
                return DesktopProjectionReconcileResponse::failure("projection_reconcile.scope_unavailable", true);
            }
            document_leases.push(doc);
        }
        match ReconcileCurrentProjectionsUsecase::new().execute(
            ReconcileCurrentProjectionsInput::new(workspace_id, document_limit),
            current_documents,
            pointer,
            work,
        ) {
            Ok(output) => DesktopProjectionReconcileResponse {
                ok: true,
                document_count: output.document_count(),
                ready_document_count: output.ready_document_count(),
                enqueued_count: output.enqueued_count(),
                reset_count: output.reset_count(),
                already_active_count: output.already_active_count(),
                error_code: None,
                retryable: false,
            },
            Err(error) => {
                DesktopProjectionReconcileResponse::failure(error.code(), error.retryable())
            }
        }
    }
}

fn recover_opened_projection(
    runtime: &DesktopProjectionRuntime,
    app_data_root: PathBuf,
    batch_limit: usize,
) -> Result<(), &'static str> {
    let mut generations = DurableSearchProjectionGenerationRepository::new(app_data_root.clone());
    let catalog = LocalSearchRecoveryWorkspaceCatalog::new(app_data_root.clone());
    let mut runner =
        DesktopSearchProjectionRecoveryRunner::new(runtime, app_data_root, batch_limit)
            .map_err(|_| "PROJECTION_SEARCH_RECOVERY_REQUIRED")?;
    // Runner-owned same-root store and validated empty-journal leases remain live
    // from before discovery/generation effects through final activation readback.
    BootstrapSearchProjectionRecoveryUsecase::new()
        .execute(
            BootstrapSearchProjectionRecoveryInput::new(batch_limit),
            &catalog,
            &mut generations,
            &mut runner,
        )
        .map(|_| ())
        .map_err(|_| "PROJECTION_SEARCH_RECOVERY_REQUIRED")
}

fn replace_corrupt_selected_search_projection(root: &Path) -> Result<(), &'static str> {
    with_selected_search_store_authority(root, || {
        // A database and committed/recovery sidecars are one durable unit. Do not
        // rename only the database or discard unresolved recovery evidence.
        for suffix in ["-journal", "-wal", "-shm"] {
            if !matches!(fs::symlink_metadata(root.join(format!("{SELECTED_SEARCH_PROJECTION_FILE}{suffix}"))),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound) {
                return Err("PROJECTION_SEARCH_RECOVERY_REQUIRED");
            }
        }
        let path = root.join(SELECTED_SEARCH_PROJECTION_FILE);
        let metadata = fs::symlink_metadata(&path).map_err(|_| "PROJECTION_SEARCH_RECOVERY_REQUIRED")?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err("PROJECTION_SEARCH_RECOVERY_REQUIRED");
        }
        let backup = root.join(format!(
            "{SELECTED_SEARCH_PROJECTION_FILE}.corrupt-{}",
            SystemTime::now().duration_since(UNIX_EPOCH)
                .map_err(|_| "PROJECTION_SEARCH_RECOVERY_REQUIRED")?.as_nanos()
        ));
        if !matches!(fs::symlink_metadata(&backup), Err(error) if error.kind() == std::io::ErrorKind::NotFound) {
            return Err("PROJECTION_SEARCH_RECOVERY_REQUIRED");
        }
        fs::rename(&path, &backup).map_err(|_| "PROJECTION_SEARCH_RECOVERY_REQUIRED")?;
        let moved = fs::symlink_metadata(&backup).map_err(|_| "PROJECTION_SEARCH_RECOVERY_REQUIRED")?;
        if !moved.is_file() || moved.file_type().is_symlink() || moved.len() != metadata.len()
            || !matches!(fs::symlink_metadata(&path), Err(error) if error.kind() == std::io::ErrorKind::NotFound) {
            return Err("PROJECTION_SEARCH_RECOVERY_REQUIRED");
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if (moved.dev(), moved.ino()) != (metadata.dev(), metadata.ino()) {
                return Err("PROJECTION_SEARCH_RECOVERY_REQUIRED");
            }
        }
        Ok(())
    }).map_err(|_| "PROJECTION_SEARCH_RECOVERY_REQUIRED")
}

/// Recovery retains whole-store and validated empty-journal authority until drop.
/// Workers borrow those exact proofs; asset work is attempt-scoped and activation
/// requires canonical snapshot equality plus exact indexed fields/absence readback.
pub struct DesktopSearchProjectionRecoveryRunner<'a> {
    reservations: NoActiveAssetDeletionSnapshot,
    store: LocalStoreMutationGuard,
    claims: LocalWorkspaceMutationClaim,
    runtime: &'a DesktopProjectionRuntime,
    current_documents: LocalCurrentDocumentProjectionCatalog,
    document_limit: usize,
    reconciled: Vec<(WorkspaceId, Vec<DocumentId>)>,
    rebuild_attempt: String,
    assets: Vec<(WorkspaceId, Vec<cabinet_domain::asset::AssetCatalogRecord>,
        Vec<cabinet_domain::asset_search_projection_work::AssetSearchProjectionWork>)>,
}

impl<'a> DesktopSearchProjectionRecoveryRunner<'a> {
    /// Same runtime/root only. Busy, active, corrupt or incomplete journal admission
    /// fails before rebuild/generation effects, never by reacquiring a shared gate.
    pub fn new(
        runtime: &'a DesktopProjectionRuntime,
        app_data_root: PathBuf,
        document_limit: usize,
    ) -> Result<Self, SearchProjectionRecoveryRunnerError> {
        if document_limit == 0 || app_data_root != runtime.app_data_root {
            return Err(SearchProjectionRecoveryRunnerError::CorruptedState);
        }
        validate_selected_search_namespace(&app_data_root)
            .map_err(|_| SearchProjectionRecoveryRunnerError::CorruptedState)?;
        let claims = LocalWorkspaceMutationClaim::new(app_data_root.clone());
        let store = claims.acquire_store_exclusive()
            .map_err(|_| SearchProjectionRecoveryRunnerError::Unavailable)?;
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(app_data_root.clone())
            .acquire_no_active_store_snapshot(&store, 10_000)
            .map_err(|_| SearchProjectionRecoveryRunnerError::Unavailable)?;
        Ok(Self {
            reservations,
            store,
            claims,
            runtime,
            current_documents: LocalCurrentDocumentProjectionCatalog::with_pointer_root(
                app_data_root.clone(),
                recovery_pointer_root(&app_data_root)?,
            ),
            document_limit,
            reconciled: Vec::new(),
            rebuild_attempt: format!("{}-{}", std::process::id(),
                SystemTime::now().duration_since(UNIX_EPOCH)
                    .map_err(|_| SearchProjectionRecoveryRunnerError::Unavailable)?.as_nanos()),
            assets: Vec::new(),
        })
    }

    fn asset_rebuild_ready(&self) -> Result<bool, SearchProjectionRecoveryRunnerError> {
        use cabinet_ports::asset_search_projection_work::AssetSearchProjectionWorkRepository;
        use cabinet_ports::asset_search_index::AssetSearchProjectionRecordReader;
        use cabinet_domain::asset::AssetLifecycleState;
        use cabinet_domain::asset_search_projection_work::AssetSearchProjectionWorkState;
        let state = self.runtime.state.lock().map_err(|_| SearchProjectionRecoveryRunnerError::Unavailable)?;
        for (workspace, records, work) in &self.assets {
            let current = state.asset_metadata.list_records_complete(workspace, self.document_limit)
                .map_err(|_| SearchProjectionRecoveryRunnerError::CorruptedState)?;
            if &current != records {
                return Err(SearchProjectionRecoveryRunnerError::CorruptedState);
            }
            for (record, identity) in records.iter().zip(work) {
                let checkpoint = state.asset_work.get(identity)
                    .map_err(|_| SearchProjectionRecoveryRunnerError::Unavailable)?
                    .ok_or(SearchProjectionRecoveryRunnerError::CorruptedState)?;
                if checkpoint.workspace_id() != identity.workspace_id() || checkpoint.asset_id() != identity.asset_id()
                    || checkpoint.change() != identity.change() {
                    return Err(SearchProjectionRecoveryRunnerError::CorruptedState);
                }
                if checkpoint.state() != AssetSearchProjectionWorkState::Ready {
                    return Ok(false);
                }
                let indexed = state.search.read_asset_projection(workspace, record.metadata().id())
                    .map_err(|_| SearchProjectionRecoveryRunnerError::CorruptedState)?;
                let expected = if matches!(record.lifecycle(), AssetLifecycleState::Archived | AssetLifecycleState::Missing) {
                    None
                } else { Some(record.metadata()) };
                if indexed.as_ref() != expected {
                    return Err(SearchProjectionRecoveryRunnerError::CorruptedState);
                }
            }
        }
        Ok(true)
    }

    fn document_rebuild_ready(&self) -> Result<bool, SearchProjectionRecoveryRunnerError> {
        for (workspace, documents) in &self.reconciled {
            for document in documents {
                let freshness = self.runtime.get_freshness(workspace.as_str(), document.as_str());
                if !freshness.ok {
                    return Err(if freshness.retryable { SearchProjectionRecoveryRunnerError::Unavailable }
                        else { SearchProjectionRecoveryRunnerError::CorruptedState });
                }
                if freshness.state.as_deref() != Some("ready") { return Ok(false); }
            }
        }
        Ok(true)
    }
}

fn recovery_pointer_root(
    app_data_root: &Path,
) -> Result<&'static str, SearchProjectionRecoveryRunnerError> {
    if app_data_root
        .join(LOCAL_DOCUMENT_VERSION_ROOT)
        .try_exists()
        .map_err(|_| SearchProjectionRecoveryRunnerError::Unavailable)?
    {
        Ok(LOCAL_DOCUMENT_POINTER_ROOT)
    } else {
        Ok("authoring-current-version")
    }
}

impl SearchProjectionRecoveryRunner for DesktopSearchProjectionRecoveryRunner<'_> {
    fn reconcile_workspace(
        &mut self,
        workspace: &WorkspaceId,
    ) -> Result<(), SearchProjectionRecoveryRunnerError> {
        let borrowed = self.claims.borrow_store_authority(&self.store)
            .map_err(|_| SearchProjectionRecoveryRunnerError::CorruptedState)?;
        let identities = self
            .current_documents
            .list_current_projection_identities(workspace, self.document_limit)
            .map_err(|_| SearchProjectionRecoveryRunnerError::CorruptedState)?;
        let (records, asset_work) = {
            use cabinet_usecases::asset_search_projection_recovery::{EnqueueAssetSearchRebuildInput, EnqueueAssetSearchRebuildUsecase};
            let mut state = self.runtime.state.lock()
                .map_err(|_| SearchProjectionRecoveryRunnerError::Unavailable)?;
            let records = state.asset_metadata.list_records_complete(workspace, self.document_limit)
                .map_err(|_| SearchProjectionRecoveryRunnerError::CorruptedState)?;
            let work = EnqueueAssetSearchRebuildUsecase.execute(
                EnqueueAssetSearchRebuildInput::new(workspace.clone(), records.clone(), self.rebuild_attempt.clone(), self.document_limit),
                &mut state.asset_work).map_err(|_| SearchProjectionRecoveryRunnerError::Unavailable)?;
            (records, work)
        };
        let result = self
            .runtime
            .reconcile_current_with_admission(workspace.as_str(), self.document_limit,
                &borrowed, &self.reservations, Some(&self.reservations));
        if !result.ok {
            return Err(if result.retryable {
                SearchProjectionRecoveryRunnerError::Unavailable
            } else {
                SearchProjectionRecoveryRunnerError::CorruptedState
            });
        }
        self.reconciled.push((
            workspace.clone(),
            identities
                .into_iter()
                .map(|identity| identity.document_id().clone())
                .collect(),
        ));
        self.assets.push((workspace.clone(), records, asset_work));
        Ok(())
    }

    fn verify_rebuilt_projection(&mut self) -> Result<(), SearchProjectionRecoveryRunnerError> {
        let borrowed = self.claims.borrow_store_authority(&self.store)
            .map_err(|_| SearchProjectionRecoveryRunnerError::CorruptedState)?;
        // Bound draining by snapshot work count; unrelated backlog may defer recovery,
        // but must never turn an unfinished asset batch into successful activation.
        let rounds = self.assets.iter().try_fold(1usize, |sum, (_, _, work)| sum.checked_add(work.len()))
            .ok_or(SearchProjectionRecoveryRunnerError::CorruptedState)?;
        // Current document fan-out has Search, Links and Graph work. Account for
        // all three kinds rather than stopping after an empty/complete asset batch.
        let rounds = self.reconciled.iter().try_fold(rounds, |sum, (_, documents)|
            documents.len().checked_mul(3).and_then(|work| sum.checked_add(work)))
            .ok_or(SearchProjectionRecoveryRunnerError::CorruptedState)?;
        let mut rebuilt_ready = false;
        for _ in 0..rounds {
            let run = self.runtime.run_once_with_admission(&borrowed, &self.reservations, Some(&self.reservations));
            if !run.ok || run.retry_scheduled_count != 0 || run.failed_count != 0 {
                return Err(if run.retryable { SearchProjectionRecoveryRunnerError::Unavailable }
                    else { SearchProjectionRecoveryRunnerError::CorruptedState });
            }
            rebuilt_ready = self.asset_rebuild_ready()? && self.document_rebuild_ready()?;
            if rebuilt_ready { break; }
            if run.ready_count == 0 { return Err(SearchProjectionRecoveryRunnerError::Unavailable); }
        }
        if !rebuilt_ready {
            return Err(SearchProjectionRecoveryRunnerError::Unavailable);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopProjectionKindFreshnessDto {
    pub kind: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopProjectionIdentityRequestDto {
    pub workspace_id: String,
    pub document_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopProjectionFreshnessResponse {
    pub ok: bool,
    pub state: Option<String>,
    pub current_version_id: Option<String>,
    pub projections: Vec<DesktopProjectionKindFreshnessDto>,
    pub error_code: Option<String>,
    pub retryable: bool,
}
impl DesktopProjectionFreshnessResponse {
    fn failure(code: &'static str, retryable: bool) -> Self {
        Self {
            ok: false,
            state: None,
            current_version_id: None,
            projections: Vec::new(),
            error_code: Some(code.to_string()),
            retryable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopProjectionReindexResponse {
    pub ok: bool,
    pub enqueued_count: usize,
    pub reset_count: usize,
    pub already_active_count: usize,
    pub error_code: Option<String>,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopProjectionReconcileResponse {
    pub ok: bool,
    pub document_count: usize,
    pub ready_document_count: usize,
    pub enqueued_count: usize,
    pub reset_count: usize,
    pub already_active_count: usize,
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopProjectionReconcileResponse {
    fn failure(code: &'static str, retryable: bool) -> Self {
        Self {
            ok: false,
            document_count: 0,
            ready_document_count: 0,
            enqueued_count: 0,
            reset_count: 0,
            already_active_count: 0,
            error_code: Some(code.to_string()),
            retryable,
        }
    }
}
impl DesktopProjectionReindexResponse {
    fn failure(code: &'static str, retryable: bool) -> Self {
        Self {
            ok: false,
            enqueued_count: 0,
            reset_count: 0,
            already_active_count: 0,
            error_code: Some(code.to_string()),
            retryable,
        }
    }
}

const fn freshness_name(state: ProjectionFreshnessState) -> &'static str {
    match state {
        ProjectionFreshnessState::Ready => "ready",
        ProjectionFreshnessState::Stale => "stale",
        ProjectionFreshnessState::Repairing => "repairing",
        ProjectionFreshnessState::Failed => "failed",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopProjectionRunResponse {
    pub ok: bool,
    pub ready_count: usize,
    pub retry_scheduled_count: usize,
    pub failed_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopProjectionRunResponse {
    fn success(ready_count: usize, retry_scheduled_count: usize, failed_count: usize) -> Self {
        Self {
            ok: true,
            ready_count,
            retry_scheduled_count,
            failed_count,
            error_code: None,
            retryable: false,
        }
    }

    fn failure(error_code: &'static str, retryable: bool) -> Self {
        Self {
            ok: false,
            ready_count: 0,
            retry_scheduled_count: 0,
            failed_count: 0,
            error_code: Some(error_code.to_string()),
            retryable,
        }
    }
}

const fn projection_worker_error_code(error: ProjectionWorkerError) -> &'static str {
    match error {
        ProjectionWorkerError::InvalidPolicy => "PROJECTION_INVALID_WORKER_POLICY",
        ProjectionWorkerError::RepositoryFailure => "PROJECTION_REPOSITORY_UNAVAILABLE",
        ProjectionWorkerError::InvalidTransition => "PROJECTION_INVALID_TRANSITION",
    }
}

pub struct DesktopDocumentMutationRuntime {
    app_data_root: PathBuf,
    mutation_lock: LocalDocumentMutationLock,
    state: Mutex<DesktopDocumentMutationState>,
}

struct DesktopDocumentMutationState {
    create: LocalCreateDocumentRevisionRuntime,
    update: LocalUpdateDocumentRevisionRuntime,
    delete_documents: LocalDocumentRepository,
    delete_pointer: LocalCurrentDocumentVersionPointer,
    delete_capture_metadata: LocalCaptureNoteStore,
    delete_logger: DesktopDocumentProductLogSink,
    events: DesktopDocumentChangeSink,
}

impl DesktopDocumentMutationRuntime {
    pub fn new(app_data_root: PathBuf, max_body_bytes: usize) -> Result<Self, &'static str> {
        let body_policy = DocumentBodyPolicy::new(max_body_bytes)
            .map_err(|_| "DOCUMENT_REVISION_INVALID_BODY_POLICY")?;
        let mutation_lock = LocalDocumentMutationLock::new(app_data_root.clone());
        Ok(Self {
            app_data_root: app_data_root.clone(),
            mutation_lock,
            state: Mutex::new(DesktopDocumentMutationState {
                create: LocalCreateDocumentRevisionRuntime::new(app_data_root.clone(), body_policy),
                update: LocalUpdateDocumentRevisionRuntime::new(app_data_root.clone(), body_policy),
                delete_documents: LocalDocumentRepository::with_body_policy(
                    app_data_root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT),
                    body_policy,
                ),
                delete_pointer: LocalCurrentDocumentVersionPointer::new(
                    app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
                ),
                delete_capture_metadata: LocalCaptureNoteStore::new(app_data_root.clone()),
                delete_logger: DesktopDocumentProductLogSink::default(),
                events: DesktopDocumentChangeSink::with_authoritative_body_policy(
                    app_data_root,
                    body_policy,
                ),
            }),
        })
    }

    pub fn execute(
        &self,
        request: DesktopDocumentMutationRequestDto,
    ) -> DesktopDocumentAuthoringCommandResponse {
        let identity = match &request {
            DesktopDocumentMutationRequestDto::Create {
                workspace_id,
                document_id,
                ..
            }
            | DesktopDocumentMutationRequestDto::Update {
                workspace_id,
                document_id,
                ..
            }
            | DesktopDocumentMutationRequestDto::Delete {
                workspace_id,
                document_id,
                ..
            } => Some((workspace_id.as_str(), document_id.as_str())),
        };
        // Current writers, deletion retries and authoritative handoff share Root→Doc.
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let workspace_guard = match &request {
            DesktopDocumentMutationRequestDto::Create { workspace_id, .. }
            | DesktopDocumentMutationRequestDto::Update { workspace_id, .. }
            | DesktopDocumentMutationRequestDto::Delete { workspace_id, .. } => {
                let Ok(workspace) = WorkspaceId::new(workspace_id) else {
                    return DesktopDocumentAuthoringCommandResponse::revision_failure(
                        "DOCUMENT_REVISION_INVALID_INPUT",
                        false,
                        false,
                    );
                };
                if self.app_data_root.as_os_str().is_empty() {
                    return DesktopDocumentAuthoringCommandResponse::revision_failure(
                        "DOCUMENT_REVISION_INVALID_INPUT",
                        false,
                        false,
                    );
                }
                match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
                    &workspace,
                    WorkspaceAssetMutationScope::Targets(&[]),
                    &claims,
                    &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
                ) {
                    Ok(guard) => Some(guard),
                    Err(_) => {
                        return DesktopDocumentAuthoringCommandResponse::revision_failure(
                            "DOCUMENT_REVISION_RECOVERY_REQUIRED",
                            true,
                            false,
                        );
                    }
                }
            }
        };
        let mutation_guard = identity.and_then(|(workspace_id, document_id)| {
            let workspace = WorkspaceId::new(workspace_id).ok()?;
            let document = DocumentId::new(document_id).ok()?;
            Some((workspace, document))
        });
        let mutation_guard = match mutation_guard {
            Some((workspace, document)) => {
                match self.mutation_lock.acquire(&workspace, &document) {
                    Ok(guard) => Some(guard),
                    Err(_) => {
                        return DesktopDocumentAuthoringCommandResponse::revision_failure(
                            "DOCUMENT_REVISION_STORAGE_UNAVAILABLE",
                            true,
                            false,
                        );
                    }
                }
            }
            None => None,
        };
        let Ok(mut state) = self.state.lock() else {
            return DesktopDocumentAuthoringCommandResponse::runtime_unavailable();
        };
        match request {
            DesktopDocumentMutationRequestDto::Create {
                operation_id,
                workspace_id,
                document_id,
                body,
                author,
                summary,
            } => {
                let input = CreateDocumentRevisionInput::new(
                    &operation_id,
                    &workspace_id,
                    &document_id,
                    &body,
                    &author,
                    &summary,
                );
                let result = match (mutation_guard.as_ref(), workspace_guard.as_ref()) {
                    (Some(guard), Some(root)) => state.create.execute_with_guards(input, guard, root, &claims),
                    _ => Err(CreateDocumentRevisionError::InvalidInput),
                };
                match result {
                    Ok(output) => {
                        if state
                            .events
                            .publish_authoritative_created(
                                &workspace_id,
                                &document_id,
                                output.version_id().as_str(),
                            )
                            .is_err()
                        {
                            return DesktopDocumentAuthoringCommandResponse::revision_failure(
                                "DOCUMENT_REVISION_RECOVERY_REQUIRED",
                                true,
                                true,
                            );
                        }
                        DesktopDocumentAuthoringCommandResponse::success_data(
                            DesktopDocumentAuthoringDataDto::without_content(
                                "created",
                                document_id,
                                output.version_id().as_str().to_string(),
                            ),
                        )
                    }
                    Err(error) => map_create_revision_error(error),
                }
            }
            DesktopDocumentMutationRequestDto::Update {
                operation_id,
                workspace_id,
                document_id,
                expected_current_version_id,
                body,
                author,
                summary,
            } => {
                let input = UpdateDocumentRevisionInput::new(
                    &operation_id,
                    &workspace_id,
                    &document_id,
                    &expected_current_version_id,
                    &body,
                    &author,
                    &summary,
                );
                let result = match (mutation_guard.as_ref(), workspace_guard.as_ref()) {
                    (Some(guard), Some(root)) => state.update.execute_with_guards(input, guard, root, &claims),
                    _ => Err(UpdateDocumentRevisionError::InvalidInput),
                };
                match result {
                    Ok(output) => {
                        if state
                            .events
                            .publish_authoritative_updated(
                                &workspace_id,
                                &document_id,
                                output.version_id().as_str(),
                            )
                            .is_err()
                        {
                            return DesktopDocumentAuthoringCommandResponse::revision_failure(
                                "DOCUMENT_REVISION_RECOVERY_REQUIRED",
                                true,
                                true,
                            );
                        }
                        DesktopDocumentAuthoringCommandResponse::success_data(
                            DesktopDocumentAuthoringDataDto::without_content(
                                "updated",
                                document_id,
                                output.version_id().as_str().to_string(),
                            ),
                        )
                    }
                    Err(error) => map_update_revision_error(error),
                }
            }
            DesktopDocumentMutationRequestDto::Delete {
                workspace_id,
                document_id,
                expected_current_version_id,
            } => {
                let parsed = WorkspaceId::new(&workspace_id).ok()
                    .zip(DocumentId::new(&document_id).ok())
                    .zip(VersionId::new(&expected_current_version_id).ok());
                let (Some(((workspace, document), expected)), Some(doc_guard), Some(root_guard)) =
                    (parsed, mutation_guard.as_ref(), workspace_guard.as_ref()) else {
                        return DesktopDocumentAuthoringCommandResponse::revision_failure(
                            "DOCUMENT_REVISION_INVALID_INPUT", false, false,
                        );
                    };
                let authority = LocalCurrentDocumentDeletionAuthority::new(self.app_data_root.clone());
                let authorization = match authority.authorize(
                    &workspace, &document, &expected, doc_guard, root_guard, &claims,
                ) {
                    Ok(authorization) => authorization,
                    Err(CurrentDocumentDeletionAuthorityError::Conflict) => {
                        return DesktopDocumentAuthoringCommandResponse::revision_failure(
                            "DOCUMENT_REVISION_CONFLICT", false, false,
                        );
                    }
                    Err(_) => {
                        return DesktopDocumentAuthoringCommandResponse::revision_failure(
                            "DOCUMENT_REVISION_RECOVERY_REQUIRED", true, false,
                        );
                    }
                };
                let response = delete_current_document(
                    &mut state, &workspace_id, &document_id, &expected_current_version_id,
                );
                if response.ok && authorization.verify_current_absence().is_err() {
                    return DesktopDocumentAuthoringCommandResponse::revision_failure(
                        "DOCUMENT_REVISION_RECOVERY_REQUIRED", true, true,
                    );
                }
                response
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum DesktopDocumentMutationRequestDto {
    Create {
        operation_id: String,
        workspace_id: String,
        document_id: String,
        body: String,
        author: String,
        summary: String,
    },
    Update {
        operation_id: String,
        workspace_id: String,
        document_id: String,
        expected_current_version_id: String,
        body: String,
        author: String,
        summary: String,
    },
    Delete {
        workspace_id: String,
        document_id: String,
        expected_current_version_id: String,
    },
}

fn delete_current_document(
    state: &mut DesktopDocumentMutationState,
    workspace_id: &str,
    document_id: &str,
    expected_current_version_id: &str,
) -> DesktopDocumentAuthoringCommandResponse {
    let Ok(workspace) = WorkspaceId::new(workspace_id) else {
        return DesktopDocumentAuthoringCommandResponse::revision_failure(
            "DOCUMENT_REVISION_INVALID_INPUT",
            false,
            false,
        );
    };
    let Ok(document) = DocumentId::new(document_id) else {
        return DesktopDocumentAuthoringCommandResponse::revision_failure(
            "DOCUMENT_REVISION_INVALID_INPUT",
            false,
            false,
        );
    };
    let Ok(expected) = VersionId::new(expected_current_version_id) else {
        return DesktopDocumentAuthoringCommandResponse::revision_failure(
            "DOCUMENT_REVISION_INVALID_INPUT",
            false,
            false,
        );
    };
    let current_pointer = match state
        .delete_pointer
        .load_current_version(&workspace, &document)
    {
        Ok(pointer) => pointer,
        Err(_) => {
            return DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_STORAGE_UNAVAILABLE",
                true,
                false,
            );
        }
    };
    match current_pointer.as_ref() {
        Some(current) if current != &expected => {
            return DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_CONFLICT",
                false,
                false,
            );
        }
        None => {
            let current = state
                .delete_documents
                .get_current_by_id(&workspace, &document);
            return match current {
                Ok(None) => {
                    if CleanupDeletedCaptureInboxMetadataUsecase::new()
                        .execute(
                            CleanupDeletedCaptureInboxMetadataInput::new(workspace_id, document_id),
                            &mut state.delete_capture_metadata,
                        )
                        .is_err()
                    {
                        DesktopDocumentAuthoringCommandResponse::revision_failure(
                            "DOCUMENT_REVISION_RECOVERY_REQUIRED",
                            true,
                            true,
                        )
                    } else {
                        DesktopDocumentAuthoringCommandResponse::success_data(
                            DesktopDocumentAuthoringDataDto::without_content(
                                "deleted",
                                document_id.to_string(),
                                expected_current_version_id.to_string(),
                            ),
                        )
                    }
                }
                Ok(Some(_)) => DesktopDocumentAuthoringCommandResponse::revision_failure(
                    "DOCUMENT_REVISION_RECOVERY_REQUIRED",
                    true,
                    true,
                ),
                Err(_) => DesktopDocumentAuthoringCommandResponse::revision_failure(
                    "DOCUMENT_REVISION_STORAGE_UNAVAILABLE",
                    true,
                    false,
                ),
            };
        }
        Some(_) => {}
    }

    let current_exists = match state
        .delete_documents
        .get_current_by_id(&workspace, &document)
    {
        Ok(current) => current.is_some(),
        Err(_) => {
            return DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_STORAGE_UNAVAILABLE",
                true,
                false,
            );
        }
    };
    if current_exists {
        let result = DeleteDocumentUsecase::new().execute(
            DeleteDocumentInput::new(workspace_id, document_id, expected_current_version_id),
            &mut state.delete_documents,
            &mut state.events,
            &mut state.delete_logger,
        );
        if let Err(error) = result {
            return map_delete_revision_error(error);
        }
    } else if state
        .events
        .publish_checked(DocumentChangeEvent::DocumentDeleted {
            workspace_id: workspace_id.to_string(),
            document_id: document_id.to_string(),
            version_id: expected_current_version_id.to_string(),
        })
        .is_err()
    {
        return DesktopDocumentAuthoringCommandResponse::revision_failure(
            "DOCUMENT_REVISION_RECOVERY_REQUIRED",
            true,
            true,
        );
    }
    if state.events.last_error_code.is_some() {
        return DesktopDocumentAuthoringCommandResponse::revision_failure(
            "DOCUMENT_REVISION_RECOVERY_REQUIRED",
            true,
            true,
        );
    }
    if CleanupDeletedCaptureInboxMetadataUsecase::new()
        .execute(
            CleanupDeletedCaptureInboxMetadataInput::new(workspace_id, document_id),
            &mut state.delete_capture_metadata,
        )
        .is_err()
    {
        return DesktopDocumentAuthoringCommandResponse::revision_failure(
            "DOCUMENT_REVISION_RECOVERY_REQUIRED",
            true,
            true,
        );
    }
    match state
        .delete_pointer
        .compare_and_delete_current_version(&workspace, &document, &expected)
    {
        Ok(()) => DesktopDocumentAuthoringCommandResponse::success_data(
            DesktopDocumentAuthoringDataDto::without_content(
                "deleted",
                document_id.to_string(),
                expected_current_version_id.to_string(),
            ),
        ),
        Err(
            cabinet_ports::current_document_version::CurrentDocumentVersionPointerError::Conflict,
        ) => DesktopDocumentAuthoringCommandResponse::revision_failure(
            "DOCUMENT_REVISION_CONFLICT",
            false,
            false,
        ),
        Err(_) => DesktopDocumentAuthoringCommandResponse::revision_failure(
            "DOCUMENT_REVISION_RECOVERY_REQUIRED",
            true,
            true,
        ),
    }
}

fn map_delete_revision_error(
    error: DeleteDocumentError,
) -> DesktopDocumentAuthoringCommandResponse {
    match error {
        DeleteDocumentError::InvalidDocumentInput => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_INVALID_INPUT",
                false,
                false,
            )
        }
        DeleteDocumentError::NotFound => DesktopDocumentAuthoringCommandResponse::revision_failure(
            "DOCUMENT_REVISION_NOT_FOUND",
            false,
            false,
        ),
        DeleteDocumentError::StorageUnavailable => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_STORAGE_UNAVAILABLE",
                true,
                false,
            )
        }
    }
}

fn map_create_revision_error(
    error: CreateDocumentRevisionError,
) -> DesktopDocumentAuthoringCommandResponse {
    match error {
        CreateDocumentRevisionError::InvalidInput => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_INVALID_INPUT",
                false,
                false,
            )
        }
        CreateDocumentRevisionError::OperationConflict
        | CreateDocumentRevisionError::CommitConflict => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_CONFLICT",
                false,
                false,
            )
        }
        CreateDocumentRevisionError::RecoveryRequired => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_RECOVERY_REQUIRED",
                true,
                true,
            )
        }
        CreateDocumentRevisionError::FingerprintUnavailable
        | CreateDocumentRevisionError::MetadataUnavailable
        | CreateDocumentRevisionError::JournalUnavailable
        | CreateDocumentRevisionError::CommitUnavailable => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_STORAGE_UNAVAILABLE",
                true,
                false,
            )
        }
    }
}

fn map_update_revision_error(
    error: UpdateDocumentRevisionError,
) -> DesktopDocumentAuthoringCommandResponse {
    match error {
        UpdateDocumentRevisionError::InvalidInput => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_INVALID_INPUT",
                false,
                false,
            )
        }
        UpdateDocumentRevisionError::NotFound => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_NOT_FOUND",
                false,
                false,
            )
        }
        UpdateDocumentRevisionError::OperationConflict
        | UpdateDocumentRevisionError::CommitConflict => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_CONFLICT",
                false,
                false,
            )
        }
        UpdateDocumentRevisionError::RecoveryRequired => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_RECOVERY_REQUIRED",
                true,
                true,
            )
        }
        UpdateDocumentRevisionError::StorageUnavailable
        | UpdateDocumentRevisionError::FingerprintUnavailable
        | UpdateDocumentRevisionError::MetadataUnavailable
        | UpdateDocumentRevisionError::JournalUnavailable
        | UpdateDocumentRevisionError::CommitUnavailable => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_REVISION_STORAGE_UNAVAILABLE",
                true,
                false,
            )
        }
    }
}

pub struct DesktopDocumentQueryRuntime {
    versions: LocalVersionStore,
    pointer: LocalCurrentDocumentVersionPointer,
    current_documents: LocalDocumentRepository,
}

impl DesktopDocumentQueryRuntime {
    pub fn new(app_data_root: PathBuf, max_body_bytes: usize) -> Result<Self, &'static str> {
        let body_policy = DocumentBodyPolicy::new(max_body_bytes)
            .map_err(|_| "DOCUMENT_QUERY_INVALID_BODY_POLICY")?;
        Ok(Self {
            versions: LocalVersionStore::with_body_policy(
                app_data_root.join(LOCAL_DOCUMENT_VERSION_ROOT),
                body_policy,
            ),
            pointer: LocalCurrentDocumentVersionPointer::new(
                app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
            ),
            current_documents: LocalDocumentRepository::with_body_policy(
                app_data_root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT),
                body_policy,
            ),
        })
    }

    pub fn execute(&self, request: DesktopDocumentQueryRequestDto) -> DesktopDocumentQueryResponse {
        match request {
            DesktopDocumentQueryRequestDto::Current {
                workspace_id,
                document_id,
            } => self.read_current_revision(&workspace_id, &document_id),
            DesktopDocumentQueryRequestDto::Version {
                workspace_id,
                document_id,
                version_token,
            } => self.read_revision(
                "version",
                GetAuthoritativeDocumentRevisionInput::version(
                    &workspace_id,
                    &document_id,
                    &version_token,
                ),
            ),
            DesktopDocumentQueryRequestDto::History {
                workspace_id,
                document_id,
                cursor,
                limit,
            } => match GetDocumentHistoryUsecase::new().execute(
                GetDocumentHistoryInput::new(
                    &workspace_id,
                    &document_id,
                    cursor.as_deref(),
                    usize::from(limit),
                ),
                &self.versions,
            ) {
                Ok(output) => match DesktopDocumentQueryDataDto::history(output.page()) {
                    Ok(data) => DesktopDocumentQueryResponse::success(data),
                    Err(()) => DesktopDocumentQueryResponse::failure(
                        "DOCUMENT_QUERY_CORRUPTED_DATA",
                        false,
                        true,
                    ),
                },
                Err(error) => match error {
                    cabinet_usecases::document::GetDocumentHistoryError::InvalidInput => {
                        DesktopDocumentQueryResponse::failure(
                            "DOCUMENT_QUERY_INVALID_INPUT",
                            false,
                            false,
                        )
                    }
                    cabinet_usecases::document::GetDocumentHistoryError::StorageUnavailable => {
                        DesktopDocumentQueryResponse::failure(
                            "DOCUMENT_QUERY_STORAGE_UNAVAILABLE",
                            true,
                            false,
                        )
                    }
                },
            },
        }
    }

    fn read_current_revision(
        &self,
        workspace_id: &str,
        document_id: &str,
    ) -> DesktopDocumentQueryResponse {
        let Ok(workspace) = WorkspaceId::new(workspace_id) else {
            return DesktopDocumentQueryResponse::failure(
                "DOCUMENT_QUERY_INVALID_INPUT",
                false,
                false,
            );
        };
        let Ok(document) = DocumentId::new(document_id) else {
            return DesktopDocumentQueryResponse::failure(
                "DOCUMENT_QUERY_INVALID_INPUT",
                false,
                false,
            );
        };
        match self
            .current_documents
            .get_current_by_id(&workspace, &document)
        {
            Ok(Some(_)) => self.read_revision(
                "current",
                GetAuthoritativeDocumentRevisionInput::current(workspace_id, document_id),
            ),
            Ok(None) => {
                DesktopDocumentQueryResponse::failure("DOCUMENT_QUERY_NOT_FOUND", false, false)
            }
            Err(_) => DesktopDocumentQueryResponse::failure(
                "DOCUMENT_QUERY_STORAGE_UNAVAILABLE",
                true,
                false,
            ),
        }
    }

    fn read_revision(
        &self,
        kind: &'static str,
        input: GetAuthoritativeDocumentRevisionInput,
    ) -> DesktopDocumentQueryResponse {
        match GetAuthoritativeDocumentRevisionUsecase::new().execute(
            input,
            &self.pointer,
            &self.versions,
        ) {
            Ok(output) => match DesktopDocumentQueryDataDto::revision(kind, output.record()) {
                Ok(data) => DesktopDocumentQueryResponse::success(data),
                Err(()) => DesktopDocumentQueryResponse::failure(
                    "DOCUMENT_QUERY_CORRUPTED_DATA",
                    false,
                    true,
                ),
            },
            Err(error) => map_authoritative_query_error(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum DesktopDocumentQueryRequestDto {
    Current {
        workspace_id: String,
        document_id: String,
    },
    History {
        workspace_id: String,
        document_id: String,
        cursor: Option<String>,
        limit: u16,
    },
    Version {
        workspace_id: String,
        document_id: String,
        version_token: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentQueryResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopDocumentQueryDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
    pub repair_required: bool,
}

impl DesktopDocumentQueryResponse {
    fn success(data: DesktopDocumentQueryDataDto) -> Self {
        Self {
            ok: true,
            data: Some(data),
            error_code: None,
            retryable: false,
            repair_required: false,
        }
    }

    fn failure(error_code: &str, retryable: bool, repair_required: bool) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error_code.to_string()),
            retryable,
            repair_required,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentQueryDataDto {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_version_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision_number: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<DesktopDocumentQueryHistoryEntryDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl DesktopDocumentQueryDataDto {
    fn revision(
        kind: &'static str,
        record: &cabinet_ports::version_store::VersionRecord,
    ) -> Result<Self, ()> {
        let revision_number = record.entry().revision_number().ok_or(())?.value();
        let version_token = record.version_id().as_str().to_string();
        let body = record.snapshot().body();
        let title = DocumentTitle::from_markdown_body(body);
        Ok(Self {
            kind: kind.to_string(),
            current_version_token: (kind == "current").then(|| version_token.clone()),
            version_token: (kind == "version").then_some(version_token),
            revision_number: Some(revision_number),
            title: Some(title.as_str().to_string()),
            body: Some(body.as_str().to_string()),
            entries: Vec::new(),
            next_cursor: None,
            has_more: false,
        })
    }

    fn history(page: &HistoryPage) -> Result<Self, ()> {
        let entries = page
            .entries()
            .iter()
            .map(|entry| {
                Ok(DesktopDocumentQueryHistoryEntryDto {
                    revision_number: entry.revision_number().ok_or(())?.value(),
                    version_token: entry.version_id().as_str().to_string(),
                    summary: entry.summary().as_str().to_string(),
                    author: entry.author().as_str().to_string(),
                    created_at_epoch_ms: entry.created_at_epoch_ms(),
                })
            })
            .collect::<Result<Vec<_>, ()>>()?;
        let next_cursor = page.next_cursor().map(|cursor| cursor.as_str().to_string());
        Ok(Self {
            kind: "history".to_string(),
            current_version_token: None,
            version_token: None,
            revision_number: None,
            title: None,
            body: None,
            entries,
            has_more: next_cursor.is_some(),
            next_cursor,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentQueryHistoryEntryDto {
    pub revision_number: u64,
    pub version_token: String,
    pub summary: String,
    pub author: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at_epoch_ms: Option<u64>,
}

fn map_authoritative_query_error(
    error: GetAuthoritativeDocumentRevisionError,
) -> DesktopDocumentQueryResponse {
    match error {
        GetAuthoritativeDocumentRevisionError::InvalidInput => {
            DesktopDocumentQueryResponse::failure("DOCUMENT_QUERY_INVALID_INPUT", false, false)
        }
        GetAuthoritativeDocumentRevisionError::NotFound => {
            DesktopDocumentQueryResponse::failure("DOCUMENT_QUERY_NOT_FOUND", false, false)
        }
        GetAuthoritativeDocumentRevisionError::StorageUnavailable => {
            DesktopDocumentQueryResponse::failure("DOCUMENT_QUERY_STORAGE_UNAVAILABLE", true, false)
        }
        GetAuthoritativeDocumentRevisionError::CorruptedData => {
            DesktopDocumentQueryResponse::failure("DOCUMENT_QUERY_CORRUPTED_DATA", false, true)
        }
    }
}

pub struct DesktopDocumentDiffRuntime {
    versions: LocalVersionStore,
    pointer: LocalCurrentDocumentVersionPointer,
    usecase: CompareAuthoritativeDocumentRevisionsUsecase,
    availability: LocalAssetAvailabilityResolver,
    resolve_availability: ResolveAttachmentDiffAvailabilityUsecase,
}

impl DesktopDocumentDiffRuntime {
    pub fn new(app_data_root: PathBuf, max_body_bytes: usize) -> Result<Self, &'static str> {
        Self::with_policy(
            app_data_root,
            max_body_bytes,
            AuthoritativeDiffPolicy::default(),
        )
    }

    pub fn with_policy(
        app_data_root: PathBuf,
        max_body_bytes: usize,
        policy: AuthoritativeDiffPolicy,
    ) -> Result<Self, &'static str> {
        let body_policy = DocumentBodyPolicy::new(max_body_bytes)
            .map_err(|_| "DOCUMENT_DIFF_INVALID_BODY_POLICY")?;
        Ok(Self {
            versions: LocalVersionStore::with_body_policy(
                app_data_root.join(LOCAL_DOCUMENT_VERSION_ROOT),
                body_policy,
            ),
            pointer: LocalCurrentDocumentVersionPointer::new(
                app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
            ),
            usecase: CompareAuthoritativeDocumentRevisionsUsecase::with_policy(policy),
            availability: LocalAssetAvailabilityResolver::new(app_data_root),
            resolve_availability: ResolveAttachmentDiffAvailabilityUsecase::new(),
        })
    }

    pub fn execute(&self, request: DesktopDocumentDiffRequestDto) -> DesktopDocumentDiffResponse {
        let (workspace_id, input) = match request {
            DesktopDocumentDiffRequestDto::CurrentToVersion {
                workspace_id,
                document_id,
                version_token,
            } => {
                let input = CompareAuthoritativeDocumentRevisionsInput::current_to_version(
                    &workspace_id,
                    &document_id,
                    &version_token,
                );
                (workspace_id, input)
            }
            DesktopDocumentDiffRequestDto::Versions {
                workspace_id,
                document_id,
                left_version_token,
                right_version_token,
            } => {
                let input = CompareAuthoritativeDocumentRevisionsInput::versions(
                    &workspace_id,
                    &document_id,
                    &left_version_token,
                    &right_version_token,
                );
                (workspace_id, input)
            }
        };
        match self.usecase.execute(input, &self.pointer, &self.versions) {
            Ok(output) => {
                let attachments = match self.resolve_availability.execute(
                    ResolveAttachmentDiffAvailabilityInput::new(
                        &workspace_id,
                        output.attachment_diff().clone(),
                    ),
                    &self.availability,
                ) {
                    Ok(attachments) => attachments,
                    Err(error) => return map_attachment_availability_error(error),
                };
                DesktopDocumentDiffResponse::success(DesktopDocumentDiffDataDto::from(
                    output.left_version_id().as_str(),
                    output.right_version_id().as_str(),
                    output.computation(),
                    &attachments,
                ))
            }
            Err(error) => map_authoritative_diff_error(error),
        }
    }
}

const DEFAULT_BACKGROUND_DIFF_MAX_BYTES: usize = 32 * 1024 * 1024;
const DEFAULT_BACKGROUND_DIFF_MAX_LINES: usize = 500_000;
const DEFAULT_BACKGROUND_DIFF_MAX_HUNKS: usize = 50_000;

pub struct DesktopDocumentDiffOperationRuntime {
    registry: ProcessLocalDocumentDiffOperationRegistry,
    ids: Mutex<DesktopDocumentDiffOperationIdSource>,
    pointer: LocalCurrentDocumentVersionPointer,
    versions: LocalVersionStore,
    worker: RunDocumentDiffOperationUsecase,
    availability: LocalAssetAvailabilityResolver,
    resolve_availability: ResolveAttachmentDiffAvailabilityUsecase,
    product_events: Arc<Mutex<Vec<&'static str>>>,
}

impl DesktopDocumentDiffOperationRuntime {
    pub fn new(
        app_data_root: PathBuf,
        max_body_bytes: usize,
        capacity: usize,
    ) -> Result<Self, &'static str> {
        let policy = AuthoritativeDiffPolicy::new(
            3,
            DEFAULT_BACKGROUND_DIFF_MAX_BYTES,
            DEFAULT_BACKGROUND_DIFF_MAX_LINES,
            DEFAULT_BACKGROUND_DIFF_MAX_HUNKS,
        )
        .map_err(|_| "DOCUMENT_DIFF_OPERATION_INVALID_POLICY")?;
        Self::with_policy(app_data_root, max_body_bytes, capacity, policy)
    }

    pub fn with_policy(
        app_data_root: PathBuf,
        max_body_bytes: usize,
        capacity: usize,
        policy: AuthoritativeDiffPolicy,
    ) -> Result<Self, &'static str> {
        let body_policy = DocumentBodyPolicy::new(max_body_bytes)
            .map_err(|_| "DOCUMENT_DIFF_OPERATION_INVALID_BODY_POLICY")?;
        let registry = ProcessLocalDocumentDiffOperationRegistry::new(capacity)
            .map_err(|_| "DOCUMENT_DIFF_OPERATION_INVALID_CAPACITY")?;
        let prefix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        Ok(Self {
            registry,
            ids: Mutex::new(DesktopDocumentDiffOperationIdSource { prefix, next: 0 }),
            pointer: LocalCurrentDocumentVersionPointer::new(
                app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
            ),
            versions: LocalVersionStore::with_body_policy(
                app_data_root.join(LOCAL_DOCUMENT_VERSION_ROOT),
                body_policy,
            ),
            worker: RunDocumentDiffOperationUsecase::with_diff_service(
                cabinet_usecases::document_diff::DocumentLineDiffService::with_policy(policy),
            ),
            availability: LocalAssetAvailabilityResolver::new(app_data_root),
            resolve_availability: ResolveAttachmentDiffAvailabilityUsecase::new(),
            product_events: Arc::new(Mutex::new(Vec::new())),
        })
    }

    pub fn start(
        &self,
        request: DesktopDocumentDiffOperationRequestDto,
    ) -> DesktopDocumentDiffOperationResponse {
        let input = match request {
            DesktopDocumentDiffOperationRequestDto::CurrentToVersion {
                workspace_id,
                document_id,
                version_token,
            } => StartDocumentDiffOperationInput::current_to_version(
                &workspace_id,
                &document_id,
                &version_token,
            ),
            DesktopDocumentDiffOperationRequestDto::Versions {
                workspace_id,
                document_id,
                left_version_token,
                right_version_token,
            } => StartDocumentDiffOperationInput::versions(
                &workspace_id,
                &document_id,
                &left_version_token,
                &right_version_token,
            ),
        };
        let Ok(mut ids) = self.ids.lock() else {
            return DesktopDocumentDiffOperationResponse::failure(
                "DOCUMENT_DIFF_OPERATION_RUNTIME_UNAVAILABLE",
                true,
            );
        };
        let mut registry = self.registry.clone();
        let output =
            match StartDocumentDiffOperationUsecase::new().execute(input, &mut *ids, &mut registry)
            {
                Ok(output) => output,
                Err(error) => return map_document_diff_operation_start_error(error),
            };
        drop(ids);
        self.record_product_event(output.product_log_event());

        let operation_token = output.operation_id().as_str().to_string();
        let worker_token = operation_token.clone();
        let worker = self.worker;
        let pointer = self.pointer.clone();
        let versions = self.versions.clone();
        let product_events = Arc::clone(&self.product_events);
        thread::spawn(move || {
            if let Ok(output) = worker.execute(
                RunDocumentDiffOperationInput::new(&worker_token),
                &mut registry,
                &pointer,
                &versions,
            ) {
                if let Some(event) = output.product_log_event() {
                    push_document_diff_product_event(&product_events, event);
                }
            }
        });

        DesktopDocumentDiffOperationResponse::success(DesktopDocumentDiffOperationDataDto {
            operation_token,
            state: document_diff_operation_state_name(output.state()).to_string(),
            diff: None,
            failure_code: None,
        })
    }

    pub fn status(
        &self,
        request: DesktopDocumentDiffOperationTokenRequestDto,
    ) -> DesktopDocumentDiffOperationResponse {
        let registry = self.registry.clone();
        let output = match GetDocumentDiffOperationStatusUsecase::new().execute(
            GetDocumentDiffOperationStatusInput::new(&request.operation_token),
            &registry,
        ) {
            Ok(output) => output,
            Err(error) => return map_document_diff_operation_status_error(error),
        };
        let diff = match output.result() {
            Some(result) => {
                let Some(target) = output.target() else {
                    return DesktopDocumentDiffOperationResponse::failure(
                        "DOCUMENT_DIFF_OPERATION_RESULT_CORRUPTED",
                        false,
                    );
                };
                let attachments = match self.resolve_availability.execute(
                    ResolveAttachmentDiffAvailabilityInput::new(
                        target.workspace_id().as_str(),
                        result.attachment_diff().clone(),
                    ),
                    &self.availability,
                ) {
                    Ok(value) => value,
                    Err(error) => return map_document_diff_operation_attachment_error(error),
                };
                Some(DesktopDocumentDiffDataDto::from(
                    result.left_version_id().as_str(),
                    result.right_version_id().as_str(),
                    result.computation(),
                    &attachments,
                ))
            }
            None => None,
        };
        DesktopDocumentDiffOperationResponse::success(DesktopDocumentDiffOperationDataDto {
            operation_token: output.operation_id().as_str().to_string(),
            state: document_diff_operation_state_name(output.state()).to_string(),
            diff,
            failure_code: output.failure_code().map(str::to_string),
        })
    }

    pub fn cancel(
        &self,
        request: DesktopDocumentDiffOperationTokenRequestDto,
    ) -> DesktopDocumentDiffOperationResponse {
        let mut registry = self.registry.clone();
        match CancelDocumentDiffOperationUsecase::new().execute(
            CancelDocumentDiffOperationInput::new(&request.operation_token),
            &mut registry,
        ) {
            Ok(output) => {
                if let Some(event) = output.product_log_event() {
                    self.record_product_event(event);
                }
                DesktopDocumentDiffOperationResponse::success(DesktopDocumentDiffOperationDataDto {
                    operation_token: output.operation_id().as_str().to_string(),
                    state: document_diff_operation_state_name(output.state()).to_string(),
                    diff: None,
                    failure_code: None,
                })
            }
            Err(error) => map_document_diff_operation_cancel_error(error),
        }
    }

    fn record_product_event(&self, event: &'static str) {
        push_document_diff_product_event(&self.product_events, event);
    }
}

struct DesktopDocumentDiffOperationIdSource {
    prefix: u128,
    next: u64,
}

impl DocumentDiffOperationIdGenerator for DesktopDocumentDiffOperationIdSource {
    fn next_id(&mut self) -> Result<String, ()> {
        self.next = self.next.checked_add(1).ok_or(())?;
        Ok(format!("diff-{:x}-{}", self.prefix, self.next))
    }
}

fn push_document_diff_product_event(events: &Arc<Mutex<Vec<&'static str>>>, event: &'static str) {
    if let Ok(mut events) = events.lock() {
        events.push(event);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum DesktopDocumentDiffOperationRequestDto {
    CurrentToVersion {
        workspace_id: String,
        document_id: String,
        version_token: String,
    },
    Versions {
        workspace_id: String,
        document_id: String,
        left_version_token: String,
        right_version_token: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentDiffOperationTokenRequestDto {
    pub operation_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentDiffOperationResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopDocumentDiffOperationDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
    pub repair_required: bool,
}

impl DesktopDocumentDiffOperationResponse {
    fn success(data: DesktopDocumentDiffOperationDataDto) -> Self {
        Self {
            ok: true,
            data: Some(data),
            error_code: None,
            retryable: false,
            repair_required: false,
        }
    }

    fn failure(error_code: &str, retryable: bool) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error_code.to_string()),
            retryable,
            repair_required: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentDiffOperationDataDto {
    pub operation_token: String,
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diff: Option<DesktopDocumentDiffDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_code: Option<String>,
}

const fn document_diff_operation_state_name(state: DocumentDiffOperationState) -> &'static str {
    match state {
        DocumentDiffOperationState::Accepted => "accepted",
        DocumentDiffOperationState::Running => "running",
        DocumentDiffOperationState::Completed => "completed",
        DocumentDiffOperationState::Cancelled => "cancelled",
        DocumentDiffOperationState::Expired => "expired",
        DocumentDiffOperationState::Failed => "failed",
    }
}

fn map_document_diff_operation_start_error(
    error: StartDocumentDiffOperationError,
) -> DesktopDocumentDiffOperationResponse {
    let code = match error {
        StartDocumentDiffOperationError::InvalidInput => "DOCUMENT_DIFF_OPERATION_INVALID_INPUT",
        StartDocumentDiffOperationError::OperationIdUnavailable => {
            "DOCUMENT_DIFF_OPERATION_ID_UNAVAILABLE"
        }
        StartDocumentDiffOperationError::AlreadyExists => "DOCUMENT_DIFF_OPERATION_ALREADY_EXISTS",
        StartDocumentDiffOperationError::CapacityExceeded => {
            "DOCUMENT_DIFF_OPERATION_CAPACITY_EXCEEDED"
        }
        StartDocumentDiffOperationError::RegistryUnavailable => {
            "DOCUMENT_DIFF_OPERATION_RUNTIME_UNAVAILABLE"
        }
    };
    DesktopDocumentDiffOperationResponse::failure(code, error.retryable())
}

fn map_document_diff_operation_status_error(
    error: GetDocumentDiffOperationStatusError,
) -> DesktopDocumentDiffOperationResponse {
    let code = match error {
        GetDocumentDiffOperationStatusError::InvalidInput => {
            "DOCUMENT_DIFF_OPERATION_INVALID_INPUT"
        }
        GetDocumentDiffOperationStatusError::RegistryUnavailable => {
            "DOCUMENT_DIFF_OPERATION_RUNTIME_UNAVAILABLE"
        }
    };
    DesktopDocumentDiffOperationResponse::failure(code, error.retryable())
}

fn map_document_diff_operation_cancel_error(
    error: CancelDocumentDiffOperationError,
) -> DesktopDocumentDiffOperationResponse {
    let code = match error {
        CancelDocumentDiffOperationError::InvalidInput => "DOCUMENT_DIFF_OPERATION_INVALID_INPUT",
        CancelDocumentDiffOperationError::InvalidTransition => {
            "DOCUMENT_DIFF_OPERATION_INVALID_TRANSITION"
        }
        CancelDocumentDiffOperationError::CancellationTooLate => {
            "DOCUMENT_DIFF_OPERATION_CANCELLATION_TOO_LATE"
        }
        CancelDocumentDiffOperationError::Conflict => "DOCUMENT_DIFF_OPERATION_CONFLICT",
        CancelDocumentDiffOperationError::RegistryUnavailable => {
            "DOCUMENT_DIFF_OPERATION_RUNTIME_UNAVAILABLE"
        }
    };
    DesktopDocumentDiffOperationResponse::failure(code, error.retryable())
}

fn map_document_diff_operation_attachment_error(
    error: ResolveAttachmentDiffAvailabilityError,
) -> DesktopDocumentDiffOperationResponse {
    match error {
        ResolveAttachmentDiffAvailabilityError::InvalidInput => {
            DesktopDocumentDiffOperationResponse::failure(
                "DOCUMENT_DIFF_OPERATION_INVALID_INPUT",
                false,
            )
        }
        ResolveAttachmentDiffAvailabilityError::StorageUnavailable => {
            DesktopDocumentDiffOperationResponse::failure(
                "DOCUMENT_DIFF_OPERATION_STORAGE_UNAVAILABLE",
                true,
            )
        }
        ResolveAttachmentDiffAvailabilityError::CorruptedData => {
            DesktopDocumentDiffOperationResponse::failure(
                "DOCUMENT_DIFF_OPERATION_CORRUPTED_DATA",
                false,
            )
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum DesktopDocumentDiffRequestDto {
    CurrentToVersion {
        workspace_id: String,
        document_id: String,
        version_token: String,
    },
    Versions {
        workspace_id: String,
        document_id: String,
        left_version_token: String,
        right_version_token: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentDiffResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopDocumentDiffDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
    pub repair_required: bool,
}

impl DesktopDocumentDiffResponse {
    fn success(data: DesktopDocumentDiffDataDto) -> Self {
        Self {
            ok: true,
            data: Some(data),
            error_code: None,
            retryable: false,
            repair_required: false,
        }
    }

    fn failure(error_code: &str, retryable: bool, repair_required: bool) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error_code.to_string()),
            retryable,
            repair_required,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentDiffDataDto {
    pub kind: String,
    pub left_version_token: String,
    pub right_version_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_reason: Option<String>,
    pub added_count: usize,
    pub removed_count: usize,
    pub attachment_diff: DesktopDocumentAttachmentDiffDto,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_delta: Option<DesktopDocumentTitleDeltaDto>,
    pub hunks: Vec<DesktopDocumentDiffHunkDto>,
}

impl DesktopDocumentDiffDataDto {
    fn from(
        left_version_token: &str,
        right_version_token: &str,
        computation: &AuthoritativeDiffComputation,
        attachment_diff: &ResolvedAttachmentDiff,
    ) -> Self {
        match computation {
            AuthoritativeDiffComputation::TooLarge(reason) => Self {
                kind: "too_large".to_string(),
                left_version_token: left_version_token.to_string(),
                right_version_token: right_version_token.to_string(),
                limit_reason: Some(diff_limit_reason(*reason).to_string()),
                added_count: 0,
                removed_count: 0,
                attachment_diff: DesktopDocumentAttachmentDiffDto::from_resolved(attachment_diff),
                title_delta: None,
                hunks: Vec::new(),
            },
            AuthoritativeDiffComputation::Complete(result) => Self {
                kind: "complete".to_string(),
                left_version_token: left_version_token.to_string(),
                right_version_token: right_version_token.to_string(),
                limit_reason: None,
                added_count: result.added_count(),
                removed_count: result.removed_count(),
                attachment_diff: DesktopDocumentAttachmentDiffDto::from_resolved(attachment_diff),
                title_delta: Some(DesktopDocumentTitleDeltaDto::from(result.title_delta())),
                hunks: result
                    .hunks()
                    .iter()
                    .map(DesktopDocumentDiffHunkDto::from)
                    .collect(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentAttachmentDiffDto {
    pub kind: String,
    pub added: Vec<DesktopDocumentAttachmentLabelDto>,
    pub removed: Vec<DesktopDocumentAttachmentLabelDto>,
    pub relabeled: Vec<DesktopDocumentAttachmentRelabelDto>,
    pub unchanged_count: usize,
}

impl DesktopDocumentAttachmentDiffDto {
    pub fn from_resolved(diff: &ResolvedAttachmentDiff) -> Self {
        match diff {
            ResolvedAttachmentDiff::Known(known) => Self {
                kind: "known".to_string(),
                added: known
                    .added()
                    .iter()
                    .map(|reference| DesktopDocumentAttachmentLabelDto {
                        label: reference.reference().label().to_string(),
                        availability: attachment_availability(reference.availability()).to_string(),
                    })
                    .collect(),
                removed: known
                    .removed()
                    .iter()
                    .map(|reference| DesktopDocumentAttachmentLabelDto {
                        label: reference.reference().label().to_string(),
                        availability: attachment_availability(reference.availability()).to_string(),
                    })
                    .collect(),
                relabeled: known
                    .relabeled()
                    .iter()
                    .map(|change| DesktopDocumentAttachmentRelabelDto {
                        before_label: change.before_label().to_string(),
                        after_label: change.after_label().to_string(),
                        availability: attachment_availability(change.availability()).to_string(),
                    })
                    .collect(),
                unchanged_count: known.unchanged_count(),
            },
            ResolvedAttachmentDiff::LegacyUnknown => Self {
                kind: "legacy_unknown".to_string(),
                added: Vec::new(),
                removed: Vec::new(),
                relabeled: Vec::new(),
                unchanged_count: 0,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentAttachmentLabelDto {
    pub label: String,
    pub availability: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentAttachmentRelabelDto {
    pub before_label: String,
    pub after_label: String,
    pub availability: String,
}

const fn attachment_availability(
    value: cabinet_ports::asset_availability::AssetAvailability,
) -> &'static str {
    match value {
        cabinet_ports::asset_availability::AssetAvailability::Available => "available",
        cabinet_ports::asset_availability::AssetAvailability::Missing => "missing",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentTitleDeltaDto {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

impl DesktopDocumentTitleDeltaDto {
    fn from(delta: &AuthoritativeDocumentTitleDelta) -> Self {
        match delta {
            AuthoritativeDocumentTitleDelta::Unchanged => Self {
                kind: "unchanged".to_string(),
                before: None,
                after: None,
            },
            AuthoritativeDocumentTitleDelta::Changed { before, after } => Self {
                kind: "changed".to_string(),
                before: Some(before.clone()),
                after: Some(after.clone()),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentDiffHunkDto {
    pub old_start_line: usize,
    pub new_start_line: usize,
    pub added_count: usize,
    pub removed_count: usize,
    pub lines: Vec<DesktopDocumentDiffLineDto>,
}

impl DesktopDocumentDiffHunkDto {
    fn from(hunk: &cabinet_usecases::document_diff::DiffHunk) -> Self {
        Self {
            old_start_line: hunk.old_start_line(),
            new_start_line: hunk.new_start_line(),
            added_count: hunk.added_count(),
            removed_count: hunk.removed_count(),
            lines: hunk
                .lines()
                .iter()
                .map(DesktopDocumentDiffLineDto::from)
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentDiffLineDto {
    pub kind: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_line_number: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_line_number: Option<usize>,
}

impl DesktopDocumentDiffLineDto {
    fn from(line: &cabinet_usecases::document_diff::LineDiff) -> Self {
        Self {
            kind: match line.kind() {
                AuthoritativeLineDiffKind::Equal => "unchanged",
                AuthoritativeLineDiffKind::Added => "added",
                AuthoritativeLineDiffKind::Removed => "removed",
            }
            .to_string(),
            text: line.text().to_string(),
            old_line_number: line.old_line_number(),
            new_line_number: line.new_line_number(),
        }
    }
}

const fn diff_limit_reason(reason: AuthoritativeDiffLimitReason) -> &'static str {
    match reason {
        AuthoritativeDiffLimitReason::Bytes => "bytes",
        AuthoritativeDiffLimitReason::Lines => "lines",
        AuthoritativeDiffLimitReason::Hunks => "hunks",
    }
}

fn map_authoritative_diff_error(
    error: CompareAuthoritativeDocumentRevisionsError,
) -> DesktopDocumentDiffResponse {
    match error {
        CompareAuthoritativeDocumentRevisionsError::InvalidInput => {
            DesktopDocumentDiffResponse::failure("DOCUMENT_DIFF_INVALID_INPUT", false, false)
        }
        CompareAuthoritativeDocumentRevisionsError::NotFound => {
            DesktopDocumentDiffResponse::failure("DOCUMENT_DIFF_NOT_FOUND", false, false)
        }
        CompareAuthoritativeDocumentRevisionsError::StorageUnavailable => {
            DesktopDocumentDiffResponse::failure("DOCUMENT_DIFF_STORAGE_UNAVAILABLE", true, false)
        }
        CompareAuthoritativeDocumentRevisionsError::CorruptedData => {
            DesktopDocumentDiffResponse::failure("DOCUMENT_DIFF_CORRUPTED_DATA", false, true)
        }
    }
}

fn map_attachment_availability_error(
    error: ResolveAttachmentDiffAvailabilityError,
) -> DesktopDocumentDiffResponse {
    match error {
        ResolveAttachmentDiffAvailabilityError::InvalidInput => {
            DesktopDocumentDiffResponse::failure("DOCUMENT_DIFF_INVALID_INPUT", false, false)
        }
        ResolveAttachmentDiffAvailabilityError::StorageUnavailable => {
            DesktopDocumentDiffResponse::failure("DOCUMENT_DIFF_STORAGE_UNAVAILABLE", true, false)
        }
        ResolveAttachmentDiffAvailabilityError::CorruptedData => {
            DesktopDocumentDiffResponse::failure("DOCUMENT_DIFF_CORRUPTED_DATA", false, true)
        }
    }
}

fn map_authoritative_restore_preview_error(
    error: PreviewAuthoritativeDocumentRestoreError,
) -> DesktopDocumentAuthoringCommandResponse {
    match error {
        PreviewAuthoritativeDocumentRestoreError::InvalidInput => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_INVALID_INPUT",
                false,
            )
        }
        PreviewAuthoritativeDocumentRestoreError::NotFound => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_NOT_FOUND",
                false,
            )
        }
        PreviewAuthoritativeDocumentRestoreError::StorageUnavailable => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_STORAGE_UNAVAILABLE",
                true,
            )
        }
        PreviewAuthoritativeDocumentRestoreError::CorruptedData => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_RESTORE_CORRUPTED_DATA",
                false,
                true,
            )
        }
    }
}

fn map_restore_preview_availability_error(
    error: ResolveAttachmentDiffAvailabilityError,
) -> DesktopDocumentAuthoringCommandResponse {
    match error {
        ResolveAttachmentDiffAvailabilityError::InvalidInput => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_INVALID_INPUT",
                false,
            )
        }
        ResolveAttachmentDiffAvailabilityError::StorageUnavailable => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_STORAGE_UNAVAILABLE",
                true,
            )
        }
        ResolveAttachmentDiffAvailabilityError::CorruptedData => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_RESTORE_CORRUPTED_DATA",
                false,
                true,
            )
        }
    }
}

fn map_restore_target_preflight_error(
    error: RestoreTargetAssetPreflightError,
) -> DesktopDocumentAuthoringCommandResponse {
    match error {
        RestoreTargetAssetPreflightError::InvalidInput => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_INVALID_INPUT",
                false,
            )
        }
        RestoreTargetAssetPreflightError::StorageUnavailable => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_STORAGE_UNAVAILABLE",
                true,
            )
        }
        RestoreTargetAssetPreflightError::CorruptedData => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_RESTORE_CORRUPTED_DATA",
                false,
                true,
            )
        }
    }
}

fn map_restore_target_snapshot_error(
    error: VersionStoreError,
) -> DesktopDocumentAuthoringCommandResponse {
    match error {
        VersionStoreError::CorruptedHistory | VersionStoreError::MismatchedVersionSnapshot => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_RESTORE_CORRUPTED_DATA",
                false,
                true,
            )
        }
        _ => DesktopDocumentAuthoringCommandResponse::restore_failure(
            "DOCUMENT_RESTORE_STORAGE_UNAVAILABLE",
            true,
        ),
    }
}

fn map_restore_document_revision_error(
    error: RestoreDocumentRevisionError,
) -> DesktopDocumentAuthoringCommandResponse {
    match error {
        RestoreDocumentRevisionError::InvalidInput => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_INVALID_INPUT",
                false,
            )
        }
        RestoreDocumentRevisionError::NotFound => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_NOT_FOUND",
                false,
            )
        }
        RestoreDocumentRevisionError::MissingDependency => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_MISSING_DEPENDENCY",
                false,
            )
        }
        RestoreDocumentRevisionError::CommitConflict
        | RestoreDocumentRevisionError::OperationConflict => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_VERSION_CONFLICT",
                false,
            )
        }
        RestoreDocumentRevisionError::StorageUnavailable
        | RestoreDocumentRevisionError::FingerprintUnavailable
        | RestoreDocumentRevisionError::MetadataUnavailable
        | RestoreDocumentRevisionError::JournalUnavailable
        | RestoreDocumentRevisionError::CommitUnavailable => {
            DesktopDocumentAuthoringCommandResponse::restore_failure(
                "DOCUMENT_RESTORE_STORAGE_UNAVAILABLE",
                true,
            )
        }
        RestoreDocumentRevisionError::RecoveryRequired => {
            DesktopDocumentAuthoringCommandResponse::revision_failure(
                "DOCUMENT_RESTORE_RECOVERY_REQUIRED",
                true,
                true,
            )
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DesktopQuickCaptureSourceDto {
    GlobalShortcut,
    StatusBar,
}

impl DesktopQuickCaptureSourceDto {
    const fn into_domain(self) -> CaptureOrigin {
        match self {
            Self::GlobalShortcut => CaptureOrigin::GlobalShortcut,
            Self::StatusBar => CaptureOrigin::StatusBar,
        }
    }
}

/// Boundary request for an explicit user submission from the quick-capture window.
/// The text is accepted only here and is never included in a response or product log payload.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopQuickCaptureRequestDto {
    text: String,
    source: DesktopQuickCaptureSourceDto,
}

impl DesktopQuickCaptureRequestDto {
    pub fn new(text: &str, source: DesktopQuickCaptureSourceDto) -> Self {
        Self {
            text: text.to_string(),
            source,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopQuickCaptureResponse {
    pub ok: bool,
    pub error_code: Option<String>,
    pub retryable: bool,
}

/// Private quick-capture-window recovery payload. This is never registered as a public/MCP DTO
/// and is only returned to the capability-scoped capture WebView to restore its own draft.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopQuickCaptureDraftPrivateResponse {
    pub present: bool,
    pub text: Option<String>,
    pub retryable: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopQuickCaptureOpenPrivateResponse {
    pub document_id: Option<String>,
}

impl DesktopQuickCaptureResponse {
    const fn completed() -> Self {
        Self {
            ok: true,
            error_code: None,
            retryable: false,
        }
    }

    fn failed(error_code: &'static str, retryable: bool) -> Self {
        Self {
            ok: false,
            error_code: Some(error_code.to_string()),
            retryable,
        }
    }
}

pub struct DesktopQuickCaptureRuntime {
    app_data_root: PathBuf,
    state: Mutex<DesktopQuickCaptureState>,
}

struct DesktopQuickCaptureState {
    journal: LocalCaptureNoteStore,
    lifecycle: LocalCaptureNoteStore,
    metadata: LocalCaptureNoteStore,
    draft: LocalCaptureNoteStore,
    execution: LocalCaptureNoteExecutionRuntime,
    next_sequence: u64,
    last_completed_document: Option<DocumentId>,
}

impl DesktopQuickCaptureRuntime {
    pub fn new(app_data_root: PathBuf, max_body_bytes: usize) -> Result<Self, &'static str> {
        if max_body_bytes != CAPTURE_NOTE_MAX_BODY_BYTES {
            return Err("QUICK_CAPTURE_INVALID_BODY_POLICY");
        }
        let body_policy = DocumentBodyPolicy::new(max_body_bytes)
            .map_err(|_| "QUICK_CAPTURE_INVALID_BODY_POLICY")?;
        let store = LocalCaptureNoteStore::new(app_data_root.clone());
        Ok(Self {
            app_data_root: app_data_root.clone(),
            state: Mutex::new(DesktopQuickCaptureState {
                journal: store.clone(),
                lifecycle: store.clone(),
                metadata: store,
                draft: LocalCaptureNoteStore::new(app_data_root.clone()),
                execution: LocalCaptureNoteExecutionRuntime::new(app_data_root, body_policy),
                next_sequence: 0,
                last_completed_document: None,
            }),
        })
    }

    pub fn execute(&self, request: DesktopQuickCaptureRequestDto) -> DesktopQuickCaptureResponse {
        self.execute_with_stage_observer(request, |_| {})
    }

    /// Invokes the host's publication hook only after durable capture success and
    /// release of its Root→Doc admission and state mutex. The hook does not create
    /// another capture; the host dispatches existing queued projection work.
    pub fn execute_with_publication(
        &self,
        request: DesktopQuickCaptureRequestDto,
        publish: impl FnMut(&WorkspaceId, &DocumentId),
    ) -> DesktopQuickCaptureResponse {
        self.execute_with_observer_and_publication(request, |_| {}, publish)
    }

    fn execute_with_stage_observer(
        &self,
        request: DesktopQuickCaptureRequestDto,
        observe: impl FnMut(&'static str),
    ) -> DesktopQuickCaptureResponse {
        self.execute_with_observer_and_publication(request, observe, |_, _| {})
    }

    fn execute_with_observer_and_publication(
        &self,
        request: DesktopQuickCaptureRequestDto,
        mut observe: impl FnMut(&'static str),
        mut publish: impl FnMut(&WorkspaceId, &DocumentId),
    ) -> DesktopQuickCaptureResponse {
        if request.text.trim().is_empty() || request.text.len() > CAPTURE_NOTE_MAX_BODY_BYTES {
            return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_INVALID_INPUT", false);
        }
        if self.app_data_root.as_os_str().is_empty() {
            return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_RUNTIME_UNAVAILABLE", false);
        }
        let Ok(mut state) = self.state.lock() else {
            return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_RUNTIME_UNAVAILABLE", true);
        };
        let captured_at = match current_capture_timestamp() {
            Some(value) => value,
            None => {
                return DesktopQuickCaptureResponse::failed(
                    "QUICK_CAPTURE_RUNTIME_UNAVAILABLE",
                    true,
                );
            }
        };
        let body = match cabinet_domain::document::DocumentBody::new(
            &request.text,
            DocumentBodyPolicy::new(CAPTURE_NOTE_MAX_BODY_BYTES)
                .expect("constant capture body policy"),
        ) {
            Ok(body) => body,
            Err(_) => {
                return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_INVALID_INPUT", false);
            }
        };
        let facts = match state
            .draft
            .load_draft(&WorkspaceId::new("workspace-1").expect("constant workspace"))
        {
            Ok(Some(draft))
                if draft.body() == &body
                    && draft.facts().origin() == request.source.into_domain() =>
            {
                draft.facts().clone()
            }
            Ok(_) => {
                state.next_sequence = state.next_sequence.saturating_add(1);
                let identity = format!("quick-capture-{captured_at}-{}", state.next_sequence);
                match (
                    DocumentOperationId::new(&format!("operation-{identity}")),
                    DocumentId::new(&format!("document-{identity}")),
                    CaptureTimestamp::new(captured_at),
                ) {
                    (Ok(operation_id), Ok(document_id), Ok(captured_at)) => CaptureFacts::new(
                        operation_id,
                        document_id,
                        captured_at,
                        request.source.into_domain(),
                    ),
                    _ => {
                        return DesktopQuickCaptureResponse::failed(
                            "QUICK_CAPTURE_RUNTIME_UNAVAILABLE",
                            true,
                        );
                    }
                }
            }
            Err(_) => {
                return DesktopQuickCaptureResponse::failed(
                    "QUICK_CAPTURE_STORAGE_UNAVAILABLE",
                    true,
                );
            }
        };
        let workspace = WorkspaceId::new("workspace-1").expect("constant workspace");
        observe("prepare");
        if state
            .draft
            .save_draft(&workspace, CaptureNoteDraft::new(facts.clone(), body))
            .is_err()
        {
            return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_STORAGE_UNAVAILABLE", true);
        }
        observe("draft");
        // Private draft persistence is allowed on contention. Shared lifecycle and all
        // canonical/metadata/projection effects begin only after Root→Doc acquisition.
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let root_guard = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace,
            WorkspaceAssetMutationScope::Targets(&[]),
            &claims,
            &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
        ) {
            Ok(guard) => guard,
            Err(_) => {
                return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_RECOVERY_REQUIRED", true);
            }
        };
        let document_guard = match LocalDocumentMutationLock::new(self.app_data_root.clone())
            .acquire(&workspace, facts.document_id())
        {
            Ok(guard) => guard,
            Err(_) => {
                return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_RECOVERY_REQUIRED", true);
            }
        };
        let DesktopQuickCaptureState {
            journal,
            lifecycle,
            metadata,
            draft,
            execution,
            last_completed_document,
            ..
        } = &mut *state;
        let mut claimed_execution = match execution.with_guards(
            &document_guard,
            &root_guard,
            &claims,
            &workspace,
            &facts,
        ) {
            Ok(execution) => execution,
            Err(_) => {
                return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_RECOVERY_REQUIRED", true);
            }
        };
        observe("admission");
        let result = CaptureNoteUsecase::new().execute(
            CaptureNoteInput::new("workspace-1", facts.clone(), &request.text),
            journal,
            lifecycle,
            metadata,
            &mut claimed_execution,
        );
        observe("usecase");
        let response = match result {
            Ok(_) if draft.discard_draft(&workspace).is_ok() => {
                *last_completed_document = Some(facts.document_id().clone());
                DesktopQuickCaptureResponse::completed()
            }
            Ok(_) => DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_RECOVERY_REQUIRED", true),
            Err(error) => map_quick_capture_error(error),
        };
        observe("discard");
        drop(claimed_execution);
        drop(document_guard);
        drop(root_guard);
        drop(state);
        if response.ok {
            publish(&workspace, facts.document_id());
        }
        response
    }

    pub fn load_private_draft(&self) -> DesktopQuickCaptureDraftPrivateResponse {
        let Ok(state) = self.state.lock() else {
            return DesktopQuickCaptureDraftPrivateResponse {
                present: false,
                text: None,
                retryable: true,
            };
        };
        match state
            .draft
            .load_draft(&WorkspaceId::new("workspace-1").expect("constant workspace"))
        {
            Ok(Some(draft)) => DesktopQuickCaptureDraftPrivateResponse {
                present: true,
                text: Some(draft.body().as_str().to_string()),
                retryable: false,
            },
            Ok(None) => DesktopQuickCaptureDraftPrivateResponse {
                present: false,
                text: None,
                retryable: false,
            },
            Err(_) => DesktopQuickCaptureDraftPrivateResponse {
                present: false,
                text: None,
                retryable: true,
            },
        }
    }

    pub fn save_private_draft(
        &self,
        request: DesktopQuickCaptureRequestDto,
    ) -> DesktopQuickCaptureResponse {
        if request.text.trim().is_empty() || request.text.len() > CAPTURE_NOTE_MAX_BODY_BYTES {
            return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_INVALID_INPUT", false);
        }
        let Ok(mut state) = self.state.lock() else {
            return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_RUNTIME_UNAVAILABLE", true);
        };
        let workspace = WorkspaceId::new("workspace-1").expect("constant workspace");
        let body = match cabinet_domain::document::DocumentBody::new(
            &request.text,
            DocumentBodyPolicy::new(CAPTURE_NOTE_MAX_BODY_BYTES)
                .expect("constant capture body policy"),
        ) {
            Ok(body) => body,
            Err(_) => {
                return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_INVALID_INPUT", false);
            }
        };
        let facts = match state.draft.load_draft(&workspace) {
            Ok(Some(draft))
                if draft.body() == &body
                    && draft.facts().origin() == request.source.into_domain() =>
            {
                draft.facts().clone()
            }
            Ok(_) => {
                let Some(captured_at) = current_capture_timestamp() else {
                    return DesktopQuickCaptureResponse::failed(
                        "QUICK_CAPTURE_RUNTIME_UNAVAILABLE",
                        true,
                    );
                };
                state.next_sequence = state.next_sequence.saturating_add(1);
                let identity = format!("quick-capture-{captured_at}-{}", state.next_sequence);
                match (
                    DocumentOperationId::new(&format!("operation-{identity}")),
                    DocumentId::new(&format!("document-{identity}")),
                    CaptureTimestamp::new(captured_at),
                ) {
                    (Ok(operation_id), Ok(document_id), Ok(captured_at)) => CaptureFacts::new(
                        operation_id,
                        document_id,
                        captured_at,
                        request.source.into_domain(),
                    ),
                    _ => {
                        return DesktopQuickCaptureResponse::failed(
                            "QUICK_CAPTURE_RUNTIME_UNAVAILABLE",
                            true,
                        );
                    }
                }
            }
            Err(_) => {
                return DesktopQuickCaptureResponse::failed(
                    "QUICK_CAPTURE_STORAGE_UNAVAILABLE",
                    true,
                );
            }
        };
        match state
            .draft
            .save_draft(&workspace, CaptureNoteDraft::new(facts, body))
        {
            Ok(()) => DesktopQuickCaptureResponse::completed(),
            Err(_) => {
                DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_STORAGE_UNAVAILABLE", true)
            }
        }
    }

    pub fn discard_draft(&self) -> DesktopQuickCaptureResponse {
        let Ok(mut state) = self.state.lock() else {
            return DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_RUNTIME_UNAVAILABLE", true);
        };
        match state
            .draft
            .discard_draft(&WorkspaceId::new("workspace-1").expect("constant workspace"))
        {
            Ok(()) => DesktopQuickCaptureResponse::completed(),
            Err(_) => {
                DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_STORAGE_UNAVAILABLE", true)
            }
        }
    }

    pub fn has_completed_document_to_open(&self) -> bool {
        self.state
            .lock()
            .ok()
            .and_then(|state| state.last_completed_document.as_ref().map(|_| ()))
            .is_some()
    }

    pub fn take_private_completed_document(&self) -> DesktopQuickCaptureOpenPrivateResponse {
        let document_id = self
            .state
            .lock()
            .ok()
            .and_then(|mut state| state.last_completed_document.take())
            .map(|document| document.as_str().to_string());
        DesktopQuickCaptureOpenPrivateResponse { document_id }
    }
}

fn current_capture_timestamp() -> Option<i64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_millis()
        .try_into()
        .ok()
}

fn map_quick_capture_error(error: CaptureNoteError) -> DesktopQuickCaptureResponse {
    match error {
        CaptureNoteError::InvalidInput => {
            DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_INVALID_INPUT", false)
        }
        CaptureNoteError::OperationConflict => {
            DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_OPERATION_CONFLICT", false)
        }
        CaptureNoteError::JournalUnavailable => {
            DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_STORAGE_UNAVAILABLE", true)
        }
        CaptureNoteError::RecoveryRequired => {
            DesktopQuickCaptureResponse::failed("QUICK_CAPTURE_RECOVERY_REQUIRED", true)
        }
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopInboxQueryRequestDto {
    cursor: Option<String>,
    status: Option<String>,
    limit: usize,
}

impl DesktopInboxQueryRequestDto {
    pub fn new(cursor: Option<&str>, status: Option<&str>, limit: usize) -> Self {
        Self {
            cursor: cursor.map(str::to_string),
            status: status.map(str::to_string),
            limit,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopInboxQueryResponse {
    pub ok: bool,
    pub items: Vec<DesktopInboxItemDto>,
    pub next_cursor: Option<String>,
    pub error_code: Option<String>,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopInboxItemDto {
    pub completion_token: String,
    pub title: String,
    pub captured_at: i64,
    pub status: String,
}

pub struct DesktopInboxRuntime {
    app_data_root: PathBuf,
    state: Mutex<DesktopInboxState>,
}
struct DesktopInboxState {
    metadata: LocalCaptureNoteStore,
    pointers: LocalCurrentDocumentVersionPointer,
    documents: LocalDocumentRepository,
    versions: LocalVersionStore,
    tokens: HashMap<String, (DocumentId, u64)>,
    tokens_by_revision: HashMap<(String, u64), String>,
    next_token: u64,
}

impl DesktopInboxRuntime {
    pub fn new(app_data_root: PathBuf) -> Self {
        Self {
            app_data_root: app_data_root.clone(),
            state: Mutex::new(DesktopInboxState {
                metadata: LocalCaptureNoteStore::new(app_data_root.clone()),
                pointers: LocalCurrentDocumentVersionPointer::new(
                    app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
                ),
                documents: LocalDocumentRepository::new(app_data_root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT)),
                versions: LocalVersionStore::new(app_data_root.join(LOCAL_DOCUMENT_VERSION_ROOT)),
                tokens: HashMap::new(),
                tokens_by_revision: HashMap::new(),
                next_token: 0,
            }),
        }
    }

    pub fn execute(&self, request: DesktopInboxQueryRequestDto) -> DesktopInboxQueryResponse {
        let status = match request.status.as_deref() {
            None => None,
            Some("pending") => Some(CaptureInboxStatus::Pending),
            Some("processed") => Some(CaptureInboxStatus::Processed),
            Some(_) => return inbox_failure("INBOX_INVALID_INPUT", false),
        };
        let Ok(mut state) = self.state.lock() else {
            return inbox_failure("INBOX_UNAVAILABLE", true);
        };
        if self.app_data_root.as_os_str().is_empty() {
            return inbox_failure("INBOX_UNAVAILABLE", false);
        }
        // A missing Inbox index is rebuilt by the query adapter. Treat that
        // publication as a workspace writer, including its current-catalog read.
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let workspace = WorkspaceId::new("workspace-1").expect("constant workspace");
        let _lease = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace,
            WorkspaceAssetMutationScope::Targets(&[]),
            &claims,
            &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
        ) {
            Ok(lease) => lease,
            Err(error) => return inbox_failure(
                "INBOX_RECOVERY_REQUIRED", asset_mutation_guard_retryable(error),
            ),
        };
        match ListCurrentInboxUsecase::new().execute(
            ListInboxInput::new(
                "workspace-1",
                request.cursor.as_deref(),
                status,
                request.limit,
            ),
            &state.metadata,
            &state.documents,
            &state.pointers,
            &state.versions,
        ) {
            Ok(output) => DesktopInboxQueryResponse {
                ok: true,
                items: output
                    .items()
                    .iter()
                    .map(|current| {
                        let item = current.item();
                        let identity = (item.document_id().clone(), item.revision().as_u64());
                        let key = (item.document_id().as_str().to_string(), item.revision().as_u64());
                        let token = if let Some(token) = state.tokens_by_revision.get(&key) {
                            token.clone()
                        } else {
                            state.next_token += 1;
                            let token = format!("inbox-{}", state.next_token);
                            state.tokens.insert(token.clone(), identity.clone());
                            state.tokens_by_revision.insert(key, token.clone());
                            token
                        };
                        DesktopInboxItemDto {
                            completion_token: token,
                            title: current.title().as_str().to_string(),
                            captured_at: item.captured_at().as_unix_millis(),
                            status: match item.status() {
                                CaptureInboxStatus::Pending => "pending".to_string(),
                                CaptureInboxStatus::Processed => "processed".to_string(),
                            },
                        }
                    })
                    .collect(),
                next_cursor: output.next_cursor().map(str::to_string),
                error_code: None,
                retryable: false,
            },
            Err(error) => { let (code, retryable) = inbox_current_error(error); inbox_failure(code, retryable) },
        }
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopInboxCompletionRequestDto {
    completion_token: String,
}
impl DesktopInboxCompletionRequestDto {
    pub fn new(completion_token: &str) -> Self {
        Self {
            completion_token: completion_token.to_string(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopInboxOpenResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopInboxRuntime {
    pub fn open(&self, request: DesktopInboxCompletionRequestDto) -> DesktopInboxOpenResponse {
        let failure = |code: &str, retryable| DesktopInboxOpenResponse {
            ok: false, document_id: None, error_code: Some(code.to_string()), retryable,
        };
        let Ok(state) = self.state.lock() else { return failure("INBOX_UNAVAILABLE", true); };
        let Some((document, revision)) = state.tokens.get(&request.completion_token) else {
            return failure("INBOX_COMPLETION_TOKEN_INVALID", false);
        };
        if self.app_data_root.as_os_str().is_empty() { return failure("INBOX_UNAVAILABLE", false); }
        let workspace = WorkspaceId::new("workspace-1").expect("constant workspace");
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let _lease = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace, WorkspaceAssetMutationScope::Targets(&[]), &claims,
            &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
        ) {
            Ok(lease) => lease,
            Err(error) => return failure("INBOX_RECOVERY_REQUIRED", asset_mutation_guard_retryable(error)),
        };
        match ReadCurrentInboxDocumentUsecase::new().execute(
            CurrentInboxDocumentInput::new(workspace.as_str(), document.as_str(), *revision),
            &state.metadata, &state.documents, &state.pointers, &state.versions,
        ) {
            Ok(output) => DesktopInboxOpenResponse { ok: true,
                document_id: Some(output.document_id().as_str().to_string()), error_code: None, retryable: false },
            Err(error) => { let (code, retryable) = inbox_current_error(error); failure(code, retryable) },
        }
    }
}
fn inbox_current_error(error: CurrentInboxError) -> (&'static str, bool) {
    match error {
        CurrentInboxError::InvalidInput => ("INBOX_INVALID_INPUT", false),
        CurrentInboxError::NotFound => ("INBOX_NOT_FOUND", false),
        CurrentInboxError::StaleRevision => ("INBOX_STALE", false),
        CurrentInboxError::CacheLimitExceeded => ("INBOX_CACHE_LIMIT_EXCEEDED", false),
        CurrentInboxError::Unavailable => ("INBOX_UNAVAILABLE", true),
        CurrentInboxError::CorruptedData => ("INBOX_RECOVERY_REQUIRED", false),
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopInboxCompletionResponse {
    pub ok: bool,
    pub error_code: Option<String>,
    pub retryable: bool,
}
impl DesktopInboxRuntime {
    pub fn complete(
        &self,
        request: DesktopInboxCompletionRequestDto,
    ) -> DesktopInboxCompletionResponse {
        let Ok(mut state) = self.state.lock() else {
            return inbox_completion_failure("INBOX_UNAVAILABLE", true);
        };
        let Some((document, revision)) = state.tokens.get(&request.completion_token).cloned()
        else {
            return inbox_completion_failure("INBOX_COMPLETION_TOKEN_INVALID", false);
        };
        if self.app_data_root.as_os_str().is_empty() {
            return inbox_completion_failure("INBOX_UNAVAILABLE", false);
        }
        // Inbox metadata is part of workspace backup/rollback authority. Retain the
        // same-root lease through authoritative reload, replacement and token update.
        // No asset references change, so its reservation scope is explicitly empty.
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let workspace = WorkspaceId::new("workspace-1").expect("constant workspace");
        let _lease = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace,
            WorkspaceAssetMutationScope::Targets(&[]),
            &claims,
            &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
        ) {
            Ok(lease) => lease,
            Err(error) => return inbox_completion_failure(
                "INBOX_RECOVERY_REQUIRED", asset_mutation_guard_retryable(error),
            ),
        };
        if let Err(error) = ReadCurrentInboxDocumentUsecase::new().execute(
            CurrentInboxDocumentInput::new(workspace.as_str(), document.as_str(), revision),
            &state.metadata, &state.documents, &state.pointers, &state.versions,
        ) {
            let (code, retryable) = inbox_current_error(error);
            return inbox_completion_failure(code, retryable);
        }
        match CompleteInboxItemUsecase::new().execute(
            CompleteInboxItemInput::new("workspace-1", document.as_str(), revision),
            &mut state.metadata,
        ) {
            Ok(output) => {
                state.tokens_by_revision.remove(&(document.as_str().to_string(), revision));
                state.tokens_by_revision.insert((document.as_str().to_string(), output.revision().as_u64()), request.completion_token.clone());
                state.tokens.insert(
                    request.completion_token,
                    (document, output.revision().as_u64()),
                );
                DesktopInboxCompletionResponse {
                    ok: true,
                    error_code: None,
                    retryable: false,
                }
            }
            Err(CompleteInboxItemError::StaleRevision) => {
                inbox_completion_failure("INBOX_STALE", false)
            }
            Err(CompleteInboxItemError::MetadataUnavailable) => {
                inbox_completion_failure("INBOX_UNAVAILABLE", true)
            }
            Err(_) => inbox_completion_failure("INBOX_COMPLETION_UNAVAILABLE", false),
        }
    }
}
fn inbox_completion_failure(code: &'static str, retryable: bool) -> DesktopInboxCompletionResponse {
    DesktopInboxCompletionResponse {
        ok: false,
        error_code: Some(code.to_string()),
        retryable,
    }
}

fn inbox_failure(error_code: &'static str, retryable: bool) -> DesktopInboxQueryResponse {
    DesktopInboxQueryResponse {
        ok: false,
        items: Vec::new(),
        next_cursor: None,
        error_code: Some(error_code.to_string()),
        retryable,
    }
}

pub struct DesktopDocumentAuthoringRuntime {
    app_data_root: PathBuf,
    body_policy: DocumentBodyPolicy,
    executor: DocumentAuthoringCommandExecutor,
    mutation_lock: LocalDocumentMutationLock,
    state: Mutex<DesktopDocumentAuthoringState>,
    #[cfg(test)]
    after_authoritative_handoff: Mutex<Option<fn()>>,
    #[cfg(test)]
    after_restore_terminal: Mutex<Option<fn()>>,
}

struct DesktopDocumentAuthoringState {
    documents: LocalDocumentRepository,
    versions: LocalVersionStore,
    pointer: LocalCurrentDocumentVersionPointer,
    authoritative_versions: LocalVersionStore,
    authoritative_pointer: LocalCurrentDocumentVersionPointer,
    availability: LocalAssetAvailabilityResolver,
    resolve_availability: ResolveAttachmentDiffAvailabilityUsecase,
    restore_preflight: RestoreTargetAssetPreflightUsecase,
    restore: LocalRestoreDocumentRevisionRuntime,
    events: DesktopDocumentChangeSink,
    authoritative_events: DesktopDocumentChangeSink,
    product_log: DesktopDocumentProductLogSink,
}

impl DesktopDocumentAuthoringRuntime {
    /// Restore startup repair and its authoritative derived-work handoff retain the same
    /// Root→Doc leases. Busy, reserved, or incomplete effect scopes defer without mutation;
    /// their bounded batch result is not a certificate of workspace-wide recovery.
    pub fn new(app_data_root: PathBuf, max_body_bytes: usize) -> Result<Self, &'static str> {
        let body_policy = DocumentBodyPolicy::new(max_body_bytes)
            .map_err(|_| "DOCUMENT_AUTHORING_INVALID_BODY_POLICY")?;
        let versions = LocalVersionStore::with_body_policy(
            app_data_root.join("authoring-versions"),
            body_policy,
        );
        migrate_constructor_revision_metadata(&app_data_root, body_policy, "authoring-versions",
            "DOCUMENT_AUTHORING_REVISION_MIGRATION_FAILED")?;
        let mut authoritative_events = DesktopDocumentChangeSink::with_authoritative_body_policy(
            app_data_root.clone(),
            body_policy,
        );
        LocalRestoreProjectionRecoveryRuntime::new(app_data_root.clone(), body_policy)
            .recover_with_handoff(1000, |candidate, _lease| {
                authoritative_events
                    .publish_authoritative_updated(
                        candidate.workspace_id().as_str(),
                        candidate.document_id().as_str(),
                        candidate.version_id().as_str(),
                    )
                    .map_err(|_| {
                        cabinet_adapters::local_restore_projection_recovery_runtime::LocalRestoreProjectionRecoveryError::RecoveryRequired
                    })
            })
            .map_err(|_| "DOCUMENT_RESTORE_STARTUP_RECOVERY_FAILED")?;
        Ok(Self {
            executor: DocumentAuthoringCommandExecutor::new(body_policy),
            app_data_root: app_data_root.clone(),
            body_policy,
            mutation_lock: LocalDocumentMutationLock::new(app_data_root.clone()),
            #[cfg(test)]
            after_authoritative_handoff: Mutex::new(None),
            #[cfg(test)]
            after_restore_terminal: Mutex::new(None),
            state: Mutex::new(DesktopDocumentAuthoringState {
                documents: LocalDocumentRepository::with_body_policy(
                    app_data_root.join("authoring-current"),
                    body_policy,
                ),
                versions,
                pointer: LocalCurrentDocumentVersionPointer::new(
                    app_data_root.join("authoring-current-version"),
                ),
                authoritative_versions: LocalVersionStore::with_body_policy(
                    app_data_root.join(LOCAL_DOCUMENT_VERSION_ROOT),
                    body_policy,
                ),
                authoritative_pointer: LocalCurrentDocumentVersionPointer::new(
                    app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
                ),
                availability: LocalAssetAvailabilityResolver::new(app_data_root.clone()),
                resolve_availability: ResolveAttachmentDiffAvailabilityUsecase::new(),
                restore_preflight: RestoreTargetAssetPreflightUsecase::new(),
                restore: LocalRestoreDocumentRevisionRuntime::new(
                    app_data_root.clone(),
                    body_policy,
                ),
                events: DesktopDocumentChangeSink::with_body_policy(
                    app_data_root.clone(),
                    body_policy,
                ),
                authoritative_events,
                product_log: DesktopDocumentProductLogSink::default(),
            }),
        })
    }

    /// Mutations retain Root→Doc authority. Current reads acquire neither lease and
    /// prefer canonical committed identity with live-current/body readback; incomplete
    /// canonical evidence is recovery-required, never a private-history fallback.
    /// Legacy fallback additionally requires absent canonical history, checked in one page.
    pub fn execute(
        &self,
        request: DesktopDocumentAuthoringRequestDto,
    ) -> DesktopDocumentAuthoringCommandResponse {
        // Mutating authoring commands retain Root before Doc; reads acquire neither Root.
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let workspace_guard = match &request {
            DesktopDocumentAuthoringRequestDto::Create { workspace_id, .. }
            | DesktopDocumentAuthoringRequestDto::Update { workspace_id, .. }
            | DesktopDocumentAuthoringRequestDto::Rename { workspace_id, .. } => {
                let Ok(workspace) = WorkspaceId::new(workspace_id) else {
                    return DesktopDocumentAuthoringCommandResponse::restore_failure(
                        "DOCUMENT_AUTHORING_INVALID_INPUT", false,
                    );
                };
                if self.app_data_root.as_os_str().is_empty() {
                    return DesktopDocumentAuthoringCommandResponse::restore_failure(
                        "DOCUMENT_AUTHORING_INVALID_INPUT", false,
                    );
                }
                match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
                    &workspace,
                    WorkspaceAssetMutationScope::Targets(&[]),
                    &claims,
                    &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
                ) {
                    Ok(guard) => Some(guard),
                    Err(_) => {
                        return DesktopDocumentAuthoringCommandResponse::restore_failure(
                            "DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true,
                        );
                    }
                }
            }
            DesktopDocumentAuthoringRequestDto::Restore { workspace_id, .. } => {
                let Ok(workspace) = WorkspaceId::new(workspace_id) else {
                    return DesktopDocumentAuthoringCommandResponse::restore_failure(
                        "DOCUMENT_RESTORE_INVALID_INPUT",
                        false,
                    );
                };
                match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
                    &workspace,
                    WorkspaceAssetMutationScope::Targets(&[]),
                    &claims,
                    &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
                ) {
                    Ok(guard) => Some(guard),
                    Err(_) => {
                        return DesktopDocumentAuthoringCommandResponse::restore_failure(
                            "DOCUMENT_RESTORE_RECOVERY_REQUIRED",
                            true,
                        );
                    }
                }
            }
            _ => None,
        };
        let direct_mutation_identity = match &request {
            DesktopDocumentAuthoringRequestDto::Create {
                workspace_id,
                document_id,
                ..
            }
            | DesktopDocumentAuthoringRequestDto::Update {
                workspace_id,
                document_id,
                ..
            }
            | DesktopDocumentAuthoringRequestDto::Rename {
                workspace_id,
                document_id,
                ..
            }
            | DesktopDocumentAuthoringRequestDto::Restore {
                workspace_id,
                document_id,
                ..
            } => Some((workspace_id.as_str(), document_id.as_str())),
            _ => None,
        };
        let mutation_guard = direct_mutation_identity.and_then(|(workspace_id, document_id)| {
            let workspace = WorkspaceId::new(workspace_id).ok()?;
            let document = DocumentId::new(document_id).ok()?;
            Some((workspace, document))
        });
        let mutation_guard = match mutation_guard {
            Some((workspace, document)) => {
                match self.mutation_lock.acquire(&workspace, &document) {
                    Ok(guard) => Some(guard),
                    Err(_) => {
                        return DesktopDocumentAuthoringCommandResponse::restore_failure(
                            "DOCUMENT_AUTHORING_STORAGE_UNAVAILABLE",
                            true,
                        );
                    }
                }
            }
            None => None,
        };
        let legacy_authority = LocalLegacyDocumentMutationAuthority::new(self.app_data_root.clone(), self.body_policy);
        let legacy_identity = match &request {
            DesktopDocumentAuthoringRequestDto::Create { workspace_id, document_id, .. } =>
                Some((workspace_id.as_str(), document_id.as_str(), None)),
            DesktopDocumentAuthoringRequestDto::Update { workspace_id, document_id, expected_version_id, .. } =>
                Some((workspace_id.as_str(), document_id.as_str(), Some(expected_version_id.as_str()))),
            DesktopDocumentAuthoringRequestDto::Rename { workspace_id, document_id, current_version_id, .. } =>
                Some((workspace_id.as_str(), document_id.as_str(), Some(current_version_id.as_str()))),
            _ => None,
        };
        let legacy_authorization = match legacy_identity {
            Some((workspace, document, expected)) => {
                let (Ok(workspace), Ok(document), Some(doc_guard), Some(root_guard)) = (
                    WorkspaceId::new(workspace), DocumentId::new(document), mutation_guard.as_ref(), workspace_guard.as_ref(),
                ) else {
                    return DesktopDocumentAuthoringCommandResponse::restore_failure("DOCUMENT_AUTHORING_INVALID_INPUT", false);
                };
                let expected = match expected.map(VersionId::new).transpose() {
                    Ok(expected) => expected,
                    Err(_) => return DesktopDocumentAuthoringCommandResponse::restore_failure("DOCUMENT_AUTHORING_INVALID_INPUT", false),
                };
                let candidate = match &request {
                    DesktopDocumentAuthoringRequestDto::Create { version_id, .. }
                    | DesktopDocumentAuthoringRequestDto::Update { version_id, .. } => {
                        match VersionId::new(version_id) {
                            Ok(version) => Some(version),
                            Err(_) => return DesktopDocumentAuthoringCommandResponse::restore_failure("DOCUMENT_AUTHORING_INVALID_INPUT", false),
                        }
                    }
                    _ => None,
                };
                let authorized = match candidate.as_ref() {
                    Some(candidate) => legacy_authority.authorize_revision(&workspace, &document,
                        expected.as_ref(), candidate, doc_guard, root_guard, &claims),
                    None => legacy_authority.authorize(&workspace, &document,
                        expected.as_ref(), doc_guard, root_guard, &claims),
                };
                match authorized {
                    Ok(proof) => Some(proof),
                    Err(LegacyDocumentMutationAuthorityError::Conflict) => return DesktopDocumentAuthoringCommandResponse::restore_failure("DOCUMENT_AUTHORING_VERSION_CONFLICT", false),
                    Err(_) => return DesktopDocumentAuthoringCommandResponse::restore_failure("DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true),
                }
            }
            None => None,
        };
        let Ok(mut state) = self.state.lock() else {
            return DesktopDocumentAuthoringCommandResponse::runtime_unavailable();
        };
        let DesktopDocumentAuthoringState {
            documents,
            versions,
            pointer,
            authoritative_versions,
            authoritative_pointer,
            availability,
            resolve_availability,
            restore_preflight,
            restore,
            events,
            authoritative_events,
            product_log,
        } = &mut *state;

        let response = match request {
            DesktopDocumentAuthoringRequestDto::Create { workspace_id, document_id, path, body,
                version_id, snapshot_ref, author, summary } => {
                publish_legacy_compatibility_revision(legacy_authorization.as_ref(), &workspace_id,
                    &document_id, CanonicalLegacyRevisionInput::new(&path, &body, None, &version_id,
                        &snapshot_ref, &author, &summary), true, authoritative_events, product_log)
            }
            DesktopDocumentAuthoringRequestDto::Update { workspace_id, document_id, body,
                expected_version_id, version_id, snapshot_ref, author, summary } => {
                let (Ok(workspace), Ok(document)) = (WorkspaceId::new(&workspace_id), DocumentId::new(&document_id)) else {
                    return DesktopDocumentAuthoringCommandResponse::restore_failure("DOCUMENT_AUTHORING_INVALID_INPUT", false);
                };
                let current = match documents.get_current_by_id(&workspace, &document) {
                    Ok(Some(current)) => current,
                    Ok(None) => return DesktopDocumentAuthoringCommandResponse::restore_failure("DOCUMENT_AUTHORING_NOT_FOUND", false),
                    Err(_) => return DesktopDocumentAuthoringCommandResponse::restore_failure("DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true),
                };
                publish_legacy_compatibility_revision(legacy_authorization.as_ref(), &workspace_id,
                    &document_id, CanonicalLegacyRevisionInput::new(current.path().as_str(), &body,
                        Some(&expected_version_id), &version_id, &snapshot_ref, &author, &summary),
                    false, authoritative_events, product_log)
            }
            DesktopDocumentAuthoringRequestDto::GetCurrent { workspace_id, document_id } => {
                let (Ok(workspace), Ok(document)) = (
                    WorkspaceId::new(&workspace_id), DocumentId::new(&document_id),
                ) else {
                    return DesktopDocumentAuthoringCommandResponse::restore_failure(
                        "DOCUMENT_AUTHORING_INVALID_INPUT", false,
                    );
                };
                // Canonical presence owns this read. Corruption or an incomplete canonical
                // publication must never fall back to an obsolete private version.
                match authoritative_pointer.load_current_version(&workspace, &document) {
                    Ok(Some(expected)) => {
                        let current = match documents.get_current_by_id(&workspace, &document) {
                            Ok(Some(current)) => current,
                            Ok(None) => return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                "DOCUMENT_AUTHORING_NOT_FOUND", false,
                            ),
                            Err(_) => return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                "DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true,
                            ),
                        };
                        let committed = match GetAuthoritativeDocumentRevisionUsecase::new().execute(
                            GetAuthoritativeDocumentRevisionInput::current(&workspace_id, &document_id),
                            authoritative_pointer, authoritative_versions,
                        ) {
                            Ok(committed) => committed,
                            Err(_) => return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                "DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true,
                            ),
                        };
                        let record = committed.record();
                        if record.version_id() != &expected
                            || record.snapshot().body() != current.body()
                            || authoritative_pointer.load_current_version(&workspace, &document)
                                .ok().flatten().as_ref() != Some(&expected)
                        {
                            return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                "DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true,
                            );
                        }
                        DesktopDocumentAuthoringCommandResponse::success(
                            DocumentAuthoringCommandResult::Current {
                                document_id,
                                title: current.metadata().title().as_str().to_string(),
                                path: current.path().as_str().to_string(),
                                body: record.snapshot().body().as_str().to_string(),
                                current_version_id: expected.as_str().to_string(),
                            },
                        )
                    }
                    Ok(None) => {
                        // Absence of a pointer alone does not prove a pre-migration profile.
                        // Inspect one history entry only, never the complete version history.
                        match documents.get_current_by_id(&workspace, &document) {
                            Ok(Some(_)) => {}
                            Ok(None) => return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                "DOCUMENT_AUTHORING_NOT_FOUND", false,
                            ),
                            Err(_) => return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                "DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true,
                            ),
                        }
                        match HistoryPageRequest::first(1).and_then(|page| {
                            authoritative_versions.list_history(&workspace, &document, page)
                        }) {
                            Ok(page) if page.entries().is_empty() => {}
                            _ => return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                "DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true,
                            ),
                        }
                        match self.executor.execute(
                            DocumentAuthoringCommandRequest::GetCurrent { workspace_id, document_id },
                            documents, versions, pointer, events, product_log,
                        ) {
                            Ok(result) => DesktopDocumentAuthoringCommandResponse::success(result),
                            Err(failure) => DesktopDocumentAuthoringCommandResponse::failure(failure),
                        }
                    }
                    Err(_) => DesktopDocumentAuthoringCommandResponse::restore_failure(
                        "DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true,
                    ),
                }
            }
            DesktopDocumentAuthoringRequestDto::Rename {
                workspace_id,
                document_id,
                current_version_id,
                title,
                path,
            } => {
                let Ok(workspace) = WorkspaceId::new(&workspace_id) else {
                    return DesktopDocumentAuthoringCommandResponse::restore_failure(
                        "DOCUMENT_AUTHORING_INVALID_INPUT",
                        false,
                    );
                };
                let Ok(document) = DocumentId::new(&document_id) else {
                    return DesktopDocumentAuthoringCommandResponse::restore_failure(
                        "DOCUMENT_AUTHORING_INVALID_INPUT",
                        false,
                    );
                };
                let Ok(expected_version) = VersionId::new(&current_version_id) else {
                    return DesktopDocumentAuthoringCommandResponse::restore_failure(
                        "DOCUMENT_AUTHORING_INVALID_INPUT",
                        false,
                    );
                };
                let current_version = authoritative_pointer.load_current_version(&workspace, &document)
                    .and_then(|canonical| match canonical {
                        Some(version) => Ok(Some(version)),
                        None => pointer.load_current_version(&workspace, &document),
                    });
                match current_version {
                    Ok(Some(current)) if current == expected_version => {}
                    Ok(_) => {
                        return DesktopDocumentAuthoringCommandResponse::restore_failure(
                            "DOCUMENT_AUTHORING_VERSION_CONFLICT",
                            false,
                        );
                    }
                    Err(_) => {
                        return DesktopDocumentAuthoringCommandResponse::restore_failure(
                            "DOCUMENT_AUTHORING_STORAGE_UNAVAILABLE",
                            true,
                        );
                    }
                }
                match RenameDocumentUsecase::new().execute(
                    RenameDocumentInput::new(
                        &workspace_id,
                        &document_id,
                        &current_version_id,
                        &title,
                        &path,
                    ),
                    documents,
                    authoritative_events,
                    product_log,
                ) {
                    Ok(output) => {
                        if authoritative_events.last_error_code.is_some() {
                            product_log.write_product(CreateDocumentProductEvent::UsecaseFailed {
                                error_code: "DOCUMENT_AUTHORING_RECOVERY_REQUIRED",
                            });
                            return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                "DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true,
                            );
                        }
                        DesktopDocumentAuthoringCommandResponse::success_data(DesktopDocumentAuthoringDataDto::renamed(
                            output.document_id().as_str(),
                            &current_version_id,
                            output.title().as_str(),
                            output.path().as_str(),
                        ))
                    },
                    Err(error) => DesktopDocumentAuthoringCommandResponse::restore_failure(
                        match error.code() {
                            "document.invalid_input" => "DOCUMENT_AUTHORING_INVALID_INPUT",
                            "document.not_found" => "DOCUMENT_AUTHORING_NOT_FOUND",
                            _ => "DOCUMENT_AUTHORING_STORAGE_UNAVAILABLE",
                        },
                        error.code() == "document.storage_unavailable",
                    ),
                }
            }
            DesktopDocumentAuthoringRequestDto::GetHistory {
                workspace_id,
                document_id,
                limit,
            } => {
                let canonical = GetDocumentHistoryUsecase::new().execute(
                    GetDocumentHistoryInput::new(
                        &workspace_id,
                        &document_id,
                        None,
                        usize::from(limit),
                    ),
                    authoritative_versions,
                );
                let result = match canonical {
                    Ok(output) if output.page().entries().is_empty() => GetDocumentHistoryUsecase::new().execute(
                        GetDocumentHistoryInput::new(&workspace_id, &document_id, None, usize::from(limit)), versions,
                    ),
                    result => result,
                };
                match result {
                    Ok(output) => {
                        match DesktopDocumentAuthoringDataDto::history(&document_id, output.page())
                        {
                            Ok(data) => DesktopDocumentAuthoringCommandResponse::success_data(data),
                            Err(error_code) => {
                                DesktopDocumentAuthoringCommandResponse::restore_failure(
                                    error_code, false,
                                )
                            }
                        }
                    }
                    Err(_) => DesktopDocumentAuthoringCommandResponse::restore_failure(
                        "DOCUMENT_RESTORE_STORAGE_UNAVAILABLE",
                        true,
                    ),
                }
            }
            DesktopDocumentAuthoringRequestDto::GetVersion {
                workspace_id,
                document_id,
                version_id,
            } => {
                let canonical = GetDocumentVersionUsecase::new().execute(
                    GetDocumentVersionInput::new(&workspace_id, &document_id, &version_id),
                    authoritative_versions,
                );
                let result = match canonical {
                    Err(error) if error.code() == "document.version_not_found" => GetDocumentVersionUsecase::new().execute(
                        GetDocumentVersionInput::new(&workspace_id, &document_id, &version_id), versions,
                    ),
                    result => result,
                };
                match result {
                    Ok(output) => DesktopDocumentAuthoringCommandResponse::success_data(
                        DesktopDocumentAuthoringDataDto::version(
                            &document_id,
                            &version_id,
                            output.snapshot().body().as_str(),
                        ),
                    ),
                    Err(_) => DesktopDocumentAuthoringCommandResponse::restore_failure(
                        "DOCUMENT_RESTORE_NOT_FOUND",
                        false,
                    ),
                }
            }
            DesktopDocumentAuthoringRequestDto::PreviewRestore {
                workspace_id,
                document_id,
                target_version_id,
            } => {
                let result = PreviewAuthoritativeDocumentRestoreUsecase::new().execute(
                    PreviewAuthoritativeDocumentRestoreInput::new(
                        &workspace_id,
                        &document_id,
                        &target_version_id,
                    ),
                    authoritative_pointer,
                    authoritative_versions,
                );
                match result {
                    Ok(output) => {
                        let workspace = match WorkspaceId::new(&workspace_id) {
                            Ok(value) => value,
                            Err(_) => {
                                return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                    "DOCUMENT_RESTORE_INVALID_INPUT",
                                    false,
                                );
                            }
                        };
                        let document = match DocumentId::new(&document_id) {
                            Ok(value) => value,
                            Err(_) => {
                                return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                    "DOCUMENT_RESTORE_INVALID_INPUT",
                                    false,
                                );
                            }
                        };
                        let target_version = match VersionId::new(&target_version_id) {
                            Ok(value) => value,
                            Err(_) => {
                                return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                    "DOCUMENT_RESTORE_INVALID_INPUT",
                                    false,
                                );
                            }
                        };
                        let target_snapshot = match authoritative_versions.get_version_snapshot(
                            &workspace,
                            &document,
                            &target_version,
                        ) {
                            Ok(Some(snapshot)) => snapshot,
                            Ok(None) => {
                                return DesktopDocumentAuthoringCommandResponse::restore_failure(
                                    "DOCUMENT_RESTORE_NOT_FOUND",
                                    false,
                                );
                            }
                            Err(error) => return map_restore_target_snapshot_error(error),
                        };
                        let preflight = match restore_preflight.execute(
                            RestoreTargetAssetPreflightInput::new(
                                &workspace_id,
                                target_snapshot.attachment_state().clone(),
                            ),
                            availability,
                        ) {
                            Ok(value) => value,
                            Err(error) => return map_restore_target_preflight_error(error),
                        };
                        let missing_asset_labels = match preflight {
                            RestoreTargetAssetPreflightOutcome::BlockedMissingAssets(missing) => {
                                missing
                                    .into_iter()
                                    .map(|reference| reference.label().to_string())
                                    .collect::<Vec<_>>()
                            }
                            RestoreTargetAssetPreflightOutcome::Available
                            | RestoreTargetAssetPreflightOutcome::LegacyPreserved => Vec::new(),
                        };
                        let attachments = match resolve_availability.execute(
                            ResolveAttachmentDiffAvailabilityInput::new(
                                &workspace_id,
                                output.attachment_diff().clone(),
                            ),
                            availability,
                        ) {
                            Ok(attachments) => attachments,
                            Err(error) => return map_restore_preview_availability_error(error),
                        };
                        let lines = match output.computation() {
                            AuthoritativeDiffComputation::Complete(result) => result.lines(),
                            AuthoritativeDiffComputation::TooLarge(_) => &[],
                        };
                        let diff = DesktopDocumentDiffDataDto::from(
                            output.expected_current_version_id().as_str(),
                            output.target_version_id().as_str(),
                            output.computation(),
                            &attachments,
                        );
                        DesktopDocumentAuthoringCommandResponse::success_data(
                            DesktopDocumentAuthoringDataDto::restore_preview(
                                &document_id,
                                output.target_version_id().as_str(),
                                output.expected_current_version_id().as_str(),
                                output.can_restore() && missing_asset_labels.is_empty(),
                                missing_asset_labels,
                                lines,
                                diff,
                            ),
                        )
                    }
                    Err(error) => map_authoritative_restore_preview_error(error),
                }
            }
            DesktopDocumentAuthoringRequestDto::Restore {
                operation_id,
                workspace_id,
                document_id,
                target_version_id,
                expected_current_version_id,
                author,
                summary,
            } => {
                let input = RestoreDocumentRevisionInput::new(
                    &operation_id,
                    &workspace_id,
                    &document_id,
                    &target_version_id,
                    &expected_current_version_id,
                    &author,
                    &summary,
                );
                let result = match (mutation_guard.as_ref(), workspace_guard.as_ref()) {
                    (Some(guard), Some(workspace_guard)) => restore
                        .execute_with_logger_and_handoff_with_guards(
                            input,
                            product_log,
                            guard,
                            workspace_guard,
                            &claims,
                            |workspace_id, document_id, version_id| {
                                let handoff = authoritative_events
                                    .publish_authoritative_updated(
                                        workspace_id.as_str(),
                                        document_id.as_str(),
                                        version_id.as_str(),
                                    )
                                    .map_err(|_| ());
                                #[cfg(test)]
                                if handoff.is_ok() {
                                    self.run_after_authoritative_handoff_test_hook();
                                }
                                handoff
                            },
                        ),
                    _ => Err(RestoreDocumentRevisionError::InvalidInput),
                };
                match result {
                    Ok(output) => {
                        #[cfg(test)]
                        self.run_after_restore_terminal_test_hook();
                        product_log.write_restore_product(RestoreProductEvent::Completed);
                        DesktopDocumentAuthoringCommandResponse::success_data(
                            DesktopDocumentAuthoringDataDto::restored(
                                &document_id,
                                output.version_id().as_str(),
                                output.revision_number().value(),
                            ),
                        )
                    }
                    Err(error) => map_restore_document_revision_error(error),
                }
            }
        };
        if let Some(proof) = legacy_authorization.as_ref().filter(|_| response.ok) {
            let verified = response.data.as_ref().and_then(|data| {
                let version = VersionId::new(&data.current_version_id).ok()?;
                proof.verify_current(&version, data.title.as_deref(), data.path.as_deref()).ok()
            });
            if verified.is_none() {
                return DesktopDocumentAuthoringCommandResponse::revision_failure(
                    "DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true, true,
                );
            }
        }
        response
    }

    pub fn product_event_count(&self) -> usize {
        self.state
            .lock()
            .map(|state| state.product_log.event_count)
            .unwrap_or(0)
    }

    pub fn restore_product_event_names(&self) -> Vec<&'static str> {
        self.state
            .lock()
            .map(|state| state.product_log.restore_event_names.clone())
            .unwrap_or_default()
    }

    #[cfg(test)]
    fn run_after_authoritative_handoff_test_hook(&self) {
        let Ok(mut hook) = self.after_authoritative_handoff.lock() else {
            return;
        };
        if let Some(hook) = hook.take() {
            hook();
        }
    }

    #[cfg(test)]
    fn run_after_restore_terminal_test_hook(&self) {
        let Ok(mut hook) = self.after_restore_terminal.lock() else {
            return;
        };
        if let Some(hook) = hook.take() {
            hook();
        }
    }
}

// Startup may defer only common claim contention or an active reservation, without
// changing version metadata. Runtime availability is not a migration completion receipt;
// corrupt history/authority remains an explicit startup error, and a later construction retries.
fn migrate_constructor_revision_metadata(
    root: &Path, policy: DocumentBodyPolicy, version_root: &str, error_code: &'static str,
) -> Result<(), &'static str> {
    match LocalDocumentStoreMigration::new(root.to_owned(), policy).migrate_revision_numbers(version_root) {
        Ok(_) | Err(LocalDocumentStoreMigrationError::Conflict) => Ok(()),
        Err(_) => Err(error_code),
    }
}

// Canonical publication and authoritative derived handoff borrow the outer Root→Doc
// proof; a failed handoff is recoverable with the same immutable client-version request.
fn publish_legacy_compatibility_revision(
    proof: Option<&AuthorizedLegacyDocumentMutation<'_, '_>>,
    workspace: &str, document: &str, input: CanonicalLegacyRevisionInput, created: bool,
    events: &mut DesktopDocumentChangeSink, logger: &mut DesktopDocumentProductLogSink,
) -> DesktopDocumentAuthoringCommandResponse {
    let Some(proof) = proof else {
        return DesktopDocumentAuthoringCommandResponse::restore_failure("DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true);
    };
    let version = match proof.publish_revision(input) {
        Ok(version) => version,
        Err(error) => return DesktopDocumentAuthoringCommandResponse::restore_failure(match error {
            LegacyDocumentMutationAuthorityError::InvalidInput => "DOCUMENT_AUTHORING_INVALID_INPUT",
            LegacyDocumentMutationAuthorityError::Conflict => "DOCUMENT_AUTHORING_VERSION_CONFLICT",
            _ => "DOCUMENT_AUTHORING_RECOVERY_REQUIRED",
        }, matches!(error, LegacyDocumentMutationAuthorityError::RecoveryRequired)),
    };
    let handoff = if created {
        events.publish_authoritative_created(workspace, document, version.as_str())
    } else {
        events.publish_authoritative_updated(workspace, document, version.as_str())
    };
    if handoff.is_err() {
        logger.write_product(CreateDocumentProductEvent::UsecaseFailed {
            error_code: "DOCUMENT_AUTHORING_RECOVERY_REQUIRED",
        });
        return DesktopDocumentAuthoringCommandResponse::restore_failure("DOCUMENT_AUTHORING_RECOVERY_REQUIRED", true);
    }
    let result = if created {
        logger.write_product(CreateDocumentProductEvent::DocumentCreated { document_id: document.into() });
        DocumentAuthoringCommandResult::Created { document_id: document.into(), current_version_id: version.as_str().into() }
    } else {
        logger.write_product(CreateDocumentProductEvent::DocumentUpdated { document_id: document.into(), version_id: version.as_str().into() });
        DocumentAuthoringCommandResult::Updated { document_id: document.into(), current_version_id: version.as_str().into() }
    };
    DesktopDocumentAuthoringCommandResponse::success(result)
}

#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum DesktopDocumentAuthoringRequestDto {
    Create {
        workspace_id: String,
        document_id: String,
        path: String,
        body: String,
        version_id: String,
        snapshot_ref: String,
        author: String,
        summary: String,
    },
    Update {
        workspace_id: String,
        document_id: String,
        body: String,
        expected_version_id: String,
        version_id: String,
        snapshot_ref: String,
        author: String,
        summary: String,
    },
    Rename {
        workspace_id: String,
        document_id: String,
        current_version_id: String,
        title: String,
        path: String,
    },
    GetCurrent {
        workspace_id: String,
        document_id: String,
    },
    GetHistory {
        workspace_id: String,
        document_id: String,
        limit: u16,
    },
    GetVersion {
        workspace_id: String,
        document_id: String,
        version_id: String,
    },
    PreviewRestore {
        workspace_id: String,
        document_id: String,
        target_version_id: String,
    },
    Restore {
        operation_id: String,
        workspace_id: String,
        document_id: String,
        target_version_id: String,
        expected_current_version_id: String,
        author: String,
        summary: String,
    },
}

impl From<DesktopDocumentAuthoringRequestDto> for DocumentAuthoringCommandRequest {
    fn from(request: DesktopDocumentAuthoringRequestDto) -> Self {
        match request {
            DesktopDocumentAuthoringRequestDto::Create {
                workspace_id,
                document_id,
                path,
                body,
                version_id,
                snapshot_ref,
                author,
                summary,
            } => Self::Create {
                workspace_id,
                document_id,
                path,
                body,
                version_id,
                snapshot_ref,
                author,
                summary,
            },
            DesktopDocumentAuthoringRequestDto::Update {
                workspace_id,
                document_id,
                body,
                expected_version_id,
                version_id,
                snapshot_ref,
                author,
                summary,
            } => Self::Update {
                workspace_id,
                document_id,
                body,
                expected_version_id,
                version_id,
                snapshot_ref,
                author,
                summary,
            },
            DesktopDocumentAuthoringRequestDto::GetCurrent {
                workspace_id,
                document_id,
            } => Self::GetCurrent {
                workspace_id,
                document_id,
            },
            DesktopDocumentAuthoringRequestDto::Rename { .. } => {
                unreachable!("rename requests are handled before authoring executor")
            }
            _ => unreachable!("history and restore requests are handled before authoring executor"),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentAuthoringCommandResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopDocumentAuthoringDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
    pub repair_required: bool,
}

impl std::fmt::Debug for DesktopDocumentAuthoringCommandResponse {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DesktopDocumentAuthoringCommandResponse")
            .field("ok", &self.ok)
            .field(
                "data_kind",
                &self.data.as_ref().map(|data| data.kind.as_str()),
            )
            .field(
                "document_id",
                &self.data.as_ref().map(|data| data.document_id.as_str()),
            )
            .field(
                "current_version_id",
                &self
                    .data
                    .as_ref()
                    .map(|data| data.current_version_id.as_str()),
            )
            .field("error_code", &self.error_code)
            .field("retryable", &self.retryable)
            .field("repair_required", &self.repair_required)
            .finish()
    }
}

impl DesktopDocumentAuthoringCommandResponse {
    fn success(result: DocumentAuthoringCommandResult) -> Self {
        Self {
            ok: true,
            data: Some(result.into()),
            error_code: None,
            retryable: false,
            repair_required: false,
        }
    }

    fn failure(failure: DocumentAuthoringCommandFailure) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(failure.error_code.to_string()),
            retryable: failure.retryable,
            repair_required: failure.repair_required,
        }
    }

    fn runtime_unavailable() -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some("DOCUMENT_AUTHORING_RUNTIME_UNAVAILABLE".to_string()),
            retryable: true,
            repair_required: false,
        }
    }

    fn success_data(data: DesktopDocumentAuthoringDataDto) -> Self {
        Self {
            ok: true,
            data: Some(data),
            error_code: None,
            retryable: false,
            repair_required: false,
        }
    }

    fn restore_failure(error_code: &str, retryable: bool) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error_code.to_string()),
            retryable,
            repair_required: false,
        }
    }

    fn revision_failure(error_code: &str, retryable: bool, repair_required: bool) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error_code.to_string()),
            retryable,
            repair_required,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentAuthoringDataDto {
    pub kind: String,
    pub document_id: String,
    pub current_version_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<DesktopDocumentHistoryEntryDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_version_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_current_version_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_restore: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restore_diff: Option<DesktopDocumentDiffDataDto>,
    pub missing_asset_labels: Vec<String>,
    pub lines: Vec<DesktopRestoreDiffLineDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restored_version_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision_number: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub final_state: Option<String>,
}

impl From<DocumentAuthoringCommandResult> for DesktopDocumentAuthoringDataDto {
    fn from(result: DocumentAuthoringCommandResult) -> Self {
        match result {
            DocumentAuthoringCommandResult::Created {
                document_id,
                current_version_id,
            } => Self::without_content("created", document_id, current_version_id),
            DocumentAuthoringCommandResult::Updated {
                document_id,
                current_version_id,
            } => Self::without_content("updated", document_id, current_version_id),
            DocumentAuthoringCommandResult::Current {
                document_id,
                title,
                path,
                body,
                current_version_id,
            } => Self {
                kind: "current".to_string(),
                document_id,
                current_version_id,
                title: Some(title),
                path: Some(path),
                body: Some(body),
                entries: Vec::new(),
                version_id: None,
                target_version_id: None,
                expected_current_version_id: None,
                can_restore: None,
                restore_diff: None,
                missing_asset_labels: Vec::new(),
                lines: Vec::new(),
                restored_version_id: None,
                revision_number: None,
                final_state: None,
            },
        }
    }
}

impl DesktopDocumentAuthoringDataDto {
    fn renamed(document_id: &str, current_version_id: &str, title: &str, path: &str) -> Self {
        Self {
            kind: "renamed".to_string(),
            document_id: document_id.to_string(),
            current_version_id: current_version_id.to_string(),
            title: Some(title.to_string()),
            path: Some(path.to_string()),
            body: None,
            entries: Vec::new(),
            version_id: None,
            target_version_id: None,
            expected_current_version_id: None,
            can_restore: None,
            restore_diff: None,
            missing_asset_labels: Vec::new(),
            lines: Vec::new(),
            restored_version_id: None,
            revision_number: None,
            final_state: None,
        }
    }

    fn without_content(kind: &str, document_id: String, current_version_id: String) -> Self {
        Self {
            kind: kind.to_string(),
            document_id,
            current_version_id,
            title: None,
            path: None,
            body: None,
            entries: Vec::new(),
            version_id: None,
            target_version_id: None,
            expected_current_version_id: None,
            can_restore: None,
            restore_diff: None,
            missing_asset_labels: Vec::new(),
            lines: Vec::new(),
            restored_version_id: None,
            revision_number: None,
            final_state: None,
        }
    }

    fn history(document_id: &str, page: &HistoryPage) -> Result<Self, &'static str> {
        let entries = page
            .entries()
            .iter()
            .map(|entry| {
                let revision_number = entry
                    .revision_number()
                    .ok_or("DOCUMENT_HISTORY_REVISION_UNAVAILABLE")?;
                Ok(DesktopDocumentHistoryEntryDto {
                    revision_number: revision_number.value(),
                    version_id: entry.version_id().as_str().to_string(),
                    summary: entry.summary().as_str().to_string(),
                    author: entry.author().as_str().to_string(),
                    created_at: entry
                        .created_at_epoch_ms()
                        .map(|value| value.to_string())
                        .unwrap_or_default(),
                })
            })
            .collect::<Result<Vec<_>, &'static str>>()?;
        Ok(Self {
            kind: "history".to_string(),
            document_id: document_id.to_string(),
            current_version_id: String::new(),
            title: None,
            path: None,
            body: None,
            entries,
            version_id: None,
            target_version_id: None,
            expected_current_version_id: None,
            can_restore: None,
            restore_diff: None,
            missing_asset_labels: Vec::new(),
            lines: Vec::new(),
            restored_version_id: None,
            revision_number: None,
            final_state: None,
        })
    }

    fn version(document_id: &str, version_id: &str, body: &str) -> Self {
        Self {
            kind: "version".to_string(),
            document_id: document_id.to_string(),
            current_version_id: String::new(),
            title: None,
            path: None,
            body: Some(body.to_string()),
            entries: Vec::new(),
            version_id: Some(version_id.to_string()),
            target_version_id: None,
            expected_current_version_id: None,
            can_restore: None,
            restore_diff: None,
            missing_asset_labels: Vec::new(),
            lines: Vec::new(),
            restored_version_id: None,
            revision_number: None,
            final_state: None,
        }
    }

    fn restore_preview(
        document_id: &str,
        target_version_id: &str,
        expected_current_version_id: &str,
        can_restore: bool,
        missing_asset_labels: Vec<String>,
        lines: &[LineDiff],
        restore_diff: DesktopDocumentDiffDataDto,
    ) -> Self {
        Self {
            kind: "restore_preview".to_string(),
            document_id: document_id.to_string(),
            current_version_id: String::new(),
            title: None,
            path: None,
            body: None,
            entries: Vec::new(),
            version_id: None,
            target_version_id: Some(target_version_id.to_string()),
            expected_current_version_id: Some(expected_current_version_id.to_string()),
            can_restore: Some(can_restore),
            restore_diff: Some(restore_diff),
            missing_asset_labels,
            lines: lines
                .iter()
                .map(|line| DesktopRestoreDiffLineDto {
                    kind: match line.kind() {
                        LineDiffKind::Equal => "unchanged".to_string(),
                        LineDiffKind::Removed => "removed".to_string(),
                        LineDiffKind::Added => "added".to_string(),
                    },
                    text: line.text().to_string(),
                })
                .collect(),
            restored_version_id: None,
            revision_number: None,
            final_state: None,
        }
    }

    fn restored(document_id: &str, restored_version_id: &str, revision_number: u64) -> Self {
        Self {
            kind: "restored".to_string(),
            document_id: document_id.to_string(),
            current_version_id: restored_version_id.to_string(),
            title: None,
            path: None,
            body: None,
            entries: Vec::new(),
            version_id: None,
            target_version_id: None,
            expected_current_version_id: None,
            can_restore: None,
            restore_diff: None,
            missing_asset_labels: Vec::new(),
            lines: Vec::new(),
            restored_version_id: Some(restored_version_id.to_string()),
            revision_number: Some(revision_number),
            final_state: Some("Completed".to_string()),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentHistoryEntryDto {
    pub revision_number: u64,
    pub version_id: String,
    pub summary: String,
    pub author: String,
    pub created_at: String,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopRestoreDiffLineDto {
    pub kind: String,
    pub text: String,
}

struct DesktopDocumentChangeSink {
    event_count: usize,
    repository: DurableProjectionWorkRepository,
    catalog: DurableDocumentLinkCatalog,
    links: DurableLocalLinkIndex,
    pointer: LocalCurrentDocumentVersionPointer,
    documents: LocalDocumentRepository,
    home: LocalWorkspaceHomeProjectionStore,
    last_error_code: Option<&'static str>,
}

struct DesktopProjectionWorkClock;

impl ProjectionWorkClock for DesktopProjectionWorkClock {
    fn now_epoch_ms(&self) -> Result<u64, ProjectionWorkClockError> {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| ProjectionWorkClockError::InvalidTime)?
            .as_millis()
            .try_into()
            .map_err(|_| ProjectionWorkClockError::InvalidTime)
    }
}

impl DesktopDocumentChangeSink {
    #[cfg(test)]
    fn new(app_data_root: PathBuf) -> Self {
        Self::with_body_policy(
            app_data_root,
            DocumentBodyPolicy::new(10 * 1024 * 1024).expect("valid desktop body policy"),
        )
    }

    fn with_body_policy(app_data_root: PathBuf, body_policy: DocumentBodyPolicy) -> Self {
        Self::with_pointer_root(app_data_root, body_policy, "authoring-current-version")
    }

    fn with_authoritative_body_policy(
        app_data_root: PathBuf,
        body_policy: DocumentBodyPolicy,
    ) -> Self {
        Self::with_pointer_root(app_data_root, body_policy, LOCAL_DOCUMENT_POINTER_ROOT)
    }

    fn with_pointer_root(
        app_data_root: PathBuf,
        body_policy: DocumentBodyPolicy,
        pointer_root: &str,
    ) -> Self {
        Self {
            event_count: 0,
            repository: DurableProjectionWorkRepository::new(app_data_root.clone()),
            catalog: DurableDocumentLinkCatalog::new(app_data_root.clone()),
            links: DurableLocalLinkIndex::new(app_data_root.clone()),
            pointer: LocalCurrentDocumentVersionPointer::new(app_data_root.join(pointer_root)),
            documents: LocalDocumentRepository::with_body_policy(
                app_data_root.join("authoring-current"),
                body_policy,
            ),
            home: LocalWorkspaceHomeProjectionStore::new(app_data_root),
            last_error_code: None,
        }
    }

    fn publish_authoritative_created(
        &mut self,
        workspace_id: &str,
        document_id: &str,
        version_id: &str,
    ) -> Result<(), &'static str> {
        let workspace =
            WorkspaceId::new(workspace_id).map_err(|_| "DOCUMENT_REVISION_INVALID_INPUT")?;
        let document =
            DocumentId::new(document_id).map_err(|_| "DOCUMENT_REVISION_INVALID_INPUT")?;
        let current = self
            .documents
            .get_current_by_id(&workspace, &document)
            .map_err(|_| "DOCUMENT_REVISION_RECOVERY_REQUIRED")?
            .ok_or("DOCUMENT_REVISION_RECOVERY_REQUIRED")?;
        let event = DocumentChangeEvent::DocumentCreated {
            workspace_id: workspace_id.to_string(),
            document_id: document_id.to_string(),
            version_id: version_id.to_string(),
            title: current.metadata().title().as_str().to_string(),
            path: current.path().as_str().to_string(),
        };
        self.publish_checked(event)
    }

    fn publish_authoritative_updated(
        &mut self,
        workspace_id: &str,
        document_id: &str,
        version_id: &str,
    ) -> Result<(), &'static str> {
        let workspace =
            WorkspaceId::new(workspace_id).map_err(|_| "DOCUMENT_REVISION_INVALID_INPUT")?;
        let document =
            DocumentId::new(document_id).map_err(|_| "DOCUMENT_REVISION_INVALID_INPUT")?;
        let current = self
            .documents
            .get_current_by_id(&workspace, &document)
            .map_err(|_| "DOCUMENT_REVISION_RECOVERY_REQUIRED")?
            .ok_or("DOCUMENT_REVISION_RECOVERY_REQUIRED")?;
        self.publish_checked(DocumentChangeEvent::DocumentUpdated {
            workspace_id: workspace_id.to_string(),
            document_id: document_id.to_string(),
            version_id: version_id.to_string(),
            title: current.metadata().title().as_str().to_string(),
            path: current.path().as_str().to_string(),
        })
    }

    fn publish_checked(&mut self, event: DocumentChangeEvent) -> Result<(), &'static str> {
        self.publish(event);
        match self.last_error_code {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

impl DocumentChangeEventPublisher for DesktopDocumentChangeSink {
    fn publish(&mut self, event: DocumentChangeEvent) {
        self.event_count += 1;
        let home_error = UpdateWorkspaceHomeProjectionUsecase::new(100)
            .expect("valid desktop home projection capacity")
            .execute(event.clone(), &self.documents, &mut self.home)
            .err()
            .map(|error| error.code());
        let catalog_error = ApplyDocumentLinkCatalogChangeUsecase::new()
            .execute(&event, &mut self.catalog)
            .err()
            .map(|error| error.code());
        let fanout_error = ReindexReferenceDependentsUsecase::new()
            .execute(&event, &self.links, &self.pointer, &mut self.repository)
            .err()
            .map(|error| error.code());
        let projection_error = EnqueueProjectionWorkUsecase::new()
            .execute(event, &DesktopProjectionWorkClock, &mut self.repository)
            .err()
            .map(|error| error.code());
        self.last_error_code = home_error
            .or(catalog_error)
            .or(fanout_error)
            .or(projection_error);
    }
}

#[derive(Default)]
struct DesktopDocumentProductLogSink {
    event_count: usize,
    last_error_code: Option<&'static str>,
    restore_event_names: Vec<&'static str>,
}

#[derive(Debug, Clone)]
pub struct DesktopAssetImportSelectionRuntime {
    app_data_root: PathBuf,
    local_workspace_id: String,
    chunk_bytes: usize,
    document_body_policy: DocumentBodyPolicy,
    source: Arc<Mutex<LocalAssetImportSource>>,
    next_handle: Arc<Mutex<u64>>,
    next_operation: Arc<Mutex<u64>>,
    operation_prefix: u128,
}

/// Bridges reservation and canonical metadata admission to the publisher port.
/// The borrowed outer lease remains live through every downstream import effect.
/// Metadata aliases or corrupt present records fail before original publication.
struct ReservedAssetImportPublisher<'a, 'claim> {
    publisher: LocalContentAddressedAssetPublisher,
    metadata: DurableAssetMetadataCatalog,
    lease: &'a WorkspaceAssetMutationGuard<'claim>,
    operations: DurableAssetOriginalDeletionOperationRepository,
    guard_failure: Option<WorkspaceAssetMutationGuardError>,
}
impl cabinet_ports::asset_object_publisher::AssetObjectPublisher
    for ReservedAssetImportPublisher<'_, '_>
{
    fn publish(
        &mut self,
        workspace: &WorkspaceId,
        operation: &AssetImportOperationId,
        expected_size: u64,
    ) -> Result<
        cabinet_ports::asset_object_publisher::PublishedAssetObject,
        cabinet_ports::asset_object_publisher::AssetObjectPublishError,
    > {
        use cabinet_ports::asset_object_publisher::AssetObjectPublishError;
        if self.lease.workspace_id() != workspace {
            self.guard_failure = Some(WorkspaceAssetMutationGuardError::InvalidScope);
            return Err(AssetObjectPublishError::Conflict);
        }
        let prepared = self
            .publisher
            .prepare(workspace, operation, expected_size)?;
        if let Err(error) = self.lease.authorize_scope(
            WorkspaceAssetMutationScope::Targets(std::slice::from_ref(prepared.asset_id())),
            &self.operations,
        ) {
            self.guard_failure = Some(error);
            return Err(AssetObjectPublishError::Conflict);
        }
        // Namespace plus any present record must be authoritative before object effects.
        self.metadata.get(workspace, prepared.asset_id())
            .map_err(|error| match error {
                cabinet_ports::asset_metadata_catalog::AssetMetadataCatalogError::StorageUnavailable => AssetObjectPublishError::StorageUnavailable,
                _ => AssetObjectPublishError::Conflict,
            })?;
        self.publisher.publish_prepared(prepared)
    }
}

impl DesktopAssetImportSelectionRuntime {
    pub fn new(max_chunk_bytes: usize) -> Result<Self, &'static str> {
        Self::with_app_data_root(PathBuf::new(), "workspace-1", max_chunk_bytes)
    }

    pub fn with_app_data_root(
        app_data_root: PathBuf,
        local_workspace_id: &str,
        max_chunk_bytes: usize,
    ) -> Result<Self, &'static str> {
        Self::with_app_data_root_and_body_policy(
            app_data_root,
            local_workspace_id,
            max_chunk_bytes,
            DocumentBodyPolicy::new(10 * 1024 * 1024)
                .map_err(|_| "asset_import.invalid_body_policy")?,
        )
    }

    /// Discovers a bounded startup import batch on this root. Every cleanup reload and
    /// mutation uses a same-root common workspace lease; reserved/busy/incomplete targets
    /// remain retryable without blocking startup. Complete Document/archived Canvas counts
    /// preserve referenced metadata. Discovery completion is not workspace-wide recovery proof.
    pub fn with_app_data_root_and_body_policy(
        app_data_root: PathBuf,
        local_workspace_id: &str,
        max_chunk_bytes: usize,
        document_body_policy: DocumentBodyPolicy,
    ) -> Result<Self, &'static str> {
        let config =
            LocalAssetImportSourceConfig::new(max_chunk_bytes).map_err(|error| error.code())?;
        WorkspaceId::new(local_workspace_id).map_err(|_| "asset_import.invalid_workspace")?;
        if !app_data_root.as_os_str().is_empty() {
            let mut operations = DurableAssetImportOperationRepository::new(app_data_root.clone());
            let mut staging = LocalAssetStagingWriter::new(app_data_root.clone());
            let mut metadata = DurableAssetMetadataCatalog::new(app_data_root.clone());
            let references =
                cabinet_adapters::local_current_asset_reference_reader::LocalCurrentAssetReferenceReader::new(
                    app_data_root.clone(),
                );
            let claims = LocalWorkspaceMutationClaim::new(app_data_root.clone());
            let deletions =
                DurableAssetOriginalDeletionOperationRepository::new(app_data_root.clone());
            let mut logger = DesktopAssetImportProductLogSink::default();
            RecoverAssetImportsUsecase::new()
                .execute(
                    RecoverAssetImportsInput::new(local_workspace_id, 500)
                        .map_err(|error| error.code())?,
                    &mut operations,
                    &mut staging,
                    &mut metadata,
                    &references,
                    &claims,
                    &deletions,
                    &mut logger,
                )
                .map_err(|error| error.code())?;
        }
        let operation_prefix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        Ok(Self {
            app_data_root,
            local_workspace_id: local_workspace_id.to_string(),
            chunk_bytes: max_chunk_bytes,
            document_body_policy,
            source: Arc::new(Mutex::new(LocalAssetImportSource::new(config))),
            next_handle: Arc::new(Mutex::new(0)),
            next_operation: Arc::new(Mutex::new(0)),
            operation_prefix,
        })
    }

    pub fn register_selected_paths(
        &self,
        paths: Vec<PathBuf>,
    ) -> DesktopAssetImportSelectionResponse {
        if paths.is_empty() {
            return DesktopAssetImportSelectionResponse::success(true, Vec::new());
        }
        let mut source = match self.source.lock() {
            Ok(source) => source,
            Err(_) => {
                return DesktopAssetImportSelectionResponse::failure(
                    "asset_import.read_unavailable",
                );
            }
        };
        let mut sequence = match self.next_handle.lock() {
            Ok(sequence) => sequence,
            Err(_) => {
                return DesktopAssetImportSelectionResponse::failure(
                    "asset_import.read_unavailable",
                );
            }
        };
        let mut files = Vec::with_capacity(paths.len());
        for path in paths {
            *sequence = sequence.saturating_add(1);
            let handle = match AssetImportHandle::new(&format!("picker:{}", *sequence)) {
                Ok(handle) => handle,
                Err(_) => {
                    return DesktopAssetImportSelectionResponse::failure(
                        "asset_import.invalid_handle",
                    );
                }
            };
            let descriptor = match source.register_selected_file(handle, &path) {
                Ok(descriptor) => descriptor,
                Err(error) => return DesktopAssetImportSelectionResponse::failure(error.code()),
            };
            files.push(DesktopAssetImportDescriptorDto {
                handle: descriptor.handle().as_str().to_string(),
                file_name: descriptor.file_name().as_str().to_string(),
                media_type: descriptor.media_type().as_str().to_string(),
                byte_size: descriptor.byte_size(),
            });
        }
        DesktopAssetImportSelectionResponse::success(false, files)
    }

    pub fn prepare_inline_image_import(
        &self,
        request: DesktopInlineImageAssetImportRequestDto,
    ) -> Result<DesktopRevisionGuardedAssetImportRequestDto, DesktopAssetImportResponse> {
        if request.workspace_id != self.local_workspace_id {
            return Err(DesktopAssetImportResponse::failure(
                "asset_import.workspace_scope_mismatch",
                false,
            ));
        }
        if !request.media_type.starts_with("image/") {
            return Err(DesktopAssetImportResponse::failure(
                "asset_import.unsupported_inline_image",
                false,
            ));
        }
        if request.file_name.trim().is_empty() || request.label.trim().is_empty() {
            return Err(DesktopAssetImportResponse::failure(
                "asset_import.invalid_inline_image",
                false,
            ));
        }
        let bytes = match BASE64.decode(request.data_base64.as_bytes()) {
            Ok(value) if !value.is_empty() => value,
            _ => {
                return Err(DesktopAssetImportResponse::failure(
                    "asset_import.invalid_inline_image",
                    false,
                ));
            }
        };
        let handle = match self.next_inline_handle() {
            Ok(value) => value,
            Err(code) => return Err(DesktopAssetImportResponse::failure(code, true)),
        };
        {
            let mut source = match self.source.lock() {
                Ok(value) => value,
                Err(_) => {
                    return Err(DesktopAssetImportResponse::failure(
                        "asset_import.runtime_unavailable",
                        true,
                    ));
                }
            };
            if let Err(error) = source.register_inline_bytes(
                handle.clone(),
                &request.file_name,
                &request.media_type,
                bytes,
            ) {
                return Err(DesktopAssetImportResponse::failure(error.code(), false));
            }
        }
        Ok(DesktopRevisionGuardedAssetImportRequestDto {
            import: DesktopAssetImportRequestDto {
                workspace_id: request.workspace_id,
                document_id: request.document_id,
                handle: handle.as_str().to_string(),
                label: request.label,
            },
            attachment_operation_id: request.attachment_operation_id,
            expected_current_version_token: request.expected_current_version_token,
        })
    }

    pub fn import(&self, request: DesktopAssetImportRequestDto) -> DesktopAssetImportResponse {
        let started = self.start(request.clone());
        match started.operation_id.as_deref() {
            Some(operation_id) => self.run_started(request, operation_id),
            None => started,
        }
    }

    pub fn import_revision_guarded(
        &self,
        request: DesktopRevisionGuardedAssetImportRequestDto,
    ) -> DesktopAssetImportResponse {
        let started = self.start_revision_guarded(&request);
        if started.state.as_deref() != Some("selected") {
            return started;
        }
        match started.operation_id.as_deref() {
            Some(operation_id) => self.run_started_revision_guarded(request, operation_id),
            None => started,
        }
    }

    pub fn start_revision_guarded(
        &self,
        request: &DesktopRevisionGuardedAssetImportRequestDto,
    ) -> DesktopAssetImportResponse {
        if DocumentOperationId::new(&request.attachment_operation_id).is_err()
            || VersionId::new(&request.expected_current_version_token).is_err()
        {
            return DesktopAssetImportResponse::failure(
                "asset_import.invalid_revision_guard",
                false,
            );
        }
        self.start_with_operation_id(request.import.clone(), &request.attachment_operation_id)
    }

    pub fn start(&self, request: DesktopAssetImportRequestDto) -> DesktopAssetImportResponse {
        let operation_id = match self.next_operation_id() {
            Ok(value) => value,
            Err(code) => return DesktopAssetImportResponse::failure(code, true),
        };
        self.start_with_operation_id(request, &operation_id)
    }

    fn start_with_operation_id(
        &self,
        request: DesktopAssetImportRequestDto,
        operation_id: &str,
    ) -> DesktopAssetImportResponse {
        if request.workspace_id != self.local_workspace_id {
            return DesktopAssetImportResponse::failure(
                "asset_import.workspace_scope_mismatch",
                false,
            );
        }
        let operation_id_value = match AssetImportOperationId::new(operation_id) {
            Ok(value) => value,
            Err(_) => {
                return DesktopAssetImportResponse::failure("asset_import.invalid_input", false);
            }
        };
        if let Err(error) = ImportAssetInput::new(
            &request.workspace_id,
            &request.document_id,
            operation_id_value.as_str(),
            &request.handle,
            &request.label,
            self.chunk_bytes,
        ) {
            return DesktopAssetImportResponse::failure(error.code(), false);
        }
        let source = match self.source.lock() {
            Ok(value) => value,
            Err(_) => {
                return DesktopAssetImportResponse::failure(
                    "asset_import.runtime_unavailable",
                    true,
                );
            }
        };
        let handle = match AssetImportHandle::new(&request.handle) {
            Ok(value) => value,
            Err(_) => {
                return DesktopAssetImportResponse::failure("asset_import.invalid_handle", false);
            }
        };
        let descriptor = match source.describe(&handle) {
            Ok(value) => value,
            Err(error) => return DesktopAssetImportResponse::failure(error.code(), false),
        };
        drop(source);
        let operation = match AssetImportOperation::new(
            operation_id_value,
            WorkspaceId::new(&request.workspace_id).expect("validated workspace"),
            DocumentId::new(&request.document_id).expect("validated document"),
            descriptor.byte_size(),
        ) {
            Ok(value) => value,
            Err(_) => {
                return DesktopAssetImportResponse::failure("asset_import.invalid_input", false);
            }
        };
        let mut operations = DurableAssetImportOperationRepository::new(self.app_data_root.clone());
        match operations.create(operation) {
            Ok(AssetImportOperationCreateOutcome::Created) => {
                DesktopAssetImportResponse::accepted(operation_id)
            }
            Ok(AssetImportOperationCreateOutcome::AlreadyExists) => {
                let id = AssetImportOperationId::new(operation_id).expect("validated operation id");
                match operations.get(&id) {
                    Ok(Some(existing))
                        if existing.workspace_id().as_str() == request.workspace_id
                            && existing.document_id().as_str() == request.document_id
                            && existing.total_bytes() == descriptor.byte_size() =>
                    {
                        if existing.state() == AssetImportState::Completed {
                            match existing.asset_id() {
                                Some(asset_id) => DesktopAssetImportResponse::completed(
                                    operation_id,
                                    asset_id.as_str(),
                                ),
                                None => DesktopAssetImportResponse::failure(
                                    "asset_import.operation_result_unavailable",
                                    false,
                                ),
                            }
                        } else if existing.state() == AssetImportState::RecoveryRequired {
                            DesktopAssetImportResponse::accepted(operation_id)
                        } else {
                            DesktopAssetImportResponse::operation(&existing)
                        }
                    }
                    Ok(_) => DesktopAssetImportResponse::failure(
                        "asset_import.operation_conflict",
                        false,
                    ),
                    Err(error) => DesktopAssetImportResponse::failure(error.code(), true),
                }
            }
            Err(error) => DesktopAssetImportResponse::failure(error.code(), true),
        }
    }

    pub fn run_started(
        &self,
        request: DesktopAssetImportRequestDto,
        operation_id: &str,
    ) -> DesktopAssetImportResponse {
        if request.workspace_id != self.local_workspace_id {
            return DesktopAssetImportResponse::failure(
                "asset_import.workspace_scope_mismatch",
                false,
            );
        }
        if self.app_data_root.as_os_str().is_empty() {
            return DesktopAssetImportResponse::failure("asset_import.runtime_unavailable", false);
        }
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let workspace = match WorkspaceId::new(&request.workspace_id) {
            Ok(workspace) => workspace,
            Err(_) => {
                return DesktopAssetImportResponse::failure("asset_import.invalid_input", false);
            }
        };
        let lease = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace,
            WorkspaceAssetMutationScope::Targets(&[]),
            &claims,
            &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
        ) {
            Ok(lease) => lease,
            Err(error) => {
                return DesktopAssetImportResponse::failure(
                    error.code(),
                    asset_mutation_guard_retryable(error),
                );
            }
        };
        let document = match DocumentId::new(&request.document_id) {
            Ok(document) => document,
            Err(_) => {
                return DesktopAssetImportResponse::failure("asset_import.invalid_input", false);
            }
        };
        let document_lock = LocalDocumentMutationLock::new(self.app_data_root.clone());
        let _document_guard = match document_lock.acquire(&workspace, &document) {
            Ok(guard) => guard,
            Err(_) => {
                return DesktopAssetImportResponse::failure(
                    "asset_import.runtime_unavailable",
                    true,
                );
            }
        };
        if let Err(error) =
            self.authorize_import_document_scope(&workspace, &document, None, &lease)
        {
            return error;
        }
        let mut associations = DurableAssetAssociationCatalog::new(self.app_data_root.clone());
        self.run_started_with_linker(request, operation_id, &mut associations, &lease)
    }

    pub fn run_started_revision_guarded(
        &self,
        request: DesktopRevisionGuardedAssetImportRequestDto,
        operation_id: &str,
    ) -> DesktopAssetImportResponse {
        if request.import.workspace_id != self.local_workspace_id {
            return DesktopAssetImportResponse::failure(
                "asset_import.workspace_scope_mismatch",
                false,
            );
        }
        if self.app_data_root.as_os_str().is_empty() {
            return DesktopAssetImportResponse::failure("asset_import.runtime_unavailable", false);
        }
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let workspace = match WorkspaceId::new(&request.import.workspace_id) {
            Ok(workspace) => workspace,
            Err(_) => {
                return DesktopAssetImportResponse::failure("asset_import.invalid_input", false);
            }
        };
        let lease = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace,
            WorkspaceAssetMutationScope::Targets(&[]),
            &claims,
            &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
        ) {
            Ok(lease) => lease,
            Err(error) => {
                return DesktopAssetImportResponse::failure(
                    error.code(),
                    asset_mutation_guard_retryable(error),
                );
            }
        };
        let document = match DocumentId::new(&request.import.document_id) {
            Ok(document) => document,
            Err(_) => {
                return DesktopAssetImportResponse::failure("asset_import.invalid_input", false);
            }
        };
        let document_lock = LocalDocumentMutationLock::new(self.app_data_root.clone());
        let document_guard = match document_lock.acquire(&workspace, &document) {
            Ok(guard) => guard,
            Err(_) => {
                return DesktopAssetImportResponse::failure(
                    "asset_import.runtime_unavailable",
                    true,
                );
            }
        };
        let baseline = match self.authorize_import_document_scope(
            &workspace,
            &document,
            Some(&request.expected_current_version_token),
            &lease,
        ) {
            Ok(baseline) => baseline,
            Err(error) => return error,
        };
        let mut linker = LocalImportedAssetDocumentRevisionLinker::new(
            LocalMutateDocumentAttachmentsRuntime::new(
                self.app_data_root.clone(),
                self.document_body_policy,
            ),
            &request.attachment_operation_id,
            &request.expected_current_version_token,
            "local-user",
            "첨부 파일 가져오기",
        )
        .with_guards(&document_guard, &lease, baseline);
        self.run_started_with_linker(request.import, operation_id, &mut linker, &lease)
    }

    /// Complete old-reference scope is authorized before any object/metadata effects.
    /// Both guards already belong to this composition root; this method never acquires one.
    fn authorize_import_document_scope(
        &self,
        workspace: &WorkspaceId,
        document: &DocumentId,
        expected_version: Option<&str>,
        lease: &WorkspaceAssetMutationGuard<'_>,
    ) -> Result<Vec<cabinet_domain::asset::AssetReference>, DesktopAssetImportResponse> {
        use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
        let failure =
            || DesktopAssetImportResponse::failure("asset_import.scope_unavailable", true);
        let associations = DurableAssetAssociationCatalog::new(self.app_data_root.clone())
            .list_workspace_associations_complete(workspace, 50_000)
            .map_err(|_| failure())?;
        let baseline = associations
            .iter()
            .filter(|association| association.document_id() == document)
            .map(|association| {
                cabinet_domain::asset::AssetReference::new(
                    association.asset_id().clone(),
                    association.label(),
                )
                .map_err(|_| failure())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut targets = baseline
            .iter()
            .map(|reference| reference.asset_id().clone())
            .collect::<Vec<_>>();
        let current = LocalCurrentDocumentVersionPointer::new(
            self.app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
        )
        .load_current_version(workspace, document)
        .map_err(|_| failure())?;
        let expected = expected_version
            .map(VersionId::new)
            .transpose()
            .map_err(|_| {
                DesktopAssetImportResponse::failure("asset_import.invalid_input", false)
            })?;
        if expected.is_some() && current.is_none() {
            return Err(failure());
        }
        let versions = LocalVersionStore::with_body_policy(
            self.app_data_root.join(LOCAL_DOCUMENT_VERSION_ROOT),
            self.document_body_policy,
        );
        for version in current.iter().chain(expected.iter()) {
            let record = versions
                .get_committed_version_record(workspace, document, version)
                .map_err(|_| failure())?
                .ok_or_else(failure)?;
            if let Some(references) = record.snapshot().attachment_state().references() {
                targets.extend(
                    references
                        .iter()
                        .map(|reference| reference.asset_id().clone()),
                );
            }
        }
        targets.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        targets.dedup();
        lease
            .authorize_scope(
                WorkspaceAssetMutationScope::Targets(&targets),
                &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
            )
            .map_err(|error| {
                DesktopAssetImportResponse::failure(
                    error.code(),
                    asset_mutation_guard_retryable(error),
                )
            })?;
        Ok(baseline)
    }

    fn run_started_with_linker<A: ImportedAssetDocumentLinkPort>(
        &self,
        request: DesktopAssetImportRequestDto,
        operation_id: &str,
        linker: &mut A,
        lease: &WorkspaceAssetMutationGuard<'_>,
    ) -> DesktopAssetImportResponse {
        let input = match ImportAssetInput::new(
            &request.workspace_id,
            &request.document_id,
            operation_id,
            &request.handle,
            &request.label,
            self.chunk_bytes,
        ) {
            Ok(value) => value,
            Err(error) => return DesktopAssetImportResponse::failure(error.code(), false),
        };
        let source = match self.source.lock() {
            Ok(value) => value,
            Err(_) => {
                return DesktopAssetImportResponse::failure(
                    "asset_import.runtime_unavailable",
                    true,
                );
            }
        };
        let documents = LocalDocumentRepository::new(self.app_data_root.join("authoring-current"));
        let mut staging = LocalAssetStagingWriter::new(self.app_data_root.clone());
        let publisher = match LocalContentAddressedAssetPublisher::new(
            self.app_data_root.clone(),
            self.chunk_bytes,
        ) {
            Ok(value) => value,
            Err(error) => return DesktopAssetImportResponse::failure(error.code(), false),
        };
        let mut publisher = ReservedAssetImportPublisher {
            publisher,
            metadata: DurableAssetMetadataCatalog::new(self.app_data_root.clone()),
            lease,
            operations: DurableAssetOriginalDeletionOperationRepository::new(
                self.app_data_root.clone(),
            ),
            guard_failure: None,
        };
        let mut metadata = DurableAssetMetadataCatalog::new(self.app_data_root.clone());
        let mut operations = DurableAssetImportOperationRepository::new(self.app_data_root.clone());
        let mut projection_work =
            DurableAssetSearchProjectionWorkRepository::new(self.app_data_root.clone());
        let mut projection_recovery =
            DurableAssetSearchProjectionRecoveryRepository::new(self.app_data_root.clone());
        let mut logger = DesktopAssetImportProductLogSink::default();
        // Completed/recovery replay may skip publication; authorize its durable asset too.
        if let Ok(id) = AssetImportOperationId::new(operation_id) {
            match operations.get(&id) {
                Ok(Some(operation)) => {
                    if let Some(asset) = operation.asset_id() {
                        if let Err(error) = lease.authorize_scope(
                            WorkspaceAssetMutationScope::Targets(std::slice::from_ref(asset)),
                            &DurableAssetOriginalDeletionOperationRepository::new(
                                self.app_data_root.clone(),
                            ),
                        ) {
                            return DesktopAssetImportResponse::failure(
                                error.code(),
                                asset_mutation_guard_retryable(error),
                            );
                        }
                    }
                }
                Ok(None) => {}
                Err(error) => return DesktopAssetImportResponse::failure(error.code(), true),
            }
        }
        let result = ImportAssetWithSearchProjectionUsecase::new().execute(
            input,
            &documents,
            &*source,
            &mut staging,
            &mut publisher,
            &mut metadata,
            linker,
            &mut operations,
            &mut logger,
            &mut projection_work,
            &mut projection_recovery,
        );
        if let Some(error) = publisher.guard_failure {
            return DesktopAssetImportResponse::failure(
                error.code(),
                asset_mutation_guard_retryable(error),
            );
        }
        match result {
            Ok(output) => match request_asset_graph_reindex(
                &self.app_data_root,
                &request.workspace_id,
                &request.document_id,
                ProjectionChangeKind::AssetAttached,
            ) {
                Ok(()) => DesktopAssetImportResponse::completed(
                    output.output().operation_id().as_str(),
                    output.output().asset_id().as_str(),
                ),
                Err(error) => DesktopAssetImportResponse::completed_with_projection_warning(
                    output.output().operation_id().as_str(),
                    output.output().asset_id().as_str(),
                    error,
                ),
            },
            Err(error) if error.code() == "imported_asset_link.recovery_required" => {
                let id = AssetImportOperationId::new(operation_id).expect("validated operation id");
                match DurableAssetImportOperationRepository::new(self.app_data_root.clone())
                    .get(&id)
                {
                    Ok(Some(operation)) => {
                        DesktopAssetImportResponse::recovery_required(&operation, error.code())
                    }
                    _ => DesktopAssetImportResponse::failure(error.code(), true),
                }
            }
            Err(error) => {
                let id = AssetImportOperationId::new(operation_id).expect("validated operation id");
                match DurableAssetImportOperationRepository::new(self.app_data_root.clone())
                    .get(&id)
                {
                    Ok(Some(operation))
                        if operation.state() == AssetImportState::MetadataCleanupRequired =>
                    {
                        DesktopAssetImportResponse::operation(&operation)
                    }
                    _ => DesktopAssetImportResponse::failure(
                        error.code(),
                        is_retryable_asset_import_error(error),
                    ),
                }
            }
        }
    }

    pub fn status(&self, workspace_id: &str, operation_id: &str) -> DesktopAssetImportResponse {
        if workspace_id != self.local_workspace_id {
            return DesktopAssetImportResponse::failure(
                "asset_import.workspace_scope_mismatch",
                false,
            );
        }
        let operation_id = match AssetImportOperationId::new(operation_id) {
            Ok(value) => value,
            Err(_) => {
                return DesktopAssetImportResponse::failure("asset_import.invalid_input", false);
            }
        };
        match DurableAssetImportOperationRepository::new(self.app_data_root.clone())
            .get(&operation_id)
        {
            Ok(Some(operation)) if operation.workspace_id().as_str() == workspace_id => {
                if operation.state() == AssetImportState::Completed {
                    match self.ensure_completed_status_graph(&operation_id, &operation) {
                        Ok(()) => DesktopAssetImportResponse::operation(&operation),
                        Err(error) => {
                            DesktopAssetImportResponse::operation_with_projection_warning(
                                &operation, error,
                            )
                        }
                    }
                } else {
                    DesktopAssetImportResponse::operation(&operation)
                }
            }
            Ok(_) => DesktopAssetImportResponse::failure("asset_import.operation_not_found", false),
            Err(error) => DesktopAssetImportResponse::failure(error.code(), true),
        }
    }

    // Completed status may repair missing Graph work. Advisory status discovery is
    // not write authority: reload it under Root→Doc and retain both through enqueue
    // and exact queue readback. This does not change the completed import journal.
    fn ensure_completed_status_graph(
        &self,
        operation_id: &AssetImportOperationId,
        observed: &AssetImportOperation,
    ) -> Result<(), ReindexAssetGraphProjectionError> {
        use ReindexAssetGraphProjectionError as Error;
        if self.app_data_root.as_os_str().is_empty() {
            return Err(Error::CorruptedState);
        }
        let workspace = observed.workspace_id();
        let document = observed.document_id();
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone());
        let root = AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            workspace, WorkspaceAssetMutationScope::Targets(&[]), &claims, &reservations,
        ).map_err(|error| if asset_mutation_guard_retryable(error) {
            Error::RepositoryConflict
        } else { Error::CorruptedState })?;
        let locks = LocalDocumentMutationLock::new(self.app_data_root.clone());
        let doc = locks.try_acquire(workspace, document)
            .map_err(|_| Error::RepositoryUnavailable)?.ok_or(Error::RepositoryConflict)?;
        let live = DurableAssetImportOperationRepository::new(self.app_data_root.clone())
            .get(operation_id).map_err(|_| Error::RepositoryUnavailable)?;
        if live.as_ref() != Some(observed) || observed.operation_id() != operation_id {
            return Err(Error::RepositoryConflict);
        }
        let authority = LocalLegacyDocumentMutationAuthority::new(self.app_data_root.clone(), self.document_body_policy);
        let admitted = authority.authorize(workspace, document, None, &doc, &root, &claims)
            .map_err(|_| Error::RepositoryConflict)?;
        let canonical = LocalCurrentDocumentVersionPointer::new(self.app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT))
            .load_current_version(workspace, document).map_err(|_| Error::PointerUnavailable)?;
        let version = match canonical {
            Some(version) => version,
            None => LocalCurrentDocumentVersionPointer::new(self.app_data_root.join("authoring-current-version"))
                .load_current_version(workspace, document).map_err(|_| Error::PointerUnavailable)?
                .ok_or(Error::CurrentVersionNotFound)?,
        };
        admitted.verify_current(&version, None, None).map_err(|_| Error::CorruptedState)?;
        let current = LocalDocumentRepository::with_body_policy(
            self.app_data_root.join("authoring-current"), self.document_body_policy,
        ).get_current_by_id(workspace, document).map_err(|_| Error::RepositoryUnavailable)?
            .ok_or(Error::CurrentVersionNotFound)?;
        let parsed = LocalMarkdownParser::new().parse(current.body()).map_err(|_| Error::CorruptedState)?;
        let targets = parsed.asset_references().iter().map(|item| item.asset_id().clone()).collect::<Vec<_>>();
        root.authorize_scope(WorkspaceAssetMutationScope::Targets(&targets), &reservations)
            .map_err(|_| Error::RepositoryConflict)?;
        ensure_asset_graph_reindex(&self.app_data_root, workspace.as_str(), document.as_str(),
            ProjectionChangeKind::AssetAttached)
    }

    /// Cancels only this operation's private staging under the same-root common lease
    /// used by import preparation/publication. Busy/unknown reservation authority returns
    /// a typed failure before operation or staging writes. No canonical asset, metadata,
    /// association or document is changed, so this command has an explicit empty asset scope.
    pub fn cancel(&self, workspace_id: &str, operation_id: &str) -> DesktopAssetImportResponse {
        if workspace_id != self.local_workspace_id {
            return DesktopAssetImportResponse::failure(
                "asset_import.workspace_scope_mismatch",
                false,
            );
        }
        let input = match CancelAssetImportInput::new(workspace_id, operation_id) {
            Ok(value) => value,
            Err(error) => return DesktopAssetImportResponse::failure(error.code(), false),
        };
        if self.app_data_root.as_os_str().is_empty() {
            return DesktopAssetImportResponse::failure("asset_import.runtime_unavailable", false);
        }
        let workspace = match WorkspaceId::new(workspace_id) {
            Ok(workspace) => workspace,
            Err(_) => {
                return DesktopAssetImportResponse::failure("asset_import.invalid_input", false);
            }
        };
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let _lease = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace,
            WorkspaceAssetMutationScope::Targets(&[]),
            &claims,
            &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
        ) {
            Ok(lease) => lease,
            Err(error) => {
                return DesktopAssetImportResponse::failure(
                    error.code(),
                    asset_mutation_guard_retryable(error),
                );
            }
        };
        let mut operations = DurableAssetImportOperationRepository::new(self.app_data_root.clone());
        let mut staging = LocalAssetStagingWriter::new(self.app_data_root.clone());
        let mut logger = DesktopAssetImportProductLogSink::default();
        match CancelAssetImportUsecase::new().execute(
            input,
            &mut operations,
            &mut staging,
            &mut logger,
        ) {
            Ok(operation) => DesktopAssetImportResponse::operation(&operation),
            Err(error) => DesktopAssetImportResponse::failure(error.code(), true),
        }
    }

    fn next_operation_id(&self) -> Result<String, &'static str> {
        let mut sequence = self
            .next_operation
            .lock()
            .map_err(|_| "asset_import.runtime_unavailable")?;
        *sequence = sequence
            .checked_add(1)
            .ok_or("asset_import.operation_id_exhausted")?;
        Ok(format!(
            "asset-import-{}-{}",
            self.operation_prefix, *sequence
        ))
    }

    fn next_inline_handle(&self) -> Result<AssetImportHandle, &'static str> {
        let mut sequence = self
            .next_handle
            .lock()
            .map_err(|_| "asset_import.runtime_unavailable")?;
        *sequence = sequence
            .checked_add(1)
            .ok_or("asset_import.handle_exhausted")?;
        AssetImportHandle::new(&format!("inline:{}", *sequence))
            .map_err(|_| "asset_import.invalid_handle")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetImportRequestDto {
    pub workspace_id: String,
    pub document_id: String,
    pub handle: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopRevisionGuardedAssetImportRequestDto {
    #[serde(flatten)]
    pub import: DesktopAssetImportRequestDto,
    pub attachment_operation_id: String,
    pub expected_current_version_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopInlineImageAssetImportRequestDto {
    pub workspace_id: String,
    pub document_id: String,
    pub file_name: String,
    pub media_type: String,
    pub data_base64: String,
    pub label: String,
    pub attachment_operation_id: String,
    pub expected_current_version_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetImportOperationRequestDto {
    pub workspace_id: String,
    pub operation_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetImportResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
    pub repair_required: bool,
}

impl DesktopAssetImportResponse {
    fn accepted(operation_id: &str) -> Self {
        Self {
            ok: true,
            operation_id: Some(operation_id.to_string()),
            asset_id: None,
            state: Some("selected".to_string()),
            error_code: None,
            retryable: false,
            repair_required: false,
        }
    }

    fn operation(operation: &AssetImportOperation) -> Self {
        let recovery_required = operation.state() == AssetImportState::RecoveryRequired;
        let metadata_cleanup_required =
            operation.state() == AssetImportState::MetadataCleanupRequired;
        Self {
            ok: true,
            operation_id: Some(operation.operation_id().as_str().to_string()),
            asset_id: operation
                .asset_id()
                .map(|asset_id| asset_id.as_str().to_string()),
            state: Some(asset_import_state_name(operation.state()).to_string()),
            error_code: metadata_cleanup_required
                .then_some("asset.import.metadata_cleanup_required".to_string()),
            retryable: recovery_required || metadata_cleanup_required,
            repair_required: recovery_required,
        }
    }

    fn recovery_required(operation: &AssetImportOperation, error_code: &str) -> Self {
        Self {
            ok: false,
            operation_id: Some(operation.operation_id().as_str().to_string()),
            asset_id: operation
                .asset_id()
                .map(|asset_id| asset_id.as_str().to_string()),
            state: Some("recovery_required".to_string()),
            error_code: Some(error_code.to_string()),
            retryable: true,
            repair_required: true,
        }
    }

    fn completed(operation_id: &str, asset_id: &str) -> Self {
        Self {
            ok: true,
            operation_id: Some(operation_id.to_string()),
            asset_id: Some(asset_id.to_string()),
            state: Some("completed".to_string()),
            error_code: None,
            retryable: false,
            repair_required: false,
        }
    }

    fn completed_with_projection_warning(
        operation_id: &str,
        asset_id: &str,
        error: ReindexAssetGraphProjectionError,
    ) -> Self {
        Self {
            ok: true,
            operation_id: Some(operation_id.to_string()),
            asset_id: Some(asset_id.to_string()),
            state: Some("recovery_required".to_string()),
            error_code: Some(error.code().to_string()),
            retryable: error.retryable(),
            repair_required: true,
        }
    }

    fn operation_with_projection_warning(
        operation: &AssetImportOperation,
        error: ReindexAssetGraphProjectionError,
    ) -> Self {
        Self {
            ok: true,
            operation_id: Some(operation.operation_id().as_str().to_string()),
            asset_id: None,
            state: Some("recovery_required".to_string()),
            error_code: Some(error.code().to_string()),
            retryable: error.retryable(),
            repair_required: true,
        }
    }

    fn failure(error_code: &str, retryable: bool) -> Self {
        Self {
            ok: false,
            operation_id: None,
            asset_id: None,
            state: Some("failed".to_string()),
            error_code: Some(error_code.to_string()),
            retryable,
            repair_required: false,
        }
    }
}

const fn asset_import_state_name(state: AssetImportState) -> &'static str {
    use AssetImportState::*;
    match state {
        Selected => "selected",
        Validating => "validating",
        Staging => "staging",
        Hashing => "hashing",
        PublishingObject => "publishing_object",
        PersistingMetadata => "persisting_metadata",
        Linking => "linking",
        Completed => "completed",
        RecoveryRequired => "recovery_required",
        MetadataCleanupRequired => "metadata_cleanup_required",
        ValidationFailed => "validation_failed",
        StagingFailed => "staging_failed",
        ObjectPublishFailed => "object_publish_failed",
        MetadataPersistFailed => "metadata_persist_failed",
        LinkFailed => "link_failed",
        Cancelling => "cancelling",
        Cancelled => "cancelled",
        CleanupRequired => "cleanup_required",
    }
}

#[derive(Default)]
struct DesktopAssetImportProductLogSink {
    event_count: usize,
    last_error_code: Option<&'static str>,
}

impl ImportAssetProductLogger for DesktopAssetImportProductLogSink {
    fn write_product(&mut self, event: ImportAssetProductEvent) {
        self.event_count = self.event_count.saturating_add(1);
        self.last_error_code = match event {
            ImportAssetProductEvent::Completed { .. } => None,
            ImportAssetProductEvent::Failed { error_code, .. } => Some(error_code),
        };
    }
}

fn is_retryable_asset_import_error(error: ImportAssetError) -> bool {
    matches!(
        error,
        ImportAssetError::Document(_)
            | ImportAssetError::Source(_)
            | ImportAssetError::Staging(_)
            | ImportAssetError::Publish(_)
            | ImportAssetError::Metadata(_)
            | ImportAssetError::Association(_)
            | ImportAssetError::Repository(_)
    )
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetImportSelectionResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopAssetImportSelectionDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopAssetImportSelectionResponse {
    fn success(cancelled: bool, files: Vec<DesktopAssetImportDescriptorDto>) -> Self {
        Self {
            ok: true,
            data: Some(DesktopAssetImportSelectionDataDto { cancelled, files }),
            error_code: None,
            retryable: false,
        }
    }

    pub fn failure(error_code: &str) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error_code.to_string()),
            retryable: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetImportSelectionDataDto {
    pub cancelled: bool,
    pub files: Vec<DesktopAssetImportDescriptorDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetImportDescriptorDto {
    pub handle: String,
    pub file_name: String,
    pub media_type: String,
    pub byte_size: u64,
}

impl DocumentProductLogger for DesktopDocumentProductLogSink {
    fn write_product(&mut self, event: CreateDocumentProductEvent) {
        self.event_count += 1;
        self.last_error_code = match event {
            CreateDocumentProductEvent::UsecaseFailed { error_code } => Some(error_code),
            _ => None,
        };
    }
}

impl RestoreProductLogger for DesktopDocumentProductLogSink {
    fn write_restore_product(&mut self, event: RestoreProductEvent) {
        self.event_count += 1;
        self.restore_event_names.push(event.name());
    }
}

#[derive(Debug, Clone)]
pub struct DesktopDocumentNavigatorRuntime {
    projection_store: LocalDocumentNavigatorProjectionStore,
    current_titles: cabinet_adapters::local_current_title_navigator_projection::LocalCurrentTitleNavigatorProjection,
}

impl DesktopDocumentNavigatorRuntime {
    pub fn new(projection_root: PathBuf, capacity: usize) -> Result<Self, &'static str> {
        Ok(Self {
            current_titles: cabinet_adapters::local_current_title_navigator_projection::LocalCurrentTitleNavigatorProjection::new(projection_root.clone(), capacity)
                .map_err(|error| error.code())?,
            projection_store: LocalDocumentNavigatorProjectionStore::new(projection_root, capacity)
                .map_err(|error| error.code())?,
        })
    }

    pub fn execute(
        &self,
        request: DesktopDocumentNavigatorRequestDto,
    ) -> DesktopDocumentNavigatorCommandResponse {
        let Some(view) = parse_navigator_view(&request.view) else {
            return DesktopDocumentNavigatorCommandResponse::invalid_input();
        };
        let input = DocumentNavigatorCommandRequest {
            workspace_id: request.workspace_id,
            view,
            view_key: request.view_key,
            filter: request.filter,
            limit: request.limit,
            cursor: request.cursor,
        };
        let result = if view == cabinet_platform::document_navigator_command::DocumentNavigatorCommandView::Tree {
            execute_document_navigator_command(input, &self.current_titles)
        } else {
            execute_document_navigator_command(input, &self.projection_store)
        };
        match result {
            Ok(result) => DesktopDocumentNavigatorCommandResponse::success(result),
            Err(error) => DesktopDocumentNavigatorCommandResponse::failure(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DesktopDocumentNavigatorRequestDto {
    pub workspace_id: String,
    pub view: String,
    pub view_key: Option<String>,
    pub filter: Option<String>,
    pub limit: u16,
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentNavigatorCommandResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopDocumentNavigatorDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopDocumentNavigatorCommandResponse {
    fn success(result: DocumentNavigatorCommandResult) -> Self {
        Self {
            ok: true,
            data: Some(DesktopDocumentNavigatorDataDto::from(result)),
            error_code: None,
            retryable: false,
        }
    }

    fn failure(error: DocumentNavigatorCommandFailure) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error.error_code.to_string()),
            retryable: error.retryable,
        }
    }

    fn invalid_input() -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some("DOCUMENT_NAVIGATOR_INVALID_INPUT".to_string()),
            retryable: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentNavigatorDataDto {
    pub workspace_id: String,
    pub view: String,
    pub state: String,
    pub items: Vec<DesktopDocumentNavigatorItemDto>,
    pub next_cursor: Option<String>,
}

impl From<DocumentNavigatorCommandResult> for DesktopDocumentNavigatorDataDto {
    fn from(result: DocumentNavigatorCommandResult) -> Self {
        Self {
            workspace_id: result.workspace_id,
            view: navigator_view_name(result.view).to_string(),
            state: match result.state {
                DocumentNavigatorCommandLoadState::Ready => "Ready",
                DocumentNavigatorCommandLoadState::EmptyResult => "EmptyResult",
                DocumentNavigatorCommandLoadState::Degraded => "Degraded",
            }
            .to_string(),
            items: result
                .items
                .into_iter()
                .map(|item| DesktopDocumentNavigatorItemDto {
                    document_id: item.document_id,
                    title: item.title,
                    path: item.path,
                    collections: item.collections,
                    tags: item.tags,
                    favorite: item.favorite,
                })
                .collect(),
            next_cursor: result.next_cursor,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentNavigatorItemDto {
    pub document_id: String,
    pub title: String,
    pub path: String,
    pub collections: Vec<String>,
    pub tags: Vec<String>,
    pub favorite: bool,
}

pub struct DesktopDocumentSearchRuntime {
    search_index: Mutex<Fts5SearchIndex>,
}

impl DesktopDocumentSearchRuntime {
    pub fn new(root: PathBuf, _body_policy: DocumentBodyPolicy) -> Result<Self, &'static str> {
        Ok(Self {
            search_index: Mutex::new(open_selected_search_reader(&root)?),
        })
    }

    pub fn execute(
        &self,
        request: DesktopDocumentSearchRequestDto,
    ) -> DesktopDocumentSearchCommandResponse {
        let workspace_id = request.workspace_id.clone();
        let text = request.text.clone();
        let Ok(search_index) = self.search_index.lock() else {
            return DesktopDocumentSearchCommandResponse::failure(
                SearchDocumentsError::StorageUnavailable,
            );
        };
        match SearchDocumentsUsecase::new().execute(
            SearchDocumentsInput::new(&workspace_id, &text, request.limit),
            &*search_index,
        ) {
            Ok(output) => {
                DesktopDocumentSearchCommandResponse::success(workspace_id, text, output.page())
            }
            Err(error) => DesktopDocumentSearchCommandResponse::failure(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DesktopDocumentSearchRequestDto {
    pub workspace_id: String,
    pub text: String,
    pub limit: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentSearchCommandResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopDocumentSearchDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopDocumentSearchCommandResponse {
    fn success(
        workspace_id: String,
        text: String,
        page: &cabinet_ports::search_index::SearchPage,
    ) -> Self {
        Self {
            ok: true,
            data: Some(DesktopDocumentSearchDataDto {
                query_name: "search-documents".to_string(),
                workspace_id: workspace_id.clone(),
                text,
                results: page
                    .results()
                    .iter()
                    .map(|result| DesktopDocumentSearchResultDto {
                        workspace_id: workspace_id.clone(),
                        document_id: result.document_id().as_str().to_string(),
                        title: result.title().as_str().to_string(),
                        path: result.path().as_str().to_string(),
                        snippet: result.snippet().to_string(),
                        score: result.score(),
                    })
                    .collect(),
            }),
            error_code: None,
            retryable: false,
        }
    }

    fn failure(error: SearchDocumentsError) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(
                match error {
                    SearchDocumentsError::InvalidInput => "SEARCH_INVALID_INPUT",
                    SearchDocumentsError::StorageUnavailable => "SEARCH_INDEX_UNAVAILABLE",
                }
                .to_string(),
            ),
            retryable: error == SearchDocumentsError::StorageUnavailable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentSearchDataDto {
    pub query_name: String,
    pub workspace_id: String,
    pub text: String,
    pub results: Vec<DesktopDocumentSearchResultDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentSearchResultDto {
    pub workspace_id: String,
    pub document_id: String,
    pub title: String,
    pub path: String,
    pub snippet: String,
    pub score: u32,
}

/// Additive local desktop boundary for the v2 public-safe knowledge search contract.
/// Its context is runtime-owned, so an invoke payload cannot grant itself authority.
pub struct DesktopV2KnowledgeSearchRuntime {
    ports: Arc<PersonalLocalKnowledgePorts>,
    context: TrustedAccessContext,
}

impl DesktopV2KnowledgeSearchRuntime {
    pub fn new(
        root: PathBuf,
        body_policy: DocumentBodyPolicy,
        workspace_id: &str,
        actor_id: &str,
    ) -> Result<Self, DesktopV2KnowledgeSearchConfigurationError> {
        let ports = Arc::new(
            PersonalLocalKnowledgePorts::open(&root, body_policy).map_err(|_| {
                DesktopV2KnowledgeSearchConfigurationError::SearchProjectionUnavailable
            })?,
        );
        Self::with_ports(ports, workspace_id, actor_id)
    }

    /// Builds the desktop search boundary from the process-owned current-knowledge ports.
    pub fn with_ports(
        ports: Arc<PersonalLocalKnowledgePorts>,
        workspace_id: &str,
        actor_id: &str,
    ) -> Result<Self, DesktopV2KnowledgeSearchConfigurationError> {
        let workspace = WorkspaceId::new(workspace_id)
            .map_err(|_| DesktopV2KnowledgeSearchConfigurationError::InvalidWorkspace)?;
        let context = TrustedAccessContext::new(
            UserId::new(actor_id)
                .map_err(|_| DesktopV2KnowledgeSearchConfigurationError::InvalidActor)?,
            workspace,
            AccessAudience::new("desktop")
                .map_err(|_| DesktopV2KnowledgeSearchConfigurationError::InvalidAudience)?,
            vec![ToolScope::Search],
        )
        .map_err(|_| DesktopV2KnowledgeSearchConfigurationError::MissingSearchScope)?;
        Ok(Self { ports, context })
    }

    pub fn execute(
        &self,
        request: DesktopV2KnowledgeSearchRequestDto,
    ) -> DesktopV2KnowledgeSearchCommandResponse {
        let Ok(query) = request.into_query() else {
            return DesktopV2KnowledgeSearchCommandResponse::failure("invalid_request", false);
        };
        match SearchKnowledgeUsecase::new().execute(
            SearchKnowledgeInput::new(self.context.clone(), query),
            &*self.ports,
        ) {
            Ok(output) => DesktopV2KnowledgeSearchCommandResponse::success(output.page()),
            Err(error) => DesktopV2KnowledgeSearchCommandResponse::failure(
                desktop_v2_knowledge_search_error(error),
                matches!(
                    error,
                    SearchKnowledgeError::IndexStale | SearchKnowledgeError::StorageUnavailable
                ),
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopV2KnowledgeSearchConfigurationError {
    InvalidWorkspace,
    InvalidActor,
    InvalidAudience,
    MissingSearchScope,
    SearchProjectionUnavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopV2KnowledgeSearchRequestDto {
    pub query: String,
    pub sources: Vec<String>,
    pub limit: usize,
    pub cursor: Option<String>,
}

impl DesktopV2KnowledgeSearchRequestDto {
    fn into_query(self) -> Result<KnowledgeSearchQuery, ()> {
        let sources = self
            .sources
            .iter()
            .map(|source| KnowledgeSourceKind::from_key(source).map_err(|_| ()))
            .collect::<Result<Vec<_>, _>>()?;
        let cursor = self
            .cursor
            .as_deref()
            .map(KnowledgeSearchCursor::new)
            .transpose()
            .map_err(|_| ())?;
        KnowledgeSearchQuery::new(&self.query, sources, self.limit, cursor).map_err(|_| ())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopV2KnowledgeSearchCommandResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopV2KnowledgeSearchPageDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<&'static str>,
    pub retryable: bool,
}

impl DesktopV2KnowledgeSearchCommandResponse {
    fn success(page: &cabinet_ports::knowledge_search::KnowledgeSearchPage) -> Self {
        Self {
            ok: true,
            data: Some(DesktopV2KnowledgeSearchPageDto {
                items: page
                    .results()
                    .iter()
                    .map(|result| DesktopV2KnowledgeSearchItemDto {
                        resource: result.resource().as_str().to_string(),
                        title: result.title().as_str().to_string(),
                        snippet: result.snippet().as_str().to_string(),
                        citation: result.citation().as_str().to_string(),
                        source: match result.source_kind() {
                            KnowledgeSourceKind::Document => "document",
                            KnowledgeSourceKind::AssetMetadata => "asset_metadata",
                        }
                        .to_string(),
                        source_revision: result.source_revision().as_str().to_string(),
                    })
                    .collect(),
                source_revision: page.source_revision().as_str().to_string(),
                next_cursor: page.next_cursor().map(|cursor| cursor.as_str().to_string()),
            }),
            error: None,
            retryable: false,
        }
    }
    fn failure(error: &'static str, retryable: bool) -> Self {
        Self {
            ok: false,
            data: None,
            error: Some(error),
            retryable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopV2KnowledgeSearchPageDto {
    pub items: Vec<DesktopV2KnowledgeSearchItemDto>,
    pub source_revision: String,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopV2KnowledgeSearchItemDto {
    pub resource: String,
    pub title: String,
    pub snippet: String,
    pub citation: String,
    pub source: String,
    pub source_revision: String,
}

fn desktop_v2_knowledge_search_error(error: SearchKnowledgeError) -> &'static str {
    match error {
        SearchKnowledgeError::AccessDenied => "access_denied",
        SearchKnowledgeError::IndexStale => "index_stale",
        SearchKnowledgeError::StorageUnavailable => "storage_unavailable",
        SearchKnowledgeError::CorruptedProjection => "corrupted_projection",
    }
}

/// Additive desktop runtime for safe current-read and related knowledge operations.
pub struct DesktopV2KnowledgeAccessRuntime {
    context: TrustedAccessContext,
    ports: Arc<PersonalLocalKnowledgePorts>,
}

impl DesktopV2KnowledgeAccessRuntime {
    pub fn new(
        root: PathBuf,
        policy: DocumentBodyPolicy,
        workspace_id: &str,
        actor_id: &str,
    ) -> Result<Self, DesktopV2KnowledgeSearchConfigurationError> {
        let ports = Arc::new(
            PersonalLocalKnowledgePorts::open(&root, policy).map_err(|_| {
                DesktopV2KnowledgeSearchConfigurationError::SearchProjectionUnavailable
            })?,
        );
        Self::with_ports(ports, workspace_id, actor_id)
    }

    /// Builds the desktop read boundary from the process-owned current-knowledge ports.
    pub fn with_ports(
        ports: Arc<PersonalLocalKnowledgePorts>,
        workspace_id: &str,
        actor_id: &str,
    ) -> Result<Self, DesktopV2KnowledgeSearchConfigurationError> {
        let workspace = WorkspaceId::new(workspace_id)
            .map_err(|_| DesktopV2KnowledgeSearchConfigurationError::InvalidWorkspace)?;
        let context = TrustedAccessContext::new(
            UserId::new(actor_id)
                .map_err(|_| DesktopV2KnowledgeSearchConfigurationError::InvalidActor)?,
            workspace,
            AccessAudience::new("desktop")
                .map_err(|_| DesktopV2KnowledgeSearchConfigurationError::InvalidAudience)?,
            vec![ToolScope::Read],
        )
        .map_err(|_| DesktopV2KnowledgeSearchConfigurationError::MissingSearchScope)?;
        Ok(Self { context, ports })
    }
    pub fn read_current(
        &self,
        request: DesktopV2KnowledgeReadRequestDto,
    ) -> DesktopV2KnowledgeAccessResponse {
        let Ok(resource) = KnowledgeResourceHandle::new(&request.resource) else {
            return DesktopV2KnowledgeAccessResponse::failure("invalid_request", false);
        };
        match ReadCurrentKnowledgeUsecase::new().execute(
            ReadCurrentKnowledgeInput::new(self.context.clone(), resource),
            &*self.ports,
        ) {
            Ok(output) => DesktopV2KnowledgeAccessResponse::current(output.document()),
            Err(error) => DesktopV2KnowledgeAccessResponse::failure(
                knowledge_access_error(error.code()),
                false,
            ),
        }
    }
    pub fn list_related(
        &self,
        request: DesktopV2KnowledgeRelatedRequestDto,
    ) -> DesktopV2KnowledgeAccessResponse {
        let Ok(resource) = KnowledgeResourceHandle::new(&request.resource) else {
            return DesktopV2KnowledgeAccessResponse::failure("invalid_request", false);
        };
        let Ok(request) =
            cabinet_ports::knowledge_related::KnowledgeRelatedRequest::new(resource, request.limit)
        else {
            return DesktopV2KnowledgeAccessResponse::failure("invalid_request", false);
        };
        match ListRelatedKnowledgeUsecase::new().execute(
            ListRelatedKnowledgeInput::new(self.context.clone(), request),
            &*self.ports,
        ) {
            Ok(output) => DesktopV2KnowledgeAccessResponse::related(output.page()),
            Err(error) => DesktopV2KnowledgeAccessResponse::failure(
                knowledge_access_error(error.code()),
                false,
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopV2KnowledgeReadRequestDto {
    pub resource: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopV2KnowledgeRelatedRequestDto {
    pub resource: String,
    pub limit: usize,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopV2KnowledgeAccessResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<&'static str>,
    pub retryable: bool,
}
impl DesktopV2KnowledgeAccessResponse {
    fn current(document: &cabinet_ports::knowledge_read::KnowledgeCurrentDocument) -> Self {
        Self {
            ok: true,
            data: Some(
                serde_json::json!({"resource": document.resource().as_str(), "title": document.title().as_str(), "markdown": document.markdown().as_str(), "sourceRevision": document.source_revision().as_str()}),
            ),
            error: None,
            retryable: false,
        }
    }
    fn related(page: &cabinet_ports::knowledge_related::KnowledgeRelatedPage) -> Self {
        Self {
            ok: true,
            data: Some(
                serde_json::json!({"items": page.items().iter().map(|item| serde_json::json!({"resource": item.resource().as_str(), "title": item.title().as_str(), "relationKind": match item.kind() { cabinet_ports::knowledge_related::KnowledgeRelationKind::OutgoingLink => "outgoing_link", cabinet_ports::knowledge_related::KnowledgeRelationKind::IncomingLink => "incoming_link" }})).collect::<Vec<_>>(), "sourceRevision": page.source_revision().as_str()}),
            ),
            error: None,
            retryable: false,
        }
    }
    fn failure(error: &'static str, retryable: bool) -> Self {
        Self {
            ok: false,
            data: None,
            error: Some(error),
            retryable,
        }
    }
}

/// User-intent command for the desktop-owned personal-local REST listener lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopLocalRestLifecycleCommand {
    Enable,
    Rotate,
    Disable,
    RetryStop,
}

/// Content-free desktop status for the personal-local REST listener.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopLocalRestLifecycleStatus {
    state: &'static str,
    endpoint: Option<String>,
    error: Option<&'static str>,
}

impl DesktopLocalRestLifecycleStatus {
    pub fn running(endpoint: &str) -> Self {
        Self {
            state: "running",
            endpoint: Some(endpoint.to_string()),
            error: None,
        }
    }

    pub const fn disabled() -> Self {
        Self {
            state: "disabled",
            endpoint: None,
            error: None,
        }
    }

    pub const fn failed(error: &'static str) -> Self {
        Self {
            state: "failed",
            endpoint: None,
            error: Some(error),
        }
    }

    pub const fn state(&self) -> &'static str {
        self.state
    }

    pub fn endpoint(&self) -> Option<&str> {
        self.endpoint.as_deref()
    }

    pub const fn error(&self) -> Option<&'static str> {
        self.error
    }
}

struct DesktopLocalRestLifecycleState {
    lifecycle: LocalListenerLifecycleState,
    endpoint: Option<BoundLocalEndpoint>,
    error: Option<LocalListenerLifecycleError>,
}

/// Desktop composition runtime that drives the shared pure lifecycle through injected I/O effects.
///
/// It never serves requests or handles token presentation: those remain separate outer boundaries.
pub struct DesktopLocalRestLifecycleRuntime<E> {
    effects: E,
    state: Mutex<DesktopLocalRestLifecycleState>,
}

impl<E> DesktopLocalRestLifecycleRuntime<E>
where
    E: LocalListenerLifecycleEffectExecutor,
{
    pub fn new(effects: E) -> Self {
        Self {
            effects,
            state: Mutex::new(DesktopLocalRestLifecycleState {
                lifecycle: LocalListenerLifecycleState::Disabled,
                endpoint: None,
                error: None,
            }),
        }
    }

    pub fn execute(
        &self,
        command: DesktopLocalRestLifecycleCommand,
    ) -> DesktopLocalRestLifecycleStatus {
        let mut event = match command {
            DesktopLocalRestLifecycleCommand::Enable => {
                LocalListenerLifecycleEvent::EnableRequested
            }
            DesktopLocalRestLifecycleCommand::Rotate => {
                LocalListenerLifecycleEvent::RotateRequested
            }
            DesktopLocalRestLifecycleCommand::Disable => {
                LocalListenerLifecycleEvent::DisableRequested
            }
            DesktopLocalRestLifecycleCommand::RetryStop => {
                LocalListenerLifecycleEvent::RetryStopRequested
            }
        };

        for _ in 0..4 {
            let effect = match self.apply_event(event) {
                Some(effect) => effect,
                None => return self.status(),
            };
            event = execute_effect(effect, &self.effects);
        }
        DesktopLocalRestLifecycleStatus::failed("lifecycle_unavailable")
    }

    pub fn status(&self) -> DesktopLocalRestLifecycleStatus {
        let Ok(state) = self.state.lock() else {
            return DesktopLocalRestLifecycleStatus::failed("lifecycle_unavailable");
        };
        status_from(&state)
    }

    fn apply_event(
        &self,
        event: LocalListenerLifecycleEvent,
    ) -> Option<LocalListenerLifecycleEffect> {
        let Ok(mut state) = self.state.lock() else {
            return None;
        };
        let transition = transition(state.lifecycle, event);
        state.lifecycle = transition.next_state();
        state.error = transition.error();
        if let Some(endpoint) = transition.bound_endpoint() {
            state.endpoint = Some(endpoint.clone());
        } else if matches!(
            state.lifecycle,
            LocalListenerLifecycleState::Disabled
                | LocalListenerLifecycleState::Failed
                | LocalListenerLifecycleState::RecoveryRequired
        ) {
            state.endpoint = None;
        }
        transition.effect()
    }

    fn when_running<T>(&self, action: impl FnOnce(&E) -> T) -> Option<T> {
        let state = self.state.lock().ok()?;
        (state.lifecycle == LocalListenerLifecycleState::Running).then(|| action(&self.effects))
    }
}

enum DesktopPersonalLocalRestWorkerRequest {
    Execute(
        DesktopLocalRestLifecycleCommand,
        mpsc::Sender<DesktopLocalRestLifecycleCommandResult>,
    ),
    Status(mpsc::Sender<DesktopLocalRestLifecycleStatus>),
    Shutdown,
}

/// Explicit lifecycle command result. A bearer is present only after enable or rotate and can be
/// consumed only by the outer copy/reveal boundary.
pub struct DesktopLocalRestLifecycleCommandResult {
    status: DesktopLocalRestLifecycleStatus,
    reveal: Option<LocalBearerReveal>,
}

impl DesktopLocalRestLifecycleCommandResult {
    fn new(status: DesktopLocalRestLifecycleStatus, reveal: Option<LocalBearerReveal>) -> Self {
        Self { status, reveal }
    }

    pub fn status(&self) -> &DesktopLocalRestLifecycleStatus {
        &self.status
    }

    pub fn reveal(&self) -> Option<&LocalBearerReveal> {
        self.reveal.as_ref()
    }

    pub fn take_reveal(&mut self) -> Option<LocalBearerReveal> {
        self.reveal.take()
    }
}

/// Owns the personal-local REST resources on one worker thread and accepts only lifecycle commands.
///
/// The loop checks commands at a bounded idle interval; it does not expose the listener, bearer,
/// audit or current-knowledge ports to callers.
pub struct DesktopPersonalLocalRestWorker {
    sender: mpsc::Sender<DesktopPersonalLocalRestWorkerRequest>,
    join: Mutex<Option<thread::JoinHandle<()>>>,
}

impl DesktopPersonalLocalRestWorker {
    const COMMAND_WAIT: Duration = Duration::from_secs(1);
    const IDLE_BACKOFF: Duration = Duration::from_millis(5);

    pub fn spawn<G, C, R, A>(
        context: TrustedAccessContext,
        ports: Arc<PersonalLocalKnowledgePorts>,
        effects: PersonalLocalRestLifecycleEffects<G, C>,
        rate_limit: R,
        mut audit: A,
    ) -> Self
    where
        G: LocalBearerGenerator + Send + 'static,
        C: LocalBearerCredentialStore + Send + 'static,
        R: KnowledgeAccessRateLimitPort + Send + 'static,
        A: KnowledgeAccessAuditPort + Send + 'static,
    {
        let (sender, receiver) = mpsc::channel();
        let join = thread::spawn(move || {
            let lifecycle = DesktopLocalRestLifecycleRuntime::new(effects);
            loop {
                match receiver.recv_timeout(Self::IDLE_BACKOFF) {
                    Ok(DesktopPersonalLocalRestWorkerRequest::Execute(command, reply)) => {
                        let status = lifecycle.execute(command);
                        let reveal = matches!(
                            command,
                            DesktopLocalRestLifecycleCommand::Enable
                                | DesktopLocalRestLifecycleCommand::Rotate
                        )
                        .then(|| lifecycle.effects.take_generated_credential())
                        .flatten();
                        let _ =
                            reply.send(DesktopLocalRestLifecycleCommandResult::new(status, reveal));
                    }
                    Ok(DesktopPersonalLocalRestWorkerRequest::Status(reply)) => {
                        let _ = reply.send(lifecycle.status());
                    }
                    Ok(DesktopPersonalLocalRestWorkerRequest::Shutdown) => {
                        let _ = lifecycle.execute(DesktopLocalRestLifecycleCommand::Disable);
                        break;
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        let _ = lifecycle.execute(DesktopLocalRestLifecycleCommand::Disable);
                        break;
                    }
                }

                let _ = lifecycle.when_running(|effects| {
                    effects.try_serve_one(
                        context.clone(),
                        &rate_limit,
                        &mut audit,
                        PersonalLocalRestKnowledgePorts::from_desktop_current_knowledge(&ports),
                    )
                });
            }
        });
        Self {
            sender,
            join: Mutex::new(Some(join)),
        }
    }

    pub fn execute(
        &self,
        command: DesktopLocalRestLifecycleCommand,
    ) -> DesktopLocalRestLifecycleStatus {
        let (sender, receiver) = mpsc::channel();
        if self
            .sender
            .send(DesktopPersonalLocalRestWorkerRequest::Execute(
                command, sender,
            ))
            .is_err()
        {
            return DesktopLocalRestLifecycleStatus::failed("lifecycle_unavailable");
        }
        receiver
            .recv_timeout(Self::COMMAND_WAIT)
            .map(|result| result.status)
            .unwrap_or_else(|_| DesktopLocalRestLifecycleStatus::failed("lifecycle_unavailable"))
    }

    pub fn execute_with_reveal(
        &self,
        command: DesktopLocalRestLifecycleCommand,
    ) -> DesktopLocalRestLifecycleCommandResult {
        let (sender, receiver) = mpsc::channel();
        if self
            .sender
            .send(DesktopPersonalLocalRestWorkerRequest::Execute(
                command, sender,
            ))
            .is_err()
        {
            return DesktopLocalRestLifecycleCommandResult::new(
                DesktopLocalRestLifecycleStatus::failed("lifecycle_unavailable"),
                None,
            );
        }
        receiver
            .recv_timeout(Self::COMMAND_WAIT)
            .unwrap_or_else(|_| {
                DesktopLocalRestLifecycleCommandResult::new(
                    DesktopLocalRestLifecycleStatus::failed("lifecycle_unavailable"),
                    None,
                )
            })
    }

    pub fn status(&self) -> DesktopLocalRestLifecycleStatus {
        let (sender, receiver) = mpsc::channel();
        if self
            .sender
            .send(DesktopPersonalLocalRestWorkerRequest::Status(sender))
            .is_err()
        {
            return DesktopLocalRestLifecycleStatus::failed("lifecycle_unavailable");
        }
        receiver
            .recv_timeout(Self::COMMAND_WAIT)
            .unwrap_or_else(|_| DesktopLocalRestLifecycleStatus::failed("lifecycle_unavailable"))
    }
}

impl Drop for DesktopPersonalLocalRestWorker {
    fn drop(&mut self) {
        let _ = self
            .sender
            .send(DesktopPersonalLocalRestWorkerRequest::Shutdown);
        if let Ok(mut join) = self.join.lock() {
            if let Some(join) = join.take() {
                let _ = join.join();
            }
        }
    }
}

fn status_from(state: &DesktopLocalRestLifecycleState) -> DesktopLocalRestLifecycleStatus {
    match state.lifecycle {
        LocalListenerLifecycleState::Disabled => DesktopLocalRestLifecycleStatus::disabled(),
        LocalListenerLifecycleState::Running => state
            .endpoint
            .as_ref()
            .map(|endpoint| DesktopLocalRestLifecycleStatus::running(endpoint.as_str()))
            .unwrap_or_else(|| DesktopLocalRestLifecycleStatus::failed("lifecycle_unavailable")),
        LocalListenerLifecycleState::Failed => {
            DesktopLocalRestLifecycleStatus::failed(lifecycle_error_code(state.error))
        }
        LocalListenerLifecycleState::RecoveryRequired => DesktopLocalRestLifecycleStatus {
            state: "recovery_required",
            endpoint: None,
            error: Some(lifecycle_error_code(state.error)),
        },
        LocalListenerLifecycleState::PreparingCredential
        | LocalListenerLifecycleState::Starting
        | LocalListenerLifecycleState::RollingBackStart
        | LocalListenerLifecycleState::RotatingCredential
        | LocalListenerLifecycleState::Stopping => DesktopLocalRestLifecycleStatus {
            state: "transitioning",
            endpoint: None,
            error: state.error.map(|error| lifecycle_error_code(Some(error))),
        },
    }
}

fn lifecycle_error_code(error: Option<LocalListenerLifecycleError>) -> &'static str {
    match error {
        Some(LocalListenerLifecycleError::CredentialPreparationFailed) => {
            "credential_preparation_failed"
        }
        Some(LocalListenerLifecycleError::BindFailed) => "bind_failed",
        Some(LocalListenerLifecycleError::StartRollbackFailed) => "start_rollback_failed",
        Some(LocalListenerLifecycleError::RotationFailed) => "rotation_failed",
        Some(LocalListenerLifecycleError::ShutdownFailed) => "shutdown_failed",
        Some(LocalListenerLifecycleError::InvalidTransition) => "invalid_transition",
        None => "lifecycle_unavailable",
    }
}

fn knowledge_access_error(code: &'static str) -> &'static str {
    match code {
        "read_current_knowledge.not_found" | "list_related_knowledge.not_found" => "not_found",
        "read_current_knowledge.index_stale" | "list_related_knowledge.index_stale" => {
            "index_stale"
        }
        "read_current_knowledge.storage_unavailable"
        | "list_related_knowledge.storage_unavailable" => "storage_unavailable",
        "read_current_knowledge.access_denied" | "list_related_knowledge.access_denied" => {
            "access_denied"
        }
        _ => "corrupted_projection",
    }
}

pub struct DesktopAssetSearchRuntime {
    search_index: Mutex<Fts5SearchIndex>,
}

impl DesktopAssetSearchRuntime {
    pub fn new(root: PathBuf) -> Result<Self, &'static str> {
        Ok(Self {
            search_index: Mutex::new(open_selected_search_reader(&root)?),
        })
    }

    pub fn execute(&self, request: DesktopAssetSearchRequestDto) -> DesktopAssetSearchResponse {
        let workspace_id = request.workspace_id.clone();
        let Ok(search_index) = self.search_index.lock() else {
            return DesktopAssetSearchResponse::failure(AssetSearchCommandFailure {
                error_code: "ASSET_SEARCH_STORAGE_UNAVAILABLE",
                retryable: true,
                product_log_event_name: None,
            });
        };
        match execute_asset_search_command(
            AssetSearchCommandRequest {
                workspace_id,
                text: request.text,
                limit: request.limit as u16,
            },
            &*search_index,
        ) {
            Ok(output) => DesktopAssetSearchResponse::success(output),
            Err(error) => DesktopAssetSearchResponse::failure(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DesktopAssetSearchRequestDto {
    pub workspace_id: String,
    pub text: String,
    pub limit: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetSearchResponse {
    pub ok: bool,
    pub data: Option<DesktopAssetSearchDataDto>,
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopAssetSearchResponse {
    fn success(output: cabinet_platform::asset_search_command::AssetSearchCommandResult) -> Self {
        Self {
            ok: true,
            data: Some(DesktopAssetSearchDataDto {
                query_name: "search-assets".to_string(),
                workspace_id: output.workspace_id,
                text: output.text,
                results: output
                    .results
                    .into_iter()
                    .map(|result| DesktopAssetSearchResultDto {
                        asset_id: result.asset_id,
                        file_name: result.file_name,
                        media_type: result.media_type,
                        byte_size: result.byte_size,
                        score: result.score,
                    })
                    .collect(),
            }),
            error_code: None,
            retryable: false,
        }
    }

    fn failure(error: AssetSearchCommandFailure) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error.error_code.to_string()),
            retryable: error.retryable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetSearchDataDto {
    pub query_name: String,
    pub workspace_id: String,
    pub text: String,
    pub results: Vec<DesktopAssetSearchResultDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetSearchResultDto {
    pub asset_id: String,
    pub file_name: String,
    pub media_type: String,
    pub byte_size: u64,
    pub score: u32,
}

fn parse_navigator_view(value: &str) -> Option<DocumentNavigatorCommandView> {
    match value {
        "Tree" => Some(DocumentNavigatorCommandView::Tree),
        "Collection" => Some(DocumentNavigatorCommandView::Collection),
        "Tag" => Some(DocumentNavigatorCommandView::Tag),
        "Recent" => Some(DocumentNavigatorCommandView::Recent),
        "Favorite" => Some(DocumentNavigatorCommandView::Favorite),
        _ => None,
    }
}

const fn navigator_view_name(view: DocumentNavigatorCommandView) -> &'static str {
    match view {
        DocumentNavigatorCommandView::Tree => "Tree",
        DocumentNavigatorCommandView::Collection => "Collection",
        DocumentNavigatorCommandView::Tag => "Tag",
        DocumentNavigatorCommandView::Recent => "Recent",
        DocumentNavigatorCommandView::Favorite => "Favorite",
    }
}

pub struct DesktopDocumentAttachmentMutationRuntime {
    app_data_root: PathBuf,
    body_policy: DocumentBodyPolicy,
    mutation_lock: LocalDocumentMutationLock,
    runtime: Mutex<LocalMutateDocumentAttachmentsRuntime>,
    metadata: DurableAssetMetadataCatalog,
}

impl DesktopDocumentAttachmentMutationRuntime {
    /// Committed startup repair owns Root→Doc through exact current/attachment readback
    /// and Graph-work handoff. Busy/reserved/incomplete candidates defer without writes;
    /// construction succeeding is not a workspace-wide recovery completion certificate.
    pub fn new(app_data_root: PathBuf, max_body_bytes: usize) -> Result<Self, &'static str> {
        let body_policy = DocumentBodyPolicy::new(max_body_bytes)
            .map_err(|_| "DOCUMENT_ATTACHMENT_INVALID_BODY_POLICY")?;
        let mut runtime =
            LocalMutateDocumentAttachmentsRuntime::new(app_data_root.clone(), body_policy);
        runtime
            .recover_committed_with_handoff(1000, |candidate, _lease| {
                request_authoritative_asset_graph_reindex(
                    &app_data_root,
                    candidate.workspace_id().as_str(),
                    candidate.document_id().as_str(),
                    candidate.change_kind(),
                )
                .map_err(|_| cabinet_adapters::local_mutate_document_attachments_runtime::LocalAttachmentMutationProjectionRecoveryError::RecoveryRequired)
            })
            .map_err(|_| "DOCUMENT_ATTACHMENT_STARTUP_RECOVERY_FAILED")?;
        Ok(Self {
            app_data_root: app_data_root.clone(),
            mutation_lock: LocalDocumentMutationLock::new(app_data_root.clone()),
            runtime: Mutex::new(runtime),
            metadata: DurableAssetMetadataCatalog::new(app_data_root),
            body_policy,
        })
    }

    pub fn execute(
        &self,
        request: DesktopDocumentAttachmentMutationRequestDto,
    ) -> DesktopDocumentAttachmentMutationResponse {
        // Root authority precedes metadata existence checks and the document lock.
        // Keep this lease alive through projections and the Graph handoff below.
        let (scope_workspace, scope_asset) = match &request {
            DesktopDocumentAttachmentMutationRequestDto::Link { workspace_id, asset_id, .. }
            | DesktopDocumentAttachmentMutationRequestDto::Unlink { workspace_id, asset_id, .. } =>
                (workspace_id.as_str(), asset_id.as_str()),
        };
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let lease = match acquire_asset_reference_mutation_guard(
            &claims, &self.app_data_root, scope_workspace, scope_asset,
        ) {
            Ok(lease) => lease,
            Err(WorkspaceAssetMutationGuardError::InvalidScope) =>
                return DesktopDocumentAttachmentMutationResponse::invalid_input(),
            Err(error) => return DesktopDocumentAttachmentMutationResponse::failure(
                error.code(), asset_mutation_guard_retryable(error), false,
            ),
        };
        let request_asset = match AssetId::from_sha256_hex(scope_asset) {
            Ok(asset) => asset,
            Err(_) => return DesktopDocumentAttachmentMutationResponse::invalid_input(),
        };
        let (input, workspace_id, document_id) = match request {
            DesktopDocumentAttachmentMutationRequestDto::Link {
                operation_id,
                workspace_id,
                document_id,
                expected_current_version_token,
                asset_id,
                label,
            } => {
                let workspace = match WorkspaceId::new(&workspace_id) {
                    Ok(value) => value,
                    Err(_) => return DesktopDocumentAttachmentMutationResponse::invalid_input(),
                };
                let asset = match cabinet_domain::asset::AssetId::from_sha256_hex(&asset_id) {
                    Ok(value) => value,
                    Err(_) => return DesktopDocumentAttachmentMutationResponse::invalid_input(),
                };
                match self.metadata.get(&workspace, &asset) {
                    Ok(Some(_)) => {}
                    Ok(None) => {
                        return DesktopDocumentAttachmentMutationResponse::failure(
                            "DOCUMENT_ATTACHMENT_ASSET_NOT_FOUND",
                            false,
                            false,
                        );
                    }
                    Err(_) => {
                        return DesktopDocumentAttachmentMutationResponse::failure(
                            "DOCUMENT_ATTACHMENT_STORAGE_UNAVAILABLE",
                            true,
                            false,
                        );
                    }
                }
                (
                    MutateDocumentAttachmentsInput::link(
                        &operation_id,
                        &workspace_id,
                        &document_id,
                        &expected_current_version_token,
                        &asset_id,
                        &label,
                        "local-user",
                        "첨부 파일 연결",
                    ),
                    workspace_id,
                    document_id,
                )
            }
            DesktopDocumentAttachmentMutationRequestDto::Unlink {
                operation_id,
                workspace_id,
                document_id,
                expected_current_version_token,
                asset_id,
            } => (
                MutateDocumentAttachmentsInput::unlink(
                    &operation_id,
                    &workspace_id,
                    &document_id,
                    &expected_current_version_token,
                    &asset_id,
                    "local-user",
                    "첨부 파일 해제",
                ),
                workspace_id,
                document_id,
            ),
        };
        let workspace = match WorkspaceId::new(&workspace_id) {
            Ok(value) => value,
            Err(_) => return DesktopDocumentAttachmentMutationResponse::invalid_input(),
        };
        let document = match DocumentId::new(&document_id) {
            Ok(value) => value,
            Err(_) => return DesktopDocumentAttachmentMutationResponse::invalid_input(),
        };
        let mutation_guard = match self.mutation_lock.acquire(&workspace, &document) {
            Ok(guard) => guard,
            Err(_) => {
                return DesktopDocumentAttachmentMutationResponse::failure(
                    "DOCUMENT_ATTACHMENT_STORAGE_UNAVAILABLE",
                    true,
                    false,
                );
            }
        };
        let input = match self.authorize_attachment_scope(input, &workspace, &document, &request_asset, &lease) {
            Ok(input) => input,
            Err(response) => return response,
        };
        let mut runtime = match self.runtime.lock() {
            Ok(value) => value,
            Err(_) => {
                return DesktopDocumentAttachmentMutationResponse::failure(
                    "DOCUMENT_ATTACHMENT_RECOVERY_REQUIRED",
                    true,
                    true,
                );
            }
        };
        match runtime.execute_with_guard(input, &mutation_guard) {
            Ok(output) => {
                let delta = output.delta();
                let change_kind = match delta {
                    AttachmentSnapshotDelta::Unlinked => ProjectionChangeKind::AssetDetached,
                    AttachmentSnapshotDelta::Linked
                    | AttachmentSnapshotDelta::Relabeled
                    | AttachmentSnapshotDelta::Unchanged => ProjectionChangeKind::AssetAttached,
                };
                if request_authoritative_asset_graph_reindex(
                    &self.app_data_root,
                    &workspace_id,
                    &document_id,
                    change_kind,
                )
                .is_err()
                {
                    return DesktopDocumentAttachmentMutationResponse::failure(
                        "DOCUMENT_ATTACHMENT_RECOVERY_REQUIRED",
                        true,
                        true,
                    );
                }
                let outcome_name = match output.kind() {
                    MutateDocumentAttachmentsOutcomeKind::Fresh => "fresh",
                    MutateDocumentAttachmentsOutcomeKind::Replayed => "replayed",
                    MutateDocumentAttachmentsOutcomeKind::NoChange => "no_change",
                };
                let delta_name = match delta {
                    AttachmentSnapshotDelta::Linked => "linked",
                    AttachmentSnapshotDelta::Relabeled => "relabeled",
                    AttachmentSnapshotDelta::Unlinked => "unlinked",
                    AttachmentSnapshotDelta::Unchanged => "unchanged",
                };
                DesktopDocumentAttachmentMutationResponse::success(
                    outcome_name,
                    delta_name,
                    output.revision_number().value(),
                )
            }
            Err(error) => map_document_attachment_mutation_error(error),
        }
    }

    /// Expands the initial target authorization under the existing lease, never by
    /// acquiring a second claim. Current and expected snapshots plus complete actual
    /// associations bound all references projection/replay can rewrite.
    fn authorize_attachment_scope(
        &self,
        input: MutateDocumentAttachmentsInput,
        workspace: &WorkspaceId,
        document: &DocumentId,
        request_asset: &AssetId,
        lease: &WorkspaceAssetMutationGuard<'_>,
    ) -> Result<MutateDocumentAttachmentsInput, DesktopDocumentAttachmentMutationResponse> {
        use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
        let failure = || {
            DesktopDocumentAttachmentMutationResponse::failure(
                "DOCUMENT_ATTACHMENT_STORAGE_UNAVAILABLE",
                true,
                false,
            )
        };
        let expected = VersionId::new(input.expected_current_version())
            .map_err(|_| DesktopDocumentAttachmentMutationResponse::invalid_input())?;
        let pointer = LocalCurrentDocumentVersionPointer::new(
            self.app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
        );
        let current = pointer
            .load_current_version(workspace, document)
            .map_err(|_| failure())?
            .ok_or_else(failure)?;
        let versions = LocalVersionStore::with_body_policy(
            self.app_data_root.join(LOCAL_DOCUMENT_VERSION_ROOT),
            self.body_policy,
        );
        let associations = DurableAssetAssociationCatalog::new(self.app_data_root.clone())
            .list_workspace_associations_complete(workspace, 50_000)
            .map_err(|_| failure())?;
        let baseline = associations
            .iter()
            .filter(|association| association.document_id() == document)
            .map(|association| {
                cabinet_domain::asset::AssetReference::new(
                    association.asset_id().clone(),
                    association.label(),
                )
                .map_err(|_| failure())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut targets = baseline
            .iter()
            .map(|reference| reference.asset_id().clone())
            .collect::<Vec<_>>();
        targets.push(request_asset.clone());
        let mut unknown_expected = false;
        for version in [&expected, &current] {
            let record = versions
                .get_committed_version_record(workspace, document, version)
                .map_err(|_| failure())?
                .ok_or_else(|| {
                    map_document_attachment_mutation_error(MutateDocumentAttachmentsError::NotFound)
                })?;
            if version == &expected {
                unknown_expected = record.snapshot().attachment_state().is_legacy_unknown();
            }
            if let Some(references) = record.snapshot().attachment_state().references() {
                targets.extend(
                    references
                        .iter()
                        .map(|reference| reference.asset_id().clone()),
                );
            }
        }
        targets.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        targets.dedup();
        lease
            .authorize_scope(
                WorkspaceAssetMutationScope::Targets(&targets),
                &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
            )
            .map_err(|error| {
                DesktopDocumentAttachmentMutationResponse::failure(
                    error.code(),
                    asset_mutation_guard_retryable(error),
                    false,
                )
            })?;
        Ok(if unknown_expected {
            input.with_legacy_attachment_baseline(baseline)
        } else {
            input
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum DesktopDocumentAttachmentMutationRequestDto {
    Link {
        operation_id: String,
        workspace_id: String,
        document_id: String,
        expected_current_version_token: String,
        asset_id: String,
        label: String,
    },
    Unlink {
        operation_id: String,
        workspace_id: String,
        document_id: String,
        expected_current_version_token: String,
        asset_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentAttachmentMutationResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision_number: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
    pub repair_required: bool,
}

impl DesktopDocumentAttachmentMutationResponse {
    fn success(outcome: &str, delta: &str, revision_number: u64) -> Self {
        Self {
            ok: true,
            outcome: Some(outcome.to_string()),
            delta: Some(delta.to_string()),
            revision_number: Some(revision_number),
            error_code: None,
            retryable: false,
            repair_required: false,
        }
    }

    fn invalid_input() -> Self {
        Self::failure("DOCUMENT_ATTACHMENT_INVALID_INPUT", false, false)
    }

    fn failure(error_code: &str, retryable: bool, repair_required: bool) -> Self {
        Self {
            ok: false,
            outcome: None,
            delta: None,
            revision_number: None,
            error_code: Some(error_code.to_string()),
            retryable,
            repair_required,
        }
    }
}

fn map_document_attachment_mutation_error(
    error: MutateDocumentAttachmentsError,
) -> DesktopDocumentAttachmentMutationResponse {
    match error {
        MutateDocumentAttachmentsError::InvalidInput => {
            DesktopDocumentAttachmentMutationResponse::invalid_input()
        }
        MutateDocumentAttachmentsError::NotFound => {
            DesktopDocumentAttachmentMutationResponse::failure(
                "DOCUMENT_ATTACHMENT_DOCUMENT_NOT_FOUND",
                false,
                false,
            )
        }
        MutateDocumentAttachmentsError::LegacyBaselineRequired => {
            DesktopDocumentAttachmentMutationResponse::failure(
                "DOCUMENT_ATTACHMENT_LEGACY_BASELINE_REQUIRED",
                false,
                true,
            )
        }
        MutateDocumentAttachmentsError::OperationConflict
        | MutateDocumentAttachmentsError::CommitConflict => {
            DesktopDocumentAttachmentMutationResponse::failure(
                "DOCUMENT_ATTACHMENT_CONFLICT",
                false,
                false,
            )
        }
        MutateDocumentAttachmentsError::RecoveryRequired => {
            DesktopDocumentAttachmentMutationResponse::failure(
                "DOCUMENT_ATTACHMENT_RECOVERY_REQUIRED",
                true,
                true,
            )
        }
        MutateDocumentAttachmentsError::CorruptedData => {
            DesktopDocumentAttachmentMutationResponse::failure(
                "DOCUMENT_ATTACHMENT_CORRUPTED_DATA",
                false,
                true,
            )
        }
        MutateDocumentAttachmentsError::StorageUnavailable
        | MutateDocumentAttachmentsError::FingerprintUnavailable
        | MutateDocumentAttachmentsError::MetadataUnavailable
        | MutateDocumentAttachmentsError::JournalUnavailable
        | MutateDocumentAttachmentsError::CommitUnavailable => {
            DesktopDocumentAttachmentMutationResponse::failure(
                "DOCUMENT_ATTACHMENT_STORAGE_UNAVAILABLE",
                true,
                false,
            )
        }
    }
}

#[derive(Clone)]
pub struct DesktopDocumentAssetsRuntime {
    app_data_root: PathBuf,
    body_policy: DocumentBodyPolicy,
    documents: LocalDocumentRepository,
    metadata: DurableAssetMetadataCatalog,
    page_limit: usize,
    preview_max_bytes: usize,
    external_opener: Arc<dyn AssetExternalOpener>,
}

impl DesktopDocumentAssetsRuntime {
    pub fn new(app_data_root: PathBuf, max_body_bytes: usize) -> Result<Self, &'static str> {
        Self::with_preview_limit(app_data_root, max_body_bytes, 2 * 1024 * 1024)
    }

    pub fn with_preview_limit(
        app_data_root: PathBuf,
        max_body_bytes: usize,
        preview_max_bytes: usize,
    ) -> Result<Self, &'static str> {
        Self::with_preview_limit_and_opener(
            app_data_root.clone(),
            max_body_bytes,
            preview_max_bytes,
            Arc::new(LocalAssetExternalOpener::new(app_data_root)),
        )
    }

    pub fn with_preview_limit_and_opener(
        app_data_root: PathBuf,
        max_body_bytes: usize,
        preview_max_bytes: usize,
        external_opener: Arc<dyn AssetExternalOpener>,
    ) -> Result<Self, &'static str> {
        if preview_max_bytes == 0 {
            return Err("ASSET_INVALID_PREVIEW_POLICY");
        }
        let policy =
            DocumentBodyPolicy::new(max_body_bytes).map_err(|_| "ASSET_INVALID_BODY_POLICY")?;
        Ok(Self {
            app_data_root: app_data_root.clone(),
            body_policy: policy,
            documents: LocalDocumentRepository::with_body_policy(
                app_data_root.join("authoring-current"),
                policy,
            ),
            metadata: DurableAssetMetadataCatalog::new(app_data_root.clone()),
            page_limit: 200,
            preview_max_bytes,
            external_opener,
        })
    }

    pub fn execute(
        &self,
        request: DesktopLocalCommandRequestDto,
    ) -> DesktopDocumentAssetsCommandResponse {
        let (input, workspace_id, document_id) =
            match map_core_local_desktop_command_request(to_platform_runtime_request(request)) {
                Ok(LocalDesktopUsecaseInput::ListDocumentAssets {
                    workspace_id,
                    document_id,
                }) => (
                    ListCatalogDocumentAssetsInput::new(
                        &workspace_id,
                        &document_id,
                        self.page_limit,
                    ),
                    workspace_id,
                    document_id,
                ),
                _ => {
                    return DesktopDocumentAssetsCommandResponse::failure(
                        ListCatalogDocumentAssetsError::InvalidInput,
                    );
                }
            };
        let input = match input {
            Ok(value) => value,
            Err(error) => return DesktopDocumentAssetsCommandResponse::failure(error),
        };
        match ListCatalogDocumentAssetsUsecase::new().execute(
            input,
            &self.documents,
            &DurableAssetAssociationCatalog::new(self.app_data_root.clone()),
            &self.metadata,
        ) {
            Ok(output) => {
                DesktopDocumentAssetsCommandResponse::success(&workspace_id, &document_id, output)
            }
            Err(error) => DesktopDocumentAssetsCommandResponse::failure(error),
        }
    }

    pub fn detail(&self, request: DesktopAssetDetailRequestDto) -> DesktopAssetDetailResponse {
        let input = match GetAssetDetailInput::new(
            &request.workspace_id,
            &request.asset_id,
            self.page_limit,
        ) {
            Ok(value) => value,
            Err(error) => return DesktopAssetDetailResponse::failure(error),
        };
        match GetAssetDetailUsecase::new().execute(
            input,
            &self.metadata,
            &DurableAssetAssociationCatalog::new(self.app_data_root.clone()),
        ) {
            Ok(output) => {
                let workspace_id = match WorkspaceId::new(&request.workspace_id) {
                    Ok(value) => value,
                    Err(_) => return DesktopAssetDetailResponse::invalid_title_request(),
                };
                let document_ids: Vec<DocumentId> = output
                    .linked_documents()
                    .iter()
                    .map(|association| association.document_id().clone())
                    .collect();
                let linked_documents = match self
                    .documents
                    .get_current_titles(&workspace_id, &document_ids)
                {
                    Ok(lookups) => lookups
                        .into_iter()
                        .map(|lookup| DesktopAssetLinkedDocumentDto {
                            document_id: lookup.document_id().as_str().to_string(),
                            title: lookup.title().map(|title| title.as_str().to_string()),
                            state: if lookup.title().is_some() {
                                "available".to_string()
                            } else {
                                "missing".to_string()
                            },
                        })
                        .collect(),
                    Err(_) => return DesktopAssetDetailResponse::title_resolution_failure(),
                };
                DesktopAssetDetailResponse::success(output, linked_documents)
            }
            Err(error) => DesktopAssetDetailResponse::failure(error),
        }
    }

    pub fn preview(&self, request: DesktopAssetDetailRequestDto) -> DesktopAssetPreviewResponse {
        let input = match GetAssetPreviewInput::new(
            &request.workspace_id,
            &request.asset_id,
            self.preview_max_bytes,
        ) {
            Ok(value) => value,
            Err(error) => return DesktopAssetPreviewResponse::failure(error),
        };
        match GetAssetPreviewUsecase::new().execute(
            input,
            &self.metadata,
            &LocalAssetPreviewReader::new(self.app_data_root.clone()),
        ) {
            Ok(output) => DesktopAssetPreviewResponse::success(&request.asset_id, output),
            Err(error) => DesktopAssetPreviewResponse::failure(error),
        }
    }

    pub fn open_external(
        &self,
        request: DesktopAssetDetailRequestDto,
    ) -> DesktopAssetExternalOpenResponse {
        let input = match OpenAssetExternallyInput::new(&request.workspace_id, &request.asset_id) {
            Ok(value) => value,
            Err(error) => return DesktopAssetExternalOpenResponse::failure(error),
        };
        let mut product_logger = DesktopAssetExternalOpenProductLogSink::default();
        match OpenAssetExternallyUsecase::new().execute(
            input,
            &self.metadata,
            self.external_opener.as_ref(),
            &mut product_logger,
        ) {
            Ok(output) => DesktopAssetExternalOpenResponse::success(output.opened()),
            Err(error) => DesktopAssetExternalOpenResponse::failure(error),
        }
    }

    pub fn list_workspace(
        &self,
        request: DesktopWorkspaceAssetsRequestDto,
    ) -> DesktopWorkspaceAssetsResponse {
        let input = match ListWorkspaceAssetsInput::new(
            &request.workspace_id,
            request.cursor.as_deref(),
            request.limit,
        ) {
            Ok(value) => value,
            Err(error) => return DesktopWorkspaceAssetsResponse::failure(error),
        };
        match ListWorkspaceAssetsUsecase::new().execute(input, &self.metadata) {
            Ok(output) => DesktopWorkspaceAssetsResponse::success(&request.workspace_id, output),
            Err(error) => DesktopWorkspaceAssetsResponse::failure(error),
        }
    }

    /// Keeps the canonical attachment snapshot and its current projections in one revision.
    pub fn link(&self, request: DesktopAssetLinkRequestDto) -> DesktopAssetLinkResponse {
        if let Err(error) = LinkAssetInput::new(
            &request.workspace_id,
            &request.document_id,
            &request.asset_id,
            &request.label,
        ) {
            return DesktopAssetLinkResponse::failure(error);
        }
        match self.mutate_direct_asset_reference(
            &request.workspace_id,
            &request.document_id,
            &request.asset_id,
            Some(&request.label),
        ) {
            Ok((delta, count)) => DesktopAssetLinkResponse {
                ok: true,
                linked: matches!(delta, AttachmentSnapshotDelta::Linked),
                reference_count: count,
                error_code: None,
                retryable: false,
            },
            Err(error) => DesktopAssetLinkResponse {
                ok: false,
                linked: false,
                reference_count: 0,
                error_code: Some(error.code.to_string()),
                retryable: error.retryable,
            },
        }
    }

    /// Unlinks through an append-only revision; original bytes and other references survive.
    pub fn unlink(&self, request: DesktopAssetUnlinkRequestDto) -> DesktopAssetUnlinkResponse {
        if let Err(error) = UnlinkAssetInput::new(
            &request.workspace_id,
            &request.document_id,
            &request.asset_id,
        ) {
            return DesktopAssetUnlinkResponse::failure(error);
        }
        match self.mutate_direct_asset_reference(
            &request.workspace_id,
            &request.document_id,
            &request.asset_id,
            None,
        ) {
            Ok((delta, count)) => DesktopAssetUnlinkResponse {
                ok: true,
                removed: matches!(delta, AttachmentSnapshotDelta::Unlinked),
                remaining_references: count,
                error_code: None,
                retryable: false,
            },
            Err(error) => DesktopAssetUnlinkResponse {
                ok: false,
                removed: false,
                remaining_references: 0,
                error_code: Some(error.code.to_string()),
                retryable: error.retryable,
            },
        }
    }

    // The initial claim precedes all authoritative reads. The same authority-bound lease
    // then authorizes every old/new asset before projection can rewrite associations.
    fn mutate_direct_asset_reference(
        &self,
        workspace: &str,
        document: &str,
        asset: &str,
        label: Option<&str>,
    ) -> Result<(AttachmentSnapshotDelta, u64), DirectAssetMutationFailure> {
        use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
        use sha2::{Digest, Sha256};
        let workspace_id = WorkspaceId::new(workspace).map_err(|_| {
            DirectAssetMutationFailure::lifecycle(AssetLifecycleError::InvalidInput)
        })?;
        let document_id = DocumentId::new(document).map_err(|_| {
            DirectAssetMutationFailure::lifecycle(AssetLifecycleError::InvalidInput)
        })?;
        let asset_id = AssetId::from_sha256_hex(asset).map_err(|_| {
            DirectAssetMutationFailure::lifecycle(AssetLifecycleError::InvalidInput)
        })?;
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let lease =
            acquire_asset_reference_mutation_guard(&claims, &self.app_data_root, workspace, asset)
                .map_err(DirectAssetMutationFailure::guard)?;
        let document_lock = LocalDocumentMutationLock::new(self.app_data_root.clone());
        let document_guard = document_lock
            .acquire(&workspace_id, &document_id)
            .map_err(|_| {
                DirectAssetMutationFailure::mutation(
                    MutateDocumentAttachmentsError::StorageUnavailable,
                )
            })?;
        if self
            .documents
            .get_current_by_id(&workspace_id, &document_id)
            .map_err(|_| {
                DirectAssetMutationFailure::mutation(
                    MutateDocumentAttachmentsError::StorageUnavailable,
                )
            })?
            .is_none()
        {
            return Err(DirectAssetMutationFailure::lifecycle(
                AssetLifecycleError::DocumentNotFound,
            ));
        }
        if self
            .metadata
            .get(&workspace_id, &asset_id)
            .map_err(|error| {
                DirectAssetMutationFailure::lifecycle(AssetLifecycleError::Metadata(error))
            })?
            .is_none()
        {
            return Err(DirectAssetMutationFailure::lifecycle(
                AssetLifecycleError::AssetNotFound,
            ));
        }
        let pointer = LocalCurrentDocumentVersionPointer::new(
            self.app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
        );
        let current = pointer
            .load_current_version(&workspace_id, &document_id)
            .map_err(|_| DirectAssetMutationFailure::mutation(MutateDocumentAttachmentsError::StorageUnavailable))?
            .ok_or_else(|| DirectAssetMutationFailure::mutation(MutateDocumentAttachmentsError::NotFound))?;
        let versions = LocalVersionStore::with_body_policy(
            self.app_data_root.join(LOCAL_DOCUMENT_VERSION_ROOT),
            self.body_policy,
        );
        let record = versions
            .get_committed_version_record(&workspace_id, &document_id, &current)
            .map_err(|_| {
                DirectAssetMutationFailure::mutation(MutateDocumentAttachmentsError::CorruptedData)
            })?
            .ok_or_else(|| {
                DirectAssetMutationFailure::mutation(MutateDocumentAttachmentsError::NotFound)
            })?;
        let associations = DurableAssetAssociationCatalog::new(self.app_data_root.clone());
        let before = associations
            .list_workspace_associations_complete(&workspace_id, 50_000)
            .map_err(|error| DirectAssetMutationFailure {
                code: error.code(),
                retryable: false,
            })?;
        let mut targets = vec![asset_id.clone()];
        if let Some(references) = record.snapshot().attachment_state().references() {
            targets.extend(
                references
                    .iter()
                    .map(|reference| reference.asset_id().clone()),
            );
        }
        targets.extend(
            before
                .iter()
                .filter(|association| association.document_id() == &document_id)
                .map(|association| association.asset_id().clone()),
        );
        targets.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        targets.dedup();
        lease
            .authorize_scope(
                WorkspaceAssetMutationScope::Targets(&targets),
                &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
            )
            .map_err(DirectAssetMutationFailure::guard)?;
        // A bounded request identity includes exact current version and the entire validated
        // intent. Repeated no-change requests do not append revisions; journal replay remains
        // deterministic for retries of an unchanged current version.
        let identity = serde_json::to_vec(&(workspace, document, current.as_str(), asset, label))
            .map_err(|_| {
            DirectAssetMutationFailure::mutation(MutateDocumentAttachmentsError::InvalidInput)
        })?;
        let operation = format!("assets-reference-{:x}", Sha256::digest(identity));
        let input = match label {
            Some(label) => MutateDocumentAttachmentsInput::link(
                &operation,
                workspace,
                document,
                current.as_str(),
                asset,
                label,
                "local-user",
                "첨부 파일 연결",
            ),
            None => MutateDocumentAttachmentsInput::unlink(
                &operation,
                workspace,
                document,
                current.as_str(),
                asset,
                "local-user",
                "첨부 파일 해제",
            ),
        };
        // The full association snapshot was read under the same live workspace lease.
        // Unknown metadata needs this complete baseline even for an unchanged relation.
        let input = if record.snapshot().attachment_state().is_legacy_unknown() {
            let baseline = before.iter()
                .filter(|association| association.document_id() == &document_id)
                .map(|association| cabinet_domain::asset::AssetReference::new(
                    association.asset_id().clone(), association.label(),
                ).map_err(|_| DirectAssetMutationFailure::mutation(
                    MutateDocumentAttachmentsError::CorruptedData,
                )))
                .collect::<Result<Vec<_>, _>>()?;
            input.with_legacy_attachment_baseline(baseline)
        } else {
            input
        };
        let mut runtime = LocalMutateDocumentAttachmentsRuntime::new(
            self.app_data_root.clone(),
            self.body_policy,
        );
        let output = runtime
            .execute_with_guard(input, &document_guard)
            .map_err(DirectAssetMutationFailure::mutation)?;
        let change = if label.is_some() {
            ProjectionChangeKind::AssetAttached
        } else {
            ProjectionChangeKind::AssetDetached
        };
        request_authoritative_asset_graph_reindex(&self.app_data_root, workspace, document, change)
            .map_err(|_| {
                DirectAssetMutationFailure::mutation(
                    MutateDocumentAttachmentsError::RecoveryRequired,
                )
            })?;
        let after = associations
            .list_workspace_associations_complete(&workspace_id, 50_000)
            .map_err(|error| DirectAssetMutationFailure {
                code: error.code(),
                retryable: true,
            })?;
        let count = after
            .iter()
            .filter(|association| association.asset_id() == &asset_id)
            .count() as u64;
        let mut logger = DesktopAssetLifecycleProductLogSink::default();
        match output.delta() {
            AttachmentSnapshotDelta::Linked => {
                logger.write_product(AssetLifecycleProductEvent::Linked {
                    document_id: document.to_string(),
                })
            }
            AttachmentSnapshotDelta::Unlinked => {
                logger.write_product(AssetLifecycleProductEvent::Unlinked {
                    document_id: document.to_string(),
                })
            }
            AttachmentSnapshotDelta::Relabeled | AttachmentSnapshotDelta::Unchanged => {}
        }
        Ok((output.delta(), count))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetDetailRequestDto {
    pub workspace_id: String,
    pub asset_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetUnlinkRequestDto {
    pub workspace_id: String,
    pub document_id: String,
    pub asset_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopWorkspaceAssetsRequestDto {
    pub workspace_id: String,
    pub cursor: Option<String>,
    pub limit: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetLinkRequestDto {
    pub workspace_id: String,
    pub document_id: String,
    pub asset_id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopWorkspaceAssetsResponse {
    pub ok: bool,
    pub data: Option<DesktopWorkspaceAssetsDataDto>,
    pub error_code: Option<String>,
    pub retryable: bool,
}
impl DesktopWorkspaceAssetsResponse {
    fn success(
        workspace_id: &str,
        output: cabinet_usecases::asset_lifecycle::ListWorkspaceAssetsOutput,
    ) -> Self {
        Self {
            ok: true,
            data: Some(DesktopWorkspaceAssetsDataDto {
                workspace_id: workspace_id.to_string(),
                assets: output
                    .records()
                    .iter()
                    .map(|record| DesktopAssetMetadataDto {
                        asset_id: record.metadata().id().as_str().to_string(),
                        label: record.metadata().file_name().as_str().to_string(),
                        file_name: record.metadata().file_name().as_str().to_string(),
                        media_type: record.metadata().media_type().as_str().to_string(),
                        byte_size: record.metadata().byte_size(),
                        status: "available".to_string(),
                    })
                    .collect(),
                next_cursor: output.next_cursor().map(str::to_string),
            }),
            error_code: None,
            retryable: false,
        }
    }
    fn failure(error: AssetLifecycleError) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error.code().to_string()),
            retryable: asset_lifecycle_retryable(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopWorkspaceAssetsDataDto {
    pub workspace_id: String,
    pub assets: Vec<DesktopAssetMetadataDto>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetLinkResponse {
    pub ok: bool,
    pub linked: bool,
    pub reference_count: u64,
    pub error_code: Option<String>,
    pub retryable: bool,
}
impl DesktopAssetLinkResponse {
    fn failure(error: AssetLifecycleError) -> Self {
        Self {
            ok: false,
            linked: false,
            reference_count: 0,
            error_code: Some(error.code().to_string()),
            retryable: asset_lifecycle_retryable(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetDetailResponse {
    pub ok: bool,
    pub data: Option<DesktopAssetDetailDto>,
    pub error_code: Option<String>,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetPreviewResponse {
    pub ok: bool,
    pub data: Option<DesktopAssetPreviewDto>,
    pub error_code: Option<String>,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetExternalOpenResponse {
    pub ok: bool,
    pub opened: bool,
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopAssetExternalOpenResponse {
    fn success(opened: bool) -> Self {
        Self {
            ok: true,
            opened,
            error_code: None,
            retryable: false,
        }
    }

    fn failure(error: OpenAssetExternallyError) -> Self {
        Self {
            ok: false,
            opened: false,
            error_code: Some(error.code().to_string()),
            retryable: error.retryable(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetPreviewDto {
    pub asset_id: String,
    pub capability: String,
    pub media_type: String,
    pub presentation: String,
    pub content: Option<String>,
}

impl DesktopAssetPreviewResponse {
    fn success(
        asset_id: &str,
        output: cabinet_usecases::asset_preview::GetAssetPreviewOutput,
    ) -> Self {
        let capability = asset_preview_name(output.capability()).to_string();
        let media_type = output.media_type().to_string();
        let (presentation, content) = match output.result() {
            AssetPreviewResult::Unsupported => ("unsupported".to_string(), None),
            AssetPreviewResult::Content(bytes)
                if output.capability() == cabinet_domain::asset::AssetPreviewCapability::Text =>
            {
                match String::from_utf8(bytes.clone()) {
                    Ok(text) => ("text".to_string(), Some(text)),
                    Err(_) => {
                        return Self::failure(AssetPreviewError::Read(
                            cabinet_ports::asset_preview::AssetPreviewReadError::Corrupted,
                        ));
                    }
                }
            }
            AssetPreviewResult::Content(bytes) => (
                "data_url".to_string(),
                Some(format!("data:{media_type};base64,{}", BASE64.encode(bytes))),
            ),
        };
        Self {
            ok: true,
            data: Some(DesktopAssetPreviewDto {
                asset_id: asset_id.to_string(),
                capability,
                media_type,
                presentation,
                content,
            }),
            error_code: None,
            retryable: false,
        }
    }
    fn failure(error: AssetPreviewError) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error.code().to_string()),
            retryable: error.retryable(),
        }
    }
}
impl DesktopAssetDetailResponse {
    fn success(
        output: cabinet_usecases::asset_lifecycle::GetAssetDetailOutput,
        linked_documents: Vec<DesktopAssetLinkedDocumentDto>,
    ) -> Self {
        let record = output.record();
        Self {
            ok: true,
            data: Some(DesktopAssetDetailDto {
                asset_id: record.metadata().id().as_str().to_string(),
                file_name: record.metadata().file_name().as_str().to_string(),
                media_type: record.metadata().media_type().as_str().to_string(),
                byte_size: record.metadata().byte_size(),
                version: record.version(),
                preview_capability: asset_preview_name(record.preview()).to_string(),
                extraction_status: asset_extraction_name(record.extraction()).to_string(),
                reference_count: output.reference_count(),
                linked_document_ids: output
                    .linked_documents()
                    .iter()
                    .map(|value| value.document_id().as_str().to_string())
                    .collect(),
                linked_documents,
            }),
            error_code: None,
            retryable: false,
        }
    }
    fn failure(error: AssetLifecycleError) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error.code().to_string()),
            retryable: asset_lifecycle_retryable(error),
        }
    }

    fn invalid_title_request() -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some("asset_detail.invalid_input".to_string()),
            retryable: false,
        }
    }

    fn title_resolution_failure() -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some("asset_detail.document_titles_unavailable".to_string()),
            retryable: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetDetailDto {
    pub asset_id: String,
    pub file_name: String,
    pub media_type: String,
    pub byte_size: u64,
    pub version: u32,
    pub preview_capability: String,
    pub extraction_status: String,
    pub reference_count: u64,
    pub linked_document_ids: Vec<String>,
    pub linked_documents: Vec<DesktopAssetLinkedDocumentDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetLinkedDocumentDto {
    pub document_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetUnlinkResponse {
    pub ok: bool,
    pub removed: bool,
    pub remaining_references: u64,
    pub error_code: Option<String>,
    pub retryable: bool,
}
impl DesktopAssetUnlinkResponse {
    fn failure(error: AssetLifecycleError) -> Self {
        Self {
            ok: false,
            removed: false,
            remaining_references: 0,
            error_code: Some(error.code().to_string()),
            retryable: asset_lifecycle_retryable(error),
        }
    }
}

struct DirectAssetMutationFailure {
    code: &'static str,
    retryable: bool,
}

impl DirectAssetMutationFailure {
    fn guard(error: WorkspaceAssetMutationGuardError) -> Self {
        Self {
            code: error.code(),
            retryable: asset_mutation_guard_retryable(error),
        }
    }

    fn lifecycle(error: AssetLifecycleError) -> Self {
        Self {
            code: error.code(),
            retryable: asset_lifecycle_retryable(error),
        }
    }

    fn mutation(error: MutateDocumentAttachmentsError) -> Self {
        Self {
            code: error.code(),
            retryable: matches!(
                error,
                MutateDocumentAttachmentsError::StorageUnavailable
                    | MutateDocumentAttachmentsError::JournalUnavailable
                    | MutateDocumentAttachmentsError::CommitUnavailable
                    | MutateDocumentAttachmentsError::RecoveryRequired
            ),
        }
    }
}

#[derive(Default)]
struct DesktopAssetLifecycleProductLogSink(usize);
impl AssetLifecycleProductLogger for DesktopAssetLifecycleProductLogSink {
    fn write_product(&mut self, event: AssetLifecycleProductEvent) {
        match event {
            AssetLifecycleProductEvent::Linked { .. }
            | AssetLifecycleProductEvent::Unlinked { .. } => self.0 = self.0.saturating_add(1),
        }
    }
}

#[derive(Default)]
struct DesktopAssetExternalOpenProductLogSink {
    event_count: usize,
    last_error_code: Option<&'static str>,
}

impl AssetExternalOpenProductLogger for DesktopAssetExternalOpenProductLogSink {
    fn write_product(&mut self, event: AssetExternalOpenProductEvent) {
        self.event_count = self.event_count.saturating_add(1);
        let AssetExternalOpenProductEvent::Failed { error_code } = event;
        self.last_error_code = Some(error_code);
    }
}

const fn asset_lifecycle_retryable(error: AssetLifecycleError) -> bool {
    matches!(
        error,
        AssetLifecycleError::Document(_)
            | AssetLifecycleError::Metadata(_)
            | AssetLifecycleError::Association(_)
    )
}

/// Exact single-target link/unlink participation. The caller retains this lease through
/// association readback and Graph-work handoff; no current-reference scope is inferred from UI.
fn acquire_asset_reference_mutation_guard<'a>(
    claims: &'a LocalWorkspaceMutationClaim,
    root: &Path,
    workspace: &str,
    asset: &str,
) -> Result<WorkspaceAssetMutationGuard<'a>, WorkspaceAssetMutationGuardError> {
    let workspace = WorkspaceId::new(workspace)
        .map_err(|_| WorkspaceAssetMutationGuardError::InvalidScope)?;
    let asset = AssetId::from_sha256_hex(asset)
        .map_err(|_| WorkspaceAssetMutationGuardError::InvalidScope)?;
    AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
        &workspace,
        WorkspaceAssetMutationScope::Targets(&[asset]),
        claims,
        &DurableAssetOriginalDeletionOperationRepository::new(root.to_path_buf()),
    )
}

const fn asset_mutation_guard_retryable(error: WorkspaceAssetMutationGuardError) -> bool {
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepositoryError as RepositoryError;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimError as ClaimError;
    matches!(
        error,
        WorkspaceAssetMutationGuardError::AssetReserved
            | WorkspaceAssetMutationGuardError::Claim(
                ClaimError::Conflict | ClaimError::StorageUnavailable
            )
            | WorkspaceAssetMutationGuardError::ReservationRead(
                RepositoryError::Conflict
                    | RepositoryError::AssetReserved
                    | RepositoryError::StorageUnavailable
            )
    )
}
const fn asset_preview_name(value: cabinet_domain::asset::AssetPreviewCapability) -> &'static str {
    use cabinet_domain::asset::AssetPreviewCapability::*;
    match value {
        Image => "image",
        Pdf => "pdf",
        Text => "text",
        Unsupported => "unsupported",
    }
}
const fn asset_extraction_name(
    value: cabinet_domain::asset::AssetExtractionStatus,
) -> &'static str {
    use cabinet_domain::asset::AssetExtractionStatus::*;
    match value {
        NotRequested => "not_requested",
        Pending => "pending",
        Ready => "ready",
        Unsupported => "unsupported",
        Failed => "failed",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentAssetsCommandResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopDocumentAssetsDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopDocumentAssetsCommandResponse {
    fn success(
        workspace_id: &str,
        document_id: &str,
        output: cabinet_usecases::asset_import::ListCatalogDocumentAssetsOutput,
    ) -> Self {
        let assets = output
            .assets()
            .iter()
            .map(|record| DesktopAssetMetadataDto {
                asset_id: record.asset_id().as_str().to_string(),
                label: record.label().to_string(),
                file_name: record.record().metadata().file_name().as_str().to_string(),
                media_type: record.record().metadata().media_type().as_str().to_string(),
                byte_size: record.record().metadata().byte_size(),
                status: "available".to_string(),
            })
            .collect();
        Self {
            ok: true,
            data: Some(DesktopDocumentAssetsDataDto {
                query_name: "list-document-assets".to_string(),
                workspace_id: workspace_id.to_string(),
                document_id: document_id.to_string(),
                assets,
            }),
            error_code: None,
            retryable: false,
        }
    }

    fn failure(error: ListCatalogDocumentAssetsError) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error.code().to_string()),
            retryable: matches!(
                error,
                ListCatalogDocumentAssetsError::Document(_)
                    | ListCatalogDocumentAssetsError::Association(_)
                    | ListCatalogDocumentAssetsError::Metadata(_)
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentAssetsDataDto {
    pub query_name: String,
    pub workspace_id: String,
    pub document_id: String,
    pub assets: Vec<DesktopAssetMetadataDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAssetMetadataDto {
    pub asset_id: String,
    pub label: String,
    pub file_name: String,
    pub media_type: String,
    pub byte_size: u64,
    pub status: String,
}

type DesktopCompositeGraphProjectionStore = CompositeGraphProjectionStore<
    DurableLocalGraphProjectionStore,
    DurableCanvasGraphRelationProjectionStore,
>;
type DesktopWorkspaceGraphSnapshotAdapter = LocalWorkspaceGraphSnapshotAdapter<
    LocalDocumentRepository,
    DesktopCompositeGraphProjectionStore,
    DurableWorkspaceGraphRevisionSource,
>;

const DESKTOP_CANVAS_GRAPH_SOURCE_LIMIT: usize = 256;

fn desktop_composite_graph_store(app_data_root: &Path) -> DesktopCompositeGraphProjectionStore {
    CompositeGraphProjectionStore::new(
        DurableLocalGraphProjectionStore::new(app_data_root.to_path_buf()),
        DurableCanvasGraphRelationProjectionStore::new(app_data_root.to_path_buf()),
        DESKTOP_CANVAS_GRAPH_SOURCE_LIMIT,
    )
    .expect("fixed desktop Canvas graph source policy must be valid")
}

const DESKTOP_GRAPH_PREFERENCE_SCHEMA_VERSION: u8 = 5;
const DESKTOP_GRAPH_PREFERENCE_ROOT: &str = "ui-settings/graph";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGraphCameraPreferenceDto {
    pub center_x: f64,
    pub center_y: f64,
    pub zoom_percent: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGraphGroupPreferenceDto {
    pub id: String,
    pub query: String,
    pub color: String,
    pub priority: u16,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGraphDisplayPreferenceDto {
    pub arrows: bool,
    pub label_fade_percent: f64,
    pub node_scale_percent: f64,
    pub link_thickness_percent: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGraphForcePreferenceDto {
    pub center_strength_percent: f64,
    pub repel_strength_percent: f64,
    pub link_strength_percent: f64,
    pub link_distance_percent: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGraphModePreferenceDto {
    pub depth: u8,
    pub direction: String,
    pub include_unresolved: bool,
    pub include_assets: bool,
    pub include_external: bool,
    pub include_tags: bool,
    pub show_orphans: bool,
    pub existing_documents_only: bool,
    pub camera: DesktopGraphCameraPreferenceDto,
    pub groups: Vec<DesktopGraphGroupPreferenceDto>,
    pub display: DesktopGraphDisplayPreferenceDto,
    pub forces: DesktopGraphForcePreferenceDto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGraphPreferenceDto {
    pub schema_version: u8,
    pub global: DesktopGraphModePreferenceDto,
    pub local: DesktopGraphModePreferenceDto,
}

impl Default for DesktopGraphPreferenceDto {
    fn default() -> Self {
        Self {
            schema_version: DESKTOP_GRAPH_PREFERENCE_SCHEMA_VERSION,
            global: DesktopGraphModePreferenceDto::default(),
            local: DesktopGraphModePreferenceDto::default(),
        }
    }
}

impl Default for DesktopGraphModePreferenceDto {
    fn default() -> Self {
        Self {
            depth: 1,
            direction: "both".to_string(),
            include_unresolved: true,
            include_assets: true,
            include_external: false,
            include_tags: false,
            show_orphans: true,
            existing_documents_only: true,
            camera: DesktopGraphCameraPreferenceDto {
                center_x: 0.0,
                center_y: 0.0,
                zoom_percent: 100.0,
            },
            groups: Vec::new(),
            display: DesktopGraphDisplayPreferenceDto {
                arrows: true,
                label_fade_percent: 100.0,
                node_scale_percent: 100.0,
                link_thickness_percent: 100.0,
            },
            forces: DesktopGraphForcePreferenceDto {
                center_strength_percent: 100.0,
                repel_strength_percent: 100.0,
                link_strength_percent: 100.0,
                link_distance_percent: 100.0,
            },
        }
    }
}

impl DesktopGraphPreferenceDto {
    fn is_valid(&self) -> bool {
        self.schema_version == DESKTOP_GRAPH_PREFERENCE_SCHEMA_VERSION
            && self.global.is_valid()
            && self.local.is_valid()
    }
}

impl DesktopGraphModePreferenceDto {
    fn is_valid(&self) -> bool {
        matches!(self.depth, 1 | 2)
            && matches!(self.direction.as_str(), "incoming" | "outgoing" | "both")
            && self.camera.center_x.is_finite()
            && self.camera.center_x.abs() <= 1_000_000.0
            && self.camera.center_y.is_finite()
            && self.camera.center_y.abs() <= 1_000_000.0
            && self.camera.zoom_percent.is_finite()
            && (25.0..=400.0).contains(&self.camera.zoom_percent)
            && self.groups_are_valid()
            && finite_in(self.display.label_fade_percent, 0.0, 200.0)
            && finite_in(self.display.node_scale_percent, 50.0, 200.0)
            && finite_in(self.display.link_thickness_percent, 25.0, 300.0)
            && finite_in(self.forces.center_strength_percent, 0.0, 200.0)
            && finite_in(self.forces.repel_strength_percent, 0.0, 200.0)
            && finite_in(self.forces.link_strength_percent, 0.0, 200.0)
            && finite_in(self.forces.link_distance_percent, 25.0, 300.0)
    }

    fn groups_are_valid(&self) -> bool {
        if self.groups.len() > 32 {
            return false;
        }
        let mut priorities = std::collections::BTreeSet::new();
        self.groups.iter().all(|group| {
            let id_valid = !group.id.is_empty()
                && group.id.len() <= 64
                && group.id.bytes().enumerate().all(|(index, byte)| {
                    byte.is_ascii_alphanumeric() || index > 0 && matches!(byte, b'_' | b'-')
                });
            id_valid
                && !group.query.is_empty()
                && group.query.len() <= 256
                && matches!(
                    group.color.as_str(),
                    "teal" | "blue" | "amber" | "rose" | "gray" | "violet"
                )
                && group.priority <= 999
                && priorities.insert(group.priority)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyDesktopGraphPreferenceDto {
    schema_version: u8,
    depth: u8,
    direction: String,
    include_unresolved: bool,
    include_assets: bool,
    #[serde(default)]
    include_external: bool,
    camera: DesktopGraphCameraPreferenceDto,
}

impl LegacyDesktopGraphPreferenceDto {
    fn migrate(self) -> Option<DesktopGraphPreferenceDto> {
        if !matches!(self.schema_version, 1 | 2) {
            return None;
        }
        let defaults = DesktopGraphModePreferenceDto::default();
        let mode = DesktopGraphModePreferenceDto {
            depth: self.depth,
            direction: self.direction,
            include_unresolved: self.include_unresolved,
            include_assets: self.include_assets,
            include_external: self.schema_version == 2 && self.include_external,
            camera: self.camera,
            ..defaults
        };
        let preference = DesktopGraphPreferenceDto {
            schema_version: DESKTOP_GRAPH_PREFERENCE_SCHEMA_VERSION,
            global: mode.clone(),
            local: mode,
        };
        preference.is_valid().then_some(preference)
    }
}

fn finite_in(value: f64, minimum: f64, maximum: f64) -> bool {
    value.is_finite() && (minimum..=maximum).contains(&value)
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGraphPreferenceLoadRequestDto {
    pub workspace_id: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGraphPreferenceSaveRequestDto {
    pub workspace_id: String,
    pub preference: DesktopGraphPreferenceDto,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGraphPreferenceLoadResponse {
    pub ok: bool,
    pub data: Option<DesktopGraphPreferenceDto>,
    pub error_code: Option<String>,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGraphPreferenceSaveDataDto {
    pub saved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGraphPreferenceSaveResponse {
    pub ok: bool,
    pub data: Option<DesktopGraphPreferenceSaveDataDto>,
    pub error_code: Option<String>,
    pub retryable: bool,
}

#[derive(Debug)]
pub struct DesktopGraphPreferenceRuntime {
    root: PathBuf,
    write_lock: Mutex<()>,
}

impl DesktopGraphPreferenceRuntime {
    pub fn new(app_data_root: PathBuf) -> Self {
        Self {
            root: app_data_root.join(DESKTOP_GRAPH_PREFERENCE_ROOT),
            write_lock: Mutex::new(()),
        }
    }

    pub fn load(
        &self,
        request: DesktopGraphPreferenceLoadRequestDto,
    ) -> DesktopGraphPreferenceLoadResponse {
        let Some(path) = self.preference_path(&request.workspace_id) else {
            return graph_preference_load_failure("GRAPH_PREFERENCE_WORKSPACE_INVALID", false);
        };
        let preference = fs::read(&path)
            .ok()
            .and_then(|bytes| deserialize_graph_preference(&bytes))
            .unwrap_or_default();
        DesktopGraphPreferenceLoadResponse {
            ok: true,
            data: Some(preference),
            error_code: None,
            retryable: false,
        }
    }

    pub fn save(
        &self,
        request: DesktopGraphPreferenceSaveRequestDto,
    ) -> DesktopGraphPreferenceSaveResponse {
        let Some(path) = self.preference_path(&request.workspace_id) else {
            return graph_preference_save_failure("GRAPH_PREFERENCE_WORKSPACE_INVALID", false);
        };
        if !request.preference.is_valid() {
            return graph_preference_save_failure("GRAPH_PREFERENCE_INVALID", false);
        }
        let Ok(_guard) = self.write_lock.lock() else {
            return graph_preference_save_failure("GRAPH_PREFERENCE_STORAGE_FAILED", true);
        };
        let Some(parent) = path.parent() else {
            return graph_preference_save_failure("GRAPH_PREFERENCE_STORAGE_FAILED", false);
        };
        if fs::create_dir_all(parent).is_err() {
            return graph_preference_save_failure("GRAPH_PREFERENCE_STORAGE_FAILED", true);
        }
        let temporary = path.with_extension("json.tmp");
        let write_result = serde_json::to_vec(&request.preference)
            .map_err(|_| ())
            .and_then(|bytes| fs::write(&temporary, bytes).map_err(|_| ()))
            .and_then(|_| fs::rename(&temporary, &path).map_err(|_| ()));
        if write_result.is_err() {
            let _ = fs::remove_file(temporary);
            return graph_preference_save_failure("GRAPH_PREFERENCE_STORAGE_FAILED", true);
        }
        DesktopGraphPreferenceSaveResponse {
            ok: true,
            data: Some(DesktopGraphPreferenceSaveDataDto { saved: true }),
            error_code: None,
            retryable: false,
        }
    }

    fn preference_path(&self, workspace_id: &str) -> Option<PathBuf> {
        let trimmed = workspace_id.trim();
        if trimmed.is_empty() || trimmed.len() > 128 {
            return None;
        }
        let key = trimmed
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        Some(self.root.join(format!("{key}.json")))
    }
}

fn deserialize_graph_preference(bytes: &[u8]) -> Option<DesktopGraphPreferenceDto> {
    let mut value = serde_json::from_slice::<serde_json::Value>(bytes).ok()?;
    match value
        .get("schemaVersion")
        .and_then(serde_json::Value::as_u64)
    {
        Some(5) => serde_json::from_value::<DesktopGraphPreferenceDto>(value)
            .ok()
            .filter(DesktopGraphPreferenceDto::is_valid),
        Some(4) => {
            value["schemaVersion"] = serde_json::Value::from(5);
            for mode in ["global", "local"] {
                value
                    .get_mut(mode)?
                    .as_object_mut()?
                    .insert("includeTags".into(), serde_json::Value::Bool(false));
            }
            serde_json::from_value::<DesktopGraphPreferenceDto>(value)
                .ok()
                .filter(DesktopGraphPreferenceDto::is_valid)
        }
        Some(3) => {
            value["schemaVersion"] = serde_json::Value::from(5);
            for mode in ["global", "local"] {
                let object = value.get_mut(mode)?.as_object_mut()?;
                object.insert("showOrphans".into(), serde_json::Value::Bool(true));
                object.insert(
                    "existingDocumentsOnly".into(),
                    serde_json::Value::Bool(true),
                );
                object.insert("includeTags".into(), serde_json::Value::Bool(false));
            }
            serde_json::from_value::<DesktopGraphPreferenceDto>(value)
                .ok()
                .filter(DesktopGraphPreferenceDto::is_valid)
        }
        Some(1 | 2) => serde_json::from_value::<LegacyDesktopGraphPreferenceDto>(value)
            .ok()
            .and_then(LegacyDesktopGraphPreferenceDto::migrate),
        _ => None,
    }
}

fn graph_preference_load_failure(
    code: &str,
    retryable: bool,
) -> DesktopGraphPreferenceLoadResponse {
    DesktopGraphPreferenceLoadResponse {
        ok: false,
        data: None,
        error_code: Some(code.to_string()),
        retryable,
    }
}

fn graph_preference_save_failure(
    code: &str,
    retryable: bool,
) -> DesktopGraphPreferenceSaveResponse {
    DesktopGraphPreferenceSaveResponse {
        ok: false,
        data: None,
        error_code: Some(code.to_string()),
        retryable,
    }
}

#[derive(Debug, Clone)]
pub struct DesktopKnowledgeGraphRuntime {
    projection_store: DesktopCompositeGraphProjectionStore,
    documents: LocalDocumentRepository,
    links: DurableLocalLinkIndex,
    current_versions: LocalCurrentDocumentVersionPointer,
    assets: DurableAssetMetadataCatalog,
}

#[derive(Debug, Clone)]
pub struct DesktopGlobalKnowledgeGraphRuntime {
    snapshots: DesktopWorkspaceGraphSnapshotAdapter,
    current_versions: LocalCurrentDocumentVersionPointer,
    documents: LocalDocumentRepository,
    assets: DurableAssetMetadataCatalog,
    continuation_codec: GlobalGraphContinuationTokenCodec,
}
impl DesktopGlobalKnowledgeGraphRuntime {
    pub fn new(app_data_root: PathBuf) -> Self {
        let documents = LocalDocumentRepository::new(app_data_root.join("authoring-current"));
        let projection_store = desktop_composite_graph_store(&app_data_root);
        let revision_source = DurableWorkspaceGraphRevisionSource::new(
            app_data_root.join("authoring-current"),
            app_data_root.clone(),
        );
        Self {
            snapshots: LocalWorkspaceGraphSnapshotAdapter::new(
                documents.clone(),
                projection_store,
                revision_source,
            ),
            current_versions: LocalCurrentDocumentVersionPointer::new(
                app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
            ),
            documents,
            assets: DurableAssetMetadataCatalog::new(app_data_root),
            continuation_codec: GlobalGraphContinuationTokenCodec::new(),
        }
    }
    pub fn execute(
        &self,
        request: DesktopGlobalKnowledgeGraphRequestDto,
    ) -> DesktopGlobalKnowledgeGraphCommandResponse {
        let continuation = match request.cursor.as_deref() {
            Some(cursor) => match self
                .continuation_codec
                .decode(cursor, &request.workspace_id)
            {
                Ok(value) => Some(value),
                Err(error) => {
                    return DesktopGlobalKnowledgeGraphCommandResponse::cursor_failure(error);
                }
            },
            None => None,
        };
        match GetAuthoritativeGlobalGraphUsecase::new().execute(
            GetAuthoritativeGlobalGraphInput::new_with_filters(
                &request.workspace_id,
                continuation,
                request.include_unresolved,
                request.include_assets,
                request.show_orphans,
                request.existing_documents_only,
                request.node_limit,
                request.projection_limit,
                request.node_limit,
                request.edge_limit,
            ),
            &self.snapshots,
            &self.current_versions,
            &self.documents,
        ) {
            Ok(output) => match output
                .continuation()
                .map(|value| self.continuation_codec.encode(value))
                .transpose()
            {
                Ok(next_cursor) => DesktopGlobalKnowledgeGraphCommandResponse::success(
                    output,
                    next_cursor,
                    &request.workspace_id,
                    &self.documents,
                    &self.assets,
                ),
                Err(error) => DesktopGlobalKnowledgeGraphCommandResponse::cursor_failure(error),
            },
            Err(error) => DesktopGlobalKnowledgeGraphCommandResponse::failure(error),
        }
    }
}

fn request_asset_graph_reindex(
    app_data_root: &Path,
    workspace_id: &str,
    document_id: &str,
    change_kind: ProjectionChangeKind,
) -> Result<(), ReindexAssetGraphProjectionError> {
    let input = ReindexAssetGraphProjectionInput::new(workspace_id, document_id, change_kind)?;
    let usecase = ReindexAssetGraphProjectionUsecase::new();
    let mut repository = DurableProjectionWorkRepository::new(app_data_root.to_path_buf());
    match usecase.execute(
        input.clone(),
        &LocalCurrentDocumentVersionPointer::new(app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT)),
        &mut repository,
    ) {
        Ok(_) => {}
        Err(ReindexAssetGraphProjectionError::CurrentVersionNotFound) => {
            usecase.execute(
                input,
                &LocalCurrentDocumentVersionPointer::new(
                    app_data_root.join("authoring-current-version"),
                ),
                &mut repository,
            )?;
        }
        Err(error) => return Err(error),
    }
    Ok(())
}

fn request_authoritative_asset_graph_reindex(
    app_data_root: &Path,
    workspace_id: &str,
    document_id: &str,
    change_kind: ProjectionChangeKind,
) -> Result<(), ReindexAssetGraphProjectionError> {
    let input = ReindexAssetGraphProjectionInput::new(workspace_id, document_id, change_kind)?;
    ReindexAssetGraphProjectionUsecase::new().ensure(
        input,
        &LocalCurrentDocumentVersionPointer::new(app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT)),
        &mut DurableProjectionWorkRepository::new(app_data_root.to_path_buf()),
    )?;
    Ok(())
}

fn ensure_asset_graph_reindex(
    app_data_root: &Path,
    workspace_id: &str,
    document_id: &str,
    change_kind: ProjectionChangeKind,
) -> Result<(), ReindexAssetGraphProjectionError> {
    let input = ReindexAssetGraphProjectionInput::new(workspace_id, document_id, change_kind)?;
    let usecase = ReindexAssetGraphProjectionUsecase::new();
    let mut repository = DurableProjectionWorkRepository::new(app_data_root.to_path_buf());
    match usecase.ensure(
        input.clone(),
        &LocalCurrentDocumentVersionPointer::new(app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT)),
        &mut repository,
    ) {
        Ok(_) => {}
        Err(ReindexAssetGraphProjectionError::CurrentVersionNotFound) => {
            usecase.ensure(
                input,
                &LocalCurrentDocumentVersionPointer::new(
                    app_data_root.join("authoring-current-version"),
                ),
                &mut repository,
            )?;
        }
        Err(error) => return Err(error),
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGlobalKnowledgeGraphRequestDto {
    pub workspace_id: String,
    pub cursor: Option<String>,
    pub include_unresolved: bool,
    pub include_assets: bool,
    pub show_orphans: bool,
    pub existing_documents_only: bool,
    pub projection_limit: usize,
    pub node_limit: usize,
    pub edge_limit: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGlobalKnowledgeGraphCommandResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopGlobalKnowledgeGraphDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
}
impl DesktopGlobalKnowledgeGraphCommandResponse {
    fn success(
        output: GetAuthoritativeGlobalGraphOutput,
        next_cursor: Option<String>,
        workspace_id: &str,
        documents: &LocalDocumentRepository,
        assets: &DurableAssetMetadataCatalog,
    ) -> Self {
        Self {
            ok: true,
            data: Some(DesktopGlobalKnowledgeGraphDataDto {
                status: graph_status_name(output.status()).into(),
                nodes: output
                    .nodes()
                    .iter()
                    .map(|node| graph_node_dto(node, workspace_id, documents, assets))
                    .collect(),
                edges: output
                    .edges()
                    .iter()
                    .map(|edge| DesktopKnowledgeGraphEdgeDto {
                        id: edge.id().into(),
                        source_id: edge.source_id().into(),
                        target_id: edge.target_id().into(),
                        kind: graph_edge_kind_name(edge.kind()).into(),
                    })
                    .collect(),
                candidate_count: output.candidate_count(),
                filtered_count: output.filtered_count(),
                source_revision: output.source_revision().to_string(),
                complete: output.complete(),
                next_cursor,
            }),
            error_code: None,
            retryable: false,
        }
    }
    fn failure(error: GetAuthoritativeGlobalGraphError) -> Self {
        let (code, retryable) = match error {
            GetAuthoritativeGlobalGraphError::InvalidInput => ("GLOBAL_GRAPH_INVALID_INPUT", false),
            GetAuthoritativeGlobalGraphError::SnapshotUnavailable => {
                ("GLOBAL_GRAPH_PROJECTION_UNAVAILABLE", true)
            }
            GetAuthoritativeGlobalGraphError::SnapshotChanged => {
                ("GLOBAL_GRAPH_SNAPSHOT_CHANGED", true)
            }
            GetAuthoritativeGlobalGraphError::CorruptedProjection => {
                ("GLOBAL_GRAPH_PROJECTION_CORRUPTED", false)
            }
            GetAuthoritativeGlobalGraphError::CapacityExceeded => {
                ("GLOBAL_GRAPH_CAPACITY_EXCEEDED", false)
            }
        };
        Self {
            ok: false,
            data: None,
            error_code: Some(code.into()),
            retryable,
        }
    }

    fn cursor_failure(error: GlobalGraphContinuationTokenError) -> Self {
        let code = match error {
            GlobalGraphContinuationTokenError::InvalidState => {
                "GLOBAL_GRAPH_CURSOR_ENCODING_FAILED"
            }
            GlobalGraphContinuationTokenError::InvalidToken
            | GlobalGraphContinuationTokenError::WorkspaceMismatch => "GLOBAL_GRAPH_CURSOR_INVALID",
        };
        Self {
            ok: false,
            data: None,
            error_code: Some(code.into()),
            retryable: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopGlobalKnowledgeGraphDataDto {
    pub status: String,
    pub nodes: Vec<DesktopKnowledgeGraphNodeDto>,
    pub edges: Vec<DesktopKnowledgeGraphEdgeDto>,
    pub candidate_count: usize,
    pub filtered_count: usize,
    pub source_revision: String,
    pub complete: bool,
    pub next_cursor: Option<String>,
}

impl DesktopKnowledgeGraphRuntime {
    pub fn new(app_data_root: PathBuf) -> Self {
        Self {
            projection_store: desktop_composite_graph_store(&app_data_root),
            documents: LocalDocumentRepository::new(app_data_root.join("authoring-current")),
            links: DurableLocalLinkIndex::new(app_data_root.clone()),
            current_versions: LocalCurrentDocumentVersionPointer::new(app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT)),
            assets: DurableAssetMetadataCatalog::new(app_data_root),
        }
    }

    pub fn execute(
        &self,
        request: DesktopLocalCommandRequestDto,
    ) -> DesktopKnowledgeGraphCommandResponse {
        let (input, workspace_id) =
            match map_core_local_desktop_command_request(to_platform_runtime_request(request)) {
                Ok(LocalDesktopUsecaseInput::GetGraphProjection {
                    workspace_id,
                    document_id,
                    depth,
                    direction,
                    include_unresolved,
                    include_assets,
                    node_limit,
                    edge_limit,
                }) => (
                    GetLocalKnowledgeGraphInput::new(
                        &workspace_id,
                        &document_id,
                        depth,
                        match direction.as_str() {
                            "incoming" => LocalGraphDirection::Incoming,
                            "outgoing" => LocalGraphDirection::Outgoing,
                            "both" => LocalGraphDirection::Both,
                            _ => return DesktopKnowledgeGraphCommandResponse::invalid_input(),
                        },
                        include_unresolved,
                        include_assets,
                        usize::from(node_limit),
                        usize::from(edge_limit),
                    ),
                    workspace_id,
                ),
                _ => return DesktopKnowledgeGraphCommandResponse::invalid_input(),
            };

        match GetLocalKnowledgeGraphUsecase::new().execute_with_current_incoming(input, &self.projection_store, &self.links, &self.documents, &self.current_versions) {
            Ok(output) => DesktopKnowledgeGraphCommandResponse::success(
                output,
                &workspace_id,
                &self.documents,
                &self.assets,
            ),
            Err(error) => DesktopKnowledgeGraphCommandResponse::failure(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopKnowledgeGraphCommandResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopKnowledgeGraphDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopKnowledgeGraphCommandResponse {
    fn success(
        output: cabinet_usecases::graph::GetLocalKnowledgeGraphOutput,
        workspace_id: &str,
        documents: &LocalDocumentRepository,
        assets: &DurableAssetMetadataCatalog,
    ) -> Self {
        let graph = output.graph();
        let data = DesktopKnowledgeGraphDataDto {
            center_document_id: graph.center_document_id().as_str().to_string(),
            status: graph_status_name(graph.status()).to_string(),
            nodes: graph
                .nodes()
                .iter()
                .map(|node| graph_node_dto(node, workspace_id, documents, assets))
                .collect(),
            edges: graph
                .edges()
                .iter()
                .map(|edge| DesktopKnowledgeGraphEdgeDto {
                    id: edge.id().to_string(),
                    source_id: edge.source_id().to_string(),
                    target_id: edge.target_id().to_string(),
                    kind: graph_edge_kind_name(edge.kind()).to_string(),
                })
                .collect(),
            stats: DesktopKnowledgeGraphStatsDto {
                candidate_count: output.candidate_count(),
                filtered_count: output.filtered_count(),
            },
            freshness_revision: output.freshness_revision().to_string(),
        };
        Self {
            ok: true,
            data: Some(data),
            error_code: None,
            retryable: false,
        }
    }

    fn invalid_input() -> Self {
        Self::failure(GetLocalKnowledgeGraphError::InvalidInput)
    }

    fn failure(error: GetLocalKnowledgeGraphError) -> Self {
        let error_code = match error {
            GetLocalKnowledgeGraphError::InvalidInput => "GRAPH_INVALID_INPUT",
            GetLocalKnowledgeGraphError::ProjectionNotFound => "GRAPH_PROJECTION_NOT_FOUND",
            GetLocalKnowledgeGraphError::ProjectionUnavailable => "GRAPH_PROJECTION_UNAVAILABLE",
            GetLocalKnowledgeGraphError::CorruptedProjection => "GRAPH_PROJECTION_CORRUPTED",
        };
        Self {
            ok: false,
            data: None,
            error_code: Some(error_code.to_string()),
            retryable: error.retryable(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopKnowledgeGraphDataDto {
    pub center_document_id: String,
    pub status: String,
    pub nodes: Vec<DesktopKnowledgeGraphNodeDto>,
    pub edges: Vec<DesktopKnowledgeGraphEdgeDto>,
    pub stats: DesktopKnowledgeGraphStatsDto,
    pub freshness_revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopKnowledgeGraphNodeDto {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub breadcrumb_label: String,
    pub availability: String,
    pub can_navigate: bool,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at_epoch_ms: Option<u64>,
}

fn graph_node_dto(
    node: &GraphNode,
    workspace_id: &str,
    documents: &LocalDocumentRepository,
    assets: &DurableAssetMetadataCatalog,
) -> DesktopKnowledgeGraphNodeDto {
    let kind = graph_node_kind_name(node.kind()).to_string();
    let fallback = || DesktopKnowledgeGraphNodeDto {
        id: node.id().to_string(),
        label: graph_node_fallback_label(node.kind()).to_string(),
        kind: kind.clone(),
        breadcrumb_label: String::new(),
        availability: "missing".to_string(),
        can_navigate: false,
        tags: Vec::new(),
        created_at_epoch_ms: None,
    };
    let Ok(workspace_id) = WorkspaceId::new(workspace_id) else {
        return fallback();
    };
    match node.kind() {
        GraphNodeKind::Document => {
            let Ok(document_id) = DocumentId::new(node.id()) else {
                return fallback();
            };
            let Ok(Some(record)) = documents.get_current_by_id(&workspace_id, &document_id) else {
                return fallback();
            };
            DesktopKnowledgeGraphNodeDto {
                id: node.id().to_string(),
                kind,
                label: DocumentTitle::from_markdown_body(record.body())
                    .as_str()
                    .to_string(),
                breadcrumb_label: document_parent_breadcrumb(record.path().as_str()),
                availability: "available".to_string(),
                can_navigate: true,
                tags: LocalMarkdownParser::new()
                    .parse(record.body())
                    .map(|parsed| {
                        parsed
                            .tags()
                            .iter()
                            .map(|tag| tag.as_str().to_string())
                            .collect()
                    })
                    .unwrap_or_default(),
                created_at_epoch_ms: record.created_at_epoch_ms(),
            }
        }
        GraphNodeKind::Attachment => {
            let Ok(asset_id) = AssetId::from_sha256_hex(node.id()) else {
                return fallback();
            };
            let Ok(Some(record)) = assets.get(&workspace_id, &asset_id) else {
                return fallback();
            };
            DesktopKnowledgeGraphNodeDto {
                id: node.id().to_string(),
                kind,
                label: record.metadata().file_name().as_str().to_string(),
                breadcrumb_label: String::new(),
                availability: "available".to_string(),
                can_navigate: true,
                tags: Vec::new(),
                created_at_epoch_ms: None,
            }
        }
        GraphNodeKind::UnresolvedLink => DesktopKnowledgeGraphNodeDto {
            id: node.id().to_string(),
            kind,
            label: bounded_safe_graph_label(node.id(), "미해결 링크"),
            breadcrumb_label: String::new(),
            availability: "missing".to_string(),
            can_navigate: false,
            tags: Vec::new(),
            created_at_epoch_ms: None,
        },
        GraphNodeKind::ExternalLink => DesktopKnowledgeGraphNodeDto {
            id: node.id().to_string(),
            kind,
            label: safe_external_graph_label(node.id()),
            breadcrumb_label: String::new(),
            availability: "available".to_string(),
            can_navigate: false,
            tags: Vec::new(),
            created_at_epoch_ms: None,
        },
    }
}

fn bounded_safe_graph_label(value: &str, fallback: &str) -> String {
    let sanitized = value
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect::<String>();
    let bounded = sanitized.trim().chars().take(120).collect::<String>();
    if bounded.is_empty() {
        fallback.to_string()
    } else {
        bounded
    }
}

fn safe_external_graph_label(value: &str) -> String {
    let authority = value
        .split_once("://")
        .map(|(_, remainder)| remainder)
        .unwrap_or(value)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .rsplit('@')
        .next()
        .unwrap_or_default();
    let host = authority.split(':').next().unwrap_or_default();
    bounded_safe_graph_label(host, "외부 링크")
}

fn graph_node_fallback_label(kind: GraphNodeKind) -> &'static str {
    match kind {
        GraphNodeKind::Document => "찾을 수 없는 문서",
        GraphNodeKind::UnresolvedLink => "미해결 링크",
        GraphNodeKind::Attachment => "첨부 파일",
        GraphNodeKind::ExternalLink => "외부 링크",
    }
}

fn document_parent_breadcrumb(path: &str) -> String {
    let mut segments = path
        .split('/')
        .filter(|segment| !segment.trim().is_empty())
        .collect::<Vec<_>>();
    segments.pop();
    segments.join(" / ")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopKnowledgeGraphEdgeDto {
    pub id: String,
    pub source_id: String,
    pub target_id: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopKnowledgeGraphStatsDto {
    pub candidate_count: usize,
    pub filtered_count: usize,
}

const fn graph_status_name(status: GraphProjectionStatus) -> &'static str {
    match status {
        GraphProjectionStatus::Clean => "clean",
        GraphProjectionStatus::ReindexRequested => "reindex_requested",
        GraphProjectionStatus::Reindexing => "reindexing",
        GraphProjectionStatus::Degraded => "degraded",
    }
}

const fn graph_node_kind_name(kind: GraphNodeKind) -> &'static str {
    match kind {
        GraphNodeKind::Document => "document",
        GraphNodeKind::UnresolvedLink => "unresolved_link",
        GraphNodeKind::Attachment => "attachment",
        GraphNodeKind::ExternalLink => "external_link",
    }
}

const fn graph_edge_kind_name(kind: GraphEdgeKind) -> &'static str {
    match kind {
        GraphEdgeKind::DocumentLink => "document_link",
        GraphEdgeKind::AttachmentReference => "attachment_reference",
        GraphEdgeKind::ExternalReference => "external_reference",
        GraphEdgeKind::CanvasRelation => "canvas_relation",
    }
}

/// Request DTO accepted at the desktop shell boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopShellRequest {
    pub command: String,
}

/// Response DTO returned from the desktop shell boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopShellResponse {
    pub boundary: &'static str,
    pub command: String,
}

/// Serializable response DTO exposed to the Tauri command boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DesktopShellCommandResponse {
    pub boundary: String,
    pub command: String,
}

/// Serializable route response for the Phase 008 local desktop command boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DesktopLocalCommandRouteResponse {
    pub boundary: String,
    pub command_name: String,
    pub accepted: bool,
    pub error_code: Option<String>,
}

/// Request DTO accepted by the local desktop command runtime boundary.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DesktopLocalCommandRequestDto {
    pub command_name: String,
    pub payload: DesktopLocalCommandPayloadDto,
}

/// Typed payload DTO accepted at the desktop shell boundary.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DesktopLocalCommandPayloadDto {
    Empty,
    WorkspaceHome {
        workspace_id: String,
        recent_documents: u16,
        favorites: u16,
        tags: u16,
        recent_changes: u16,
        unfinished_items: u16,
    },
    DocumentIdentity {
        workspace_id: String,
        document_id: String,
    },
    DocumentUpdate {
        workspace_id: String,
        document_id: String,
        title: String,
        path: String,
        body: String,
        expected_version_id: String,
    },
    DocumentHistory {
        workspace_id: String,
        document_id: String,
        limit: u16,
    },
    DocumentVersion {
        workspace_id: String,
        document_id: String,
        version_id: String,
    },
    Search {
        workspace_id: String,
        text: String,
        limit: u16,
    },
    GraphProjection {
        workspace_id: String,
        document_id: String,
        depth: u8,
        direction: String,
        include_unresolved: bool,
        include_assets: bool,
        node_limit: u16,
        edge_limit: u16,
    },
    AssetAttachment {
        workspace_id: String,
        document_id: String,
        asset_id: String,
        label: String,
        file_name: String,
        media_type: String,
        byte_size: u64,
    },
    Workspace {
        workspace_id: String,
    },
    ImportPreview {
        workspace_id: String,
        source_label: String,
        file_count: u16,
    },
    RestorePackage {
        workspace_id: String,
        package_label: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopBackupPackageRequestDto {
    pub workspace_id: String,
    pub package_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopBackupOperationRequestDto {
    pub workspace_id: String,
    pub operation_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopBackupOperationResponse {
    pub ok: bool,
    pub operation_id: String,
    pub state: String,
    pub progress_completed_units: u64,
    pub progress_total_units: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopRestoreConfirmRequestDto {
    pub workspace_id: String,
    pub package_id: String,
    pub operation_id: String,
    pub confirmed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopRestoreCancelRequestDto {
    pub workspace_id: String,
    pub operation_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopBackupRecoveryRequestDto {
    pub workspace_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopBackupCatalogRequestDto {
    pub workspace_id: String,
    pub cursor: Option<String>,
    pub limit: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopBackupManifestEntryDto {
    pub data_class: String,
    pub record_count: u64,
    pub byte_count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopBackupManifestDto {
    pub package_id: String,
    pub schema_version: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at_epoch_ms: Option<u64>,
    pub entries: Vec<DesktopBackupManifestEntryDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopBackupCatalogResponse {
    pub ok: bool,
    pub state: String,
    pub records: Vec<DesktopBackupManifestDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopStartupRecoveryDto {
    pub cleaned_staging_count: u64,
    pub rolled_back_operation_ids: Vec<String>,
    pub cleanup_required_operation_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopBackupRecoveryResponse {
    pub ok: bool,
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manifest: Option<DesktopBackupManifestDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmation_ready: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery: Option<DesktopStartupRecoveryDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DesktopBackupProductEvent {
    Package {
        event_name: String,
        error_code: Option<String>,
    },
    Restore {
        event_name: String,
        state: String,
        error_code: Option<String>,
    },
    Recovery {
        event_name: String,
    },
    Operation {
        event_name: String,
        state: String,
        error_code: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct DesktopBackupRecoveryRuntime {
    root: PathBuf,
    policy: LocalBackupPackagePolicy,
    projection_body_max_bytes: usize,
    projection_batch_limit: usize,
    projection_max_attempts: u32,
    product_events: Arc<Mutex<Vec<DesktopBackupProductEvent>>>,
    rebuild_errors: Arc<Mutex<std::collections::HashMap<(String, String), &'static str>>>,
}

impl DesktopBackupRecoveryRuntime {
    pub fn new(
        root: PathBuf,
        max_file_count: u64,
        max_total_bytes: u64,
    ) -> Result<Self, &'static str> {
        Self::new_with_projection_policy(
            root,
            max_file_count,
            max_total_bytes,
            10 * 1024 * 1024,
            64,
            3,
        )
    }

    pub fn new_with_projection_policy(
        root: PathBuf,
        max_file_count: u64,
        max_total_bytes: u64,
        projection_body_max_bytes: usize,
        projection_batch_limit: usize,
        projection_max_attempts: u32,
    ) -> Result<Self, &'static str> {
        let policy = LocalBackupPackagePolicy::new(max_file_count, max_total_bytes)
            .map_err(|_| "BACKUP_INVALID_POLICY")?;
        ProjectionWorkerPolicy::new(projection_batch_limit, projection_max_attempts)
            .map_err(|_| "BACKUP_INVALID_PROJECTION_POLICY")?;
        DocumentBodyPolicy::new(projection_body_max_bytes)
            .map_err(|_| "BACKUP_INVALID_PROJECTION_POLICY")?;
        Ok(Self {
            root,
            policy,
            projection_body_max_bytes,
            projection_batch_limit,
            projection_max_attempts,
            product_events: Arc::new(Mutex::new(Vec::new())),
            rebuild_errors: Arc::new(Mutex::new(std::collections::HashMap::new())),
        })
    }

    pub fn product_events(&self) -> Vec<DesktopBackupProductEvent> {
        self.product_events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn list_catalog(
        &self,
        request: DesktopBackupCatalogRequestDto,
    ) -> DesktopBackupCatalogResponse {
        let catalog = LocalBackupPackageStore::new(self.root.clone(), self.policy);
        match ListBackupCatalogUsecase::new().execute(
            ListBackupCatalogInput::new(
                &request.workspace_id,
                request.cursor.as_deref(),
                request.limit,
            ),
            &catalog,
        ) {
            Ok(output) => DesktopBackupCatalogResponse {
                ok: true,
                state: "Ready".to_string(),
                records: output
                    .records()
                    .iter()
                    .map(|record| to_backup_manifest(record.package_id(), record.summary()))
                    .collect(),
                next_cursor: output.next_cursor().map(str::to_string),
                error_code: None,
                retryable: false,
            },
            Err(error) => DesktopBackupCatalogResponse {
                ok: false,
                state: "Failed".to_string(),
                records: vec![],
                next_cursor: None,
                error_code: Some(error.code().to_string()),
                retryable: matches!(error, ListBackupCatalogError::CatalogUnavailable),
            },
        }
    }

    pub fn start_operation(
        &self,
        request: DesktopBackupOperationRequestDto,
    ) -> DesktopBackupOperationResponse {
        let mut jobs = LocalBackupStore::new(self.root.clone());
        let mut logger = self.logger();
        match StartBackupPackageOperationUsecase::new().execute(
            StartBackupPackageOperationInput::new(
                "local-user",
                &request.workspace_id,
                &request.operation_id,
            ),
            &mut jobs,
            &mut logger,
        ) {
            Ok(output) => to_operation_response(output),
            Err(error) => backup_operation_failure(&request.operation_id, error.code()),
        }
    }

    /// Snapshot admission precedes operation transitions; the package port borrows
    /// it through publication/readback without nesting a second workspace claim.
    pub fn run_operation(
        &self,
        request: DesktopBackupOperationRequestDto,
    ) -> DesktopBackupOperationResponse {
        let workspace = match WorkspaceId::new(&request.workspace_id) {
            Ok(workspace) => workspace,
            Err(_) => return backup_operation_failure(&request.operation_id, "backup_operation.invalid_input"),
        };
        let claims = LocalWorkspaceMutationClaim::new(self.root.clone());
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(self.root.clone());
        let guard = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace, WorkspaceAssetMutationScope::WorkspaceSnapshot, &claims, &reservations) {
            Ok(guard) => guard,
            Err(error) => {
                let mut response = backup_operation_failure(&request.operation_id, error.code());
                response.retryable = asset_mutation_guard_retryable(error);
                return response;
            },
        };
        let mut jobs = LocalBackupStore::new(self.root.clone());
        let mut packages = LocalBackupPackageStore::new(self.root.clone(), self.policy);
        let mut packages = match packages.with_snapshot_admission(&guard, &claims) {
            Ok(packages) => packages,
            Err(error) => return backup_operation_failure(&request.operation_id, error.code()),
        };
        let mut logger = self.logger();
        match RunBackupPackageOperationUsecase::new().execute(
            RunBackupPackageOperationInput::new(
                "local-user",
                &request.workspace_id,
                &request.operation_id,
            ),
            &mut jobs,
            &mut packages,
            &mut logger,
        ) {
            Ok(output) => to_operation_response(output),
            Err(error) => backup_operation_failure(&request.operation_id, error.code()),
        }
    }

    pub fn operation_status(
        &self,
        request: DesktopBackupOperationRequestDto,
    ) -> DesktopBackupOperationResponse {
        let jobs = LocalBackupStore::new(self.root.clone());
        match GetBackupPackageOperationUsecase::new().execute(
            GetBackupPackageOperationInput::new(
                "local-user",
                &request.workspace_id,
                &request.operation_id,
            ),
            &jobs,
        ) {
            Ok(output) => to_operation_response(output),
            Err(error) => backup_operation_failure(&request.operation_id, error.code()),
        }
    }

    pub fn cancel_operation(
        &self,
        request: DesktopBackupOperationRequestDto,
    ) -> DesktopBackupOperationResponse {
        let mut jobs = LocalBackupStore::new(self.root.clone());
        let mut logger = self.logger();
        match CancelBackupPackageOperationUsecase::new().execute(
            CancelBackupPackageOperationInput::new(
                "local-user",
                &request.workspace_id,
                &request.operation_id,
            ),
            &mut jobs,
            &mut logger,
        ) {
            Ok(output) => to_operation_response(output),
            Err(error) => backup_operation_failure(&request.operation_id, error.code()),
        }
    }

    /// Direct snapshot creation shares the same retained authority as the worker.
    pub fn create(&self, request: DesktopBackupPackageRequestDto) -> DesktopBackupRecoveryResponse {
        let workspace = match WorkspaceId::new(&request.workspace_id) {
            Ok(workspace) => workspace,
            Err(_) => return DesktopBackupRecoveryResponse::failure("Failed", "backup_package.invalid_input", false),
        };
        let claims = LocalWorkspaceMutationClaim::new(self.root.clone());
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(self.root.clone());
        let guard = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace, WorkspaceAssetMutationScope::WorkspaceSnapshot, &claims, &reservations) {
            Ok(guard) => guard,
            Err(error) => return DesktopBackupRecoveryResponse::failure("Failed", error.code(), asset_mutation_guard_retryable(error)),
        };
        let mut store = LocalBackupPackageStore::new(self.root.clone(), self.policy);
        let mut store = match store.with_snapshot_admission(&guard, &claims) {
            Ok(store) => store,
            Err(error) => return DesktopBackupRecoveryResponse::failure("Failed", error.code(), matches!(error, cabinet_ports::backup_package::BackupPackageStoreError::StorageUnavailable | cabinet_ports::backup_package::BackupPackageStoreError::Conflict)),
        };
        let mut logger = self.logger();
        match CreateBackupPackageUsecase::new().execute(
            CreateBackupPackageInput::new("local-user", &request.workspace_id, &request.package_id),
            &mut store,
            &mut logger,
        ) {
            Ok(output) => DesktopBackupRecoveryResponse::success(
                "Ready",
                Some(to_backup_manifest(output.package_id(), output.summary())),
            ),
            Err(error) => DesktopBackupRecoveryResponse::failure(
                "Failed",
                error.code(),
                matches!(
                    error,
                    cabinet_usecases::backup_package::BackupPackageUsecaseError::StorageUnavailable
                ),
            ),
        }
    }

    pub fn preview(
        &self,
        request: DesktopBackupPackageRequestDto,
    ) -> DesktopBackupRecoveryResponse {
        let mut store = LocalBackupPackageStore::new(self.root.clone(), self.policy);
        let mut logger = self.logger();
        match PreviewBackupRestoreUsecase::new().execute(
            PreviewBackupRestoreInput::new(
                "local-user",
                &request.workspace_id,
                &request.package_id,
            ),
            &mut store,
            &mut logger,
        ) {
            Ok(output) => {
                let mut response = DesktopBackupRecoveryResponse::success(
                    restore_state_name(output.state()),
                    Some(to_backup_manifest(output.package_id(), output.summary())),
                );
                response.confirmation_ready = Some(output.confirmation_ready());
                response.error_code = output.validation_error_code().map(str::to_string);
                response
            }
            Err(error) => DesktopBackupRecoveryResponse::failure(
                "Failed",
                error.code(),
                matches!(
                    error,
                    cabinet_usecases::backup_package::BackupPackageUsecaseError::StorageUnavailable
                ),
            ),
        }
    }

    pub fn confirm(
        &self,
        request: DesktopRestoreConfirmRequestDto,
    ) -> DesktopBackupRecoveryResponse {
        self.run_restore_operation(request)
    }

    fn confirm_with_handoff(
        &self,
        request: DesktopRestoreConfirmRequestDto,
        handoff: impl FnOnce() -> Result<(), &'static str>,
    ) -> DesktopBackupRecoveryResponse {
        if !request.confirmed {
            return DesktopBackupRecoveryResponse::failure(
                "Failed", "RESTORE_CONFIRMATION_REQUIRED", false,
            );
        }
        let workspace = match WorkspaceId::new(&request.workspace_id) {
            Ok(workspace) => workspace,
            Err(_) => return DesktopBackupRecoveryResponse::failure(
                "Failed", "RESTORE_INVALID_INPUT", false,
            ),
        };
        let operation = match BackupJobId::new(&request.operation_id) {
            Ok(operation) => operation,
            Err(_) => return DesktopBackupRecoveryResponse::failure("Failed", "RESTORE_INVALID_INPUT", false),
        };
        let claims = LocalWorkspaceMutationClaim::new(self.root.clone());
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(self.root.clone());
        // Keep admission through apply, reopen, compensation and status readback.
        let guard = match AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace, WorkspaceAssetMutationScope::WorkspaceSnapshot, &claims, &reservations,
        ) {
            Ok(guard) => guard,
            Err(error) => return DesktopBackupRecoveryResponse::failure(
                "Failed", error.code(), asset_mutation_guard_retryable(error),
            ),
        };
        let mut packages = LocalBackupPackageStore::new(self.root.clone(), self.policy);
        let mut restores = LocalBackupRestoreStore::new(self.root.clone(), self.policy);
        let mut restores = match restores.with_restore_admission(&guard, &claims) {
            Ok(restores) => restores,
            Err(error) => return DesktopBackupRecoveryResponse::failure(
                "Failed", error.code(), matches!(error, cabinet_ports::backup_restore::BackupRestoreStoreError::Conflict | cabinet_ports::backup_restore::BackupRestoreStoreError::StorageUnavailable),
            ),
        };
        let mut reopener = LocalWorkspaceReopener::new(self.root.clone());
        let mut handoff = DesktopRestoreProjectionHandoff {
            workspace: workspace.clone(), operation, callback: Some(handoff), error_code: None,
        };
        let mut logger = self.logger();
        let mut response = match ConfirmBackupRestoreUsecase::new().execute_with_handoff(
            ConfirmBackupRestoreInput::new(
                "local-user",
                &request.workspace_id,
                &request.package_id,
                &request.operation_id,
                request.confirmed,
            ),
            &mut packages,
            &mut restores,
            &mut reopener,
            &mut handoff,
            &mut logger,
        ) {
            Ok(output) => {
                let mut response = DesktopBackupRecoveryResponse::success(
                    restore_state_name(output.state()),
                    None,
                );
                response.operation_id = Some(output.operation_id().to_string());
                response.error_code = output.error_code().map(str::to_string);
                response.retryable = output.state() == RestoreState::RecoveryRequired;
                response
            }
            Err(error) => DesktopBackupRecoveryResponse::failure(
                "Failed",
                error.code(),
                matches!(
                    error,
                    cabinet_usecases::backup_restore::ConfirmBackupRestoreError::StorageUnavailable
                ),
            ),
        };
        // Retain the exact apply/reopen authority until durable projection enqueue.
        // Workers run only after this function returns and releases the outer lease.
        if let Some(error_code) = handoff.error_code {
            let persisted = response.state == "RecoveryRequired"
                && response.error_code.as_deref() == Some("RESTORE_PROJECTION_HANDOFF_FAILED");
            self.projection_rebuild_failure_response(persisted, RestoreState::RecoveryRequired, error_code, &mut response);
        }
        response
    }

    pub fn start_restore_operation(
        &self,
        request: DesktopRestoreConfirmRequestDto,
    ) -> DesktopBackupRecoveryResponse {
        let mut packages = LocalBackupPackageStore::new(self.root.clone(), self.policy);
        let mut restores = LocalBackupRestoreStore::new(self.root.clone(), self.policy);
        let mut logger = self.logger();
        match StartBackupRestoreOperationUsecase::new().execute(
            StartBackupRestoreOperationInput::new(
                "local-user",
                &request.workspace_id,
                &request.package_id,
                &request.operation_id,
                request.confirmed,
            ),
            &mut packages,
            &mut restores,
            &mut logger,
        ) {
            Ok(output) => restore_operation_response(output),
            Err(error) => DesktopBackupRecoveryResponse::failure(
                "Failed",
                error.code(),
                matches!(
                    error,
                    cabinet_usecases::backup_restore::ConfirmBackupRestoreError::StorageUnavailable
                ),
            ),
        }
    }

    pub fn run_restore_operation(
        &self,
        request: DesktopRestoreConfirmRequestDto,
    ) -> DesktopBackupRecoveryResponse {
        self.run_restore_operation_with_handoff(request.clone(), || self.enqueue_restore_projections(&request.workspace_id))
    }

    fn enqueue_restore_projections(&self, workspace_id: &str) -> Result<(), &'static str> {
        let catalog = LocalCurrentDocumentProjectionCatalog::new(self.root.clone());
        let mut repository = DurableProjectionWorkRepository::new(self.root.clone());
        RebuildRestoreProjectionsUsecase::new(100_000).execute(
            RebuildRestoreProjectionsInput::new(workspace_id), &catalog, &mut repository,
        ).map(|_| ()).map_err(|error| error.code())
    }

    fn run_restore_operation_with_handoff(
        &self,
        request: DesktopRestoreConfirmRequestDto,
        handoff: impl FnOnce() -> Result<(), &'static str>,
    ) -> DesktopBackupRecoveryResponse {
        let mut response = self.confirm_with_handoff(request.clone(), handoff);
        if response.ok && response.state == "RebuildingProjections" {
            self.logger().push(DesktopBackupProductEvent::Operation {
                event_name: "restore.projection_rebuild.requested".into(),
                state: "Pending".into(),
                error_code: None,
            });
            let outcome = self.finish_restored_projections(&request.workspace_id, &request.operation_id);
            if outcome == Ok(RestoreState::Completed) {
                if let Ok(mut errors) = self.rebuild_errors.lock() {
                    errors.remove(&(request.workspace_id.clone(), request.operation_id.clone()));
                }
                self.logger().push(DesktopBackupProductEvent::Operation {
                    event_name: "restore.projection_rebuild.completed".into(),
                    state: "Completed".into(),
                    error_code: None,
                });
                response.state = "Completed".into();
            } else {
                // Durable status remains rebuilding or cleanup-required and is
                // never reported as a successful completed operation.
                let code = outcome.err().unwrap_or("RESTORE_PROJECTION_CLEANUP_REQUIRED");
                if let Ok(mut errors) = self.rebuild_errors.lock() {
                    errors.insert((request.workspace_id.clone(), request.operation_id.clone()), code);
                }
                response.ok = false;
                response.state = match outcome {
                    Ok(state) => restore_state_name(state).into(),
                    Err(_) => "RecoveryRequired".into(),
                };
                response.error_code = Some(code.into());
                response.retryable = true;
            }
        }
        response
    }

    #[cfg(test)]
    fn process_restored_projections(&self, workspace_id: &str) -> Result<(), &'static str> {
        let projection = DesktopProjectionRuntime::new(
            self.root.clone(),
            self.projection_body_max_bytes,
            self.projection_batch_limit,
            self.projection_max_attempts,
        )
        .map_err(|_| "RESTORE_PROJECTION_RUNTIME_INVALID")?;
        let claims = LocalWorkspaceMutationClaim::new(self.root.clone());
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(self.root.clone());
        self.process_restored_projections_with_admission(&projection, workspace_id, &claims, &reservations, None)
    }

    fn finish_restored_projections(&self, workspace_id: &str, operation_id: &str) -> Result<RestoreState, &'static str> {
        let workspace = WorkspaceId::new(workspace_id).map_err(|_| "RESTORE_INVALID_INPUT")?;
        let operation = BackupJobId::new(operation_id).map_err(|_| "RESTORE_INVALID_INPUT")?;
        // Construct before acquiring the whole-store lease: initialization may
        // need its own admission for revision migration.
        let projection = DesktopProjectionRuntime::new(self.root.clone(), self.projection_body_max_bytes,
            self.projection_batch_limit, self.projection_max_attempts)
            .map_err(|_| "RESTORE_PROJECTION_RUNTIME_INVALID")?;
        let mut error_code = None;
        let result = LocalBackupRestoreStore::new(self.root.clone(), self.policy)
            .finish_projection_rebuild(&workspace, &operation, |claims, reservations| {
                self.enqueue_restore_projections(workspace_id)
                    .and_then(|_| projection.prepare_restored_workspace(workspace_id, claims, reservations))
                    .and_then(|_| self.process_restored_projections_with_admission(&projection, workspace_id,
                        claims, reservations, Some(reservations))).map_err(|error| {
                        error_code = Some(error);
                        cabinet_ports::backup_restore::BackupRestoreStoreError::StorageUnavailable
                    })
            });
        result.map(|snapshot| snapshot.state()).map_err(|_| error_code.unwrap_or("RESTORE_PROJECTION_FINALIZE_FAILED"))
    }

    fn process_restored_projections_with_admission(&self, projection: &DesktopProjectionRuntime, workspace_id: &str,
        claims: &impl LocalWorkspaceMutationOrigin, reservations: &impl AssetOriginalDeletionOperationRepository,
        snapshot: Option<&NoActiveAssetDeletionSnapshot>) -> Result<(), &'static str> {
        for _ in 0..=self.projection_max_attempts {
            let pending_count = DurableProjectionWorkRepository::new(self.root.clone())
                .list_resumable(300_000)
                .map_err(|_| "RESTORE_PROJECTION_REPOSITORY_UNAVAILABLE")?
                .len();
            let max_runs = pending_count
                .div_ceil(self.projection_batch_limit)
                .saturating_mul(self.projection_max_attempts as usize)
                .saturating_add(1);
            let mut drained = false;
            for _ in 0..max_runs {
                let processed = projection.run_once_with_admission(claims, reservations, snapshot);
                if !processed.ok {
                    return Err("RESTORE_PROJECTION_PROCESSING_FAILED");
                }
                if processed.ready_count == 0
                    && processed.retry_scheduled_count == 0
                    && processed.failed_count == 0
                {
                    drained = true;
                    break;
                }
            }
            if !drained {
                return Err("RESTORE_PROJECTION_PROCESSING_INCOMPLETE");
            }
            let reconciled = projection.reconcile_current_with_admission(workspace_id, 100_000, claims, reservations, snapshot);
            if !reconciled.ok {
                return Err("RESTORE_PROJECTION_RECONCILE_FAILED");
            }
            if reconciled.ready_document_count == reconciled.document_count {
                // Ready queue records alone are not durable Graph readback: a
                // projection may have been removed after its work completed.
                use cabinet_ports::graph_projection::GraphProjectionStore;
                let workspace = WorkspaceId::new(workspace_id).map_err(|_| "RESTORE_INVALID_INPUT")?;
                let state = projection.state.lock().map_err(|_| "RESTORE_PROJECTION_RUNTIME_INVALID")?;
                let identities = state.current_documents.list_current_projection_identities(&workspace, 100_000)
                    .map_err(|_| "RESTORE_PROJECTION_RECONCILE_FAILED")?;
                let mut stale = Vec::new();
                for identity in identities {
                    let graph = state.graphs.get_projection(&workspace, identity.document_id())
                        .map_err(|_| "RESTORE_GRAPH_READBACK_FAILED")?;
                    let graph_matches = graph.as_ref().is_some_and(|graph| graph.freshness_revision() == identity.version_id().as_str());
                    let current = state.documents.get_current_by_id(&workspace, identity.document_id())
                        .map_err(|_| "RESTORE_SEARCH_READBACK_FAILED")?
                        .ok_or("RESTORE_SEARCH_READBACK_FAILED")?;
                    let parsed = state.parser.parse(current.body()).map_err(|_| "RESTORE_SEARCH_READBACK_FAILED")?;
                    let tags = parsed.tags().iter().map(|tag| cabinet_ports::search_index::SearchProjectionTag::new(tag.as_str()))
                        .collect::<Result<Vec<_>, _>>().map_err(|_| "RESTORE_SEARCH_READBACK_FAILED")?;
                    let record = cabinet_ports::search_index::SearchDocumentRecord::new(
                        current.document_id().clone(), current.metadata().title().clone(), current.path().clone(), current.body().clone(),
                    ).with_tags(tags).map_err(|_| "RESTORE_SEARCH_READBACK_FAILED")?;
                    let search_matches = state.search.matches_document_projection(&workspace, &record)
                        .map_err(|_| "RESTORE_SEARCH_READBACK_FAILED")?;
                    if !graph_matches || !search_matches {
                        stale.push(identity.document_id().clone());
                    }
                }
                drop(state);
                if stale.is_empty() { return Ok(()); }
                for document in stale {
                    let queued = projection.request_reindex_with_admission(workspace_id, document.as_str(), claims, reservations, snapshot);
                    if !queued.ok { return Err("RESTORE_PROJECTION_REINDEX_FAILED"); }
                }
                continue;
            }
            if reconciled.enqueued_count == 0 && reconciled.reset_count == 0 {
                return Err("RESTORE_PROJECTION_PROCESSING_FAILED");
            }
        }
        Err("RESTORE_PROJECTION_PROCESSING_INCOMPLETE")
    }

    fn projection_rebuild_failure_response(
        &self,
        persisted: bool,
        persisted_state: RestoreState,
        error_code: &'static str,
        response: &mut DesktopBackupRecoveryResponse,
    ) {
        let (state, error_code) = if persisted {
            (restore_state_name(persisted_state), error_code)
        } else {
            ("RecoveryRequired", "RESTORE_PROJECTION_CLEANUP_PERSIST_FAILED")
        };
        self.logger().push(DesktopBackupProductEvent::Operation {
            event_name: "restore.projection_rebuild.failed".into(),
            state: state.into(),
            error_code: Some(error_code.into()),
        });
        response.ok = false;
        response.state = state.into();
        response.error_code = Some(error_code.into());
        response.retryable = true;
    }

    pub fn restore_operation_status(
        &self,
        request: DesktopRestoreCancelRequestDto,
    ) -> DesktopBackupRecoveryResponse {
        let restores = LocalBackupRestoreStore::new(self.root.clone(), self.policy);
        match GetBackupRestoreOperationUsecase::new().execute(
            GetBackupRestoreOperationInput::new(
                "local-user",
                &request.workspace_id,
                &request.operation_id,
            ),
            &restores,
        ) {
            Ok(output) => {
                let mut response = restore_operation_response(output);
                if response.state == "RebuildingProjections" {
                    match self.rebuild_errors.lock() {
                        Ok(errors) => if let Some(code) = errors.get(&(request.workspace_id.clone(), request.operation_id.clone())) {
                            response.state = "RecoveryRequired".into();
                            response.error_code = Some((*code).into());
                            response.retryable = true;
                        },
                        Err(_) => {
                            response.state = "RecoveryRequired".into();
                            response.error_code = Some("RESTORE_PROJECTION_STATUS_UNAVAILABLE".into());
                            response.retryable = true;
                        }
                    }
                }
                response
            },
            Err(error) => DesktopBackupRecoveryResponse::failure(
                "Failed",
                error.code(),
                matches!(
                    error,
                    cabinet_usecases::backup_restore::ConfirmBackupRestoreError::StorageUnavailable
                ),
            ),
        }
    }

    pub fn cancel(&self, request: DesktopRestoreCancelRequestDto) -> DesktopBackupRecoveryResponse {
        let mut restores = LocalBackupRestoreStore::new(self.root.clone(), self.policy);
        let mut logger = self.logger();
        match CancelBackupRestoreUsecase::new().execute(
            CancelBackupRestoreInput::new(
                "local-user",
                &request.workspace_id,
                &request.operation_id,
            ),
            &mut restores,
            &mut logger,
        ) {
            Ok(output) => {
                let mut response = DesktopBackupRecoveryResponse::success(
                    restore_state_name(output.state()),
                    None,
                );
                response.operation_id = Some(output.operation_id().to_string());
                response.error_code = output.error_code().map(str::to_string);
                response
            }
            Err(error) => DesktopBackupRecoveryResponse::failure(
                "Failed",
                error.code(),
                matches!(
                    error,
                    cabinet_usecases::backup_restore::ConfirmBackupRestoreError::StorageUnavailable
                ),
            ),
        }
    }

    pub fn recover_startup(
        &self,
        request: DesktopBackupRecoveryRequestDto,
    ) -> DesktopBackupRecoveryResponse {
        let mut restores = LocalBackupRestoreStore::new(self.root.clone(), self.policy);
        let mut logger = self.logger();
        match RecoverBackupStartupUsecase::new().execute(
            RecoverBackupStartupInput::new("local-user", &request.workspace_id),
            &mut restores,
            &mut logger,
        ) {
            Ok(output) => {
                let mut remaining = Vec::new();
                for operation_id in output.cleanup_required_operation_ids() {
                    let store = LocalBackupRestoreStore::new(self.root.clone(), self.policy);
                    let state = GetBackupRestoreOperationUsecase::new().execute(
                        GetBackupRestoreOperationInput::new("local-user", &request.workspace_id, operation_id), &store);
                    if !state.is_ok_and(|value| matches!(value.state(), RestoreState::RebuildingProjections | RestoreState::CleanupRequired))
                        || self.finish_restored_projections(&request.workspace_id, operation_id)
                            != Ok(RestoreState::Completed)
                    {
                        remaining.push(operation_id.clone());
                    } else if let Ok(mut errors) = self.rebuild_errors.lock() {
                        errors.remove(&(request.workspace_id.clone(), operation_id.clone()));
                    }
                }
                let mut response = DesktopBackupRecoveryResponse::success("Completed", None);
                response.recovery = Some(DesktopStartupRecoveryDto {
                    cleaned_staging_count: output.cleaned_staging_count(),
                    rolled_back_operation_ids: output.rolled_back_operation_ids().to_vec(),
                    cleanup_required_operation_ids: remaining,
                });
                response
            }
            Err(error) => DesktopBackupRecoveryResponse::failure(
                "Failed",
                match error {
                    cabinet_usecases::backup_recovery::BackupRecoveryUsecaseError::InvalidInput => "BACKUP_RECOVERY_INVALID_INPUT",
                    cabinet_usecases::backup_recovery::BackupRecoveryUsecaseError::StorageUnavailable => "BACKUP_RECOVERY_STORAGE_UNAVAILABLE",
                },
                matches!(error, cabinet_usecases::backup_recovery::BackupRecoveryUsecaseError::StorageUnavailable),
            ),
        }
    }

    fn logger(&self) -> DesktopBackupLogSink {
        DesktopBackupLogSink {
            events: Arc::clone(&self.product_events),
        }
    }
}

/// Private composition adapter: no callback or framework type crosses into the usecase.
struct DesktopRestoreProjectionHandoff<F> {
    workspace: WorkspaceId,
    operation: BackupJobId,
    callback: Option<F>,
    error_code: Option<&'static str>,
}

impl<F: FnOnce() -> Result<(), &'static str>> WorkspaceRestoreHandoff for DesktopRestoreProjectionHandoff<F> {
    fn enqueue_restored_workspace(&mut self, workspace: &WorkspaceId, operation: &BackupJobId) -> Result<(), WorkspaceRestoreHandoffError> {
        if workspace != &self.workspace || operation != &self.operation {
            self.error_code = Some("RESTORE_PROJECTION_HANDOFF_IDENTITY_MISMATCH");
            return Err(WorkspaceRestoreHandoffError::StorageUnavailable);
        }
        let Some(callback) = self.callback.take() else {
            self.error_code = Some("RESTORE_PROJECTION_HANDOFF_ALREADY_CONSUMED");
            return Err(WorkspaceRestoreHandoffError::StorageUnavailable);
        };
        callback().map_err(|error_code| {
            self.error_code = Some(error_code);
            WorkspaceRestoreHandoffError::StorageUnavailable
        })
    }
}

impl DesktopBackupRecoveryResponse {
    fn success(state: &str, manifest: Option<DesktopBackupManifestDto>) -> Self {
        Self {
            ok: true,
            state: state.to_string(),
            manifest,
            confirmation_ready: None,
            operation_id: None,
            recovery: None,
            error_code: None,
            retryable: false,
        }
    }

    fn failure(state: &str, error_code: &str, retryable: bool) -> Self {
        Self {
            ok: false,
            state: state.to_string(),
            manifest: None,
            confirmation_ready: None,
            operation_id: None,
            recovery: None,
            error_code: Some(error_code.to_string()),
            retryable,
        }
    }
}

struct DesktopBackupLogSink {
    events: Arc<Mutex<Vec<DesktopBackupProductEvent>>>,
}

impl BackupPackageUsecaseLogger for DesktopBackupLogSink {
    fn write_product(&mut self, event: BackupPackageProductEvent) {
        self.push(DesktopBackupProductEvent::Package {
            event_name: event.event_name().to_string(),
            error_code: event.error_code().map(str::to_string),
        });
    }
}

impl BackupRestoreUsecaseLogger for DesktopBackupLogSink {
    fn write_product(&mut self, event: BackupRestoreProductEvent) {
        self.push(DesktopBackupProductEvent::Restore {
            event_name: event.event_name().to_string(),
            state: restore_state_name(event.state()).to_string(),
            error_code: event.error_code().map(str::to_string),
        });
    }
}

impl BackupRecoveryUsecaseLogger for DesktopBackupLogSink {
    fn write_product(&mut self, event: BackupRecoveryProductEvent) {
        self.push(DesktopBackupProductEvent::Recovery {
            event_name: event.event_name().to_string(),
        });
    }
}

impl BackupPackageOperationLogger for DesktopBackupLogSink {
    fn write_product(&mut self, event: BackupPackageOperationEvent) {
        self.push(DesktopBackupProductEvent::Operation {
            event_name: event.event_name().to_string(),
            state: backup_job_state_name(event.state()).to_string(),
            error_code: event.error_code().map(str::to_string),
        });
    }
}

impl DesktopBackupLogSink {
    fn push(&self, event: DesktopBackupProductEvent) {
        self.events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(event);
    }
}

fn to_backup_manifest(
    package_id: &str,
    summary: &BackupPackageSummary,
) -> DesktopBackupManifestDto {
    DesktopBackupManifestDto {
        package_id: package_id.to_string(),
        schema_version: summary.schema_version(),
        created_at_epoch_ms: summary.created_at_epoch_ms(),
        entries: summary
            .entries()
            .iter()
            .map(|entry| DesktopBackupManifestEntryDto {
                data_class: backup_data_class_name(entry.data_class()).to_string(),
                record_count: entry.record_count(),
                byte_count: entry.byte_count(),
            })
            .collect(),
    }
}

const fn backup_data_class_name(data_class: BackupDataClass) -> &'static str {
    match data_class {
        BackupDataClass::CurrentDocuments => "current_documents",
        BackupDataClass::VersionHistory => "version_history",
        BackupDataClass::CanvasRecords => "canvas_records",
        BackupDataClass::AssetMetadata => "asset_metadata",
        BackupDataClass::AssetObjects => "asset_objects",
        BackupDataClass::AssetAssociations => "asset_associations",
        BackupDataClass::CaptureInboxMetadata => "capture_inbox_metadata",
        BackupDataClass::GraphRebuildMetadata => "graph_rebuild_metadata",
        BackupDataClass::SearchRebuildMetadata => "search_rebuild_metadata",
    }
}

const fn restore_state_name(state: RestoreState) -> &'static str {
    match state {
        RestoreState::Requested => "Requested",
        RestoreState::Previewing => "Previewing",
        RestoreState::Validating => "Validating",
        RestoreState::AwaitingConfirmation => "AwaitingConfirmation",
        RestoreState::Staging => "Staging",
        RestoreState::Applying => "Applying",
        RestoreState::Reopening => "Reopening",
        RestoreState::RebuildingProjections => "RebuildingProjections",
        RestoreState::CleanupRequired => "CleanupRequired",
        RestoreState::RollbackRequired => "RollbackRequired",
        RestoreState::RecoveryRequired => "RecoveryRequired",
        RestoreState::Completed => "Completed",
        RestoreState::Failed => "Failed",
        RestoreState::Cancelled => "Cancelled",
        RestoreState::RolledBack => "RolledBack",
    }
}

fn to_operation_response(output: BackupPackageOperationOutput) -> DesktopBackupOperationResponse {
    DesktopBackupOperationResponse {
        ok: true,
        operation_id: output.operation_id().to_string(),
        state: backup_job_state_name(output.state()).to_string(),
        progress_completed_units: output.progress_completed_units(),
        progress_total_units: output.progress_total_units(),
        error_code: output.error_code().map(str::to_string),
        retryable: output.state() == BackupJobState::Failed,
    }
}

fn restore_operation_response(
    output: cabinet_usecases::backup_restore::ConfirmBackupRestoreOutput,
) -> DesktopBackupRecoveryResponse {
    let mut response =
        DesktopBackupRecoveryResponse::success(restore_state_name(output.state()), None);
    response.operation_id = Some(output.operation_id().to_string());
    response.error_code = output.error_code().map(str::to_string);
    response.retryable = output.state() == RestoreState::RecoveryRequired;
    response
}

fn backup_operation_failure(
    operation_id: &str,
    error_code: &str,
) -> DesktopBackupOperationResponse {
    DesktopBackupOperationResponse {
        ok: false,
        operation_id: operation_id.to_string(),
        state: "Failed".to_string(),
        progress_completed_units: 0,
        progress_total_units: 1,
        error_code: Some(error_code.to_string()),
        retryable: error_code == "BACKUP_OPERATION_STORAGE_UNAVAILABLE",
    }
}

const fn backup_job_state_name(state: BackupJobState) -> &'static str {
    match state {
        BackupJobState::Queued => "Queued",
        BackupJobState::Running => "Running",
        BackupJobState::Completed => "Completed",
        BackupJobState::Failed => "Failed",
        BackupJobState::Retrying => "Retrying",
        BackupJobState::Abandoned => "Abandoned",
    }
}

/// UI-safe command response DTO exposed by the desktop shell boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DesktopLocalCommandRuntimeResponse {
    pub boundary: String,
    pub command_name: String,
    pub accepted: bool,
    pub usecase_name: Option<String>,
    pub error_code: Option<String>,
    pub retryable: bool,
    pub body_byte_len: Option<usize>,
    pub asset_byte_len: Option<u64>,
    pub result_limit: Option<u16>,
}

#[derive(Debug, Clone)]
pub struct DesktopWorkspaceHomeRuntime {
    projection_store: LocalWorkspaceHomeQueryStore,
}

impl DesktopWorkspaceHomeRuntime {
    pub fn new(projection_root: PathBuf) -> Self {
        Self {
            projection_store: LocalWorkspaceHomeQueryStore::new(projection_root),
        }
    }

    pub fn execute(
        &self,
        request: DesktopLocalCommandRequestDto,
    ) -> DesktopWorkspaceHomeCommandResponse {
        let platform_request = to_platform_runtime_request(request);
        match map_core_local_desktop_command_request(platform_request) {
            Ok(input) => match execute_workspace_home_command(input, &self.projection_store) {
                Ok(result) => DesktopWorkspaceHomeCommandResponse::success(result),
                Err(error) => DesktopWorkspaceHomeCommandResponse::failure(error),
            },
            Err(error) => DesktopWorkspaceHomeCommandResponse {
                ok: false,
                data: None,
                error_code: Some(map_platform_error_code(error.error_code).to_string()),
                retryable: false,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopWorkspaceHomeCommandResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DesktopWorkspaceHomeDataDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub retryable: bool,
}

impl DesktopWorkspaceHomeCommandResponse {
    fn success(result: WorkspaceHomeCommandResult) -> Self {
        Self {
            ok: true,
            data: Some(DesktopWorkspaceHomeDataDto::from(result)),
            error_code: None,
            retryable: false,
        }
    }

    fn failure(error: WorkspaceHomeCommandFailure) -> Self {
        Self {
            ok: false,
            data: None,
            error_code: Some(error.error_code.to_string()),
            retryable: error.retryable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopWorkspaceHomeDataDto {
    pub workspace_id: String,
    pub state: String,
    pub recent_documents: Vec<DesktopWorkspaceHomeDocumentDto>,
    pub favorites: Vec<DesktopWorkspaceHomeDocumentDto>,
    pub tags: Vec<DesktopWorkspaceHomeTagDto>,
    pub recent_changes: Vec<DesktopWorkspaceHomeChangeDto>,
    pub unfinished_items: Vec<DesktopWorkspaceHomeUnfinishedDto>,
    pub backup_status: String,
    pub health_status: String,
    pub document_count: u32,
    pub asset_count: u32,
    pub canvas_count: u32,
    pub summary_unavailable: Vec<String>,
}

impl From<WorkspaceHomeCommandResult> for DesktopWorkspaceHomeDataDto {
    fn from(result: WorkspaceHomeCommandResult) -> Self {
        Self {
            workspace_id: result.workspace_id,
            state: match result.state {
                WorkspaceHomeCommandLoadState::Ready => "Ready",
                WorkspaceHomeCommandLoadState::Empty => "Empty",
                WorkspaceHomeCommandLoadState::Degraded => "Degraded",
            }
            .to_string(),
            recent_documents: result
                .recent_documents
                .into_iter()
                .map(|item| DesktopWorkspaceHomeDocumentDto {
                    document_id: item.document_id,
                    title: item.title,
                    path: item.path,
                })
                .collect(),
            favorites: result
                .favorites
                .into_iter()
                .map(|item| DesktopWorkspaceHomeDocumentDto {
                    document_id: item.document_id,
                    title: item.title,
                    path: item.path,
                })
                .collect(),
            tags: result
                .tags
                .into_iter()
                .map(|item| DesktopWorkspaceHomeTagDto {
                    label: item.label,
                    document_count: item.document_count,
                })
                .collect(),
            recent_changes: result
                .recent_changes
                .into_iter()
                .map(|item| DesktopWorkspaceHomeChangeDto {
                    document_id: item.document_id,
                    summary: item.summary,
                })
                .collect(),
            unfinished_items: result
                .unfinished_items
                .into_iter()
                .map(|item| DesktopWorkspaceHomeUnfinishedDto {
                    document_id: item.document_id,
                    label: item.label,
                })
                .collect(),
            backup_status: result.backup_status.to_string(),
            health_status: result.health_status.to_string(),
            document_count: result.document_count,
            asset_count: result.asset_count,
            canvas_count: result.canvas_count,
            summary_unavailable: result
                .summary_unavailable
                .into_iter()
                .map(str::to_string)
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopWorkspaceHomeDocumentDto {
    pub document_id: String,
    pub title: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopWorkspaceHomeTagDto {
    pub label: String,
    pub document_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopWorkspaceHomeChangeDto {
    pub document_id: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopWorkspaceHomeUnfinishedDto {
    pub document_id: String,
    pub label: String,
}

/// Report returned by the packaged desktop smoke path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopPackageSmokeReport {
    pub boundary: &'static str,
    pub dist_dir: PathBuf,
    pub index_html_exists: bool,
    pub app_bundle_exists: bool,
    pub styles_css_exists: bool,
    pub node_runtime_required: bool,
}

/// Routes a command through the desktop shell boundary.
pub fn route_desktop_command(request: DesktopShellRequest) -> DesktopShellResponse {
    DesktopShellResponse {
        boundary: cabinet_platform::layer_name(),
        command: request.command,
    }
}

/// Routes a Tauri command DTO without exposing Tauri types to the domain or usecase layers.
pub fn route_tauri_command(command: String) -> DesktopShellCommandResponse {
    let response = route_desktop_command(DesktopShellRequest { command });
    DesktopShellCommandResponse {
        boundary: response.boundary.to_string(),
        command: response.command,
    }
}

const LOCAL_DESKTOP_COMMAND_NAMES: &[&str] = &[
    "local_workspace_bootstrap",
    "local_workspace_home",
    "local_document_navigator",
    "create_document",
    "save_document_revision",
    "get_current_document",
    "update_current_document",
    "get_document_history",
    "get_document_version",
    "preview_document_restore",
    "restore_document_version",
    "search_documents",
    "search_assets",
    "get_link_overview",
    "get_graph_projection",
    "list_document_assets",
    "attach_document_asset",
    "create_backup",
    "preview_import",
    "preview_restore",
    "apply_restore",
];

/// Returns the Phase 009 command names accepted by the local desktop command bridge.
pub const fn local_desktop_command_names() -> &'static [&'static str] {
    LOCAL_DESKTOP_COMMAND_NAMES
}

/// Routes a local desktop command name without performing persistence or business logic.
pub fn route_local_desktop_command(command_name: String) -> DesktopLocalCommandRouteResponse {
    let accepted = LOCAL_DESKTOP_COMMAND_NAMES.contains(&command_name.as_str());
    DesktopLocalCommandRouteResponse {
        boundary: cabinet_platform::layer_name().to_string(),
        command_name,
        accepted,
        error_code: if accepted {
            None
        } else {
            Some("COMMAND_UNSUPPORTED".to_string())
        },
    }
}

/// Routes a typed local desktop command DTO through the platform mapper.
pub fn route_local_desktop_command_request(
    request: DesktopLocalCommandRequestDto,
) -> DesktopLocalCommandRuntimeResponse {
    let platform_request = to_platform_runtime_request(request);
    let summary = summarize_local_desktop_command_for_product_log(&platform_request);
    let command_name = platform_request.command_name.clone();

    match map_core_local_desktop_command_request(platform_request) {
        Ok(input) => DesktopLocalCommandRuntimeResponse {
            boundary: cabinet_platform::layer_name().to_string(),
            command_name,
            accepted: true,
            usecase_name: Some(usecase_input_name(&input).to_string()),
            error_code: None,
            retryable: false,
            body_byte_len: summary.body_byte_len,
            asset_byte_len: summary.asset_byte_len,
            result_limit: summary.result_limit,
        },
        Err(error) => DesktopLocalCommandRuntimeResponse {
            boundary: cabinet_platform::layer_name().to_string(),
            command_name,
            accepted: false,
            usecase_name: None,
            error_code: Some(map_platform_error_code(error.error_code).to_string()),
            retryable: false,
            body_byte_len: summary.body_byte_len,
            asset_byte_len: summary.asset_byte_len,
            result_limit: summary.result_limit,
        },
    }
}

fn to_platform_runtime_request(
    request: DesktopLocalCommandRequestDto,
) -> LocalDesktopRuntimeCommandRequest {
    LocalDesktopRuntimeCommandRequest::new(
        &request.command_name,
        match request.payload {
            DesktopLocalCommandPayloadDto::Empty => LocalDesktopCommandPayload::Empty,
            DesktopLocalCommandPayloadDto::WorkspaceHome {
                workspace_id,
                recent_documents,
                favorites,
                tags,
                recent_changes,
                unfinished_items,
            } => LocalDesktopCommandPayload::WorkspaceHome {
                workspace_id,
                recent_documents,
                favorites,
                tags,
                recent_changes,
                unfinished_items,
            },
            DesktopLocalCommandPayloadDto::DocumentIdentity {
                workspace_id,
                document_id,
            } => LocalDesktopCommandPayload::DocumentIdentity {
                workspace_id,
                document_id,
            },
            DesktopLocalCommandPayloadDto::DocumentUpdate {
                workspace_id,
                document_id,
                title,
                path,
                body,
                expected_version_id,
            } => LocalDesktopCommandPayload::DocumentUpdate {
                workspace_id,
                document_id,
                title,
                path,
                body,
                expected_version_id,
            },
            DesktopLocalCommandPayloadDto::DocumentHistory {
                workspace_id,
                document_id,
                limit,
            } => LocalDesktopCommandPayload::DocumentHistory {
                workspace_id,
                document_id,
                limit,
            },
            DesktopLocalCommandPayloadDto::DocumentVersion {
                workspace_id,
                document_id,
                version_id,
            } => LocalDesktopCommandPayload::DocumentVersion {
                workspace_id,
                document_id,
                version_id,
            },
            DesktopLocalCommandPayloadDto::Search {
                workspace_id,
                text,
                limit,
            } => LocalDesktopCommandPayload::Search {
                workspace_id,
                text,
                limit,
            },
            DesktopLocalCommandPayloadDto::GraphProjection {
                workspace_id,
                document_id,
                depth,
                direction,
                include_unresolved,
                include_assets,
                node_limit,
                edge_limit,
            } => LocalDesktopCommandPayload::GraphProjection {
                workspace_id,
                document_id,
                depth,
                direction,
                include_unresolved,
                include_assets,
                node_limit,
                edge_limit,
            },
            DesktopLocalCommandPayloadDto::AssetAttachment {
                workspace_id,
                document_id,
                asset_id,
                label,
                file_name,
                media_type,
                byte_size,
            } => LocalDesktopCommandPayload::AssetAttachment {
                workspace_id,
                document_id,
                asset_id,
                label,
                file_name,
                media_type,
                byte_size,
            },
            DesktopLocalCommandPayloadDto::Workspace { workspace_id } => {
                LocalDesktopCommandPayload::Workspace { workspace_id }
            }
            DesktopLocalCommandPayloadDto::ImportPreview {
                workspace_id,
                source_label,
                file_count,
            } => LocalDesktopCommandPayload::ImportPreview {
                workspace_id,
                source_label,
                file_count,
            },
            DesktopLocalCommandPayloadDto::RestorePackage {
                workspace_id,
                package_label,
            } => LocalDesktopCommandPayload::RestorePackage {
                workspace_id,
                package_label,
            },
        },
    )
}

fn usecase_input_name(input: &LocalDesktopUsecaseInput) -> &'static str {
    match input {
        LocalDesktopUsecaseInput::BootstrapWorkspace => "BootstrapWorkspace",
        LocalDesktopUsecaseInput::WorkspaceHome { .. } => "WorkspaceHome",
        LocalDesktopUsecaseInput::GetCurrentDocument { .. } => "GetCurrentDocument",
        LocalDesktopUsecaseInput::UpdateCurrentDocument { .. } => "UpdateCurrentDocument",
        LocalDesktopUsecaseInput::GetDocumentHistory { .. } => "GetDocumentHistory",
        LocalDesktopUsecaseInput::GetDocumentVersion { .. } => "GetDocumentVersion",
        LocalDesktopUsecaseInput::PreviewDocumentRestore { .. } => "PreviewDocumentRestore",
        LocalDesktopUsecaseInput::RestoreDocumentVersion { .. } => "RestoreDocumentVersion",
        LocalDesktopUsecaseInput::SearchDocuments { .. } => "SearchDocuments",
        LocalDesktopUsecaseInput::SearchAssets { .. } => "SearchAssets",
        LocalDesktopUsecaseInput::GetLinkOverview { .. } => "GetLinkOverview",
        LocalDesktopUsecaseInput::GetGraphProjection { .. } => "GetGraphProjection",
        LocalDesktopUsecaseInput::ListDocumentAssets { .. } => "ListDocumentAssets",
        LocalDesktopUsecaseInput::AttachDocumentAsset { .. } => "AttachDocumentAsset",
        LocalDesktopUsecaseInput::CreateBackup { .. } => "CreateBackup",
        LocalDesktopUsecaseInput::PreviewImport { .. } => "PreviewImport",
        LocalDesktopUsecaseInput::PreviewRestore { .. } => "PreviewRestore",
        LocalDesktopUsecaseInput::ApplyRestore { .. } => "ApplyRestore",
    }
}

fn map_platform_error_code(error_code: LocalDesktopCommandErrorCode) -> &'static str {
    match error_code {
        LocalDesktopCommandErrorCode::UnsupportedCommand => "COMMAND_UNSUPPORTED",
        LocalDesktopCommandErrorCode::InvalidInput => "COMMAND_INVALID_INPUT",
        LocalDesktopCommandErrorCode::UsecaseFailed => "COMMAND_USECASE_FAILED",
        LocalDesktopCommandErrorCode::ResultMappingFailed => "COMMAND_RESULT_MAPPING_FAILED",
        LocalDesktopCommandErrorCode::InvalidTransition => "COMMAND_INVALID_TRANSITION",
    }
}

/// Returns the expected bundled desktop asset directory.
pub fn bundled_desktop_dist_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("src-tauri must have a desktop parent directory")
        .join("dist")
}

/// Checks whether the packaged desktop runtime can load bundled Web assets without Node.js.
pub fn create_desktop_package_smoke_report() -> DesktopPackageSmokeReport {
    let dist_dir = bundled_desktop_dist_dir();
    DesktopPackageSmokeReport {
        boundary: cabinet_platform::layer_name(),
        index_html_exists: dist_dir.join("index.html").is_file(),
        app_bundle_exists: dist_dir.join("app.bundle.js").is_file(),
        styles_css_exists: dist_dir.join("styles.css").is_file(),
        dist_dir,
        node_runtime_required: false,
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;
    use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_JOURNAL_ROOT;
    use cabinet_adapters::local_document_operation_journal::LocalDocumentOperationJournal;
    use cabinet_domain::asset_import_operation::AssetImportEvent;
    use cabinet_domain::document::{DocumentBody, DocumentMetadata, DocumentPath, DocumentTitle};
    use cabinet_domain::version::CurrentDocumentSnapshot;
    use cabinet_ports::document_repository::{CurrentDocumentRecord, DocumentRepository};
    use cabinet_ports::document_revision_commit::{
        DocumentOperationJournalPort, DocumentOperationJournalState,
    };
    use cabinet_ports::graph_projection::GraphProjectionStore;
    use cabinet_ports::link_target_resolver::{DocumentLinkTargetResolver, LinkTargetResolution};
    use cabinet_ports::workspace_home::{
        WorkspaceHomeProjectionLimits, WorkspaceHomeProjectionPort,
    };

    struct CaptureDiagnosticRoot(PathBuf);

    impl CaptureDiagnosticRoot {
        fn new() -> Self {
            let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let path = std::env::temp_dir().join(format!(
                "cabinet-native-capture-stages-{}-{suffix}", std::process::id(),
            ));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for CaptureDiagnosticRoot {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn capture_stage_observer_reports_successful_boundaries_only() {
        let root = CaptureDiagnosticRoot::new();
        let runtime = DesktopQuickCaptureRuntime::new(root.0.clone(), CAPTURE_NOTE_MAX_BODY_BYTES).unwrap();
        let mut stages = Vec::new();
        let response = runtime.execute_with_stage_observer(
            DesktopQuickCaptureRequestDto::new("# Fast capture\ncontent", DesktopQuickCaptureSourceDto::GlobalShortcut),
            |stage| stages.push(stage),
        );
        assert!(response.ok);
        assert_eq!(stages, ["prepare", "draft", "admission", "usecase", "discard"]);
        stages.clear();
        let invalid = runtime.execute_with_stage_observer(
            DesktopQuickCaptureRequestDto::new(" \n", DesktopQuickCaptureSourceDto::GlobalShortcut),
            |stage| stages.push(stage),
        );
        assert!(!invalid.ok);
        assert!(stages.is_empty());
    }

    #[test]
    #[ignore = "explicit development-only stage diagnostic; not a performance acceptance gate"]
    fn quick_capture_full_path_stage_diagnostic() {
        use std::time::Instant;
        const WARMUP: usize = 20;
        const SAMPLES: usize = 200;
        const STAGES: [&str; 5] = ["prepare", "draft", "admission", "usecase", "discard"];
        let root = CaptureDiagnosticRoot::new();
        let runtime = DesktopQuickCaptureRuntime::new(root.0.clone(), CAPTURE_NOTE_MAX_BODY_BYTES).unwrap();
        let mut times: [Vec<u128>; 5] = std::array::from_fn(|_| Vec::with_capacity(SAMPLES));
        let mut totals = Vec::with_capacity(SAMPLES);
        for iteration in 0..WARMUP + SAMPLES {
            let started = Instant::now();
            let mut previous = started;
            let mut index = 0;
            let response = runtime.execute_with_stage_observer(
                DesktopQuickCaptureRequestDto::new("# Fast capture\ncontent", DesktopQuickCaptureSourceDto::GlobalShortcut),
                |stage| {
                    assert_eq!(stage, STAGES[index]);
                    let now = Instant::now();
                    if iteration >= WARMUP { times[index].push(now.duration_since(previous).as_micros()); }
                    previous = now;
                    index += 1;
                },
            );
            assert!(response.ok);
            assert_eq!(index, STAGES.len());
            if iteration >= WARMUP { totals.push(started.elapsed().as_micros()); }
        }
        for (stage, values) in STAGES.iter().zip(times.iter_mut()) {
            assert_eq!(values.len(), SAMPLES);
            values.sort_unstable();
            eprintln!("DEV capture.stage name={} median_us={} p95_us={} max_us={} samples={SAMPLES}",
                stage, values[SAMPLES / 2], values[(SAMPLES * 95).div_ceil(100) - 1], values[SAMPLES - 1]);
        }
        totals.sort_unstable();
        eprintln!("DEV capture.total median_us={} p95_us={} max_us={} warmup={WARMUP} samples={SAMPLES} build={} diagnostic_only=true",
            totals[SAMPLES / 2], totals[(SAMPLES * 95).div_ceil(100) - 1], totals[SAMPLES - 1],
            if cfg!(debug_assertions) { "debug" } else { "release" });
    }

    #[test]
    fn backup_restore_handoff_retains_workspace_and_whole_store_exclusion() {
        let (root, runtime, request) = seed_backup_handoff_fixture("admission");
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let contender = LocalWorkspaceMutationClaim::new(root.clone());
        let mut handoff_observed = false;
        let response = runtime.run_restore_operation_with_handoff(request.clone(), || {
            handoff_observed = true;
            let pending = runtime.restore_operation_status(DesktopRestoreCancelRequestDto {
                workspace_id: request.workspace_id.clone(), operation_id: request.operation_id.clone(),
            });
            assert_eq!(pending.state, "Reopening", "status must not publish completion before durable handoff");
            assert!(matches!(
                cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort::acquire(
                    &contender, &workspace,
                ),
                Err(cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimError::Conflict)
            ), "competing workspace writer entered during restore handoff");
            assert!(matches!(
                contender.acquire_store_exclusive(),
                Err(cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimError::Conflict)
            ), "whole-store writer entered during restore handoff");
            let catalog = LocalCurrentDocumentProjectionCatalog::new(root.clone());
            let mut works = DurableProjectionWorkRepository::new(root.clone());
            RebuildRestoreProjectionsUsecase::new(100_000).execute(
                RebuildRestoreProjectionsInput::new(&request.workspace_id), &catalog, &mut works,
            ).map(|_| ()).map_err(|error| error.code())
        });
        assert!(handoff_observed);
        assert!(response.ok, "handoff response: {:?}", response.error_code);
        assert_eq!(response.state, "Completed");
        // Projection workers must have run after the outer lease was released.
        let lease = cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort::acquire(
            &contender, &workspace,
        ).expect("workspace available after handoff and worker drain");
        drop(lease);
        drop(contender.acquire_store_exclusive().expect("store available after handoff"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn restore_rebuild_runs_workers_without_publishing_completion() {
        let (root, runtime, request) = seed_backup_handoff_fixture("worker-before-finalize");
        let result = runtime.confirm_with_handoff(request.clone(), || runtime.enqueue_restore_projections(&request.workspace_id));
        assert!(result.ok, "projection processing: {:?}", result.error_code);
        assert_eq!(result.state, "RebuildingProjections");
        runtime.process_restored_projections(&request.workspace_id).unwrap();
        assert_eq!(runtime.restore_operation_status(DesktopRestoreCancelRequestDto {
            workspace_id: request.workspace_id.clone(), operation_id: request.operation_id,
        }).state, "RebuildingProjections");
        let projection = DesktopProjectionRuntime::new(root.clone(), 1024 * 1024, 100, 3).unwrap();
        let freshness = projection.reconcile_current(&request.workspace_id, 100_000);
        assert!(freshness.ok);
        assert_eq!(freshness.ready_document_count, freshness.document_count);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn backup_restore_status_waits_for_enqueued_projections() {
        let (root, runtime, request) = seed_backup_handoff_fixture("status-projections");
        let applied = runtime.confirm_with_handoff(request.clone(), || runtime.enqueue_restore_projections(&request.workspace_id));
        assert!(applied.ok, "restore application: {:?}", applied.error_code);
        let status_request = DesktopRestoreCancelRequestDto {
            workspace_id: request.workspace_id.clone(),
            operation_id: request.operation_id.clone(),
        };
        assert_eq!(runtime.restore_operation_status(status_request.clone()).state, "RebuildingProjections");
        let reopened = DesktopBackupRecoveryRuntime::new(root.clone(), 100, 1024 * 1024).unwrap();
        assert_eq!(
            reopened.restore_operation_status(status_request.clone()).state, "RebuildingProjections",
            "restarting the runtime must not report unfinished projection work as completed"
        );
        assert_eq!(runtime.finish_restored_projections(&request.workspace_id, &request.operation_id).unwrap(), RestoreState::Completed);
        assert_eq!(runtime.restore_operation_status(status_request.clone()).state, "Completed");
        let authoring = DesktopDocumentMutationRuntime::new(root.clone(), 1024 * 1024).unwrap();
        assert!(authoring.execute(DesktopDocumentMutationRequestDto::Create {
            operation_id: "later-create".into(), workspace_id: "workspace-1".into(),
            document_id: "later-document".into(), body: "later".into(),
            author: "local-user".into(), summary: "created".into(),
        }).ok);
        assert_eq!(
            runtime.restore_operation_status(status_request).state, "Completed",
            "later document changes must not reopen a completed restore"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn cleanup_retry_preserves_newer_document_and_refuses_old_snapshot() {
        use cabinet_ports::backup_restore::BackupRestoreStore;
        let (root, runtime, request) = seed_backup_handoff_fixture("cleanup-newer-document");
        assert_eq!(runtime.run_restore_operation(request.clone()).state, "Completed");
        let authoring = DesktopDocumentMutationRuntime::new(root.clone(), 1024 * 1024).unwrap();
        assert!(authoring.execute(DesktopDocumentMutationRequestDto::Create {
            operation_id: "after-restore".into(), workspace_id: request.workspace_id.clone(), document_id: "newer-document".into(),
            body: "newer content".into(), author: "local-user".into(), summary: "created".into(),
        }).ok);
        let workspace = WorkspaceId::new(&request.workspace_id).unwrap();
        let operation = BackupJobId::new(&request.operation_id).unwrap();
        LocalBackupRestoreStore::new(root.clone(), runtime.policy).mark_cleanup_required(&workspace, &operation).unwrap();
        let recovery = runtime.recover_startup(DesktopBackupRecoveryRequestDto { workspace_id: request.workspace_id });
        assert_eq!(recovery.recovery.unwrap().cleanup_required_operation_ids, vec!["operation-1"]);
        assert!(root.join("authoring-current/workspace-1/documents/by-id/newer-document/body.md").exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn completed_restore_cleanup_required_can_retry_after_verification() {
        use cabinet_ports::backup_restore::BackupRestoreStore;
        let (root, runtime, request) = seed_backup_handoff_fixture("cleanup-retry");
        assert_eq!(runtime.run_restore_operation(request.clone()).state, "Completed");
        let workspace = WorkspaceId::new(&request.workspace_id).unwrap();
        let operation = BackupJobId::new(&request.operation_id).unwrap();
        LocalBackupRestoreStore::new(root.clone(), runtime.policy).mark_cleanup_required(&workspace, &operation).unwrap();
        let recovery = runtime.recover_startup(DesktopBackupRecoveryRequestDto { workspace_id: request.workspace_id.clone() });
        assert!(recovery.ok);
        assert!(recovery.recovery.unwrap().cleanup_required_operation_ids.is_empty());
        assert_eq!(runtime.restore_operation_status(DesktopRestoreCancelRequestDto {
            workspace_id: request.workspace_id, operation_id: request.operation_id,
        }).state, "Completed");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn rebuild_failure_status_clears_when_same_operation_recovers() {
        let (root, runtime, request) = seed_backup_handoff_fixture("rebuild-retry-visible");
        assert!(runtime.confirm_with_handoff(request.clone(), || runtime.enqueue_restore_projections(&request.workspace_id)).ok);
        runtime.rebuild_errors.lock().unwrap().insert((request.workspace_id.clone(), request.operation_id.clone()), "RESTORE_PROJECTION_PROCESSING_FAILED");
        let status_request = DesktopRestoreCancelRequestDto { workspace_id: request.workspace_id.clone(), operation_id: request.operation_id.clone() };
        assert_eq!(runtime.restore_operation_status(status_request.clone()).state, "RecoveryRequired");
        let recovered = runtime.recover_startup(DesktopBackupRecoveryRequestDto { workspace_id: request.workspace_id });
        assert!(recovered.ok);
        assert!(recovered.recovery.unwrap().cleanup_required_operation_ids.is_empty());
        assert_eq!(runtime.restore_operation_status(status_request).state, "Completed");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn failed_projection_rebuild_surfaces_retryable_recovery_state() {
        let (root, runtime, request) = seed_backup_handoff_fixture("rebuild-failure-visible");
        let result = runtime.run_restore_operation_with_handoff(request.clone(), || {
            runtime.enqueue_restore_projections(&request.workspace_id)?;
            std::fs::write(root.join("search-projection.sqlite"), b"synthetic corruption").unwrap();
            Ok(())
        });
        assert!(!result.ok);
        let status = runtime.restore_operation_status(DesktopRestoreCancelRequestDto {
            workspace_id: request.workspace_id, operation_id: request.operation_id,
        });
        assert_eq!(status.state, "RecoveryRequired");
        assert!(status.retryable);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn restore_rebuilds_missing_search_before_completion() {
        let (root, runtime, request) = seed_backup_handoff_fixture("missing-search-readback");
        assert!(runtime.confirm_with_handoff(request.clone(), || runtime.enqueue_restore_projections(&request.workspace_id)).ok);
        runtime.process_restored_projections(&request.workspace_id).unwrap();
        let catalog = LocalCurrentDocumentProjectionCatalog::new(root.clone());
        let workspace = WorkspaceId::new(&request.workspace_id).unwrap();
        let identities = catalog.list_current_projection_identities(&workspace, 100_000).unwrap();
        assert!(!identities.is_empty());
        let mut search = Fts5SearchIndex::open(&root.join("search-projection.sqlite")).unwrap();
        use cabinet_ports::search_index::SearchIndex;
        search.delete_document(&workspace, identities[0].document_id()).unwrap();
        drop(search);
        assert_eq!(runtime.finish_restored_projections(&request.workspace_id, &request.operation_id).unwrap(), RestoreState::Completed);
        assert_eq!(runtime.restore_operation_status(DesktopRestoreCancelRequestDto {
            workspace_id: request.workspace_id, operation_id: request.operation_id,
        }).state, "Completed");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn restore_rebuilds_missing_graph_before_completion() {
        let (root, runtime, request) = seed_backup_handoff_fixture("missing-graph-readback");
        assert!(runtime.confirm_with_handoff(request.clone(), || runtime.enqueue_restore_projections(&request.workspace_id)).ok);
        runtime.process_restored_projections(&request.workspace_id).unwrap();
        let graph_root = root.join("graph-projections");
        std::fs::remove_dir_all(graph_root).unwrap();
        assert_eq!(runtime.finish_restored_projections(&request.workspace_id, &request.operation_id).unwrap(), RestoreState::Completed);
        assert_eq!(runtime.restore_operation_status(DesktopRestoreCancelRequestDto {
            workspace_id: request.workspace_id, operation_id: request.operation_id,
        }).state, "Completed");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn interrupted_projection_rebuild_resumes_same_restore_on_recovery() {
        let (root, runtime, request) = seed_backup_handoff_fixture("resume-projections");
        let pending = runtime.confirm_with_handoff(request.clone(), || runtime.enqueue_restore_projections(&request.workspace_id));
        assert_eq!(pending.state, "RebuildingProjections");
        drop(runtime);
        let reopened = DesktopBackupRecoveryRuntime::new(root.clone(), 100, 1024 * 1024).unwrap();
        let recovery = reopened.recover_startup(DesktopBackupRecoveryRequestDto { workspace_id: request.workspace_id.clone() });
        assert!(recovery.ok);
        assert!(recovery.recovery.unwrap().cleanup_required_operation_ids.is_empty());
        assert_eq!(reopened.restore_operation_status(DesktopRestoreCancelRequestDto {
            workspace_id: request.workspace_id, operation_id: request.operation_id,
        }).state, "Completed");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn unfinished_backup_restore_does_not_report_completed_after_runtime_restart() {
        let (root, runtime, request) = seed_backup_handoff_fixture("restart-projections");
        assert!(runtime.confirm_with_handoff(request.clone(), || runtime.enqueue_restore_projections(&request.workspace_id)).ok);
        drop(runtime);
        let reopened = DesktopBackupRecoveryRuntime::new(root.clone(), 100, 1024 * 1024).unwrap();
        let status = reopened.restore_operation_status(DesktopRestoreCancelRequestDto {
            workspace_id: request.workspace_id, operation_id: request.operation_id,
        });
        assert_eq!(status.state, "RebuildingProjections");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn completed_backup_restore_status_survives_later_document_creation() {
        let (root, runtime, request) = seed_backup_handoff_fixture("historical-status");
        assert_eq!(runtime.run_restore_operation(request.clone()).state, "Completed");
        let authoring = DesktopDocumentMutationRuntime::new(root.clone(), 1024 * 1024).unwrap();
        assert!(authoring.execute(DesktopDocumentMutationRequestDto::Create {
            operation_id: "later-create".into(), workspace_id: "workspace-1".into(),
            document_id: "later-document".into(), body: "later".into(),
            author: "local-user".into(), summary: "created".into(),
        }).ok);
        let status = runtime.restore_operation_status(DesktopRestoreCancelRequestDto {
            workspace_id: request.workspace_id, operation_id: request.operation_id,
        });
        assert_eq!(status.state, "Completed");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn restore_reconciles_asset_search_to_current_metadata() {
        use cabinet_domain::asset::{AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType, AssetMetadata, AssetPreviewCapability};
        use cabinet_ports::asset_metadata_catalog::AssetMetadataCatalog;
        use cabinet_ports::asset_search_index::{AssetSearchProjectionWriter, AssetSearchProjectionRecordReader};
        let (root, _runtime, _request) = seed_backup_handoff_fixture("asset-search-fields");
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let asset = AssetId::from_sha256_hex(&"b".repeat(64)).unwrap();
        let make = |name: &str| AssetCatalogRecord::new(AssetMetadata::new(asset.clone(), AssetFileName::new(name).unwrap(),
            AssetMediaType::new("application/pdf").unwrap(), 12).unwrap(), 1,
            AssetPreviewCapability::Pdf, AssetExtractionStatus::NotRequested).unwrap();
        let expected = make("restored-name.pdf");
        DurableAssetMetadataCatalog::new(root.clone()).put(&workspace, expected.clone()).unwrap();
        let mut index = Fts5SearchIndex::open(&root.join("search-projection.sqlite")).unwrap();
        index.upsert_asset_projection(&workspace, make("outdated-name.pdf")).unwrap();
        drop(index);
        let projection = DesktopProjectionRuntime::new(root.clone(), 1024 * 1024, 100, 3).unwrap();
        let claims = LocalWorkspaceMutationClaim::new(root.clone());
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(root.clone());
        projection.prepare_restored_workspace("workspace-1", &claims, &reservations).unwrap();
        let reopened = Fts5SearchIndex::open(&root.join("search-projection.sqlite")).unwrap();
        assert_eq!(reopened.read_asset_projection(&workspace, &asset).unwrap(), Some(expected.metadata().clone()));
        drop(reopened);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn restore_removes_asset_search_rows_absent_from_backup() {
        use cabinet_domain::asset::{AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType, AssetMetadata, AssetPreviewCapability};
        use cabinet_ports::asset_search_index::AssetSearchProjectionWriter;
        let (root, runtime, request) = seed_backup_handoff_fixture("obsolete-asset-search");
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
        let record = AssetCatalogRecord::new(AssetMetadata::new(asset, AssetFileName::new("obsolete-manual.pdf").unwrap(),
            AssetMediaType::new("application/pdf").unwrap(), 12).unwrap(), 1,
            AssetPreviewCapability::Pdf, AssetExtractionStatus::NotRequested).unwrap();
        let mut index = Fts5SearchIndex::open(&root.join("search-projection.sqlite")).unwrap();
        index.upsert_asset_projection(&workspace, record).unwrap();
        drop(index);
        let outcome = runtime.run_restore_operation(request);
        assert!(outcome.ok, "restore error: {:?}", outcome.error_code);
        let search = DesktopAssetSearchRuntime::new(root.clone()).unwrap().execute(DesktopAssetSearchRequestDto {
            workspace_id: "workspace-1".into(), text: "obsolete".into(), limit: 20,
        });
        assert!(search.ok);
        assert!(search.data.unwrap().results.is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn workspace_home_uses_restored_title_for_surviving_recent_document() {
        let (root, runtime, restore) = seed_backup_handoff_fixture("home-restored-title");
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let document = DocumentId::new("doc-1").unwrap();
        let pointer = LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT));
        let version = pointer.load_current_version(&workspace, &document).unwrap().unwrap();
        let authoring = DesktopDocumentMutationRuntime::new(root.clone(), 1024 * 1024).unwrap();
        assert!(authoring.execute(DesktopDocumentMutationRequestDto::Update {
            operation_id: "change-title".into(), workspace_id: "workspace-1".into(), document_id: "doc-1".into(),
            expected_current_version_id: version.as_str().into(), body: "newer title".into(),
            author: "local-user".into(), summary: "updated".into(),
        }).ok);
        let result = runtime.run_restore_operation(restore);
        assert!(result.ok, "restore error: {:?}", result.error_code);
        let home = DesktopWorkspaceHomeRuntime::new(root.clone()).execute(DesktopLocalCommandRequestDto {
            command_name: "local_workspace_home".into(), payload: DesktopLocalCommandPayloadDto::WorkspaceHome {
                workspace_id: "workspace-1".into(), recent_documents: 12, favorites: 8, tags: 10, recent_changes: 14, unfinished_items: 6,
            },
        });
        let data = home.data.unwrap();
        let recent = data.recent_documents.iter().find(|d| d.document_id == "doc-1").unwrap();
        assert_eq!(recent.title, "body");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn restore_finishes_with_pre_restore_pending_document_work() {
        let (root, runtime, restore) = seed_backup_handoff_fixture("restore-obsolete-work");
        let authoring = DesktopDocumentMutationRuntime::new(root.clone(), 1024 * 1024).unwrap();
        assert!(authoring.execute(DesktopDocumentMutationRequestDto::Create {
            operation_id: "pending-create".into(), workspace_id: "workspace-1".into(),
            document_id: "not-in-backup".into(), body: "new document".into(),
            author: "local-user".into(), summary: "created".into(),
        }).ok);
        let result = runtime.run_restore_operation(restore);
        assert!(result.ok, "restore error: {:?}", result.error_code);
        assert_eq!(result.state, "Completed");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn workspace_home_excludes_recent_documents_removed_by_backup_restore() {
        let (root, runtime, restore) = seed_backup_handoff_fixture("home-restore-recent");
        let authoring = DesktopDocumentMutationRuntime::new(root.clone(), 1024 * 1024).unwrap();
        assert!(authoring.execute(DesktopDocumentMutationRequestDto::Create {
            operation_id: "post-backup-create".into(), workspace_id: "workspace-1".into(),
            document_id: "post-backup-document".into(), body: "post backup".into(),
            author: "local-user".into(), summary: "created".into(),
        }).ok);
        let query = || DesktopLocalCommandRequestDto { command_name: "local_workspace_home".into(),
            payload: DesktopLocalCommandPayloadDto::WorkspaceHome { workspace_id: "workspace-1".into(),
                recent_documents: 12, favorites: 8, tags: 10, recent_changes: 14, unfinished_items: 6 } };
        let home = DesktopWorkspaceHomeRuntime::new(root.clone());
        assert!(home.execute(query()).data.unwrap().recent_documents.iter().any(|d| d.document_id == "post-backup-document"));
        let worker = DesktopProjectionRuntime::new(root.clone(), 1024 * 1024, 100, 3).unwrap();
        for _ in 0..10 {
            let result = worker.run_once();
            assert!(result.ok);
            if result.ready_count == 0 && result.retry_scheduled_count == 0 { break; }
        }
        assert_eq!(runtime.run_restore_operation(restore).state, "Completed");
        let reopened = DesktopWorkspaceHomeRuntime::new(root.clone()).execute(query());
        assert!(!reopened.data.unwrap().recent_documents.iter().any(|d| d.document_id == "post-backup-document"));
        let search = DesktopDocumentSearchRuntime::new(root.clone(), DocumentBodyPolicy::new(1024 * 1024).unwrap()).unwrap()
            .execute(DesktopDocumentSearchRequestDto { workspace_id: "workspace-1".into(), text: "backup".into(), limit: 20 });
        assert!(search.ok);
        assert!(!search.data.unwrap().results.iter().any(|d| d.document_id == "post-backup-document"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn workspace_home_recognizes_a_created_backup() {
        let (root, _runtime, _request) = seed_backup_handoff_fixture("home-backup-status");
        let request = || DesktopLocalCommandRequestDto {
                command_name: "local_workspace_home".into(),
                payload: DesktopLocalCommandPayloadDto::WorkspaceHome {
                    workspace_id: "workspace-1".into(), recent_documents: 12,
                    favorites: 8, tags: 10, recent_changes: 14, unfinished_items: 6,
                },
            };
        let home = DesktopWorkspaceHomeRuntime::new(root.clone()).execute(request());
        assert!(home.ok, "home error: {:?}", home.error_code);
        assert_eq!(home.data.unwrap().backup_status, "Available");
        let reopened = DesktopWorkspaceHomeRuntime::new(root.clone()).execute(request());
        assert_eq!(reopened.data.unwrap().backup_status, "Available");
        let packages = root.join("backup-packages").join("776f726b73706163652d31");
        std::fs::write(packages.join("invalid-entry"), b"not a package").unwrap();
        let damaged = DesktopWorkspaceHomeRuntime::new(root.clone()).execute(request());
        assert_eq!(damaged.data.unwrap().backup_status, "Failed");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    #[ignore = "release-only home lookup measurement"]
    fn workspace_home_with_backup_lookup_meets_latency_target() {
        use std::time::Instant;
        let (root, runtime, _request) = seed_backup_handoff_fixture("home-backup-latency");
        for index in 1..100 {
            let created = runtime.create(DesktopBackupPackageRequestDto {
                workspace_id: "workspace-1".into(),
                package_id: format!("latency-backup-{index}"),
            });
            assert!(created.ok, "backup fixture creation: {:?}", created.error_code);
        }
        let home = DesktopWorkspaceHomeRuntime::new(root.clone());
        let request = || DesktopLocalCommandRequestDto {
            command_name: "local_workspace_home".into(),
            payload: DesktopLocalCommandPayloadDto::WorkspaceHome {
                workspace_id: "workspace-1".into(), recent_documents: 12,
                favorites: 8, tags: 10, recent_changes: 14, unfinished_items: 6,
            },
        };
        let mut samples = Vec::with_capacity(200);
        for index in 0..220 {
            let start = Instant::now();
            let response = home.execute(request());
            let elapsed = start.elapsed();
            assert_eq!(response.data.unwrap().backup_status, "Available");
            if index >= 20 {
                samples.push(elapsed);
            }
        }
        samples.sort_unstable();
        let p95 = samples[189];
        println!("home_with_backup_count=100 warmup=20 samples=200 p95_ms={:.3}", p95.as_secs_f64() * 1000.0);
        assert!(p95 <= std::time::Duration::from_millis(300));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn backup_restore_handoff_failure_persists_recovery_required() {
        let (root, runtime, request) = seed_backup_handoff_fixture("failure");
        let response = runtime.run_restore_operation_with_handoff(request.clone(), || {
            Err("SYNTHETIC_RESTORE_HANDOFF_FAILED")
        });
        assert!(!response.ok, "failed handoff must not report success");
        assert_eq!(response.state, "RecoveryRequired");
        assert_eq!(response.error_code.as_deref(), Some("SYNTHETIC_RESTORE_HANDOFF_FAILED"));
        let status = runtime.restore_operation_status(DesktopRestoreCancelRequestDto {
            workspace_id: request.workspace_id,
            operation_id: request.operation_id,
        });
        assert_eq!(status.state, "RecoveryRequired");
        assert!(response.retryable);
        let recovered = runtime.recover_startup(DesktopBackupRecoveryRequestDto { workspace_id: "workspace-1".into() });
        assert!(recovered.ok);
        assert_eq!(recovered.recovery.unwrap().rolled_back_operation_ids, vec!["operation-1"]);
        assert_eq!(runtime.restore_operation_status(DesktopRestoreCancelRequestDto {
            workspace_id: "workspace-1".into(), operation_id: "operation-1".into(),
        }).state, "RolledBack");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn backup_restore_handoff_refuses_foreign_identity_before_callback() {
        for (workspace, operation) in [("other-workspace", "operation-1"), ("workspace-1", "other-operation")] {
            let mut called = false;
            {
                let mut handoff = DesktopRestoreProjectionHandoff {
                    workspace: WorkspaceId::new("workspace-1").unwrap(),
                    operation: BackupJobId::new("operation-1").unwrap(),
                    callback: Some(|| { called = true; Ok(()) }), error_code: None,
                };
                assert_eq!(handoff.enqueue_restored_workspace(&WorkspaceId::new(workspace).unwrap(), &BackupJobId::new(operation).unwrap()), Err(WorkspaceRestoreHandoffError::StorageUnavailable));
            }
            assert!(!called);
        }
    }

    #[cfg(unix)]
    #[test]
    fn backup_restore_handoff_status_publication_failure_requires_recovery() {
        use std::os::unix::fs::symlink;
        let (root, runtime, request) = seed_backup_handoff_fixture("status-failure");
        let encoded = |value: &str| value.as_bytes().iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        let status = root.join("restore-operations").join(encoded(&request.workspace_id))
            .join(encoded(&request.operation_id)).join("status.tsv");
        let outside = root.join("synthetic-foreign-status");
        std::fs::write(&outside, b"foreign status").unwrap();
        let response = runtime.run_restore_operation_with_handoff(request, || {
            std::fs::remove_file(&status).unwrap();
            symlink(&outside, &status).unwrap();
            Err("SYNTHETIC_RESTORE_HANDOFF_FAILED")
        });
        assert!(!response.ok);
        assert_eq!(response.state, "RecoveryRequired");
        assert_eq!(response.error_code.as_deref(), Some("RESTORE_PROJECTION_CLEANUP_PERSIST_FAILED"));
        assert!(response.retryable);
        assert_eq!(std::fs::read(&outside).unwrap(), b"foreign status");
        let _ = std::fs::remove_dir_all(root);
    }

    fn seed_backup_handoff_fixture(label: &str) -> (PathBuf, DesktopBackupRecoveryRuntime, DesktopRestoreConfirmRequestDto) {
        let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("cabinet-native-backup-handoff-{label}-{}-{suffix}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let authoring = DesktopDocumentMutationRuntime::new(root.clone(), 1024 * 1024).unwrap();
        assert!(authoring.execute(DesktopDocumentMutationRequestDto::Create {
            operation_id: "document-create".into(), workspace_id: "workspace-1".into(),
            document_id: "doc-1".into(), body: "body".into(), author: "local-user".into(), summary: "created".into(),
        }).ok);
        let runtime = DesktopBackupRecoveryRuntime::new(root.clone(), 100, 1024 * 1024).unwrap();
        assert!(runtime.create(DesktopBackupPackageRequestDto {
            workspace_id: "workspace-1".into(), package_id: "package-1".into(),
        }).ok);
        let request = DesktopRestoreConfirmRequestDto {
            workspace_id: "workspace-1".into(), package_id: "package-1".into(),
            operation_id: "operation-1".into(), confirmed: true,
        };
        assert!(runtime.start_restore_operation(request.clone()).ok);
        (root, runtime, request)
    }

    #[test]
    fn asset_import_projection_warning_requires_recovery_without_exposing_details() {
        let response = DesktopAssetImportResponse::completed_with_projection_warning(
            "operation-1",
            "asset-1",
            ReindexAssetGraphProjectionError::RepositoryUnavailable,
        );

        assert!(response.ok);
        assert_eq!(response.state.as_deref(), Some("recovery_required"));
        assert!(response.repair_required);
        assert_eq!(
            response.error_code.as_deref(),
            Some("asset_graph_reindex.repository_unavailable")
        );
        assert!(response.retryable);
        let json = serde_json::to_string(&response).expect("response json");
        assert!(json.contains("\"repairRequired\":true"));
        assert!(!json.contains("/private/"));
        assert!(!json.contains("document body"));
    }

    #[test]
    fn asset_import_status_projection_warning_requires_recovery() {
        let workspace = WorkspaceId::new("workspace-1").expect("workspace");
        let mut operation = AssetImportOperation::new(
            AssetImportOperationId::new("operation-2").expect("operation"),
            workspace,
            DocumentId::new("document-1").expect("document"),
            1,
        )
        .expect("operation");
        operation.apply(AssetImportEvent::Begin, 1).expect("begin");
        operation
            .apply(AssetImportEvent::ValidationSucceeded, 1)
            .expect("validation");
        operation
            .apply(AssetImportEvent::StagingSucceeded, 1)
            .expect("staging");
        operation
            .apply(AssetImportEvent::HashingSucceeded, 1)
            .expect("hashing");
        operation
            .apply(AssetImportEvent::ObjectPublished, 1)
            .expect("object");
        operation
            .apply(AssetImportEvent::MetadataPersisted, 1)
            .expect("metadata");
        operation
            .apply(AssetImportEvent::LinkSucceeded, 1)
            .expect("association");

        let response = DesktopAssetImportResponse::operation_with_projection_warning(
            &operation,
            ReindexAssetGraphProjectionError::CorruptedState,
        );

        assert!(response.ok);
        assert_eq!(response.state.as_deref(), Some("recovery_required"));
        assert!(response.repair_required);
        assert!(!response.retryable);
    }

    #[test]
    fn asset_import_terminal_responses_do_not_require_recovery_by_default() {
        let completed = DesktopAssetImportResponse::completed("operation-3", "asset-3");
        let failed = DesktopAssetImportResponse::failure("asset_import.invalid_input", false);

        assert!(!completed.repair_required);
        assert!(!failed.repair_required);
    }

    #[test]
    fn desktop_restore_handoff_crash_recovers_previous_and_reuses_same_version() {
        const CHILD_ROOT: &str = "CABINET_DESKTOP_RESTORE_HANDOFF_CHILD_ROOT";
        const CHILD_TARGET: &str = "CABINET_DESKTOP_RESTORE_HANDOFF_CHILD_TARGET";
        const CHILD_PREVIOUS: &str = "CABINET_DESKTOP_RESTORE_HANDOFF_CHILD_PREVIOUS";
        const OPERATION_ID: &str = "desktop-restore-handoff-crash";

        if let Some(root) = std::env::var_os(CHILD_ROOT) {
            let target_version = std::env::var(CHILD_TARGET).expect("child target version");
            let previous_version = std::env::var(CHILD_PREVIOUS).expect("child previous version");
            let runtime = DesktopDocumentAuthoringRuntime::new(PathBuf::from(root), 4096)
                .expect("desktop authoring runtime");
            *runtime
                .after_authoritative_handoff
                .lock()
                .expect("handoff test hook") = Some(exit_after_authoritative_handoff);
            let _ = runtime.execute(DesktopDocumentAuthoringRequestDto::Restore {
                operation_id: OPERATION_ID.to_string(),
                workspace_id: "workspace-1".to_string(),
                document_id: "doc-1".to_string(),
                target_version_id: target_version,
                expected_current_version_id: previous_version,
                author: "local-user".to_string(),
                summary: "Restore".to_string(),
            });
            panic!("child must exit after the actual desktop event sink succeeds");
        }

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "cabinet-desktop-restore-handoff-crash-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).expect("fixture root");
        let workspace = WorkspaceId::new("workspace-1").expect("workspace");
        let document = DocumentId::new("doc-1").expect("document");
        let mutation = DesktopDocumentMutationRuntime::new(root.clone(), 4096)
            .expect("document mutation runtime");
        let target_version = mutation
            .execute(DesktopDocumentMutationRequestDto::Create {
                operation_id: "desktop-handoff-create".to_string(),
                workspace_id: workspace.as_str().to_string(),
                document_id: document.as_str().to_string(),
                body: "# Target title\ntarget body".to_string(),
                author: "local-user".to_string(),
                summary: "Create".to_string(),
            })
            .data
            .expect("target document")
            .current_version_id;
        let target_version = VersionId::new(&target_version).expect("target version");
        let previous_version = mutation
            .execute(DesktopDocumentMutationRequestDto::Update {
                operation_id: "desktop-handoff-update".to_string(),
                workspace_id: workspace.as_str().to_string(),
                document_id: document.as_str().to_string(),
                expected_current_version_id: target_version.as_str().to_string(),
                body: "# Previous title\nprevious body".to_string(),
                author: "local-user".to_string(),
                summary: "Update".to_string(),
            })
            .data
            .expect("previous current")
            .current_version_id;
        let previous_version = VersionId::new(&previous_version).expect("previous version");
        drop(mutation);

        let child = Command::new(std::env::current_exe().expect("current test executable"))
            .arg("--exact")
            .arg("tests::desktop_restore_handoff_crash_recovers_previous_and_reuses_same_version")
            .arg("--nocapture")
            .env(CHILD_ROOT, &root)
            .env(CHILD_TARGET, target_version.as_str())
            .env(CHILD_PREVIOUS, previous_version.as_str())
            .output()
            .expect("launch desktop handoff crash child");
        assert_eq!(child.status.code(), Some(77));

        let pointer =
            LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT));
        let documents = LocalDocumentRepository::with_body_policy(
            root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT),
            DocumentBodyPolicy::new(4096).expect("body policy"),
        );
        let current_after_crash = pointer
            .load_current_version(&workspace, &document)
            .expect("candidate pointer")
            .expect("candidate exists before startup recovery");
        assert_ne!(current_after_crash, previous_version);
        assert_eq!(
            documents
                .get_current_by_id(&workspace, &document)
                .expect("candidate current readback")
                .expect("candidate document")
                .body()
                .as_str(),
            "# Target title\ntarget body"
        );
        let home = LocalWorkspaceHomeProjectionStore::new(root.clone())
            .load_workspace_home(
                &workspace,
                WorkspaceHomeProjectionLimits::new(100, 100, 100, 100, 100).expect("home limits"),
            )
            .expect("desktop sink home projection");
        assert_eq!(home.recent_documents()[0].title(), "Target title");

        let journal = LocalDocumentOperationJournal::new(root.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
        let operation_id = DocumentOperationId::new(OPERATION_ID).expect("operation id");
        let interrupted = journal
            .load_operation(&operation_id)
            .expect("interrupted journal")
            .expect("restore operation");
        assert_eq!(
            interrupted.state(),
            DocumentOperationJournalState::RecoveryRequired
        );
        assert_eq!(
            interrupted
                .result()
                .expect("candidate outcome")
                .version_id(),
            &current_after_crash
        );

        let restarted = DesktopDocumentAuthoringRuntime::new(root.clone(), 4096)
            .expect("startup repairs the handoff-interrupted restore");
        assert_eq!(
            pointer
                .load_current_version(&workspace, &document)
                .expect("previous pointer")
                .as_ref(),
            Some(&previous_version)
        );
        assert_eq!(
            documents
                .get_current_by_id(&workspace, &document)
                .expect("previous current readback")
                .expect("previous document")
                .body()
                .as_str(),
            "# Previous title\nprevious body"
        );
        let repaired_home = LocalWorkspaceHomeProjectionStore::new(root.clone())
            .load_workspace_home(
                &workspace,
                WorkspaceHomeProjectionLimits::new(100, 100, 100, 100, 100).expect("home limits"),
            )
            .expect("startup replays previous-current handoff");
        assert_eq!(
            repaired_home.recent_documents()[0].title(),
            "Previous title"
        );
        assert_eq!(
            journal
                .load_operation(&operation_id)
                .expect("nonterminal journal")
                .expect("restore operation")
                .state(),
            DocumentOperationJournalState::RecoveryRequired
        );

        let retry = restarted.execute(DesktopDocumentAuthoringRequestDto::Restore {
            operation_id: OPERATION_ID.to_string(),
            workspace_id: workspace.as_str().to_string(),
            document_id: document.as_str().to_string(),
            target_version_id: target_version.as_str().to_string(),
            expected_current_version_id: previous_version.as_str().to_string(),
            author: "local-user".to_string(),
            summary: "Restore".to_string(),
        });
        assert!(retry.ok, "same restore operation must resume after restart");
        assert_eq!(
            pointer
                .load_current_version(&workspace, &document)
                .expect("retried pointer")
                .as_ref(),
            Some(&current_after_crash)
        );
        let committed = journal
            .load_operation(&operation_id)
            .expect("committed journal")
            .expect("restore operation");
        assert_eq!(committed.state(), DocumentOperationJournalState::Committed);
        assert_eq!(
            committed
                .result()
                .expect("committed candidate")
                .version_id(),
            &current_after_crash
        );
        let history = GetDocumentHistoryUsecase::new()
            .execute(
                GetDocumentHistoryInput::new(workspace.as_str(), document.as_str(), None, 20),
                &LocalVersionStore::with_body_policy(
                    root.join(LOCAL_DOCUMENT_VERSION_ROOT),
                    DocumentBodyPolicy::new(4096).expect("body policy"),
                ),
            )
            .expect("authoritative history");
        assert_eq!(history.page().entries().len(), 3);
        let _ = std::fs::remove_dir_all(root);
    }

    fn exit_after_authoritative_handoff() {
        std::process::exit(77);
    }

    #[test]
    fn desktop_restore_terminal_crash_keeps_committed_version_after_restart() {
        const CHILD_ROOT: &str = "CABINET_DESKTOP_RESTORE_TERMINAL_CHILD_ROOT";
        const CHILD_TARGET: &str = "CABINET_DESKTOP_RESTORE_TERMINAL_CHILD_TARGET";
        const CHILD_PREVIOUS: &str = "CABINET_DESKTOP_RESTORE_TERMINAL_CHILD_PREVIOUS";
        const OPERATION_ID: &str = "desktop-restore-terminal-crash";

        if let Some(root) = std::env::var_os(CHILD_ROOT) {
            let target_version = std::env::var(CHILD_TARGET).expect("child target version");
            let previous_version = std::env::var(CHILD_PREVIOUS).expect("child previous version");
            let runtime = DesktopDocumentAuthoringRuntime::new(PathBuf::from(root), 4096)
                .expect("desktop authoring runtime");
            *runtime
                .after_restore_terminal
                .lock()
                .expect("terminal test hook") = Some(exit_after_restore_terminal);
            let _ = runtime.execute(DesktopDocumentAuthoringRequestDto::Restore {
                operation_id: OPERATION_ID.to_string(),
                workspace_id: "workspace-1".to_string(),
                document_id: "doc-1".to_string(),
                target_version_id: target_version,
                expected_current_version_id: previous_version,
                author: "local-user".to_string(),
                summary: "Restore".to_string(),
            });
            panic!("child must exit after terminal journal completion");
        }

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "cabinet-desktop-restore-terminal-crash-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).expect("fixture root");
        let workspace = WorkspaceId::new("workspace-1").expect("workspace");
        let document = DocumentId::new("doc-1").expect("document");
        let mutation = DesktopDocumentMutationRuntime::new(root.clone(), 4096)
            .expect("document mutation runtime");
        let target_version = mutation
            .execute(DesktopDocumentMutationRequestDto::Create {
                operation_id: "desktop-terminal-create".to_string(),
                workspace_id: workspace.as_str().to_string(),
                document_id: document.as_str().to_string(),
                body: "# Target title\ntarget body".to_string(),
                author: "local-user".to_string(),
                summary: "Create".to_string(),
            })
            .data
            .expect("target document")
            .current_version_id;
        let previous_version = mutation
            .execute(DesktopDocumentMutationRequestDto::Update {
                operation_id: "desktop-terminal-update".to_string(),
                workspace_id: workspace.as_str().to_string(),
                document_id: document.as_str().to_string(),
                expected_current_version_id: target_version.clone(),
                body: "# Previous title\nprevious body".to_string(),
                author: "local-user".to_string(),
                summary: "Update".to_string(),
            })
            .data
            .expect("previous current")
            .current_version_id;
        drop(mutation);

        let child = Command::new(std::env::current_exe().expect("current test executable"))
            .arg("--exact")
            .arg("tests::desktop_restore_terminal_crash_keeps_committed_version_after_restart")
            .arg("--nocapture")
            .env(CHILD_ROOT, &root)
            .env(CHILD_TARGET, &target_version)
            .env(CHILD_PREVIOUS, &previous_version)
            .output()
            .expect("launch desktop terminal crash child");
        assert_eq!(child.status.code(), Some(78));

        let pointer =
            LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT));
        let journal = LocalDocumentOperationJournal::new(root.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
        let operation_id = DocumentOperationId::new(OPERATION_ID).expect("operation id");
        let committed = journal
            .load_operation(&operation_id)
            .expect("terminal journal")
            .expect("restore operation");
        assert_eq!(committed.state(), DocumentOperationJournalState::Committed);
        let committed_version = committed
            .result()
            .expect("committed outcome")
            .version_id()
            .clone();
        assert_eq!(
            pointer
                .load_current_version(&workspace, &document)
                .expect("committed pointer")
                .as_ref(),
            Some(&committed_version)
        );

        let restarted = DesktopDocumentAuthoringRuntime::new(root.clone(), 4096)
            .expect("startup preserves the terminal restore");
        let documents = LocalDocumentRepository::with_body_policy(
            root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT),
            DocumentBodyPolicy::new(4096).expect("body policy"),
        );
        assert_eq!(
            documents
                .get_current_by_id(&workspace, &document)
                .expect("committed current readback")
                .expect("committed document")
                .body()
                .as_str(),
            "# Target title\ntarget body"
        );
        let home = LocalWorkspaceHomeProjectionStore::new(root.clone())
            .load_workspace_home(
                &workspace,
                WorkspaceHomeProjectionLimits::new(100, 100, 100, 100, 100).expect("home limits"),
            )
            .expect("replayed committed handoff");
        assert_eq!(home.recent_documents()[0].title(), "Target title");

        let retry = restarted.execute(DesktopDocumentAuthoringRequestDto::Restore {
            operation_id: OPERATION_ID.to_string(),
            workspace_id: workspace.as_str().to_string(),
            document_id: document.as_str().to_string(),
            target_version_id: target_version,
            expected_current_version_id: previous_version,
            author: "local-user".to_string(),
            summary: "Restore".to_string(),
        });
        assert!(retry.ok, "same committed restore operation must replay");
        assert_eq!(
            retry.data.expect("replayed restore").current_version_id,
            committed_version.as_str()
        );
        let history = GetDocumentHistoryUsecase::new()
            .execute(
                GetDocumentHistoryInput::new(workspace.as_str(), document.as_str(), None, 20),
                &LocalVersionStore::with_body_policy(
                    root.join(LOCAL_DOCUMENT_VERSION_ROOT),
                    DocumentBodyPolicy::new(4096).expect("body policy"),
                ),
            )
            .expect("authoritative history");
        assert_eq!(history.page().entries().len(), 3);
        let _ = std::fs::remove_dir_all(root);
    }

    fn exit_after_restore_terminal() {
        std::process::exit(78);
    }

    #[test]
    fn document_change_sink_persists_rename_and_delete_catalog_lifecycle() {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "cabinet-desktop-catalog-lifecycle-{}-{suffix}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let mut sink = DesktopDocumentChangeSink::new(root.clone());
        seed_current_document(&mut sink.documents, "Original", "notes/original.md");
        sink.publish(DocumentChangeEvent::DocumentCreated {
            workspace_id: "workspace-1".to_string(),
            document_id: "doc-1".to_string(),
            version_id: "version-1".to_string(),
            title: "Original".to_string(),
            path: "notes/original.md".to_string(),
        });
        assert_eq!(sink.last_error_code, None);
        seed_current_document(&mut sink.documents, "Renamed", "notes/renamed.md");
        sink.publish(DocumentChangeEvent::DocumentRenamed {
            workspace_id: "workspace-1".to_string(),
            document_id: "doc-1".to_string(),
            version_id: "version-1".to_string(),
            title: "Renamed".to_string(),
            old_path: "notes/original.md".to_string(),
            new_path: "notes/renamed.md".to_string(),
        });
        assert_eq!(sink.last_error_code, None);
        drop(sink);

        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let catalog = DurableDocumentLinkCatalog::new(root.clone());
        assert!(matches!(
            catalog.resolve(&workspace, "Original").unwrap(),
            LinkTargetResolution::Unresolved(_)
        ));
        assert!(matches!(
            catalog.resolve(&workspace, "Renamed").unwrap(),
            LinkTargetResolution::Resolved(_)
        ));
        drop(catalog);

        let mut sink = DesktopDocumentChangeSink::new(root.clone());
        sink.publish(DocumentChangeEvent::DocumentDeleted {
            workspace_id: "workspace-1".to_string(),
            document_id: "doc-1".to_string(),
            version_id: "version-1".to_string(),
        });
        assert_eq!(sink.last_error_code, None);
        drop(sink);
        let catalog = DurableDocumentLinkCatalog::new(root.clone());
        assert!(matches!(
            catalog.resolve(&workspace, "Renamed").unwrap(),
            LinkTargetResolution::Unresolved(_)
        ));
        let _ = std::fs::remove_dir_all(root);
    }

    fn seed_current_document(repository: &mut LocalDocumentRepository, title: &str, path: &str) {
        let workspace = WorkspaceId::new("workspace-1").expect("workspace");
        let document = DocumentId::new("doc-1").expect("document");
        let metadata = DocumentMetadata::new(
            document.clone(),
            DocumentTitle::new(title).expect("title"),
            DocumentPath::new(path).expect("path"),
        )
        .expect("metadata");
        let snapshot = CurrentDocumentSnapshot::new(
            document,
            DocumentBody::new(
                "catalog lifecycle fixture",
                DocumentBodyPolicy::new(1024).expect("body policy"),
            )
            .expect("body"),
        );
        repository
            .put_current(
                &workspace,
                CurrentDocumentRecord::new(metadata, snapshot).expect("current record"),
            )
            .expect("seed current document");
    }

    #[test]
    fn document_change_sink_fans_out_rename_resolution_to_source_graph() {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "cabinet-desktop-reference-fanout-{}-{suffix}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let authoring = DesktopDocumentAuthoringRuntime::new(root.clone(), 4096).unwrap();
        for request in [
            DesktopDocumentAuthoringRequestDto::Create {
                workspace_id: "workspace-1".into(),
                document_id: "target".into(),
                path: "target.md".into(),
                body: "# Target\ntarget body".into(),
                version_id: "tv1".into(),
                snapshot_ref: "snapshot-tv1".into(),
                author: "local-user".into(),
                summary: "Created".into(),
            },
            DesktopDocumentAuthoringRequestDto::Create {
                workspace_id: "workspace-1".into(),
                document_id: "source".into(),
                path: "source.md".into(),
                body: "# Source\n[[Target]]".into(),
                version_id: "sv1".into(),
                snapshot_ref: "snapshot-sv1".into(),
                author: "local-user".into(),
                summary: "Created".into(),
            },
        ] {
            assert!(authoring.execute(request).ok);
        }
        drop(authoring);
        let projection = DesktopProjectionRuntime::new(root.clone(), 4096, 20, 3).unwrap();
        let initial_projection = projection.run_once();
        assert_eq!(
            (
                initial_projection.ready_count,
                initial_projection.retry_scheduled_count,
                initial_projection.failed_count,
            ),
            (6, 0, 0)
        );
        drop(projection);

        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let source = DocumentId::new("source").unwrap();
        assert_eq!(LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
            .load_current_version(&workspace, &source).unwrap(), Some(VersionId::new("sv1").unwrap()));
        assert_eq!(LocalCurrentDocumentVersionPointer::new(root.join("authoring-current-version"))
            .load_current_version(&workspace, &source).unwrap(), None);
        let mut sink = DesktopDocumentChangeSink::with_authoritative_body_policy(
            root.clone(), DocumentBodyPolicy::new(4096).unwrap(),
        );
        sink.publish(DocumentChangeEvent::DocumentRenamed {
            workspace_id: "workspace-1".into(),
            document_id: "target".into(),
            version_id: "tv1".into(),
            title: "Renamed".into(),
            old_path: "target.md".into(),
            new_path: "renamed.md".into(),
        });
        assert_eq!(sink.last_error_code, None);
        drop(sink);
        let projection = DesktopProjectionRuntime::new(root.clone(), 4096, 20, 3).unwrap();
        assert_eq!(projection.run_once().ready_count, 6);
        drop(projection);

        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let source = DocumentId::new("source").unwrap();
        let graph = DurableLocalGraphProjectionStore::new(root.clone())
            .get_projection(&workspace, &source)
            .unwrap()
            .unwrap();
        assert!(
            graph
                .graph()
                .nodes()
                .iter()
                .any(|node| node.kind() == GraphNodeKind::UnresolvedLink)
        );

        let mut sink = DesktopDocumentChangeSink::with_authoritative_body_policy(
            root.clone(), DocumentBodyPolicy::new(4096).unwrap(),
        );
        sink.publish(DocumentChangeEvent::DocumentRenamed {
            workspace_id: "workspace-1".into(),
            document_id: "target".into(),
            version_id: "tv1".into(),
            title: "Target".into(),
            old_path: "renamed.md".into(),
            new_path: "target.md".into(),
        });
        assert_eq!(sink.last_error_code, None);
        drop(sink);
        let projection = DesktopProjectionRuntime::new(root.clone(), 4096, 20, 3).unwrap();
        assert_eq!(projection.run_once().ready_count, 3);
        drop(projection);

        let graph = DurableLocalGraphProjectionStore::new(root.clone())
            .get_projection(&workspace, &source)
            .unwrap()
            .unwrap();
        assert!(
            graph
                .graph()
                .nodes()
                .iter()
                .any(|node| node.kind() == GraphNodeKind::Document && node.id().contains("target"))
        );
        assert!(
            !graph
                .graph()
                .nodes()
                .iter()
                .any(|node| node.kind() == GraphNodeKind::UnresolvedLink)
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn desktop_shell_routes_to_platform_boundary() {
        let response = route_desktop_command(DesktopShellRequest {
            command: "open_workspace".to_string(),
        });

        assert_eq!(response.boundary, "platform");
        assert_eq!(response.command, "open_workspace");
    }

    #[test]
    fn tauri_command_boundary_maps_to_platform_response_dto() {
        let response = route_tauri_command("open_workspace".to_string());

        assert_eq!(response.boundary, "platform");
        assert_eq!(response.command, "open_workspace");
    }

    #[test]
    fn local_desktop_command_contract_exposes_phase009_command_names() {
        assert_eq!(
            local_desktop_command_names(),
            &[
                "local_workspace_bootstrap",
                "local_workspace_home",
                "local_document_navigator",
                "create_document",
                "save_document_revision",
                "get_current_document",
                "update_current_document",
                "get_document_history",
                "get_document_version",
                "preview_document_restore",
                "restore_document_version",
                "search_documents",
                "search_assets",
                "get_link_overview",
                "get_graph_projection",
                "list_document_assets",
                "attach_document_asset",
                "create_backup",
                "preview_import",
                "preview_restore",
                "apply_restore",
            ]
        );
    }

    #[test]
    fn local_desktop_command_route_accepts_known_command_without_payload_logging() {
        let response = route_local_desktop_command("update_current_document".to_string());

        assert_eq!(response.boundary, "platform");
        assert_eq!(response.command_name, "update_current_document");
        assert!(response.accepted);
        assert_eq!(response.error_code, None);
        assert!(!format!("{response:?}").contains("raw document body"));
    }

    #[test]
    fn local_desktop_command_route_rejects_old_alias_hosted_or_admin_commands() {
        for command_name in [
            "open_default_workspace",
            "save_current_document",
            "list_document_history",
            "get_asset_metadata",
            "server_workspace_connect",
            "tenant_admin",
            "billing",
            "sso_settings",
            "unknown",
        ] {
            let response = route_local_desktop_command(command_name.to_string());

            assert_eq!(response.boundary, "platform");
            assert_eq!(response.command_name, command_name);
            assert!(!response.accepted);
            assert_eq!(response.error_code, Some("COMMAND_UNSUPPORTED".to_string()));
        }
    }

    #[test]
    fn local_desktop_command_request_dto_maps_core_document_command_to_safe_response() {
        let response = route_local_desktop_command_request(DesktopLocalCommandRequestDto {
            command_name: "get_current_document".to_string(),
            payload: DesktopLocalCommandPayloadDto::DocumentIdentity {
                workspace_id: "workspace-1".to_string(),
                document_id: "doc-1".to_string(),
            },
        });

        assert_eq!(response.boundary, "platform");
        assert_eq!(response.command_name, "get_current_document");
        assert!(response.accepted);
        assert_eq!(
            response.usecase_name,
            Some("GetCurrentDocument".to_string())
        );
        assert_eq!(response.error_code, None);
        assert_eq!(response.body_byte_len, None);
    }

    #[test]
    fn workspace_home_request_dto_preserves_workspace_and_bounded_limits() {
        let response = route_local_desktop_command_request(DesktopLocalCommandRequestDto {
            command_name: "local_workspace_home".to_string(),
            payload: DesktopLocalCommandPayloadDto::WorkspaceHome {
                workspace_id: "workspace-1".to_string(),
                recent_documents: 12,
                favorites: 8,
                tags: 10,
                recent_changes: 14,
                unfinished_items: 6,
            },
        });

        assert!(response.accepted);
        assert_eq!(response.usecase_name, Some("WorkspaceHome".to_string()));
        assert_eq!(response.result_limit, Some(50));
        assert_eq!(response.error_code, None);
    }

    #[test]
    fn workspace_home_request_dto_rejects_invalid_limit_safely() {
        let response = route_local_desktop_command_request(DesktopLocalCommandRequestDto {
            command_name: "local_workspace_home".to_string(),
            payload: DesktopLocalCommandPayloadDto::WorkspaceHome {
                workspace_id: "private-workspace-id".to_string(),
                recent_documents: 101,
                favorites: 8,
                tags: 10,
                recent_changes: 14,
                unfinished_items: 6,
            },
        });

        assert!(!response.accepted);
        assert_eq!(
            response.error_code,
            Some("COMMAND_INVALID_INPUT".to_string())
        );
        assert!(!response.retryable);
        assert!(!format!("{response:?}").contains("private-workspace-id"));
    }

    #[test]
    fn local_desktop_command_request_dto_sanitizes_update_payload_response() {
        let response = route_local_desktop_command_request(DesktopLocalCommandRequestDto {
            command_name: "update_current_document".to_string(),
            payload: DesktopLocalCommandPayloadDto::DocumentUpdate {
                workspace_id: "workspace-1".to_string(),
                document_id: "doc-1".to_string(),
                title: "Source".to_string(),
                path: "docs/source.md".to_string(),
                body: "raw document body fixture must not leak".to_string(),
                expected_version_id: "version-1".to_string(),
            },
        });

        assert!(response.accepted);
        assert_eq!(
            response.usecase_name,
            Some("UpdateCurrentDocument".to_string())
        );
        assert_eq!(response.body_byte_len, Some(39));
        assert!(!format!("{response:?}").contains("raw document body fixture"));
        assert!(!format!("{response:?}").contains("docs/source.md"));
    }

    #[test]
    fn local_desktop_command_request_dto_maps_invalid_payload_to_stable_error_code() {
        let invalid_payload = route_local_desktop_command_request(DesktopLocalCommandRequestDto {
            command_name: "get_current_document".to_string(),
            payload: DesktopLocalCommandPayloadDto::Empty,
        });
        let unsupported = route_local_desktop_command_request(DesktopLocalCommandRequestDto {
            command_name: "unsupported_future_command".to_string(),
            payload: DesktopLocalCommandPayloadDto::Empty,
        });

        assert!(!invalid_payload.accepted);
        assert_eq!(
            invalid_payload.error_code,
            Some("COMMAND_INVALID_INPUT".to_string())
        );
        assert_eq!(invalid_payload.retryable, false);
        assert!(!unsupported.accepted);
        assert_eq!(
            unsupported.error_code,
            Some("COMMAND_UNSUPPORTED".to_string())
        );
        assert_eq!(unsupported.retryable, false);
    }

    #[test]
    fn local_desktop_command_request_dto_covers_discovery_asset_backup_and_restore_commands() {
        let commands = [
            DesktopLocalCommandRequestDto {
                command_name: "search_documents".to_string(),
                payload: DesktopLocalCommandPayloadDto::Search {
                    workspace_id: "workspace-1".to_string(),
                    text: "needle".to_string(),
                    limit: 10,
                },
            },
            DesktopLocalCommandRequestDto {
                command_name: "search_assets".to_string(),
                payload: DesktopLocalCommandPayloadDto::Search {
                    workspace_id: "workspace-1".to_string(),
                    text: "needle".to_string(),
                    limit: 10,
                },
            },
            DesktopLocalCommandRequestDto {
                command_name: "get_graph_projection".to_string(),
                payload: DesktopLocalCommandPayloadDto::GraphProjection {
                    workspace_id: "workspace-1".to_string(),
                    document_id: "doc-1".to_string(),
                    depth: 2,
                    direction: "both".to_string(),
                    include_unresolved: true,
                    include_assets: false,
                    node_limit: 120,
                    edge_limit: 240,
                },
            },
            DesktopLocalCommandRequestDto {
                command_name: "attach_document_asset".to_string(),
                payload: DesktopLocalCommandPayloadDto::AssetAttachment {
                    workspace_id: "workspace-1".to_string(),
                    document_id: "doc-1".to_string(),
                    asset_id: "asset-1".to_string(),
                    label: "Reference".to_string(),
                    file_name: "/Users/example/private/source.pdf".to_string(),
                    media_type: "application/pdf".to_string(),
                    byte_size: 42,
                },
            },
            DesktopLocalCommandRequestDto {
                command_name: "create_backup".to_string(),
                payload: DesktopLocalCommandPayloadDto::Workspace {
                    workspace_id: "workspace-1".to_string(),
                },
            },
            DesktopLocalCommandRequestDto {
                command_name: "preview_import".to_string(),
                payload: DesktopLocalCommandPayloadDto::ImportPreview {
                    workspace_id: "workspace-1".to_string(),
                    source_label: "/Users/example/private/import".to_string(),
                    file_count: 3,
                },
            },
            DesktopLocalCommandRequestDto {
                command_name: "preview_restore".to_string(),
                payload: DesktopLocalCommandPayloadDto::RestorePackage {
                    workspace_id: "workspace-1".to_string(),
                    package_label: "/Users/example/private/backup.zip".to_string(),
                },
            },
        ];

        let responses = commands
            .into_iter()
            .map(route_local_desktop_command_request)
            .collect::<Vec<_>>();

        assert!(responses.iter().all(|response| response.accepted));
        assert_eq!(responses[1].usecase_name, Some("SearchAssets".to_string()));
        assert_eq!(
            responses[3].usecase_name,
            Some("AttachDocumentAsset".to_string())
        );
        assert_eq!(responses[3].asset_byte_len, Some(42));
        assert!(!format!("{responses:?}").contains("/Users/example/private"));
        assert!(!format!("{responses:?}").contains("source.pdf"));
        assert!(!format!("{responses:?}").contains("backup.zip"));
    }

    #[test]
    fn bundled_desktop_dist_dir_is_outside_src_tauri() {
        let dist_dir = bundled_desktop_dist_dir();

        assert!(dist_dir.ends_with("dist"));
        assert!(!dist_dir.ends_with("src-tauri"));
    }

    #[test]
    fn packaged_runtime_smoke_does_not_require_node() {
        let report = create_desktop_package_smoke_report();

        assert_eq!(report.boundary, "platform");
        assert!(!report.node_runtime_required);
    }
}
