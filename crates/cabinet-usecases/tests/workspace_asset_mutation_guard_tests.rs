use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionCheckpoint as Checkpoint, AssetOriginalDeletionOperation as Operation,
    AssetOriginalDeletionOperationId as Id, AssetOriginalDeletionState as State,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_original_deletion_operation_repository::{
    AssetOriginalDeletionOperationRepository,
    AssetOriginalDeletionOperationRepositoryError as JournalError,
    AssetOriginalDeletionReservationOutcome,
};
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimLease, WorkspaceMutationClaimPort,
};
use cabinet_usecases::workspace_asset_mutation_guard::{
    AcquireWorkspaceAssetMutationGuardUsecase as Guard, WorkspaceAssetMutationGuardError as Error,
    WorkspaceAssetMutationScope as Scope,
};
use std::cell::Cell;

#[test]
fn affected_scope_can_expand_under_the_same_workspace_authority_without_nested_claim() {
    let claim = Claim::default();
    let journal = Journal::new(
        &claim,
        vec![operation("w", "op", asset('a'), State::Reserving)],
    );
    let lease = Guard::new()
        .execute(&w("w"), Scope::Targets(&[asset('b')]), &claim, &journal)
        .unwrap();
    assert!(lease.was_acquired_from(&claim));
    assert!(!lease.was_acquired_from(&Claim::default()));
    assert_eq!(journal.reads.get(), 1);
    assert_eq!(
        lease.authorize_scope(Scope::Targets(&[asset('a'), asset('b')]), &journal),
        Err(Error::AssetReserved)
    );
    assert!(
        claim.held.get(),
        "an authorization error does not drop caller's live lease"
    );
    assert_eq!(journal.reads.get(), 2);
    assert!(
        lease
            .authorize_scope(Scope::Targets(&[asset('b'), asset('c')]), &journal)
            .is_ok()
    );
    assert_eq!(
        lease.authorize_scope(Scope::Targets(&vec![asset('b'); 10_001]), &journal),
        Err(Error::InvalidScope)
    );
    assert_eq!(
        journal.reads.get(),
        3,
        "invalid scope performs no journal query"
    );
    drop(lease);
    assert!(!claim.held.get());
}

#[test]
fn targeted_pending_and_recovery_reservations_block_and_release_lease() {
    let claim = Claim::default();
    for state in [State::Reserving, State::RecoveryRequired] {
        let journal = Journal::new(&claim, vec![operation("w", "op", asset('a'), state)]);
        assert!(matches!(
            Guard::new().execute(&w("w"), Scope::Targets(&[asset('a')]), &claim, &journal),
            Err(Error::AssetReserved)
        ));
        assert!(!claim.held.get());
        assert_eq!(journal.reads.get(), 1);
    }
}
#[test]
fn unrelated_targets_and_no_asset_change_keep_a_lease_but_whole_workspace_is_blocked() {
    let claim = Claim::default();
    let journal = Journal::new(
        &claim,
        vec![operation("w", "op", asset('a'), State::DeletingObject)],
    );
    for assets in [vec![asset('b')], vec![]] {
        let lease = Guard::new()
            .execute(&w("w"), Scope::Targets(&assets), &claim, &journal)
            .unwrap();
        assert!(claim.held.get());
        drop(lease);
    }
    assert!(matches!(
        Guard::new().execute(&w("w"), Scope::WorkspaceSnapshot, &claim, &journal),
        Err(Error::AssetReserved)
    ));
}
#[test]
fn claim_conflict_precedes_journal_read_and_drop_allows_next_writer() {
    let claim = Claim::default();
    let journal = Journal::new(&claim, vec![]);
    let lease = Guard::new()
        .execute(&w("w"), Scope::WorkspaceSnapshot, &claim, &journal)
        .unwrap();
    assert!(matches!(
        Guard::new().execute(&w("w"), Scope::WorkspaceSnapshot, &claim, &journal),
        Err(Error::Claim(WorkspaceMutationClaimError::Conflict))
    ));
    assert_eq!(journal.reads.get(), 1);
    drop(lease);
    assert!(
        Guard::new()
            .execute(&w("w"), Scope::WorkspaceSnapshot, &claim, &journal)
            .is_ok()
    );
}
#[test]
fn every_journal_error_remains_fail_closed_and_releases_the_lease() {
    let claim = Claim::default();
    for error in [
        JournalError::LimitExceeded,
        JournalError::CorruptedRecord,
        JournalError::UnsupportedSchema,
        JournalError::StorageUnavailable,
        JournalError::Conflict,
    ] {
        let mut journal = Journal::new(&claim, vec![]);
        journal.error = Some(error);
        assert!(
            matches!(Guard::new().execute(&w("w"),Scope::Targets(&[]),&claim,&journal),Err(Error::ReservationRead(actual)) if actual==error)
        );
        assert!(!claim.held.get());
    }
}
#[test]
fn foreign_terminal_unreserved_and_duplicate_reservations_are_invalid_evidence() {
    let claim = Claim::default();
    for records in [
        vec![operation("other", "op", asset('a'), State::Reserving)],
        vec![operation("w", "op", asset('a'), State::Completed)],
        vec![operation("w", "op", asset('a'), State::Requested)],
        vec![
            operation("w", "op1", asset('a'), State::Reserving),
            operation("w", "op2", asset('a'), State::Reserving),
        ],
        vec![
            operation("w", "op", asset('a'), State::Reserving),
            operation("w", "op", asset('b'), State::Reserving),
        ],
    ] {
        let journal = Journal::new(&claim, records);
        assert!(matches!(
            Guard::new().execute(&w("w"), Scope::Targets(&[]), &claim, &journal),
            Err(Error::ReservationRead(JournalError::CorruptedRecord))
        ));
        assert!(!claim.held.get());
    }
}
#[test]
fn overlarge_target_scope_is_rejected_before_claim_or_queries() {
    let claim = Claim::default();
    let journal = Journal::new(&claim, vec![]);
    assert!(matches!(
        Guard::new().execute(
            &w("w"),
            Scope::Targets(&vec![asset('a'); 10_001]),
            &claim,
            &journal
        ),
        Err(Error::InvalidScope)
    ));
    assert_eq!(claim.calls.get(), 0);
    assert_eq!(journal.reads.get(), 0);
}
#[test]
fn incorrectly_over_limit_port_result_is_not_accepted_as_complete() {
    let claim = Claim::default();
    let records = (0..501)
        .map(|i| {
            operation(
                "w",
                &format!("op-{i}"),
                AssetId::from_sha256_hex(&format!("{i:064x}")).unwrap(),
                State::Reserving,
            )
        })
        .collect();
    let journal = Journal::new(&claim, records);
    assert!(matches!(
        Guard::new().execute(&w("w"), Scope::Targets(&[]), &claim, &journal),
        Err(Error::ReservationRead(JournalError::LimitExceeded))
    ));
    assert!(!claim.held.get());
}

