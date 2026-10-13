use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Barrier};

use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository as Repository;
use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionCheckpoint as Checkpoint, AssetOriginalDeletionEvent as Event,
    AssetOriginalDeletionOperation as Operation, AssetOriginalDeletionOperationId as OperationId,
    AssetOriginalDeletionState as State,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_original_deletion_operation_repository::{
    AssetOriginalDeletionOperationRepository,
    AssetOriginalDeletionOperationRepositoryError as Error,
    AssetOriginalDeletionReservationOutcome as Outcome,
};
use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
use sha2::{Digest, Sha256};

#[test]
fn validated_snapshot_admits_borrowed_workspace_without_nested_journal_gate() {
    use cabinet_usecases::workspace_asset_mutation_guard::{
        AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationScope,
    };
    let temp = TempRoot::new();
    let claims = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let root = claims.acquire_store_exclusive().unwrap();
    let mut repo = Repository::new(temp.0.clone());
    let mut snapshot = repo.acquire_no_active_store_snapshot(&root, 100).unwrap();
    assert!(snapshot.matches(&claims));
    assert!(!snapshot.matches(&LocalWorkspaceMutationClaim::new(temp.0.join("foreign"))));
    let borrowed = claims.borrow_store_authority(&root).unwrap();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let guard = AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
        &workspace,
        WorkspaceAssetMutationScope::WorkspaceSnapshot,
        &borrowed,
        &snapshot,
    );
    assert!(
        guard.is_ok(),
        "validated snapshot must not reacquire its retained journal gate"
    );
    drop(guard);
    assert_eq!(
        snapshot.list_active(&workspace, 0),
        Err(Error::InvalidLimit)
    );
    assert_eq!(
        snapshot.reserve(operation("blocked-view", "workspace-1", 'a', 1)),
        Err(Error::Conflict)
    );
    assert_eq!(
        repo.reserve(operation("blocked", "workspace-1", 'a', 1)),
        Err(Error::Conflict)
    );
    drop(snapshot);
    repo.reserve(operation("blocked", "workspace-1", 'a', 1))
        .unwrap();
    assert!(matches!(
        repo.acquire_no_active_store_snapshot(&root, 100),
        Err(Error::AssetReserved)
    ));
}

#[test]
fn store_snapshot_guard_rejects_foreign_proof_and_invalid_limit_before_journal_effects() {
    let temp = TempRoot::new();
    let foreign = TempRoot::new();
    let root = LocalWorkspaceMutationClaim::new(foreign.0.clone())
        .acquire_store_exclusive()
        .unwrap();
    let repo = Repository::new(temp.0.clone());
    assert!(matches!(
        repo.acquire_store_snapshot_guard(&root, 0),
        Err(Error::InvalidLimit)
    ));
    assert!(matches!(
        repo.acquire_store_snapshot_guard(&root, 100),
        Err(Error::Conflict)
    ));
    assert!(!temp.0.join("operations").exists());
}

#[test]
fn store_snapshot_guard_scans_undiscovered_workspaces_and_blocks_raw_journal_writers() {
    let temp = TempRoot::new();
    let root = LocalWorkspaceMutationClaim::new(temp.0.clone())
        .acquire_store_exclusive()
        .unwrap();
    let mut repo = Repository::new(temp.0.clone());
    let guard = repo.acquire_store_snapshot_guard(&root, 100).unwrap();
    assert_eq!(
        repo.reserve(operation("late", "new-workspace", 'a', 1)),
        Err(Error::Conflict)
    );
    drop(guard);
    repo.reserve(operation("late", "new-workspace", 'a', 1))
        .unwrap();
    assert!(matches!(
        repo.acquire_store_snapshot_guard(&root, 100),
        Err(Error::AssetReserved)
    ));
    assert!(matches!(
        repo.acquire_store_snapshot_guard(&root, 1),
        Err(Error::LimitExceeded)
    ));
}

#[test]
fn terminal_reservation_allows_store_guard_but_corrupt_completed_record_does_not() {
    let temp = TempRoot::new();
    let mut repo = Repository::new(temp.0.clone());
    let mut completed = operation("completed", "workspace-1", 'a', 1);
    repo.reserve(completed.clone()).unwrap();
    for event in [
        Event::ReservationPersisted,
        Event::ObjectDeleted,
        Event::MetadataRemoved,
        Event::SearchTombstoneEnqueued,
        Event::ReadbackMatched,
        Event::ReservationCleared,
    ] {
        advance(&mut repo, &mut completed, event);
    }
    let root = LocalWorkspaceMutationClaim::new(temp.0.clone())
        .acquire_store_exclusive()
        .unwrap();
    drop(repo.acquire_store_snapshot_guard(&root, 100).unwrap());
    fs::write(record_path(&temp.0), "corrupt completed journal").unwrap();
    assert!(matches!(
        repo.acquire_store_snapshot_guard(&root, 100),
        Err(Error::CorruptedRecord)
    ));
}

