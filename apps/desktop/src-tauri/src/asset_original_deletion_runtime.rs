//! Native composition boundary for original deletion; no UI command is enabled here.
use cabinet_adapters::{
    durable_asset_metadata_catalog::DurableAssetMetadataCatalog,
    durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository,
    local_asset_original_deletion_store::LocalAssetOriginalDeletionStore,
    local_current_asset_reference_reader::LocalCurrentAssetReferenceReader,
    local_workspace_mutation_claim::LocalWorkspaceMutationClaim,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimLease, WorkspaceMutationClaimPort,
};
use cabinet_usecases::delete_original_asset::{
    AssetOriginalDeletionProductLogger, DeleteOriginalAssetInput, DeleteOriginalAssetOutput,
    DeleteOriginalAssetUsecase,
};
use cabinet_usecases::preview_original_asset_deletion::{
    PreviewOriginalAssetDeletionInput, PreviewOriginalAssetDeletionOutput,
    PreviewOriginalAssetDeletionUsecase,
};
use cabinet_usecases::recover_original_asset_deletions::{
    RecoverOriginalAssetDeletionsInput, RecoverOriginalAssetDeletionsOutput,
    RecoverOriginalAssetDeletionsUsecase,
};
use std::path::PathBuf;

#[derive(Clone)]
pub struct DesktopAssetOriginalDeletionRuntime {
    root: PathBuf,
}

impl DesktopAssetOriginalDeletionRuntime {
    pub fn preview_for_assets(
        &self,
        request: super::asset_original_deletion_presentation::DesktopOriginalDeletionPreviewRequest,
    ) -> super::asset_original_deletion_presentation::DesktopOriginalDeletionPreviewResponse {
        use super::asset_original_deletion_presentation::{
            failure_state, DesktopOriginalDeletionPreviewData, DesktopOriginalDeletionPreviewResponse,
        };
        let result = PreviewOriginalAssetDeletionInput::new(&request.workspace_id, &request.asset_id)
            .map_err(|error| error.code()).and_then(|input| self.preview(input));
        match result {
            Ok(preview) => DesktopOriginalDeletionPreviewResponse {
                ok: true, status: if preview.deletion_allowed() { "PreviewReady" } else { "BlockedReferenced" },
                data: Some(DesktopOriginalDeletionPreviewData {
                    file_name: preview.record().metadata().file_name().as_str().into(),
                    expected_asset_version: preview.expected_asset_version(),
                    can_delete: preview.deletion_allowed(),
                    document_references: preview.reference_counts().document_references(),
                    canvas_references: preview.reference_counts().canvas_references(),
                }), error_code: None, retryable: false,
            },
            Err(code) => {
                let (status, retryable) = failure_state(code);
                DesktopOriginalDeletionPreviewResponse { ok: false, status, data: None, error_code: Some(code), retryable }
            }
        }
    }

    pub fn delete_for_assets(
        &self,
        request: super::asset_original_deletion_presentation::DesktopOriginalDeletionCommandRequest,
    ) -> super::asset_original_deletion_presentation::DesktopOriginalDeletionCommandResponse {
        use super::asset_original_deletion_presentation::{failure_state, DesktopOriginalDeletionCommandResponse};
        let result = DeleteOriginalAssetInput::new(&request.workspace_id, &request.asset_id,
            request.expected_asset_version, &request.operation_id)
            .map_err(|error| error.code()).and_then(|input| self.delete(input));
        match result {
            Ok(output) => DesktopOriginalDeletionCommandResponse {
                ok: true, status: "Completed", replayed: output.replayed(), error_code: None, retryable: false,
            },
            Err(code) => {
                let (status, retryable) = failure_state(code);
                DesktopOriginalDeletionCommandResponse { ok: false, status, replayed: false, error_code: Some(code), retryable }
            }
        }
    }

