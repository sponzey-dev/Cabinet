use sha2::Digest;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimPort,
};

#[test]
fn admission_generations_survive_restart_and_include_whole_store_writers() {
    let temp = TempRoot::new();
    let origin = LocalWorkspaceMutationClaim::new(temp.0.clone());
    drop(origin.acquire(&workspace()).unwrap());
    let generation_root = temp.0.join("workspace-mutation-locks");
    let generation_file = generation_root.join(format!(
        "{:x}.generation",
        sha2::Sha256::digest(workspace().as_str().as_bytes())
    ));
    assert_eq!(fs::read_to_string(&generation_file).unwrap(), "1\n");
    let restarted = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let lease = restarted.acquire(&workspace()).unwrap();
    assert_eq!(fs::read_to_string(&generation_file).unwrap(), "2\n");
    assert!(matches!(
        origin.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    assert_eq!(fs::read_to_string(&generation_file).unwrap(), "2\n");
    drop(lease);
    let store = origin.acquire_store_exclusive().unwrap();
    assert_eq!(
        fs::read_to_string(generation_root.join("store.generation")).unwrap(),
        "1\n"
    );
    let borrowed = origin.borrow_store_authority(&store).unwrap();
    drop(borrowed.acquire(&workspace()).unwrap());
    assert_eq!(fs::read_to_string(&generation_file).unwrap(), "3\n");
    drop(borrowed);
    drop(store);
    drop(restarted.acquire_store_exclusive().unwrap());
    assert_eq!(
        fs::read_to_string(generation_root.join("store.generation")).unwrap(),
        "2\n"
    );
}

#[test]
fn generation_reads_require_exact_live_guard_issuer() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_usecases::workspace_asset_mutation_guard::{
        AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationScope,
    };
    let temp = TempRoot::new();
    let origin = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let clone = origin.clone();
    let journal = DurableAssetOriginalDeletionOperationRepository::new(temp.0.clone());
    let guard = AcquireWorkspaceAssetMutationGuardUsecase::new()
        .execute(
            &workspace(),
            WorkspaceAssetMutationScope::WorkspaceSnapshot,
            &origin,
            &journal,
        )
        .unwrap();
    assert!(origin.generation_under(&guard).is_ok());
    assert_eq!(
        clone.generation_under(&guard),
        Err(WorkspaceMutationClaimError::Conflict)
    );
    let foreign = LocalWorkspaceMutationClaim::new(temp.0.join("foreign"));
    assert_eq!(
        foreign.generation_under(&guard),
        Err(WorkspaceMutationClaimError::Conflict)
    );
    assert!(!temp.0.join("foreign").exists());
}

#[cfg(unix)]
#[test]
fn generation_redirect_is_rejected_without_writing_its_destination() {
    let temp = TempRoot::new();
    let origin = LocalWorkspaceMutationClaim::new(temp.0.clone());
    drop(origin.acquire(&workspace()).unwrap());
    let path = temp.0.join("workspace-mutation-locks").join(format!(
        "{:x}.generation",
        sha2::Sha256::digest(workspace().as_str().as_bytes())
    ));
    fs::remove_file(&path).unwrap();
    let target = temp.0.join("outside-generation");
    fs::write(&target, "7\n").unwrap();
    std::os::unix::fs::symlink(&target, &path).unwrap();
    assert!(matches!(
        origin.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::CorruptedLock)
    ));
    assert_eq!(fs::read_to_string(target).unwrap(), "7\n");
}

