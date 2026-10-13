//! Actual synthetic stores exercise scoped authority, canonical publication and complete-source admission.
//! Only isolated synthetic attachment bytes are created; no normal profile, user document or credential is accessed.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository as Journal;
use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock;
use cabinet_adapters::local_document_repository::LocalDocumentRepository;
use cabinet_adapters::local_legacy_document_mutation_authority::{
    CanonicalLegacyRevisionInput, LegacyDocumentMutationAuthorityError as Error,
    LocalLegacyDocumentMutationAuthority,
};
use cabinet_adapters::local_version_store::LocalVersionStore;
use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::asset::{AssetId, AssetReference};
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState,
};
use cabinet_domain::document::{
    DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
};
use cabinet_domain::version::{
    AttachmentSnapshotState, CurrentDocumentSnapshot, DocumentSnapshotRef, VersionAuthor,
    VersionEntry, VersionId, VersionSummary,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::{CurrentDocumentRecord, DocumentRepository};
use cabinet_ports::version_store::{VersionRecord, VersionSnapshot, VersionStore};
use cabinet_ports::workspace_mutation_claim::{
    WorkspaceMutationClaimError, WorkspaceMutationClaimPort,
};
use cabinet_usecases::workspace_asset_mutation_guard::{
    AcquireWorkspaceAssetMutationGuardUsecase as Guard, WorkspaceAssetMutationScope as Scope,
};

#[test]
fn canonical_compatibility_create_update_and_replay_share_current_and_ready_identity() {
    use cabinet_adapters::local_create_document_revision_runtime::{
        LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
    };
    let fixture = Fixture::new("canonical-publication");
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let root_guard = Guard::new()
        .execute(
            &workspace(),
            Scope::Targets(&[]),
            &claims,
            &Journal::new(fixture.root.clone()),
        )
        .unwrap();
    let locks = LocalDocumentMutationLock::new(fixture.root.clone());
    let doc_guard = locks.acquire(&workspace(), &document()).unwrap();
    let authority = LocalLegacyDocumentMutationAuthority::new(fixture.root.clone(), policy());
    let created = VersionId::new("client-v1").unwrap();
    let updated = VersionId::new("client-v2").unwrap();
    let input = |expected, version, body| {
        CanonicalLegacyRevisionInput::new(
            "notes/source.md",
            body,
            expected,
            version,
            "client-snapshot",
            "Local",
            "Save",
        )
    };
    let proof = authority
        .authorize(
            &workspace(),
            &document(),
            None,
            &doc_guard,
            &root_guard,
            &claims,
        )
        .unwrap();
    assert_eq!(
        proof
            .publish_revision(input(None, "client-v1", "# First\nbody"))
            .unwrap(),
        created
    );
    assert_eq!(
        proof
            .publish_revision(input(None, "client-v1", "# First\nbody"))
            .unwrap(),
        created
    );
    assert_eq!(
        proof.publish_revision(input(None, "client-v1", "changed request")),
        Err(Error::Conflict)
    );
    drop(proof);
    let proof = authority
        .authorize(
            &workspace(),
            &document(),
            Some(&created),
            &doc_guard,
            &root_guard,
            &claims,
        )
        .unwrap();
    assert_eq!(
        proof
            .publish_revision(input(Some("client-v1"), "client-v2", "# Second\nbody"))
            .unwrap(),
        updated
    );
    drop(proof);
    let proof = authority
        .authorize_revision(
            &workspace(),
            &document(),
            Some(&created),
            &updated,
            &doc_guard,
            &root_guard,
            &claims,
        )
        .unwrap();
    assert_eq!(
        proof
            .publish_revision(input(Some("client-v1"), "client-v2", "# Second\nbody"))
            .unwrap(),
        updated
    );
    assert_eq!(
        proof
            .publish_revision(input(Some("client-v1"), "client-v2", "# Second\nbody"))
            .unwrap(),
        updated
    );
    let versions = LocalVersionStore::with_body_policy(
        fixture.root.join(LOCAL_DOCUMENT_VERSION_ROOT),
        policy(),
    );
    let history = versions
        .list_history(
            &workspace(),
            &document(),
            cabinet_ports::version_store::HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap();
    assert_eq!(history.entries().len(), 2);
    assert_eq!(
        LocalCurrentDocumentVersionPointer::new(fixture.root.join(LOCAL_DOCUMENT_POINTER_ROOT))
            .load_current_version(&workspace(), &document())
            .unwrap(),
        Some(updated.clone())
    );
    let current = LocalDocumentRepository::new(fixture.root.join("authoring-current"))
        .get_current_by_id(&workspace(), &document())
        .unwrap()
        .unwrap();
    assert_eq!(current.body().as_str(), "# Second\nbody");
    assert_eq!(current.metadata().title().as_str(), "Second");
    let snapshot = versions
        .get_version_snapshot(&workspace(), &document(), &updated)
        .unwrap()
        .unwrap();
    assert_eq!(
        snapshot.attachment_state().references(),
        Some([].as_slice())
    );
    assert!(!fixture.root.join("authoring-versions").exists());
    assert!(!fixture.root.join("authoring-current-version").exists());
}

#[test]
fn canonical_compatibility_retry_after_prepare_failure_does_not_stall_claimed_operation() {
    use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_VERSION_ROOT;
    let fixture = Fixture::new("prepare-failure-retry");
    let blocker = fixture
        .root
        .join(LOCAL_DOCUMENT_VERSION_ROOT)
        .join("w/prepared");
    fs::create_dir_all(blocker.parent().unwrap()).unwrap();
    fs::write(&blocker, "synthetic preparation blocker").unwrap();
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let root_guard = Guard::new()
        .execute(
            &workspace(),
            Scope::Targets(&[]),
            &claims,
            &Journal::new(fixture.root.clone()),
        )
        .unwrap();
    let locks = LocalDocumentMutationLock::new(fixture.root.clone());
    let doc_guard = locks.acquire(&workspace(), &document()).unwrap();
    let authority = LocalLegacyDocumentMutationAuthority::new(fixture.root.clone(), policy());
    let proof = authority
        .authorize(
            &workspace(),
            &document(),
            None,
            &doc_guard,
            &root_guard,
            &claims,
        )
        .unwrap();
    let request = || {
        CanonicalLegacyRevisionInput::new(
            "notes/source.md",
            "# Created\nbody",
            None,
            "client-v1",
            "client-snapshot",
            "Local",
            "Save",
        )
    };
    assert_eq!(
        proof.publish_revision(request()),
        Err(Error::RecoveryRequired)
    );
    assert!(
        LocalDocumentRepository::new(fixture.root.join("authoring-current"))
            .get_current_by_id(&workspace(), &document())
            .unwrap()
            .is_none()
    );
    fs::remove_file(blocker).unwrap();
    assert_eq!(
        proof.publish_revision(request()).unwrap(),
        VersionId::new("client-v1").unwrap()
    );
    assert_eq!(
        proof.publish_revision(request()).unwrap(),
        VersionId::new("client-v1").unwrap()
    );
}

#[test]
fn canonical_compatibility_unknown_promotion_appends_known_without_changing_old_snapshot() {
    use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
    use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_VERSION_ROOT;
    use cabinet_adapters::local_document_store_migration::LocalDocumentStoreMigration;
    use cabinet_domain::asset::AssetAssociation;
    use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
    use sha2::{Digest, Sha256};
    let fixture = Fixture::new("unknown-promotion");
    fixture.seed(AttachmentSnapshotState::legacy_unknown());
    let original = b"synthetic promotion original";
    let asset = AssetId::from_sha256_hex(&format!("{:x}", Sha256::digest(original))).unwrap();
    let object = fixture
        .root
        .join("assets/objects/77")
        .join(&asset.as_str()[..2])
        .join(format!("{}.bin", asset.as_str()));
    fs::create_dir_all(object.parent().unwrap()).unwrap();
    fs::write(object, original).unwrap();
    DurableAssetAssociationCatalog::new(fixture.root.clone())
        .link(
            &workspace(),
            AssetAssociation::new(asset.clone(), document(), "Original").unwrap(),
        )
        .unwrap();
    LocalDocumentStoreMigration::new(fixture.root.clone(), policy())
        .execute()
        .unwrap();
    let old_path = fixture
        .root
        .join(LOCAL_DOCUMENT_VERSION_ROOT)
        .join("w/documents/d/snapshots/v");
    let old_body = fs::read(old_path.join("body.md")).unwrap();
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let root_guard = Guard::new()
        .execute(
            &workspace(),
            Scope::Targets(&[]),
            &claims,
            &Journal::new(fixture.root.clone()),
        )
        .unwrap();
    let locks = LocalDocumentMutationLock::new(fixture.root.clone());
    let doc_guard = locks.acquire(&workspace(), &document()).unwrap();
    let authority = LocalLegacyDocumentMutationAuthority::new(fixture.root.clone(), policy());
    let proof = authority
        .authorize(
            &workspace(),
            &document(),
            Some(&version()),
            &doc_guard,
            &root_guard,
            &claims,
        )
        .unwrap();
    let updated = proof
        .publish_revision(CanonicalLegacyRevisionInput::new(
            "notes/source.md",
            "# Updated\nbody",
            Some("v"),
            "v2",
            "snapshot-v2",
            "Local",
            "Save",
        ))
        .unwrap();
    let versions = LocalVersionStore::with_body_policy(
        fixture.root.join(LOCAL_DOCUMENT_VERSION_ROOT),
        policy(),
    );
    assert!(
        versions
            .get_version_snapshot(&workspace(), &document(), &version())
            .unwrap()
            .unwrap()
            .attachment_state()
            .is_legacy_unknown()
    );
    assert_eq!(fs::read(old_path.join("body.md")).unwrap(), old_body);
    let snapshot = versions
        .get_version_snapshot(&workspace(), &document(), &updated)
        .unwrap()
        .unwrap();
    assert_eq!(
        snapshot.attachment_state().references().unwrap(),
        [AssetReference::new(asset, "Original").unwrap()]
    );
    assert!(
        LocalVersionStore::with_body_policy(fixture.root.join("authoring-versions"), policy())
            .get_version_snapshot(&workspace(), &document(), &VersionId::new("v2").unwrap())
            .unwrap()
            .is_none()
    );
}

#[test]
fn maintenance_admission_retains_validated_journal_without_nested_scope_claim() {
    let fixture = Fixture::new("maintenance-journal");
    fixture.seed(AttachmentSnapshotState::legacy_unknown());
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let store = claims.acquire_store_exclusive().unwrap();
    let journal = Journal::new(fixture.root.clone());
    let snapshot = journal
        .acquire_no_active_store_snapshot(&store, 100)
        .unwrap();
    let borrowed = claims.borrow_store_authority(&store).unwrap();
    let root = Guard::new()
        .execute(&workspace(), Scope::WorkspaceSnapshot, &borrowed, &snapshot)
        .unwrap();
    let locks = LocalDocumentMutationLock::new(fixture.root.clone());
    let doc = locks.acquire(&workspace(), &document()).unwrap();
    let authority = LocalLegacyDocumentMutationAuthority::new(fixture.root.clone(), policy());
    assert!(
        authority
            .authorize_maintenance(
                &workspace(),
                &document(),
                Some(&version()),
                &doc,
                &root,
                &borrowed,
                &snapshot
            )
            .is_ok(),
        "maintenance scope must reuse the validated retained journal proof"
    );
    let foreign = Fixture::new("maintenance-foreign-journal");
    let foreign_claims = LocalWorkspaceMutationClaim::new(foreign.root.clone());
    let foreign_store = foreign_claims.acquire_store_exclusive().unwrap();
    let foreign_snapshot = Journal::new(foreign.root.clone())
        .acquire_no_active_store_snapshot(&foreign_store, 100)
        .unwrap();
    assert!(matches!(
        authority.authorize_maintenance(
            &workspace(),
            &document(),
            Some(&version()),
            &doc,
            &root,
            &borrowed,
            &foreign_snapshot
        ),
        Err(Error::InvalidAuthority)
    ));
}

#[test]
fn borrowed_store_origin_requires_exact_issuer_and_local_document_proof() {
    let fixture = Fixture::new("borrowed-origin");
    fixture.seed(AttachmentSnapshotState::legacy_unknown());
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let store = claims.acquire_store_exclusive().unwrap();
    let borrowed = claims.borrow_store_authority(&store).unwrap();
    let other_origin = claims.borrow_store_authority(&store).unwrap();
    let root_guard = Guard::new()
        .execute(
            &workspace(),
            Scope::Targets(&[]),
            &borrowed,
            &Journal::new(fixture.root.clone()),
        )
        .unwrap();
    assert!(root_guard.was_acquired_from(&borrowed));
    assert!(!root_guard.was_acquired_from(&other_origin));
    assert!(!root_guard.was_acquired_from(&claims));
    let locks = LocalDocumentMutationLock::new(fixture.root.clone());
    let doc_guard = locks.acquire(&workspace(), &document()).unwrap();
    let authority = LocalLegacyDocumentMutationAuthority::new(fixture.root.clone(), policy());
    assert!(
        authority
            .authorize(
                &workspace(),
                &document(),
                Some(&version()),
                &doc_guard,
                &root_guard,
                &borrowed
            )
            .is_ok()
    );
    for issuer in [&other_origin] {
        assert!(matches!(
            authority.authorize(
                &workspace(),
                &document(),
                Some(&version()),
                &doc_guard,
                &root_guard,
                issuer
            ),
            Err(Error::InvalidAuthority)
        ));
    }
    assert!(matches!(
        authority.authorize(
            &workspace(),
            &document(),
            Some(&version()),
            &doc_guard,
            &root_guard,
            &claims
        ),
        Err(Error::InvalidAuthority)
    ));
    let foreign = fixture.root.join("foreign-root");
    let foreign_doc = LocalDocumentMutationLock::new(foreign.clone())
        .acquire(&workspace(), &document())
        .unwrap();
    assert!(matches!(
        authority.authorize(
            &workspace(),
            &document(),
            Some(&version()),
            &foreign_doc,
            &root_guard,
            &borrowed
        ),
        Err(Error::InvalidAuthority)
    ));
    assert!(matches!(
        LocalLegacyDocumentMutationAuthority::new(foreign.clone(), policy()).authorize(
            &workspace(),
            &document(),
            Some(&version()),
            &doc_guard,
            &root_guard,
            &borrowed
        ),
        Err(Error::InvalidAuthority)
    ));
    assert!(!foreign.join("authoring-current").exists());
    assert!(!fixture.root.join("document-versions").exists());
}

#[test]
fn legacy_authority_rejects_foreign_origin_root_and_document_without_storage_effects() {
    let fixture = Fixture::new("foreign");
    fixture.seed(AttachmentSnapshotState::legacy_unknown());
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let cloned = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let root_guard = Guard::new()
        .execute(
            &workspace(),
            Scope::Targets(&[]),
            &claims,
            &Journal::new(fixture.root.clone()),
        )
        .unwrap();
    let locks = LocalDocumentMutationLock::new(fixture.root.clone());
    let doc_guard = locks.acquire(&workspace(), &document()).unwrap();
    let other = locks
        .acquire(&workspace(), &DocumentId::new("other").unwrap())
        .unwrap();
    let authority = LocalLegacyDocumentMutationAuthority::new(fixture.root.clone(), policy());
    assert!(matches!(
        authority.authorize(
            &workspace(),
            &document(),
            Some(&version()),
            &doc_guard,
            &root_guard,
            &cloned
        ),
        Err(Error::InvalidAuthority)
    ));
    assert!(matches!(
        authority.authorize(
            &workspace(),
            &document(),
            Some(&version()),
            &other,
            &root_guard,
            &claims
        ),
        Err(Error::InvalidAuthority)
    ));
    let foreign = fixture.root.join("foreign-root");
    assert!(matches!(
        LocalLegacyDocumentMutationAuthority::new(foreign.clone(), policy()).authorize(
            &workspace(),
            &document(),
            Some(&version()),
            &doc_guard,
            &root_guard,
            &claims
        ),
        Err(Error::InvalidAuthority)
    ));
    assert!(!foreign.exists());
    assert!(matches!(
        authority.authorize(
            &workspace(),
            &document(),
            Some(&VersionId::new("stale").unwrap()),
            &doc_guard,
            &root_guard,
            &claims
        ),
        Err(Error::Conflict)
    ));
}

#[test]
fn legacy_known_snapshot_targets_block_without_any_physical_association() {
    let fixture = Fixture::new("known");
    fixture.seed(
        AttachmentSnapshotState::known(vec![AssetReference::new(asset(), "Old").unwrap()]).unwrap(),
    );
    fixture.reserve();
    fixture.assert_recovery_required();
}

#[test]
fn legacy_authority_includes_canonical_references_without_physical_or_legacy_refs() {
    use cabinet_adapters::local_create_document_revision_runtime::{
        LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
    };
    let fixture = Fixture::new("canonical-scope");
    fixture.seed(AttachmentSnapshotState::legacy_unknown());
    let reference = DocumentSnapshotRef::new("canonical-snapshot").unwrap();
    let entry = VersionEntry::new(
        version(),
        document(),
        reference.clone(),
        VersionAuthor::new("Local").unwrap(),
        VersionSummary::new("Canonical").unwrap(),
    )
    .unwrap();
    LocalVersionStore::with_body_policy(fixture.root.join(LOCAL_DOCUMENT_VERSION_ROOT), policy())
        .append_version(
            &workspace(),
            VersionRecord::new(
                entry,
                VersionSnapshot::with_attachment_state(
                    document(),
                    reference,
                    DocumentBody::new("# Source\nbody", policy()).unwrap(),
                    AttachmentSnapshotState::known(vec![
                        AssetReference::new(asset(), "Canonical").unwrap(),
                    ])
                    .unwrap(),
                ),
            )
            .unwrap(),
        )
        .unwrap();
    LocalCurrentDocumentVersionPointer::new(fixture.root.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .compare_and_set_current_version(&workspace(), &document(), None, version())
        .unwrap();
    fixture.reserve();
    fixture.assert_recovery_required();
}

#[test]
fn legacy_pointer_without_snapshot_is_incomplete_scope_not_empty() {
    let fixture = Fixture::new("missing");
    fixture.seed(AttachmentSnapshotState::legacy_unknown());
    fs::remove_file(fixture.snapshot_dir().join("body.md")).unwrap();
    fixture.assert_recovery_required();
}

#[test]
fn legacy_readback_checks_body_pointer_and_returned_metadata_under_retained_claim() {
    let fixture = Fixture::new("readback");
    fixture.seed(AttachmentSnapshotState::legacy_unknown());
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let root_guard = Guard::new()
        .execute(
            &workspace(),
            Scope::Targets(&[]),
            &claims,
            &Journal::new(fixture.root.clone()),
        )
        .unwrap();
    let locks = LocalDocumentMutationLock::new(fixture.root.clone());
    let doc_guard = locks.acquire(&workspace(), &document()).unwrap();
    let authority = LocalLegacyDocumentMutationAuthority::new(fixture.root.clone(), policy());
    let proof = authority
        .authorize(
            &workspace(),
            &document(),
            Some(&version()),
            &doc_guard,
            &root_guard,
            &claims,
        )
        .unwrap();
    assert_eq!(
        proof.verify_current(&version(), Some("Source"), Some("notes/source.md")),
        Ok(())
    );
    assert_eq!(
        proof.verify_current(&version(), Some("Wrong"), None),
        Err(Error::RecoveryRequired)
    );
    assert_eq!(
        proof.verify_current(&version(), None, Some("wrong.md")),
        Err(Error::RecoveryRequired)
    );
    assert_eq!(
        proof.verify_current(&VersionId::new("wrong").unwrap(), None, None),
        Err(Error::RecoveryRequired)
    );
    let mut documents = LocalDocumentRepository::new(fixture.root.join("authoring-current"));
    let original = documents
        .get_current_by_id(&workspace(), &document())
        .unwrap()
        .unwrap();
    documents
        .put_current(
            &workspace(),
            CurrentDocumentRecord::new(
                original.metadata().clone(),
                CurrentDocumentSnapshot::new(
                    document(),
                    DocumentBody::new("Changed", policy()).unwrap(),
                ),
            )
            .unwrap(),
        )
        .unwrap();
    assert_eq!(
        proof.verify_current(&version(), None, None),
        Err(Error::RecoveryRequired)
    );
    assert!(matches!(
        claims.acquire(&workspace()),
        Err(WorkspaceMutationClaimError::Conflict)
    ));
}

#[cfg(unix)]
#[test]
fn legacy_redirected_sidecar_is_not_trusted_as_zero_reference_scope() {
    let fixture = Fixture::new("redirected");
    fixture.seed(
        AttachmentSnapshotState::known(vec![AssetReference::new(asset(), "Old").unwrap()]).unwrap(),
    );
    let sidecar = fixture.snapshot_dir().join("attachments.json");
    let foreign = fixture.root.join("foreign-sidecar.json");
    fs::write(
        &foreign,
        r#"{"schema_version":1,"state":"known","references":[]}"#,
    )
    .unwrap();
    fs::remove_file(&sidecar).unwrap();
    std::os::unix::fs::symlink(&foreign, &sidecar).unwrap();
    fixture.reserve();
    fixture.assert_recovery_required();
}

#[test]
fn legacy_oversized_sidecar_is_not_an_unbounded_reference_source() {
    let fixture = Fixture::new("oversized");
    fixture.seed(AttachmentSnapshotState::known(vec![]).unwrap());
    let content = format!(
        r#"{{"schema_version":1,"state":"known","references":[]}}{}"#,
        " ".repeat(1_048_577)
    );
    fs::write(fixture.snapshot_dir().join("attachments.json"), content).unwrap();
    fixture.assert_recovery_required();
}

fn workspace() -> WorkspaceId {
    WorkspaceId::new("w").unwrap()
}
fn document() -> DocumentId {
    DocumentId::new("d").unwrap()
}
fn version() -> VersionId {
    VersionId::new("v").unwrap()
}
fn policy() -> DocumentBodyPolicy {
    DocumentBodyPolicy::new(65_536).unwrap()
}
fn asset() -> AssetId {
    AssetId::from_sha256_hex(&"a".repeat(64)).unwrap()
}

struct Fixture {
    root: PathBuf,
}
impl Fixture {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "cabinet-legacy-authority-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }
    fn snapshot_dir(&self) -> PathBuf {
        self.root
            .join("authoring-versions/w/documents/d/snapshots/v")
    }
    fn seed(&self, state: AttachmentSnapshotState) {
        let reference = DocumentSnapshotRef::new("snapshot-v").unwrap();
        let entry = VersionEntry::new(
            version(),
            document(),
            reference.clone(),
            VersionAuthor::new("Local").unwrap(),
            VersionSummary::new("Fixture").unwrap(),
        )
        .unwrap();
        let body = DocumentBody::new("# Source\nbody", policy()).unwrap();
        LocalVersionStore::with_body_policy(self.root.join("authoring-versions"), policy())
            .append_version(
                &workspace(),
                VersionRecord::new(
                    entry,
                    VersionSnapshot::with_attachment_state(
                        document(),
                        reference,
                        body.clone(),
                        state,
                    ),
                )
                .unwrap(),
            )
            .unwrap();
        LocalCurrentDocumentVersionPointer::new(self.root.join("authoring-current-version"))
            .compare_and_set_current_version(&workspace(), &document(), None, version())
            .unwrap();
        LocalDocumentRepository::new(self.root.join("authoring-current"))
            .put_current(
                &workspace(),
                CurrentDocumentRecord::new(
                    DocumentMetadata::new(
                        document(),
                        DocumentTitle::new("Source").unwrap(),
                        DocumentPath::new("notes/source.md").unwrap(),
                    )
                    .unwrap(),
                    CurrentDocumentSnapshot::new(document(), body),
                )
                .unwrap(),
            )
            .unwrap();
    }
    fn reserve(&self) {
        Journal::new(self.root.clone())
            .reserve(
                AssetOriginalDeletionOperation::restore(
                    AssetOriginalDeletionOperationId::new("reserved").unwrap(),
                    workspace(),
                    asset(),
                    1,
                    AssetOriginalDeletionState::Reserving,
                    None,
                )
                .unwrap(),
            )
            .unwrap();
    }
    fn assert_recovery_required(&self) {
        let claims = LocalWorkspaceMutationClaim::new(self.root.clone());
        let root_guard = Guard::new()
            .execute(
                &workspace(),
                Scope::Targets(&[]),
                &claims,
                &Journal::new(self.root.clone()),
            )
            .unwrap();
        let locks = LocalDocumentMutationLock::new(self.root.clone());
        let doc_guard = locks.acquire(&workspace(), &document()).unwrap();
        let authority = LocalLegacyDocumentMutationAuthority::new(self.root.clone(), policy());
        assert!(matches!(
            authority.authorize(
                &workspace(),
                &document(),
                Some(&version()),
                &doc_guard,
                &root_guard,
                &claims
            ),
            Err(Error::RecoveryRequired)
        ));
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