    pub fn recover_startup(
        &self,
        limit: usize,
    ) -> Result<RecoverOriginalAssetDeletionsOutput, &'static str> {
        let claims = LocalWorkspaceMutationClaim::new(self.root.clone());
        let root_guard = claims.acquire_store_exclusive().map_err(|error| error.code())?;
        let workspaces = DurableAssetOriginalDeletionOperationRepository::new(self.root.clone())
            .discover_active_workspaces_complete(&root_guard, limit).map_err(|error| error.code())?;
        let borrowed = claims.borrow_store_authority(&root_guard).map_err(|error| error.code())?;
        let mut output = RecoverOriginalAssetDeletionsOutput::default();
        for workspace in workspaces {
            let input = RecoverOriginalAssetDeletionsInput::new(workspace.as_str(), limit)
                .map_err(|error| error.code())?;
            output = output.combine(self.recover_workspace_with_claims(input, &borrowed)?);
        }
        Ok(output)
    }

    pub fn recover_workspace(
        &self,
        input: RecoverOriginalAssetDeletionsInput,
    ) -> Result<RecoverOriginalAssetDeletionsOutput, &'static str> {
        let claims = LocalWorkspaceMutationClaim::new(self.root.clone());
        self.recover_workspace_with_claims(input, &claims)
    }

    fn recover_workspace_with_claims(
        &self,
        input: RecoverOriginalAssetDeletionsInput,
        claims: &impl WorkspaceMutationClaimPort,
    ) -> Result<RecoverOriginalAssetDeletionsOutput, &'static str> {
        let workspace = input.workspace_id().clone();
        let lease = claims.acquire(&workspace).map_err(|error| error.code())?;
        let admission = HeldWorkspaceAdmission { workspace: &workspace, lease: lease.as_ref() };
        super::validate_selected_search_namespace(&self.root)?;
        let path = self.root.join(super::SELECTED_SEARCH_PROJECTION_FILE);
        let reader = Fts5SearchIndex::open_read_only(&path).map_err(|_| "SEARCH_INDEX_UNAVAILABLE")?;
        let mut search = super::SelectedSearchProjectionWriter::new(path, reader);
        RecoverOriginalAssetDeletionsUsecase::new().execute(
            input, &admission,
            &mut DurableAssetMetadataCatalog::new(self.root.clone()),
            &LocalCurrentAssetReferenceReader::new(self.root.clone()),
            &mut LocalAssetOriginalDeletionStore::new(self.root.clone()),
            &mut search,
            &mut DurableAssetOriginalDeletionOperationRepository::new(self.root.clone()),
            &mut ProductLog,
        ).map_err(|error| error.code())
    }

    pub fn new(root: PathBuf) -> Result<Self, &'static str> {
        if root.as_os_str().is_empty() {
            return Err("ASSET_ORIGINAL_DELETION_INVALID_ROOT");
        }
        Ok(Self { root })
    }

    pub fn preview(
        &self,
        input: PreviewOriginalAssetDeletionInput,
    ) -> Result<PreviewOriginalAssetDeletionOutput, &'static str> {
        let claims = LocalWorkspaceMutationClaim::new(self.root.clone());
        let _claim = claims
            .acquire(input.workspace_id())
            .map_err(|error| error.code())?;
        PreviewOriginalAssetDeletionUsecase::new()
            .execute(
                input,
                &DurableAssetMetadataCatalog::new(self.root.clone()),
                &LocalCurrentAssetReferenceReader::new(self.root.clone()),
            )
            .map_err(|error| error.code())
    }

    pub fn delete(
        &self,
        input: DeleteOriginalAssetInput,
    ) -> Result<DeleteOriginalAssetOutput, &'static str> {
        let claims = LocalWorkspaceMutationClaim::new(self.root.clone());
        let workspace = input.workspace_id().clone();
        let lease = claims.acquire(&workspace).map_err(|error| error.code())?;
        let admission = HeldWorkspaceAdmission {
            workspace: &workspace,
            lease: lease.as_ref(),
        };
        // Opening an initialized read-only connection cannot repair/backfill before a guard.
        super::validate_selected_search_namespace(&self.root)?;
        let path = self.root.join(super::SELECTED_SEARCH_PROJECTION_FILE);
        let reader =
            Fts5SearchIndex::open_read_only(&path).map_err(|_| "SEARCH_INDEX_UNAVAILABLE")?;
        let mut search = super::SelectedSearchProjectionWriter::new(path, reader);
        DeleteOriginalAssetUsecase::new()
            .execute(
                input,
                &admission,
                &mut DurableAssetMetadataCatalog::new(self.root.clone()),
                &LocalCurrentAssetReferenceReader::new(self.root.clone()),
                &mut LocalAssetOriginalDeletionStore::new(self.root.clone()),
                &mut search,
                &mut DurableAssetOriginalDeletionOperationRepository::new(self.root.clone()),
                &mut ProductLog,
            )
            .map_err(|error| error.code())
    }
}

/// Private composition-only bridge: this can only borrow the actual local lease acquired
/// above, with adapters built from that same immutable bootstrap root. It neither creates
/// authority nor reacquires Root. Its result cannot outlive the outer lease.
struct HeldWorkspaceAdmission<'a> {
    workspace: &'a WorkspaceId,
    lease: &'a dyn WorkspaceMutationClaimLease,
}
struct BorrowedLiveLease<'a> {
    _owner: &'a dyn WorkspaceMutationClaimLease,
}
impl WorkspaceMutationClaimLease for BorrowedLiveLease<'_> {}
impl WorkspaceMutationClaimPort for HeldWorkspaceAdmission<'_> {
    fn acquire<'a>(
        &'a self,
        workspace: &WorkspaceId,
    ) -> Result<Box<dyn WorkspaceMutationClaimLease + 'a>, WorkspaceMutationClaimError> {
        if workspace != self.workspace {
            return Err(WorkspaceMutationClaimError::Conflict);
        }
        Ok(Box::new(BorrowedLiveLease { _owner: self.lease }))
    }
}

struct ProductLog;
impl AssetOriginalDeletionProductLogger for ProductLog {
    fn write_product(&mut self, event: &'static str) {
        // Only stable usecase-generated event names; no IDs, filenames, paths or bytes.
        eprintln!("{event}");
    }
}