#[test]
fn restart_keeps_exact_recovery_checkpoint_and_completion_resolves_reservation() {
    let temp = TempRoot::new();
    let mut repo = Repository::new(temp.0.clone());
    let mut original = operation("delete-1", "workspace-1", 'a', 1);
    assert_eq!(repo.reserve(original.clone()).unwrap(), Outcome::Reserved);
    assert_eq!(
        repo.reserve(original.clone()).unwrap(),
        Outcome::AlreadyReserved
    );
    advance(&mut repo, &mut original, Event::ReservationPersisted);
    advance(&mut repo, &mut original, Event::SideEffectUncertain);
    assert_eq!(
        original.resume_checkpoint(),
        Some(Checkpoint::DeletingObject)
    );
    let mut restarted = Repository::new(temp.0.clone());
    assert_eq!(
        restarted
            .get(original.workspace_id(), original.operation_id())
            .unwrap(),
        Some(original.clone())
    );
    assert_eq!(
        restarted
            .active_for_asset(original.workspace_id(), original.asset_id())
            .unwrap(),
        Some(original.clone())
    );
    for event in [
        Event::RetryRequested,
        Event::ResumeAtObjectDeletion,
        Event::ObjectDeleted,
        Event::MetadataRemoved,
        Event::SearchTombstoneEnqueued,
        Event::ReadbackMatched,
        Event::ReservationCleared,
    ] {
        advance(&mut restarted, &mut original, event);
    }
    assert_eq!(original.state(), State::Completed);
    let mut restarted = Repository::new(temp.0.clone());
    assert!(
        restarted
            .active_for_asset(original.workspace_id(), original.asset_id())
            .unwrap()
            .is_none()
    );
    assert!(
        restarted
            .list_active(original.workspace_id(), 10)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        restarted
            .get(original.workspace_id(), original.operation_id())
            .unwrap(),
        Some(original)
    );
    assert_eq!(
        restarted
            .reserve(operation("delete-2", "workspace-1", 'a', 1))
            .unwrap(),
        Outcome::Reserved
    );
}

#[test]
fn immutable_identity_and_active_asset_are_guarded_but_workspaces_are_independent() {
    let temp = TempRoot::new();
    let mut repo = Repository::new(temp.0.clone());
    repo.reserve(operation("delete-1", "workspace-1", 'a', 1))
        .unwrap();
    assert_eq!(
        repo.reserve(operation("delete-1", "workspace-1", 'b', 1)),
        Err(Error::Conflict)
    );
    assert_eq!(
        repo.reserve(operation("delete-1", "workspace-1", 'a', 2)),
        Err(Error::Conflict)
    );
    assert_eq!(
        repo.reserve(operation("delete-2", "workspace-1", 'a', 1)),
        Err(Error::AssetReserved)
    );
    assert_eq!(
        repo.reserve(operation("delete-1", "other-workspace", 'a', 1))
            .unwrap(),
        Outcome::Reserved
    );
}

#[test]
fn compare_and_replace_rejects_stale_state_changed_facts_and_skipped_transitions() {
    let temp = TempRoot::new();
    let mut repo = Repository::new(temp.0.clone());
    let original = operation("delete-1", "workspace-1", 'a', 1);
    repo.reserve(original.clone()).unwrap();
    let mut next = original.clone();
    next.apply(Event::ReservationPersisted).unwrap();
    assert_eq!(
        repo.replace(
            original.workspace_id(),
            original.operation_id(),
            next,
            State::DeletingObject
        ),
        Err(Error::Conflict)
    );
    let changed = operation("delete-1", "workspace-1", 'a', 2);
    assert_eq!(
        repo.replace(
            original.workspace_id(),
            original.operation_id(),
            changed,
            State::Reserving
        ),
        Err(Error::Conflict)
    );
    let skipped = Operation::restore(
        original.operation_id().clone(),
        original.workspace_id().clone(),
        original.asset_id().clone(),
        1,
        State::Completed,
        None,
    )
    .unwrap();
    assert_eq!(
        repo.replace(
            original.workspace_id(),
            original.operation_id(),
            skipped,
            State::Reserving
        ),
        Err(Error::Conflict)
    );
    assert_eq!(
        repo.get(original.workspace_id(), original.operation_id())
            .unwrap(),
        Some(original)
    );
}

