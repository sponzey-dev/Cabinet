use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository as Journal;
use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionOperation as Operation, AssetOriginalDeletionOperationId,
    AssetOriginalDeletionState as State,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_original_deletion_operation_repository::{
    AssetOriginalDeletionOperationRepository,
    AssetOriginalDeletionOperationRepositoryError as JournalError,
};
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimPort,
};
use cabinet_usecases::workspace_asset_mutation_guard::{
    AcquireWorkspaceAssetMutationGuardUsecase as Guard, WorkspaceAssetMutationGuardError as Error,
    WorkspaceAssetMutationScope as Scope,
};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn target_reservation_blocks_asset_and_workspace_snapshots_but_not_unrelated_assets() {
    let root = TempRoot::new();
    let mut journal = Journal::new(root.0.clone());
    journal.reserve(operation("w", "op", 'a')).unwrap();
    let claim = LocalWorkspaceMutationClaim::new(root.0.clone());
    assert!(matches!(
        Guard::new().execute(
            &workspace("w"),
            Scope::Targets(&[asset('a')]),
            &claim,
            &journal
        ),
        Err(Error::AssetReserved)
    ));
    assert!(matches!(
        Guard::new().execute(&workspace("w"), Scope::WorkspaceSnapshot, &claim, &journal),
        Err(Error::AssetReserved)
    ));
    let lease = Guard::new()
        .execute(
            &workspace("w"),
            Scope::Targets(&[asset('b')]),
            &claim,
            &journal,
        )
        .unwrap();
    assert!(matches!(
        claim.acquire(&workspace("w")),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    drop(lease);
    assert!(
        Guard::new()
            .execute(
                &workspace("other"),
                Scope::WorkspaceSnapshot,
                &claim,
                &journal
            )
            .is_ok()
    );
    assert_eq!(journal.list_active(&workspace("w"), 10).unwrap().len(), 1);
}

#[test]
fn claim_is_held_before_journal_read_and_released_after_scope_or_error() {
    let root = TempRoot::new();
    let journal = Journal::new(root.0.clone());
    let claim = LocalWorkspaceMutationClaim::new(root.0.clone());
    let held = claim.acquire(&workspace("w")).unwrap();
    assert!(matches!(
        Guard::new().execute(&workspace("w"), Scope::WorkspaceSnapshot, &claim, &journal),
        Err(Error::Claim(WorkspaceMutationClaimError::Conflict))
    ));
    assert!(
        !root.0.join("operations").exists(),
        "claim conflict must precede even journal namespace creation"
    );
    drop(held);
    let lease = Guard::new()
        .execute(&workspace("w"), Scope::Targets(&[]), &claim, &journal)
        .unwrap();
    assert!(matches!(
        LocalWorkspaceMutationClaim::new(root.0.clone()).acquire(&workspace("w")),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
    drop(lease);
    assert!(claim.acquire(&workspace("w")).is_ok());
}

#[test]
fn corrupt_durable_reservation_is_an_error_for_even_empty_target_mutations() {
    let root = TempRoot::new();
    let mut journal = Journal::new(root.0.clone());
    journal.reserve(operation("w", "op", 'a')).unwrap();
    let records = root.0.join("operations/asset-original-deletion/records");
    let w = fs::read_dir(records)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let record = fs::read_dir(w).unwrap().next().unwrap().unwrap().path();
    fs::write(record, b"corrupt").unwrap();
    let claim = LocalWorkspaceMutationClaim::new(root.0.clone());
    assert!(matches!(
        Guard::new().execute(&workspace("w"), Scope::Targets(&[]), &claim, &journal),
        Err(Error::ReservationRead(JournalError::CorruptedRecord))
    ));
    assert!(claim.acquire(&workspace("w")).is_ok());
}

#[test]
fn capture_borrowed_authority_rejects_foreign_guards_and_replays_only_exact_body() {
    use cabinet_adapters::local_capture_note_execution_runtime::LocalCaptureNoteExecutionRuntime;
    use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_VERSION_ROOT;
    use cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock;
    use cabinet_adapters::local_version_store::LocalVersionStore;
    use cabinet_domain::capture_note::{CaptureFacts, CaptureOrigin, CaptureTimestamp};
    use cabinet_domain::document::{DocumentBody, DocumentBodyPolicy, DocumentId};
    use cabinet_domain::document_revision::DocumentOperationId;
    use cabinet_ports::capture_note_execution::{
        CaptureNoteDocumentCommitPort, CaptureNoteDocumentCommitRequest,
    };
    use cabinet_ports::version_store::{HistoryPageRequest, VersionStore};
    let root = TempRoot::new();
    let w = workspace("w");
    let policy = DocumentBodyPolicy::new(65_536).unwrap();
    let facts = CaptureFacts::new(
        DocumentOperationId::new("capture-op").unwrap(),
        DocumentId::new("capture-doc").unwrap(),
        CaptureTimestamp::new(42).unwrap(),
        CaptureOrigin::GlobalShortcut,
    );
    let claims = LocalWorkspaceMutationClaim::new(root.0.clone());
    let cloned_origin = LocalWorkspaceMutationClaim::new(root.0.clone());
    let lease = Guard::new()
        .execute(
            &w,
            Scope::Targets(&[]),
            &claims,
            &Journal::new(root.0.clone()),
        )
        .unwrap();
    let doc_lock = LocalDocumentMutationLock::new(root.0.clone());
    let doc_guard = doc_lock.acquire(&w, facts.document_id()).unwrap();
    let wrong_doc = doc_lock
        .acquire(&w, &DocumentId::new("wrong-doc").unwrap())
        .unwrap();
    let mut runtime = LocalCaptureNoteExecutionRuntime::new(root.0.clone(), policy);
    assert!(
        runtime
            .with_guards(&doc_guard, &lease, &cloned_origin, &w, &facts)
            .is_err()
    );
    assert!(
        runtime
            .with_guards(&wrong_doc, &lease, &claims, &w, &facts)
            .is_err()
    );
    let mut foreign = LocalCaptureNoteExecutionRuntime::new(root.0.join("foreign"), policy);
    assert!(
        foreign
            .with_guards(&doc_guard, &lease, &claims, &w, &facts)
            .is_err()
    );
    assert!(!root.0.join("foreign").exists());
    let mut scoped = runtime
        .with_guards(&doc_guard, &lease, &claims, &w, &facts)
        .unwrap();
    let request = CaptureNoteDocumentCommitRequest::new(
        w.clone(),
        facts.clone(),
        DocumentBody::new("# exact capture", policy).unwrap(),
    );
    let first = scoped.commit_canonical_markdown(request.clone()).unwrap();
    assert_eq!(scoped.commit_canonical_markdown(request).unwrap(), first);
    let changed_facts = CaptureFacts::new(
        facts.operation_id().clone(),
        facts.document_id().clone(),
        CaptureTimestamp::new(43).unwrap(),
        CaptureOrigin::GlobalShortcut,
    );
    assert!(
        scoped
            .commit_canonical_markdown(CaptureNoteDocumentCommitRequest::new(
                w.clone(),
                changed_facts,
                DocumentBody::new("# exact capture", policy).unwrap()
            ))
            .is_err(),
        "immutable capture time must not be accepted for an existing operation"
    );
    assert!(
        scoped
            .commit_canonical_markdown(CaptureNoteDocumentCommitRequest::new(
                w.clone(),
                facts.clone(),
                DocumentBody::new("# changed capture", policy).unwrap()
            ))
            .is_err()
    );
    assert_eq!(
        LocalVersionStore::new(root.0.join(LOCAL_DOCUMENT_VERSION_ROOT))
            .list_history(
                &w,
                facts.document_id(),
                HistoryPageRequest::first(10).unwrap()
            )
            .unwrap()
            .entries()
            .len(),
        1
    );
    assert!(matches!(
        claims.acquire(&w),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
}

#[test]
fn current_deletion_borrowed_authority_rejects_foreign_guards_and_requires_durable_absence() {
    use cabinet_adapters::local_create_document_revision_runtime::{
        LOCAL_DOCUMENT_POINTER_ROOT, LocalCreateDocumentRevisionRuntime,
    };
    use cabinet_adapters::local_current_document_deletion_authority::{
        CurrentDocumentDeletionAuthorityError as DeleteError, LocalCurrentDocumentDeletionAuthority,
    };
    use cabinet_adapters::local_current_document_revision_projection::LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT;
    use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
    use cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock;
    use cabinet_adapters::local_document_repository::LocalDocumentRepository;
    use cabinet_domain::document::{DocumentBodyPolicy, DocumentId};
    use cabinet_ports::current_document_version::CurrentDocumentVersionPointerDeletionPort;
    use cabinet_ports::document_repository::DocumentRepository;
    use cabinet_usecases::create_document_revision::CreateDocumentRevisionInput;

    let root = TempRoot::new();
    let workspace = workspace("w");
    let document = DocumentId::new("d").unwrap();
    let expected = LocalCreateDocumentRevisionRuntime::new(
        root.0.clone(),
        DocumentBodyPolicy::new(4096).unwrap(),
    )
    .execute(CreateDocumentRevisionInput::new(
        "delete-authority-create",
        "w",
        "d",
        "# Current",
        "Local",
        "Create",
    ))
    .unwrap()
    .version_id()
    .clone();
    let claims = LocalWorkspaceMutationClaim::new(root.0.clone());
    let wrong_origin = LocalWorkspaceMutationClaim::new(root.0.clone());
    let root_guard = Guard::new()
        .execute(
            &workspace,
            Scope::Targets(&[]),
            &claims,
            &Journal::new(root.0.clone()),
        )
        .unwrap();
    let locks = LocalDocumentMutationLock::new(root.0.clone());
    let doc_guard = locks.acquire(&workspace, &document).unwrap();
    let other_guard = locks
        .acquire(&workspace, &DocumentId::new("other").unwrap())
        .unwrap();
    let authority = LocalCurrentDocumentDeletionAuthority::new(root.0.clone());
    assert!(matches!(
        authority.authorize(
            &workspace,
            &document,
            &expected,
            &doc_guard,
            &root_guard,
            &wrong_origin
        ),
        Err(DeleteError::InvalidAuthority)
    ));
    assert!(matches!(
        authority.authorize(
            &workspace,
            &document,
            &expected,
            &other_guard,
            &root_guard,
            &claims
        ),
        Err(DeleteError::InvalidAuthority)
    ));
    let foreign = root.0.join("foreign");
    assert!(matches!(
        LocalCurrentDocumentDeletionAuthority::new(foreign.clone()).authorize(
            &workspace,
            &document,
            &expected,
            &doc_guard,
            &root_guard,
            &claims
        ),
        Err(DeleteError::InvalidAuthority)
    ));
    assert!(!foreign.exists());
    let authorized = authority
        .authorize(
            &workspace,
            &document,
            &expected,
            &doc_guard,
            &root_guard,
            &claims,
        )
        .unwrap();
    assert_eq!(
        authorized.verify_current_absence(),
        Err(DeleteError::RecoveryRequired)
    );
    LocalDocumentRepository::new(root.0.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT))
        .delete_current(&workspace, &document)
        .unwrap();
    assert_eq!(
        authorized.verify_current_absence(),
        Err(DeleteError::RecoveryRequired)
    );
    LocalCurrentDocumentVersionPointer::new(root.0.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .compare_and_delete_current_version(&workspace, &document, &expected)
        .unwrap();
    assert_eq!(authorized.verify_current_absence(), Ok(()));
    assert!(
        matches!(
            authority.authorize(
                &workspace,
                &document,
                &cabinet_domain::version::VersionId::new("missing-expected").unwrap(),
                &doc_guard,
                &root_guard,
                &claims,
            ),
            Err(DeleteError::RecoveryRequired)
        ),
        "missing expected history is incomplete scope, not empty scope"
    );
    assert!(matches!(
        claims.acquire(&workspace),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
}

fn operation(w: &str, id: &str, a: char) -> Operation {
    Operation::restore(
        AssetOriginalDeletionOperationId::new(id).unwrap(),
        workspace(w),
        asset(a),
        1,
        State::Reserving,
        None,
    )
    .unwrap()
}
fn workspace(w: &str) -> WorkspaceId {
    WorkspaceId::new(w).unwrap()
}
fn asset(a: char) -> AssetId {
    AssetId::from_sha256_hex(&a.to_string().repeat(64)).unwrap()
}
struct TempRoot(PathBuf);
impl TempRoot {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "cabinet-asset-guard-{}-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap_or("test"),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