#[derive(Default)]
struct Claim {
    held: Cell<bool>,
    calls: Cell<usize>,
}
struct Lease<'a>(&'a Cell<bool>);
impl WorkspaceMutationClaimLease for Lease<'_> {}
impl Drop for Lease<'_> {
    fn drop(&mut self) {
        self.0.set(false)
    }
}
impl WorkspaceMutationClaimPort for Claim {
    fn acquire<'a>(
        &'a self,
        _: &WorkspaceId,
    ) -> Result<Box<dyn WorkspaceMutationClaimLease + 'a>, WorkspaceMutationClaimError> {
        self.calls.set(self.calls.get() + 1);
        if self.held.replace(true) {
            return Err(WorkspaceMutationClaimError::Conflict);
        }
        Ok(Box::new(Lease(&self.held)))
    }
}
struct Journal<'a> {
    claim: &'a Claim,
    records: Vec<Operation>,
    reads: Cell<usize>,
    error: Option<JournalError>,
}
impl<'a> Journal<'a> {
    fn new(claim: &'a Claim, records: Vec<Operation>) -> Self {
        Self {
            claim,
            records,
            reads: Cell::new(0),
            error: None,
        }
    }
}
impl AssetOriginalDeletionOperationRepository for Journal<'_> {
    fn list_active(&self, _: &WorkspaceId, limit: usize) -> Result<Vec<Operation>, JournalError> {
        assert!(self.claim.held.get());
        assert_eq!(limit, 500);
        self.reads.set(self.reads.get() + 1);
        match self.error {
            Some(e) => Err(e),
            None => Ok(self.records.clone()),
        }
    }
    fn get(&self, _: &WorkspaceId, _: &Id) -> Result<Option<Operation>, JournalError> {
        panic!("unexpected get")
    }
    fn active_for_asset(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<Option<Operation>, JournalError> {
        panic!("unexpected partial query")
    }
    fn reserve(
        &mut self,
        _: Operation,
    ) -> Result<AssetOriginalDeletionReservationOutcome, JournalError> {
        panic!("no journal write")
    }
    fn replace(
        &mut self,
        _: &WorkspaceId,
        _: &Id,
        _: Operation,
        _: State,
    ) -> Result<(), JournalError> {
        panic!("no journal write")
    }
}
fn operation(workspace: &str, id: &str, asset: AssetId, state: State) -> Operation {
    Operation::restore(
        Id::new(id).unwrap(),
        w(workspace),
        asset,
        1,
        state,
        if state == State::RecoveryRequired {
            Some(Checkpoint::DeletingObject)
        } else {
            None
        },
    )
    .unwrap()
}
fn w(value: &str) -> WorkspaceId {
    WorkspaceId::new(value).unwrap()
}
fn asset(value: char) -> AssetId {
    AssetId::from_sha256_hex(&value.to_string().repeat(64)).unwrap()
}