#[test]
fn active_listing_is_complete_or_limit_exceeded() {
    let temp = TempRoot::new();
    let mut repo = Repository::new(temp.0.clone());
    repo.reserve(operation("delete-1", "workspace-1", 'a', 1))
        .unwrap();
    repo.reserve(operation("delete-2", "workspace-1", 'b', 1))
        .unwrap();
    assert_eq!(
        repo.list_active(&workspace("workspace-1"), 0),
        Err(Error::InvalidLimit)
    );
    assert_eq!(
        repo.list_active(&workspace("workspace-1"), 1),
        Err(Error::LimitExceeded)
    );
    assert_eq!(
        repo.list_active(&workspace("workspace-1"), 2)
            .unwrap()
            .len(),
        2
    );
    assert!(repo.list_active(&workspace("other"), 2).unwrap().is_empty());
}

#[test]
fn corruption_and_unsupported_schema_fail_closed_for_reads_and_reservations() {
    for unknown_schema in [false, true] {
        let temp = TempRoot::new();
        let mut repo = Repository::new(temp.0.clone());
        let original = operation("delete-1", "workspace-1", 'a', 1);
        repo.reserve(original.clone()).unwrap();
        let path = record_path(&temp.0);
        let mut envelope: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        if unknown_schema {
            envelope["schema"] = serde_json::json!(999);
        } else {
            envelope["checksum"] = serde_json::json!("bad");
        }
        fs::write(&path, serde_json::to_vec(&envelope).unwrap()).unwrap();
        let expected = if unknown_schema {
            Error::UnsupportedSchema
        } else {
            Error::CorruptedRecord
        };
        assert_eq!(
            repo.get(original.workspace_id(), original.operation_id()),
            Err(expected)
        );
        assert_eq!(
            repo.active_for_asset(original.workspace_id(), original.asset_id()),
            Err(expected)
        );
        assert_eq!(repo.list_active(original.workspace_id(), 10), Err(expected));
        assert_eq!(
            repo.reserve(operation("another", "workspace-1", 'b', 1)),
            Err(expected)
        );
    }
}

#[test]
fn valid_checksum_cannot_hide_invalid_checkpoint_or_mismatched_record_identity() {
    for wrong_identity in [false, true] {
        let temp = TempRoot::new();
        let mut repo = Repository::new(temp.0.clone());
        let original = operation("delete-1", "workspace-1", 'a', 1);
        repo.reserve(original.clone()).unwrap();
        let path = record_path(&temp.0);
        let mut envelope: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let mut payload: serde_json::Value =
            serde_json::from_str(envelope["payload"].as_str().unwrap()).unwrap();
        if wrong_identity {
            payload["operation"] = serde_json::json!("wrong-identity");
        } else {
            payload["state"] = serde_json::json!("recovery_required");
            payload["checkpoint"] = serde_json::Value::Null;
        }
        let payload = serde_json::to_string(&payload).unwrap();
        envelope["checksum"] =
            serde_json::json!(format!("{:x}", Sha256::digest(payload.as_bytes())));
        envelope["payload"] = serde_json::json!(payload);
        fs::write(&path, serde_json::to_vec(&envelope).unwrap()).unwrap();
        assert_eq!(
            repo.get(original.workspace_id(), original.operation_id()),
            Err(Error::CorruptedRecord)
        );
        assert_eq!(
            repo.list_active(original.workspace_id(), 10),
            Err(Error::CorruptedRecord)
        );
    }
}

