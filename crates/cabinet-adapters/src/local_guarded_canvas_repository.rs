//! Canvas publication boundary borrowing exact same-root workspace authority.
//! Validates complete live old/new attachment scope before any revision/viewport/pointer
//! effect, including historical activation; reads remain available without a lease.

use crate::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
use crate::durable_canvas_repository::DurableCanvasRepository;
use crate::local_asset_availability_resolver::LocalAssetAvailabilityResolver;
use crate::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::asset::AssetId;
use cabinet_domain::canvas::{CanvasId, CanvasNodeTarget, CanvasRevision};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_availability::{AssetAvailability, AssetAvailabilityBatchResolver};
use cabinet_ports::canvas_recovery::{CanvasRecoveryRepository, CanvasRecoveryRepositoryError};
use cabinet_ports::canvas_repository::{CanvasRecord, CanvasRepository, CanvasRepositoryError};
use cabinet_ports::canvas_viewport_query::{
    CanvasViewportPage, CanvasViewportQuery, CanvasViewportQueryError, CanvasViewportQueryPort,
};
use cabinet_usecases::workspace_asset_mutation_guard::{
    WorkspaceAssetMutationGuard, WorkspaceAssetMutationGuardError, WorkspaceAssetMutationScope,
};
use std::path::{Path, PathBuf};

/// Admission errors preserve bounded public meaning independently of port failure mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasMutationAdmissionError {
    InvalidAuthority,
    Guard(WorkspaceAssetMutationGuardError),
    IncompleteCurrent,
    MissingOriginal,
    ReadbackRequired,
}
impl CanvasMutationAdmissionError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidAuthority => "CANVAS_MUTATION_INVALID_AUTHORITY",
            Self::Guard(error) => error.code(),
            Self::IncompleteCurrent => "CANVAS_ASSET_SCOPE_UNAVAILABLE",
            Self::MissingOriginal => "CANVAS_BLOCKED_MISSING_ASSETS",
            Self::ReadbackRequired => "CANVAS_RECOVERY_REQUIRED",
        }
    }
}

/// Validates known old/new current references under the exact issuing lease. Unknown
/// old state is allowed only by explicit recovery with a no-active-reservations snapshot
/// guard; it is never certified empty. New referenced originals must exist.
/// The caller must supply the authoritative preimage reloaded under this retained lease;
/// this helper does not discover current. Redirected Canvas publication paths are rejected.
pub fn authorize_canvas_transition(
    root: &Path,
    workspace: &WorkspaceId,
    guard: &WorkspaceAssetMutationGuard<'_>,
    origin: &LocalWorkspaceMutationClaim,
    old: Option<&CanvasRecord>,
    new: &CanvasRecord,
    unknown_old: bool,
) -> Result<(), CanvasMutationAdmissionError> {
    use CanvasMutationAdmissionError as Error;
    validate_authority(root, workspace, guard, origin)?;
    DurableCanvasRepository::new(root.to_path_buf())
        .validate_publication_namespace(workspace, new.canvas().id(), new.revision())
        .map_err(|_| Error::IncompleteCurrent)?;
    if old.is_some_and(|old| old.canvas().id() != new.canvas().id())
        || (unknown_old && old.is_some())
    {
        return Err(Error::InvalidAuthority);
    }
    let operations = DurableAssetOriginalDeletionOperationRepository::new(root.to_path_buf());
    if unknown_old {
        guard
            .authorize_scope(WorkspaceAssetMutationScope::WorkspaceSnapshot, &operations)
            .map_err(Error::Guard)?;
    }
    let required = attachment_ids(new);
    let mut targets = required.clone();
    if let Some(old) = old {
        targets.extend(attachment_ids(old));
    }
    targets.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    targets.dedup();
    guard
        .authorize_scope(WorkspaceAssetMutationScope::Targets(&targets), &operations)
        .map_err(Error::Guard)?;
    let availability = LocalAssetAvailabilityResolver::new(root.to_path_buf())
        .resolve_batch(workspace, &required)
        .map_err(|_| Error::IncompleteCurrent)?;
    if availability.len() != required.len()
        || availability.iter().zip(&required).any(|(record, asset)| {
            record.asset_id() != asset || record.availability() != AssetAvailability::Available
        })
    {
        return Err(Error::MissingOriginal);
    }
    Ok(())
}