#[test]
fn a_missing_established_generation_is_not_reset_to_a_fresh_authority() {
    for whole_store in [false, true] {
        let temp = TempRoot::new();
        let origin = LocalWorkspaceMutationClaim::new(temp.0.clone());
        let name = if whole_store {
            drop(origin.acquire_store_exclusive().unwrap());
            "store.generation".to_string()
        } else {
            drop(origin.acquire(&workspace()).unwrap());
            format!(
                "{:x}.generation",
                sha2::Sha256::digest(workspace().as_str().as_bytes())
            )
        };
        let path = temp.0.join("workspace-mutation-locks").join(name);
        fs::remove_file(&path).unwrap();
        let refused = if whole_store {
            matches!(
                origin.acquire_store_exclusive(),
                Err(WorkspaceMutationClaimError::CorruptedLock)
            )
        } else {
            matches!(
                origin.acquire(&workspace()),
                Err(WorkspaceMutationClaimError::CorruptedLock)
            )
        };
        assert!(
            refused,
            "missing durable fencing evidence must not reset its generation"
        );
        assert!(!path.exists());
    }
}

#[test]
fn legacy_empty_lock_files_initialize_evidence_once_without_replacing_locks() {
    let temp = TempRoot::new();
    let root = temp.0.join("workspace-mutation-locks");
    fs::create_dir(&root).unwrap();
    let lock = root.join(format!(
        "{:x}.lock",
        sha2::Sha256::digest(workspace().as_str().as_bytes())
    ));
    fs::write(root.join("store.gate"), b"").unwrap();
    fs::write(&lock, b"").unwrap();
    let origin = LocalWorkspaceMutationClaim::new(temp.0.clone());
    drop(origin.acquire(&workspace()).unwrap());
    assert_eq!(fs::read(&lock).unwrap(), b"");
    let generation = root.join(format!(
        "{:x}.generation",
        sha2::Sha256::digest(workspace().as_str().as_bytes())
    ));
    assert_eq!(fs::read_to_string(&generation).unwrap(), "1\n");
    drop(origin.acquire(&workspace()).unwrap());
    assert_eq!(fs::read_to_string(&generation).unwrap(), "2\n");
}

#[test]
fn corrupted_established_witness_refuses_normal_and_borrowed_admission() {
    let temp = TempRoot::new();
    let origin = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let store = origin.acquire_store_exclusive().unwrap();
    let witness = temp
        .0
        .join("workspace-mutation-locks/store.generation.established");
    fs::write(&witness, "not-empty").unwrap();
    let borrowed = origin.borrow_store_authority(&store).unwrap();
    assert!(matches!(
        borrowed.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::CorruptedLock)
    ));
    drop(borrowed);
    drop(store);
    assert!(matches!(
        origin.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::CorruptedLock)
    ));
    assert_eq!(fs::read_to_string(&witness).unwrap(), "not-empty");
}