#[test]
fn two_independent_writers_cannot_both_reserve_the_same_asset() {
    let temp = TempRoot::new();
    let barrier = Arc::new(Barrier::new(2));
    let threads = (0..2)
        .map(|index| {
            let root = temp.0.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                let mut repo = Repository::new(root);
                barrier.wait();
                repo.reserve(operation(&format!("delete-{index}"), "workspace-1", 'a', 1))
            })
        })
        .collect::<Vec<_>>();
    let results = threads
        .into_iter()
        .map(|thread| thread.join().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        results
            .iter()
            .filter(|result| **result == Ok(Outcome::Reserved))
            .count(),
        1
    );
    assert!(results.iter().all(|result| matches!(
        result,
        Ok(Outcome::Reserved) | Err(Error::Conflict | Error::AssetReserved)
    )));
    let repo = Repository::new(temp.0.clone());
    assert_eq!(
        repo.list_active(&workspace("workspace-1"), 2)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn journal_contention_and_unusable_root_never_publish_a_record() {
    let temp = TempRoot::new();
    let claim =
        LocalWorkspaceMutationClaim::new(temp.0.join("operations").join("asset-original-deletion"));
    let workspace = workspace("workspace-1");
    let lease = claim.acquire(&workspace).unwrap();
    let mut repo = Repository::new(temp.0.clone());
    assert_eq!(
        repo.reserve(operation("delete-1", "workspace-1", 'a', 1)),
        Err(Error::Conflict)
    );
    drop(lease);
    assert_eq!(
        repo.reserve(operation("delete-1", "workspace-1", 'a', 1))
            .unwrap(),
        Outcome::Reserved
    );
    let invalid = temp.0.join("file-root");
    fs::write(&invalid, b"fixture").unwrap();
    let mut repo = Repository::new(invalid);
    assert_eq!(
        repo.reserve(operation("delete-1", "workspace-1", 'a', 1)),
        Err(Error::StorageUnavailable)
    );
}

#[test]
fn journal_coordination_is_independent_of_the_outer_workspace_mutation_lease() {
    let temp = TempRoot::new();
    let outer = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let workspace = workspace("workspace-1");
    let _lease = outer.acquire(&workspace).unwrap();
    let mut repo = Repository::new(temp.0.clone());
    assert_eq!(
        repo.reserve(operation("delete-1", "workspace-1", 'a', 1))
            .unwrap(),
        Outcome::Reserved
    );
    assert_eq!(repo.list_active(&workspace, 10).unwrap().len(), 1);
}

#[test]
fn oversized_record_and_non_reserving_operation_are_rejected() {
    let temp = TempRoot::new();
    let mut repo = Repository::new(temp.0.clone());
    let mut original = operation("delete-1", "workspace-1", 'a', 1);
    original.apply(Event::ReservationPersisted).unwrap();
    assert_eq!(repo.reserve(original.clone()), Err(Error::Conflict));
    let mut original = operation("delete-1", "workspace-1", 'a', 1);
    repo.reserve(original.clone()).unwrap();
    fs::write(record_path(&temp.0), vec![b'x'; 16 * 1024 + 1]).unwrap();
    assert_eq!(
        repo.get(original.workspace_id(), original.operation_id()),
        Err(Error::CorruptedRecord)
    );
    original.apply(Event::ReservationPersisted).unwrap();
    assert_eq!(
        repo.replace(
            original.workspace_id(),
            original.operation_id(),
            original.clone(),
            State::Reserving
        ),
        Err(Error::CorruptedRecord)
    );
}

#[test]
fn startup_discovery_includes_journal_only_workspaces_and_releases_scan_gate() {
    let temp = TempRoot::new();
    let mut repo = Repository::new(temp.0.clone());
    repo.reserve(operation("first", "workspace-1", 'a', 1)).unwrap();
    repo.reserve(operation("second", "workspace-2", 'b', 1)).unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let guard = claims.acquire_store_exclusive().unwrap();
    assert_eq!(repo.discover_active_workspaces_complete(&guard, 100).unwrap(),
        vec![workspace("workspace-1"), workspace("workspace-2")]);
    assert_eq!(repo.list_active(&workspace("workspace-1"), 100).unwrap().len(), 1,
        "discovery must release journal gate before child recovery");
    assert_eq!(repo.discover_active_workspaces_complete(&guard, 1), Err(Error::LimitExceeded));
    assert_eq!(repo.discover_active_workspaces_complete(&guard, 0), Err(Error::InvalidLimit));
    let foreign = TempRoot::new();
    let foreign_guard = LocalWorkspaceMutationClaim::new(foreign.0.clone())
        .acquire_store_exclusive().unwrap();
    assert_eq!(repo.discover_active_workspaces_complete(&foreign_guard, 100), Err(Error::Conflict));
}

fn operation(id: &str, workspace_id: &str, asset: char, version: u32) -> Operation {
    Operation::restore(
        OperationId::new(id).unwrap(),
        workspace(workspace_id),
        AssetId::from_sha256_hex(&asset.to_string().repeat(64)).unwrap(),
        version,
        State::Reserving,
        None,
    )
    .unwrap()
}
fn workspace(value: &str) -> WorkspaceId {
    WorkspaceId::new(value).unwrap()
}
fn advance(repo: &mut Repository, operation: &mut Operation, event: Event) {
    let expected = operation.state();
    operation.apply(event).unwrap();
    repo.replace(
        operation.workspace_id(),
        operation.operation_id(),
        operation.clone(),
        expected,
    )
    .unwrap();
}
fn record_path(root: &Path) -> PathBuf {
    let directory = root
        .join("operations")
        .join("asset-original-deletion")
        .join("records")
        .join(format!("{:x}", Sha256::digest(b"workspace-1")));
    fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().and_then(|s| s.to_str()) == Some("delete"))
        .unwrap()
}
struct TempRoot(PathBuf);
impl TempRoot {
    fn new() -> Self {
        let root =
            std::env::temp_dir().join(format!("cabinet-deletion-journal-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
