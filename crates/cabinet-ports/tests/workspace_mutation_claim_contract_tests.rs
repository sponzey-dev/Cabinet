use std::cell::Cell;

use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimLease, WorkspaceMutationClaimPort,
};

struct Lease<'a> {
    held: &'a Cell<bool>,
}

impl WorkspaceMutationClaimLease for Lease<'_> {}

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        self.held.set(false);
    }
}

struct ExclusiveClaim {
    held: Cell<bool>,
}

impl WorkspaceMutationClaimPort for ExclusiveClaim {
    fn acquire<'a>(
        &'a self,
        _: &WorkspaceId,
    ) -> Result<Box<dyn WorkspaceMutationClaimLease + 'a>, WorkspaceMutationClaimError> {
        if self.held.replace(true) {
            return Err(WorkspaceMutationClaimError::Conflict);
        }
        Ok(Box::new(Lease { held: &self.held }))
    }
}

#[test]
fn workspace_claim_is_exclusive_and_releases_when_lease_drops() {
    let claim = ExclusiveClaim {
        held: Cell::new(false),
    };
    let workspace = WorkspaceId::new("workspace-1").unwrap();

    let lease = claim.acquire(&workspace).expect("first lease");
    assert!(matches!(
        claim.acquire(&workspace),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    drop(lease);

    let next = claim.acquire(&workspace).expect("lease released on drop");
    drop(next);
}

#[test]
fn claim_failures_have_stable_fail_closed_codes() {
    assert_eq!(
        WorkspaceMutationClaimError::Conflict.code(),
        "workspace_mutation_claim.conflict"
    );
    assert_eq!(
        WorkspaceMutationClaimError::StorageUnavailable.code(),
        "workspace_mutation_claim.storage_unavailable"
    );
    assert_eq!(
        WorkspaceMutationClaimError::CorruptedLock.code(),
        "workspace_mutation_claim.corrupted"
    );
}
