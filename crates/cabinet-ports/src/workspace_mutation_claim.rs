use cabinet_domain::workspace::WorkspaceId;

/// Marker for one exclusive workspace claim; dropping the lease releases the claim.
pub trait WorkspaceMutationClaimLease {}

/// Shared critical-section boundary for reference mutations, asset Search projection writes,
/// deletion and consistent backups.
///
/// Callers hold the returned lease from before authoritative reference reads until all related
/// canonical writes and required readbacks complete. Adapters own OS locking and stale/corrupt
/// lock recovery; domain and usecases receive only this scoped contract.
pub trait WorkspaceMutationClaimPort {
    fn acquire<'a>(
        &'a self,
        workspace_id: &WorkspaceId,
    ) -> Result<Box<dyn WorkspaceMutationClaimLease + 'a>, WorkspaceMutationClaimError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceMutationClaimError {
    Conflict,
    StorageUnavailable,
    CorruptedLock,
}

impl WorkspaceMutationClaimError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Conflict => "workspace_mutation_claim.conflict",
            Self::StorageUnavailable => "workspace_mutation_claim.storage_unavailable",
            Self::CorruptedLock => "workspace_mutation_claim.corrupted",
        }
    }
}