fn validate_authority(
    root: &Path,
    workspace: &WorkspaceId,
    guard: &WorkspaceAssetMutationGuard<'_>,
    origin: &LocalWorkspaceMutationClaim,
) -> Result<(), CanvasMutationAdmissionError> {
    if root.as_os_str().is_empty()
        || guard.workspace_id() != workspace
        || !guard.was_acquired_from(origin)
        || !LocalWorkspaceMutationClaim::new(root.to_path_buf()).shares_authority_with(origin)
    {
        return Err(CanvasMutationAdmissionError::InvalidAuthority);
    }
    Ok(())
}

fn attachment_ids(record: &CanvasRecord) -> Vec<AssetId> {
    let mut ids = record
        .canvas()
        .nodes()
        .iter()
        .filter_map(|node| match node.target() {
            CanvasNodeTarget::Attachment(id) => Some(id.clone()),
            _ => None,
        })
        .collect::<Vec<_>>();
    ids.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    ids.dedup();
    ids
}

/// Borrowed publication adapter. Absence of a lease permits queries only; mutation
/// attempts fail before I/O. The caller retains authority through derived handoff.
pub struct LocalGuardedCanvasRepository<'a, 'claim> {
    inner: DurableCanvasRepository,
    root: PathBuf,
    guard: Option<&'a WorkspaceAssetMutationGuard<'claim>>,
    origin: &'a LocalWorkspaceMutationClaim,
    failure: Option<CanvasMutationAdmissionError>,
}
impl<'a, 'claim> LocalGuardedCanvasRepository<'a, 'claim> {
    /// Binds an immutable app root and optional borrowed lease without repository I/O.
    /// A missing lease allows queries only; each publication checks exact issuing origin.
    pub fn new(
        root: PathBuf,
        guard: Option<&'a WorkspaceAssetMutationGuard<'claim>>,
        origin: &'a LocalWorkspaceMutationClaim,
    ) -> Self {
        Self {
            inner: DurableCanvasRepository::new(root.clone()),
            root,
            guard,
            origin,
            failure: None,
        }
    }
    /// Last denied admission/readback; no document content or locator escapes this result.
    pub fn admission_failure(&self) -> Option<CanvasMutationAdmissionError> {
        self.failure
    }
    fn check_authority(&mut self, workspace: &WorkspaceId) -> Result<(), CanvasRepositoryError> {
        self.failure = None;
        let result = self
            .guard
            .ok_or(CanvasMutationAdmissionError::InvalidAuthority)
            .and_then(|guard| validate_authority(&self.root, workspace, guard, self.origin));
        if let Err(error) = result {
            self.failure = Some(error);
            return Err(CanvasRepositoryError::StorageUnavailable);
        }
        Ok(())
    }
    fn admit(
        &mut self,
        workspace: &WorkspaceId,
        record: &CanvasRecord,
        recovery: bool,
    ) -> Result<(), CanvasRepositoryError> {
        self.check_authority(workspace)?;
        let result = (|| {
            let guard = self
                .guard
                .ok_or(CanvasMutationAdmissionError::InvalidAuthority)?;
            validate_authority(&self.root, workspace, guard, self.origin)?;
            self.inner
                .validate_publication_namespace(workspace, record.canvas().id(), record.revision())
                .map_err(|_| CanvasMutationAdmissionError::IncompleteCurrent)?;
            let (old, unknown) = match self.inner.get_canvas(workspace, record.canvas().id()) {
                Ok(old) => (old, false),
                Err(
                    CanvasRepositoryError::CorruptedCanvas
                    | CanvasRepositoryError::UnsupportedSchema,
                ) if recovery => (None, true),
                Err(_) => return Err(CanvasMutationAdmissionError::IncompleteCurrent),
            };
            authorize_canvas_transition(
                &self.root,
                workspace,
                guard,
                self.origin,
                old.as_ref(),
                record,
                unknown,
            )
        })();
        if let Err(error) = result {
            self.failure = Some(error);
            return Err(CanvasRepositoryError::StorageUnavailable);
        }
        Ok(())
    }
    fn verify(
        &mut self,
        workspace: &WorkspaceId,
        record: &CanvasRecord,
    ) -> Result<(), CanvasRepositoryError> {
        if self
            .inner
            .get_canvas(workspace, record.canvas().id())
            .ok()
            .flatten()
            .as_ref()
            != Some(record)
        {
            self.failure = Some(CanvasMutationAdmissionError::ReadbackRequired);
            return Err(CanvasRepositoryError::StorageUnavailable);
        }
        Ok(())
    }
}
impl CanvasRepository for LocalGuardedCanvasRepository<'_, '_> {
    fn create_canvas(
        &mut self,
        workspace: &WorkspaceId,
        record: CanvasRecord,
    ) -> Result<(), CanvasRepositoryError> {
        self.admit(workspace, &record, false)?;
        self.inner.create_canvas(workspace, record.clone())?;
        self.verify(workspace, &record)
    }
    fn replace_canvas(
        &mut self,
        workspace: &WorkspaceId,
        expected: CanvasRevision,
        record: CanvasRecord,
    ) -> Result<(), CanvasRepositoryError> {
        self.admit(workspace, &record, false)?;
        self.inner
            .replace_canvas(workspace, expected, record.clone())?;
        self.verify(workspace, &record)
    }
    fn get_canvas(
        &self,
        workspace: &WorkspaceId,
        canvas: &CanvasId,
    ) -> Result<Option<CanvasRecord>, CanvasRepositoryError> {
        self.inner.get_canvas(workspace, canvas)
    }
}
impl CanvasRecoveryRepository for LocalGuardedCanvasRepository<'_, '_> {
    fn list_valid_revisions(
        &mut self,
        workspace: &WorkspaceId,
        canvas: &CanvasId,
        limit: usize,
    ) -> Result<Vec<CanvasRevision>, CanvasRecoveryRepositoryError> {
        self.inner.list_valid_revisions(workspace, canvas, limit)
    }
    fn activate_revision(
        &mut self,
        workspace: &WorkspaceId,
        canvas: &CanvasId,
        revision: CanvasRevision,
    ) -> Result<(), CanvasRecoveryRepositoryError> {
        self.check_authority(workspace)
            .map_err(|_| CanvasRecoveryRepositoryError::StorageUnavailable)?;
        if self
            .inner
            .validate_publication_namespace(workspace, canvas, revision)
            .is_err()
        {
            self.failure = Some(CanvasMutationAdmissionError::IncompleteCurrent);
            return Err(CanvasRecoveryRepositoryError::CorruptedCatalog);
        }
        let record = self
            .inner
            .read_revision_for_admission(workspace, canvas, revision)
            .map_err(|_| CanvasRecoveryRepositoryError::CorruptedCatalog)?;
        self.admit(workspace, &record, true)
            .map_err(|_| CanvasRecoveryRepositoryError::StorageUnavailable)?;
        self.inner.activate_revision(workspace, canvas, revision)?;
        self.verify(workspace, &record)
            .map_err(|_| CanvasRecoveryRepositoryError::StorageUnavailable)
    }
}
impl CanvasViewportQueryPort for LocalGuardedCanvasRepository<'_, '_> {
    fn query_viewport(
        &self,
        workspace: &WorkspaceId,
        canvas: &CanvasId,
        query: CanvasViewportQuery,
    ) -> Result<Option<CanvasViewportPage>, CanvasViewportQueryError> {
        self.inner.query_viewport(workspace, canvas, query)
    }
}
