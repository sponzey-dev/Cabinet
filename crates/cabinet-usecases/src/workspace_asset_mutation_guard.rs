//! Shared mutation participation policy for original-deletion reservations.
//! Obtains the common workspace lease before complete journal reads; contains no storage I/O.

use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_original_deletion_operation::AssetOriginalDeletionState as State;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_original_deletion_operation_repository::{
    AssetOriginalDeletionOperationRepository, AssetOriginalDeletionOperationRepositoryError,
};
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimLease, WorkspaceMutationClaimPort,
};
use std::collections::BTreeSet;

const MAX_TARGETS: usize = 10_000;
const MAX_ACTIVE_RESERVATIONS: usize = 500;

/// Participating writer's complete affected scope, not a query/page of visible assets.
#[derive(Debug, Clone, Copy)]
pub enum WorkspaceAssetMutationScope<'a> {
    /// Include both old and new assets when changing references. Empty means no asset changes,
    /// not unknown scope; the lease and complete journal validation are still required.
    Targets(&'a [AssetId]),
    /// Backup snapshot/apply or a workspace-wide rebuild: any pending deletion blocks it.
    WorkspaceSnapshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceAssetMutationGuardError {
    InvalidScope,
    Claim(WorkspaceMutationClaimError),
    ReservationRead(AssetOriginalDeletionOperationRepositoryError),
    AssetReserved,
}
impl WorkspaceAssetMutationGuardError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidScope => "workspace_asset_mutation.invalid_scope",
            Self::Claim(error) => error.code(),
            Self::ReservationRead(error) => error.code(),
            Self::AssetReserved => "workspace_asset_mutation.asset_reserved",
        }
    }
}

pub struct AcquireWorkspaceAssetMutationGuardUsecase;

/// Authority-bound lease: further affected targets can be authorized without nested acquisition.
/// The workspace cannot be changed by callers, and dropping this value releases the claim.
pub struct WorkspaceAssetMutationGuard<'a> {
    workspace: WorkspaceId,
    _lease: Box<dyn WorkspaceMutationClaimLease + 'a>,
    authority: &'a dyn WorkspaceMutationClaimPort,
}

impl WorkspaceAssetMutationGuard<'_> {
    /// Identifies the exact injected port instance that issued this still-live lease.
    /// This does not equate cloned ports or validate their storage namespace; a local
    /// composing adapter must separately verify that the origin belongs to its root.
    /// No I/O or nested claim occurs, and the borrowed origin cannot move while leased.
    /// Zero-sized ports do not have distinct addresses: provenance-sensitive adapters
    /// must use an identity-bearing, non-zero-sized claim implementation.
    pub fn was_acquired_from(&self, claims: &impl WorkspaceMutationClaimPort) -> bool {
        std::ptr::addr_eq(self.authority, claims as &dyn WorkspaceMutationClaimPort)
    }

    /// The immutable workspace whose common claim this guard actually owns.
    pub const fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace
    }

    /// Revalidates a complete scope after authoritative reads under this same live claim.
    /// An error authorizes no effects; the caller still owns and must drop the lease.
    pub fn authorize_scope(
        &self,
        scope: WorkspaceAssetMutationScope<'_>,
        operations: &impl AssetOriginalDeletionOperationRepository,
    ) -> Result<(), WorkspaceAssetMutationGuardError> {
        validate_scope(&self.workspace, scope, operations)
    }
}
impl Default for AcquireWorkspaceAssetMutationGuardUsecase {
    fn default() -> Self {
        Self::new()
    }
}
impl AcquireWorkspaceAssetMutationGuardUsecase {
    pub const fn new() -> Self {
        Self
    }

    /// Returns a live exclusive lease only after complete reservation validation. The writer
    /// must retain it through authoritative reads, all effects and durable readbacks. Construct
    /// target scope from validated input plus version-bound current refs; before effects the
    /// writer must verify that same expected current version/revision within this lease.
    /// An unknown current scope must not be replaced with an empty target list.
    /// Do not nest this claim with original-delete or other participating writer acquisition.
    /// Query/conflict/unknown failures release the lease and never authorize any mutation.
    pub fn execute<'a>(
        &self,
        workspace: &WorkspaceId,
        scope: WorkspaceAssetMutationScope<'_>,
        claims: &'a impl WorkspaceMutationClaimPort,
        operations: &impl AssetOriginalDeletionOperationRepository,
    ) -> Result<WorkspaceAssetMutationGuard<'a>, WorkspaceAssetMutationGuardError> {
        use WorkspaceAssetMutationGuardError as Error;
        if matches!(scope, WorkspaceAssetMutationScope::Targets(assets) if assets.len() > MAX_TARGETS)
        {
            return Err(Error::InvalidScope);
        }
        let lease = claims.acquire(workspace).map_err(Error::Claim)?;
        let guard = WorkspaceAssetMutationGuard {
            workspace: workspace.clone(),
            _lease: lease,
            authority: claims,
        };
        guard.authorize_scope(scope, operations)?;
        Ok(guard)
    }
}

fn validate_scope(
    workspace: &WorkspaceId,
    scope: WorkspaceAssetMutationScope<'_>,
    operations: &impl AssetOriginalDeletionOperationRepository,
) -> Result<(), WorkspaceAssetMutationGuardError> {
    use WorkspaceAssetMutationGuardError as Error;
    if matches!(scope, WorkspaceAssetMutationScope::Targets(assets) if assets.len() > MAX_TARGETS) {
        return Err(Error::InvalidScope);
    }
    let active = operations
        .list_active(workspace, MAX_ACTIVE_RESERVATIONS)
        .map_err(Error::ReservationRead)?;
    if active.len() > MAX_ACTIVE_RESERVATIONS {
        return Err(Error::ReservationRead(
            AssetOriginalDeletionOperationRepositoryError::LimitExceeded,
        ));
    }
    let mut targets = BTreeSet::new();
    let mut identities = BTreeSet::new();
    for operation in &active {
        if operation.workspace_id() != workspace
            || !matches!(
                operation.state(),
                State::Reserving
                    | State::DeletingObject
                    | State::RemovingMetadata
                    | State::ReconcilingSearch
                    | State::Verifying
                    | State::Finalizing
                    | State::RecoveryRequired
                    | State::Resuming
            )
            || !targets.insert(operation.asset_id().as_str())
            || !identities.insert(operation.operation_id().as_str())
        {
            return Err(Error::ReservationRead(
                AssetOriginalDeletionOperationRepositoryError::CorruptedRecord,
            ));
        }
    }
    let blocked = match scope {
        WorkspaceAssetMutationScope::Targets(assets) => {
            assets.iter().any(|asset| targets.contains(asset.as_str()))
        }
        WorkspaceAssetMutationScope::WorkspaceSnapshot => !active.is_empty(),
    };
    if blocked {
        return Err(Error::AssetReserved);
    }
    Ok(())
}