#[test]
fn explicit_borrowed_store_claim_does_not_reacquire_shared_store_admission() {
    let temp = TempRoot::new();
    let origin = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let store = origin.acquire_store_exclusive().unwrap();
    let borrowed = origin.borrow_store_authority(&store).unwrap();
    let workspace = workspace();
    let result = borrowed.acquire(&workspace);
    assert!(
        result.is_ok(),
        "explicit store proof must permit workspace-only admission without nested store acquisition"
    );
    assert!(matches!(
        origin.acquire(&workspace),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    drop(result);
    drop(borrowed);
    drop(store);
    assert!(origin.acquire(&workspace).is_ok());
}

#[test]
fn foreign_store_proof_cannot_create_a_borrowed_local_namespace() {
    let temp = TempRoot::new();
    let origin = LocalWorkspaceMutationClaim::new(temp.0.join("own"));
    let foreign = LocalWorkspaceMutationClaim::new(temp.0.join("foreign"));
    let store = foreign.acquire_store_exclusive().unwrap();
    assert!(matches!(
        origin.borrow_store_authority(&store),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    assert!(!temp.0.join("own").exists());
}

#[test]
fn borrowed_ports_still_exclude_same_workspace_and_allow_independent_workspaces() {
    let temp = TempRoot::new();
    let origin = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let store = origin.acquire_store_exclusive().unwrap();
    let first = origin.borrow_store_authority(&store).unwrap();
    let second = origin.borrow_store_authority(&store).unwrap();
    let lease = first.acquire(&workspace()).unwrap();
    assert!(matches!(
        second.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    let other = WorkspaceId::new("other-workspace").unwrap();
    let other_lease = second.acquire(&other).unwrap();
    drop(lease);
    assert!(second.acquire(&workspace()).is_ok());
    drop(other_lease);
    assert!(matches!(
        origin.acquire_store_exclusive(),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
}

#[test]
fn independent_instances_share_one_workspace_lease_and_drop_releases_it() {
    let temp = TempRoot::new();
    let first = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let second = LocalWorkspaceMutationClaim::new(temp.0.clone());
    assert!(first.shares_authority_with(&second));
    assert!(
        !first.shares_authority_with(&LocalWorkspaceMutationClaim::new(temp.0.join("foreign")))
    );
    let workspace = workspace();
    let lease = first.acquire(&workspace).unwrap();
    assert!(matches!(
        second.acquire(&workspace),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    let other = WorkspaceId::new("other-workspace").unwrap();
    let other_lease = second.acquire(&other).unwrap();
    drop(lease);
    assert!(second.acquire(&workspace).is_ok());
    drop(other_lease);
}

#[test]
fn another_process_holds_the_same_lease_and_process_exit_releases_it() {
    let temp = TempRoot::new();
    let mut process = ChildCleanup(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "workspace_claim_child",
                "--nocapture",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let request = serde_json::to_vec(&temp.0).unwrap();
    let mut stdin = process.0.stdin.take().unwrap();
    stdin.write_all(&request).unwrap();
    stdin.write_all(b"\n").unwrap();
    drop(stdin);
    let stdout = process.0.stdout.take().unwrap();
    let (sender, receiver) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let ready = BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
            .any(|line| line == "workspace-claim-held");
        let _ = sender.send(ready);
    });
    assert!(
        receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("bounded child readiness")
    );
    reader.join().unwrap();
    let local = LocalWorkspaceMutationClaim::new(temp.0.clone());
    assert!(matches!(
        local.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    assert!(matches!(
        local.acquire_store_exclusive(),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    process.0.kill().unwrap();
    process.0.wait().unwrap();
    assert!(local.acquire(&workspace()).is_ok());
    assert!(local.acquire_store_exclusive().is_ok());
}

#[test]
fn exclusive_store_gate_blocks_all_workspaces_but_not_other_app_roots() {
    let temp = TempRoot::new();
    let independent = TempRoot::new();
    let origin = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let second = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let other_root = LocalWorkspaceMutationClaim::new(independent.0.clone());
    let gate = origin.acquire_store_exclusive().unwrap();
    assert!(gate.matches(&second));
    assert!(!gate.matches(&other_root));
    for workspace in [
        workspace(),
        WorkspaceId::new("undiscovered-workspace").unwrap(),
    ] {
        assert!(matches!(
            second.acquire(&workspace),
            Err(WorkspaceMutationClaimError::Conflict)
        ));
    }
    assert!(matches!(
        second.acquire_store_exclusive(),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    assert!(other_root.acquire_store_exclusive().is_ok());
    drop(gate);
    assert!(second.acquire(&workspace()).is_ok());
}

#[test]
fn ordinary_independent_workspace_writers_share_gate_and_exclude_store_migration() {
    let temp = TempRoot::new();
    let first = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let second = LocalWorkspaceMutationClaim::new(temp.0.clone());
    let writer = first.acquire(&workspace()).unwrap();
    let other = second.acquire(&WorkspaceId::new("other").unwrap()).unwrap();
    assert!(matches!(
        second.acquire_store_exclusive(),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    drop(writer);
    assert!(matches!(
        first.acquire_store_exclusive(),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    drop(other);
    assert!(first.acquire_store_exclusive().is_ok());
}

#[test]
fn corrupt_store_gate_never_creates_an_alternate_workspace_authority() {
    let temp = TempRoot::new();
    let local = LocalWorkspaceMutationClaim::new(temp.0.clone());
    drop(local.acquire_store_exclusive().unwrap());
    let gate = temp.0.join("workspace-mutation-locks/store.gate");
    fs::write(&gate, "unexpected gate content").unwrap();
    assert!(matches!(
        local.acquire_store_exclusive(),
        Err(WorkspaceMutationClaimError::CorruptedLock)
    ));
    assert!(matches!(
        local.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::CorruptedLock)
    ));
    assert_eq!(fs::read_dir(gate.parent().unwrap()).unwrap().count(), 3);
}

#[test]
fn malformed_or_overflowed_generations_refuse_admission_without_resetting_evidence() {
    for value in [
        "0\n",
        "01\n",
        "18446744073709551615\n",
        "garbage",
        "999999999999999999999999",
    ] {
        let temp = TempRoot::new();
        let origin = LocalWorkspaceMutationClaim::new(temp.0.clone());
        drop(origin.acquire(&workspace()).unwrap());
        let path = temp.0.join("workspace-mutation-locks").join(format!(
            "{:x}.generation",
            sha2::Sha256::digest(workspace().as_str().as_bytes())
        ));
        fs::write(&path, value).unwrap();
        assert!(matches!(
            origin.acquire(&workspace()),
            Err(WorkspaceMutationClaimError::CorruptedLock)
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), value);
    }
}

#[test]
fn empty_app_root_is_rejected_before_any_lock_file_effects() {
    let local = LocalWorkspaceMutationClaim::new(PathBuf::new());
    assert!(matches!(
        local.acquire_store_exclusive(),
        Err(WorkspaceMutationClaimError::StorageUnavailable)
    ));
    assert!(matches!(
        local.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::StorageUnavailable)
    ));
}

#[test]
#[ignore = "helper executed by the parent subprocess test with an isolated root on stdin"]
fn workspace_claim_child() {
    let mut request = String::new();
    std::io::stdin().read_line(&mut request).unwrap();
    let root: PathBuf = serde_json::from_str(&request).unwrap();
    let local = LocalWorkspaceMutationClaim::new(root);
    let _lease = local.acquire(&workspace()).unwrap();
    println!("workspace-claim-held");
    std::io::stdout().flush().unwrap();
    loop {
        std::thread::park();
    }
}

#[test]
fn an_unusable_app_root_is_a_typed_storage_error() {
    let temp = TempRoot::new();
    let root = temp.0.join("file-not-directory");
    fs::write(&root, b"fixture").unwrap();
    let local = LocalWorkspaceMutationClaim::new(root);
    assert!(matches!(
        local.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::StorageUnavailable)
    ));
}

#[test]
fn lock_files_with_unexpected_content_are_not_treated_as_free_leases() {
    let temp = TempRoot::new();
    let local = LocalWorkspaceMutationClaim::new(temp.0.clone());
    drop(local.acquire(&workspace()).unwrap());
    let lock = fs::read_dir(temp.0.join("workspace-mutation-locks"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::write(lock, b"unexpected state").unwrap();
    assert!(matches!(
        local.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::CorruptedLock)
    ));
}

#[cfg(unix)]
#[test]
fn a_redirected_lock_namespace_is_rejected() {
    let temp = TempRoot::new();
    let destination = TempRoot::new();
    std::os::unix::fs::symlink(&destination.0, temp.0.join("workspace-mutation-locks")).unwrap();
    let local = LocalWorkspaceMutationClaim::new(temp.0.clone());
    assert!(matches!(
        local.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::CorruptedLock)
    ));
    assert_eq!(fs::read_dir(&destination.0).unwrap().count(), 0);
}

fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-claim-test").unwrap()
}

struct TempRoot(PathBuf);
impl TempRoot {
    fn new() -> Self {
        let root =
            std::env::temp_dir().join(format!("cabinet-workspace-claim-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
struct ChildCleanup(Child);
impl Drop for ChildCleanup {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
