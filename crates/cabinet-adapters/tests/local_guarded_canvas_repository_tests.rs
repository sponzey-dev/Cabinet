//! Isolated actual-store contracts for borrowed Canvas publication authority.
use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository as Journal;
use cabinet_adapters::durable_canvas_repository::DurableCanvasRepository;
use cabinet_adapters::local_guarded_canvas_repository::{
    CanvasMutationAdmissionError as Error, LocalGuardedCanvasRepository,
};
use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState,
};
use cabinet_domain::canvas::{
    Canvas, CanvasId, CanvasLifecycleState, CanvasNode, CanvasNodeId, CanvasNodeTarget,
    CanvasPosition, CanvasRevision, CanvasTitle, CanvasViewport,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
use cabinet_ports::canvas_recovery::CanvasRecoveryRepository;
use cabinet_ports::canvas_repository::{CanvasRecord, CanvasRepository};
use cabinet_usecases::workspace_asset_mutation_guard::{
    AcquireWorkspaceAssetMutationGuardUsecase as Acquire, WorkspaceAssetMutationGuardError,
    WorkspaceAssetMutationScope as Scope,
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn foreign_root_origin_and_workspace_are_rejected_before_publication() {
    let root = Fixture::new();
    let other = Fixture::new();
    let claims = LocalWorkspaceMutationClaim::new(root.0.clone());
    let clone = claims.clone();
    let guard = Acquire::new()
        .execute(
            &workspace(),
            Scope::Targets(&[]),
            &claims,
            &Journal::new(root.0.clone()),
        )
        .unwrap();
    for (path, origin, ws) in [
        (other.0.clone(), &claims, workspace()),
        (root.0.clone(), &clone, workspace()),
        (
            root.0.clone(),
            &claims,
            WorkspaceId::new("other-workspace").unwrap(),
        ),
    ] {
        let mut repository = LocalGuardedCanvasRepository::new(path.clone(), Some(&guard), origin);
        assert!(repository
            .create_canvas(&ws, record(None, 1, CanvasLifecycleState::Draft))
            .is_err());
        assert_eq!(
            repository.admission_failure(),
            Some(Error::InvalidAuthority)
        );
        assert!(!path.join("canvases").exists());
    }
}

#[test]
#[cfg(unix)]
fn redirected_canvas_namespace_cannot_publish_under_another_roots_lease() {
    use std::os::unix::fs::symlink;
    let base = format!(
        "canvases/{}/{}",
        hex(workspace().as_str()),
        hex(canvas().as_str())
    );
    for relative in [
        "canvases".to_string(),
        format!("canvases/{}", hex(workspace().as_str())),
        base.clone(),
        format!("{base}/revisions"),
        format!("{base}/viewport"),
        format!("{base}/viewport/revisions"),
        format!("{base}/viewport/revisions/00000000000000000001"),
        format!("{base}/viewport/revisions/00000000000000000001/tiles"),
    ] {
        let root = Fixture::new();
        let other = Fixture::new();
        let claims = LocalWorkspaceMutationClaim::new(root.0.clone());
        let guard = Acquire::new()
            .execute(
                &workspace(),
                Scope::Targets(&[]),
                &claims,
                &Journal::new(root.0.clone()),
            )
            .unwrap();
        let redirect = root.0.join(&relative);
        std::fs::create_dir_all(redirect.parent().unwrap()).unwrap();
        symlink(&other.0, &redirect).unwrap();
        let mut repository =
            LocalGuardedCanvasRepository::new(root.0.clone(), Some(&guard), &claims);
        assert!(
            repository
                .create_canvas(&workspace(), record(None, 1, CanvasLifecycleState::Draft))
                .is_err(),
            "same-root admission must reject redirected Canvas publication"
        );
        assert!(
            std::fs::read_dir(&other.0).unwrap().next().is_none(),
            "foreign root must stay untouched"
        );
        assert_eq!(
            repository.admission_failure(),
            Some(Error::IncompleteCurrent)
        );
        assert!(!root.0.join(&base).join("current.canvas").exists());
        assert!(repository
            .activate_revision(&workspace(), &canvas(), CanvasRevision::new(1).unwrap())
            .is_err());
        assert_eq!(
            repository.admission_failure(),
            Some(Error::IncompleteCurrent)
        );
        assert!(std::fs::read_dir(&other.0).unwrap().next().is_none());
    }
}

#[test]
#[cfg(unix)]
fn redirected_current_revision_cannot_hide_reserved_old_references() {
    use std::os::unix::fs::symlink;
    let root = Fixture::new();
    let foreign = Fixture::new();
    DurableCanvasRepository::new(root.0.clone())
        .create_canvas(
            &workspace(),
            record(Some('a'), 1, CanvasLifecycleState::Saved),
        )
        .unwrap();
    DurableCanvasRepository::new(foreign.0.clone())
        .create_canvas(&workspace(), record(None, 1, CanvasLifecycleState::Saved))
        .unwrap();
    reserve(&root, 'a');
    fs::remove_file(root.revision(1)).unwrap();
    symlink(foreign.revision(1), root.revision(1)).unwrap();
    let current = root
        .revision(1)
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("current.canvas");
    let before = fs::read(&current).unwrap();
    let foreign_before = fs::read(foreign.revision(1)).unwrap();
    let claims = LocalWorkspaceMutationClaim::new(root.0.clone());
    let guard = Acquire::new()
        .execute(
            &workspace(),
            Scope::Targets(&[]),
            &claims,
            &Journal::new(root.0.clone()),
        )
        .unwrap();
    let mut repository = LocalGuardedCanvasRepository::new(root.0.clone(), Some(&guard), &claims);
    assert!(
        repository
            .replace_canvas(
                &workspace(),
                CanvasRevision::new(1).unwrap(),
                record(None, 2, CanvasLifecycleState::Updated)
            )
            .is_err(),
        "redirected current revision must not hide a reserved old reference"
    );
    assert_eq!(fs::read(&current).unwrap(), before);
    assert!(!root.revision(2).exists());
    assert_eq!(fs::read(foreign.revision(1)).unwrap(), foreign_before);
}

#[test]
fn unleased_mutation_and_historical_activation_fail_before_repository_io() {
    let root = Fixture::new();
    let claims = LocalWorkspaceMutationClaim::new(root.0.clone());
    let mut repository = LocalGuardedCanvasRepository::new(root.0.clone(), None, &claims);
    assert!(repository
        .create_canvas(&workspace(), record(None, 1, CanvasLifecycleState::Draft))
        .is_err());
    assert_eq!(
        repository.admission_failure(),
        Some(Error::InvalidAuthority)
    );
    assert!(repository
        .activate_revision(&workspace(), &canvas(), CanvasRevision::new(1).unwrap())
        .is_err());
    assert_eq!(
        repository.admission_failure(),
        Some(Error::InvalidAuthority)
    );
    assert!(!root.0.join("canvases").exists());
}

#[test]
fn complete_archived_old_scope_blocks_removal_when_its_original_is_reserved() {
    let root = Fixture::new();
    let old = record(Some('a'), 1, CanvasLifecycleState::Archived);
    DurableCanvasRepository::new(root.0.clone())
        .create_canvas(&workspace(), old.clone())
        .unwrap();
    reserve(&root, 'a');
    let claims = LocalWorkspaceMutationClaim::new(root.0.clone());
    let guard = Acquire::new()
        .execute(
            &workspace(),
            Scope::Targets(&[]),
            &claims,
            &Journal::new(root.0.clone()),
        )
        .unwrap();
    let mut repository = LocalGuardedCanvasRepository::new(root.0.clone(), Some(&guard), &claims);
    assert!(repository
        .replace_canvas(
            &workspace(),
            old.revision(),
            record(None, 2, CanvasLifecycleState::Archived)
        )
        .is_err());
    assert_eq!(
        repository.admission_failure(),
        Some(Error::Guard(
            WorkspaceAssetMutationGuardError::AssetReserved
        ))
    );
    assert_eq!(
        repository.get_canvas(&workspace(), &canvas()).unwrap(),
        Some(old)
    );
}

#[test]
fn unrelated_reservation_permits_complete_transition_and_missing_old_original_removal() {
    let root = Fixture::new();
    let old = record(Some('a'), 1, CanvasLifecycleState::Updated);
    DurableCanvasRepository::new(root.0.clone())
        .create_canvas(&workspace(), old.clone())
        .unwrap();
    reserve(&root, 'b');
    let claims = LocalWorkspaceMutationClaim::new(root.0.clone());
    let guard = Acquire::new()
        .execute(
            &workspace(),
            Scope::Targets(&[]),
            &claims,
            &Journal::new(root.0.clone()),
        )
        .unwrap();
    let mut repository = LocalGuardedCanvasRepository::new(root.0.clone(), Some(&guard), &claims);
    let new = record(None, 2, CanvasLifecycleState::Updated);
    repository
        .replace_canvas(&workspace(), old.revision(), new.clone())
        .unwrap();
    assert_eq!(
        repository.get_canvas(&workspace(), &canvas()).unwrap(),
        Some(new)
    );
    assert!(
        root.revision(1).is_file(),
        "history must survive transition"
    );
    assert_eq!(
        Journal::new(root.0.clone())
            .list_active(&workspace(), 10)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn missing_required_original_is_no_write_and_same_adapter_retries_after_repair() {
    let root = Fixture::new();
    let claims = LocalWorkspaceMutationClaim::new(root.0.clone());
    let guard = Acquire::new()
        .execute(
            &workspace(),
            Scope::Targets(&[]),
            &claims,
            &Journal::new(root.0.clone()),
        )
        .unwrap();
    let mut repository = LocalGuardedCanvasRepository::new(root.0.clone(), Some(&guard), &claims);
    let new = record(Some('a'), 1, CanvasLifecycleState::Draft);
    assert!(repository.create_canvas(&workspace(), new.clone()).is_err());
    assert_eq!(repository.admission_failure(), Some(Error::MissingOriginal));
    assert!(!root.0.join("canvases").exists());
    root.object('a');
    repository.create_canvas(&workspace(), new.clone()).unwrap();
    assert_eq!(repository.admission_failure(), None);
    assert_eq!(
        repository.get_canvas(&workspace(), &canvas()).unwrap(),
        Some(new)
    );
}

#[test]
fn historical_activation_with_unknown_current_requires_no_pending_reservations() {
    for pending in [false, true] {
        let root = Fixture::new();
        root.object('a');
        let target = record(Some('a'), 1, CanvasLifecycleState::Updated);
        DurableCanvasRepository::new(root.0.clone())
            .create_canvas(&workspace(), target.clone())
            .unwrap();
        let pointer = root
            .revision(1)
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("current.canvas");
        fs::write(&pointer, b"corrupt-current-pointer").unwrap();
        if pending {
            reserve(&root, 'b');
        }
        let claims = LocalWorkspaceMutationClaim::new(root.0.clone());
        let guard = Acquire::new()
            .execute(
                &workspace(),
                Scope::Targets(&[]),
                &claims,
                &Journal::new(root.0.clone()),
            )
            .unwrap();
        let mut repository =
            LocalGuardedCanvasRepository::new(root.0.clone(), Some(&guard), &claims);
        let result = repository.activate_revision(&workspace(), &canvas(), target.revision());
        if pending {
            assert!(result.is_err());
            assert_eq!(
                repository.admission_failure(),
                Some(Error::Guard(
                    WorkspaceAssetMutationGuardError::AssetReserved
                ))
            );
            assert_eq!(fs::read(&pointer).unwrap(), b"corrupt-current-pointer");
        } else {
            result.unwrap();
            assert_eq!(
                repository.get_canvas(&workspace(), &canvas()).unwrap(),
                Some(target)
            );
        }
    }
}

fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").unwrap()
}
fn canvas() -> CanvasId {
    CanvasId::new("canvas-1").unwrap()
}
fn asset(ch: char) -> AssetId {
    AssetId::from_sha256_hex(&ch.to_string().repeat(64)).unwrap()
}
fn record(ch: Option<char>, revision: u64, state: CanvasLifecycleState) -> CanvasRecord {
    let nodes = ch
        .map(|ch| {
            CanvasNode::new(
                CanvasNodeId::new("asset-1").unwrap(),
                CanvasNodeTarget::Attachment(asset(ch)),
                CanvasPosition::new(0, 0),
            )
            .unwrap()
        })
        .into_iter()
        .collect();
    CanvasRecord::with_metadata(
        Canvas::new(canvas(), nodes, vec![], state).unwrap(),
        CanvasTitle::new("Synthetic Canvas").unwrap(),
        CanvasRevision::new(revision).unwrap(),
        CanvasViewport::default(),
    )
}
fn reserve(root: &Fixture, ch: char) {
    Journal::new(root.0.clone())
        .reserve(
            AssetOriginalDeletionOperation::restore(
                AssetOriginalDeletionOperationId::new("synthetic-delete").unwrap(),
                workspace(),
                asset(ch),
                1,
                AssetOriginalDeletionState::Reserving,
                None,
            )
            .unwrap(),
        )
        .unwrap();
}
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-guarded-canvas-{}-{now}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn revision(&self, revision: u64) -> PathBuf {
        self.0
            .join("canvases")
            .join(hex("workspace-1"))
            .join(hex("canvas-1"))
            .join("revisions")
            .join(format!("{revision:020}.canvas"))
    }
    fn object(&self, ch: char) {
        let path = self
            .0
            .join("assets/objects")
            .join(hex("workspace-1"))
            .join(ch.to_string().repeat(2))
            .join(format!("{}.bin", asset(ch).as_str()));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"synthetic").unwrap();
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn hex(value: &str) -> String {
    value.bytes().map(|byte| format!("{byte:02x}")).collect()
}
