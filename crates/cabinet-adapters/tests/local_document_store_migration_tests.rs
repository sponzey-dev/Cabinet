use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
use cabinet_adapters::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
};
use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use cabinet_adapters::local_document_store_migration::{
    AUTHORITATIVE_DOCUMENT_MIGRATION_MARKER, LEGACY_DOCUMENT_POINTER_ROOT,
    LEGACY_DOCUMENT_VERSION_ROOT, LocalDocumentStoreMigration, LocalDocumentStoreMigrationError,
    LocalDocumentStoreMigrationOutcome,
};
use cabinet_adapters::local_version_store::LocalVersionStore;
use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::asset::AssetId;
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState,
};
use cabinet_domain::document::{DocumentBody, DocumentBodyPolicy, DocumentId};
use cabinet_domain::version::{
    AttachmentSnapshotState, DocumentRevisionNumber, DocumentSnapshotRef, VersionAuthor,
    VersionEntry, VersionId, VersionSummary,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::version_store::{VersionRecord, VersionSnapshot, VersionStore};
use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;

#[test]
fn migration_authority_root_contention_does_not_publish_or_change_legacy_bytes() {
    let temp = migration_authority_fixture("root-contention");
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let held = claims.acquire(&workspace).unwrap();
    let before = migration_profile_bytes(&temp.path);
    let migration = LocalDocumentStoreMigration::new(temp.path.clone(), policy());

    let result = migration.execute();

    assert!(
        migration_profile_bytes(&temp.path) == before,
        "busy Root must prevent staging, publication, marker and legacy writes"
    );
    assert!(result.is_err(), "busy migration must not report completion");
    drop(held);
    assert_eq!(
        migration.execute().unwrap(),
        LocalDocumentStoreMigrationOutcome::Migrated
    );
}

#[test]
fn migration_authority_pending_deletion_does_not_publish_or_change_legacy_bytes() {
    let temp = migration_authority_fixture("pending-deletion");
    DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone())
        .reserve(
            AssetOriginalDeletionOperation::restore(
                AssetOriginalDeletionOperationId::new("pending-migration").unwrap(),
                WorkspaceId::new("workspace-1").unwrap(),
                AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
                1,
                AssetOriginalDeletionState::Reserving,
                None,
            )
            .unwrap(),
        )
        .unwrap();
    let before = migration_profile_bytes(&temp.path);

    let result = LocalDocumentStoreMigration::new(temp.path.clone(), policy()).execute();

    let after = migration_profile_bytes(&temp.path);
    let changed = after
        .iter()
        .filter(|entry| !before.contains(entry))
        .map(|entry| entry.0.clone())
        .collect::<Vec<_>>();
    assert!(
        after == before,
        "pending deletion must prevent workspace migration writes; changed fixture paths: {changed:?}"
    );
    assert!(
        result.is_err(),
        "reserved migration must not report completion"
    );
}

#[test]
fn migration_authority_writer_in_workspace_absent_from_discovery_prevents_tree_switch() {
    let temp = migration_authority_fixture("undiscovered-writer");
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let undiscovered = WorkspaceId::new("new-workspace-with-no-stored-document").unwrap();
    let held = claims.acquire(&undiscovered).unwrap();
    let before = migration_profile_bytes(&temp.path);
    let migration = LocalDocumentStoreMigration::new(temp.path.clone(), policy());
    let result = migration.execute();
    assert!(
        migration_profile_bytes(&temp.path) == before,
        "tree publication must exclude writers even outside discovered workspaces"
    );
    assert!(result.is_err());
    drop(held);
    assert_eq!(
        migration.execute().unwrap(),
        LocalDocumentStoreMigrationOutcome::Migrated
    );
}

#[test]
fn migration_authority_corrupt_reservation_namespace_does_not_publish() {
    let temp = migration_authority_fixture("corrupt-reservations");
    fs::create_dir_all(temp.path.join("operations")).unwrap();
    fs::write(
        temp.path.join("operations/asset-original-deletion"),
        "invalid namespace",
    )
    .unwrap();
    let before = migration_profile_bytes(&temp.path);

    let result = LocalDocumentStoreMigration::new(temp.path.clone(), policy()).execute();

    assert!(
        migration_profile_bytes(&temp.path) == before,
        "unavailable reservation evidence must prevent migration writes"
    );
    assert!(
        result.is_err(),
        "corrupt reservation evidence is not free scope"
    );
}

#[test]
fn completed_store_migration_remains_read_only_during_busy_or_reserved_startup() {
    for reserved in [false, true] {
        let temp = migration_authority_fixture("completed-startup");
        let migration = LocalDocumentStoreMigration::new(temp.path.clone(), policy());
        assert_eq!(
            migration.execute().unwrap(),
            LocalDocumentStoreMigrationOutcome::Migrated
        );
        let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let held = if reserved {
            DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone())
                .reserve(
                    AssetOriginalDeletionOperation::restore(
                        AssetOriginalDeletionOperationId::new("warm-startup").unwrap(),
                        workspace.clone(),
                        AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
                        1,
                        AssetOriginalDeletionState::Reserving,
                        None,
                    )
                    .unwrap(),
                )
                .unwrap();
            None
        } else {
            Some(claims.acquire(&workspace).unwrap())
        };
        let before = migration_profile_bytes(&temp.path);
        assert_eq!(
            migration.execute().unwrap(),
            LocalDocumentStoreMigrationOutcome::AlreadyMigrated,
            "read-only completed bootstrap must not prevent deletion recovery startup"
        );
        assert!(migration_profile_bytes(&temp.path) == before);
        drop(held);
    }
}

#[test]
fn initialized_clean_store_can_restart_with_pending_deletion_without_initialization_writes() {
    let temp = TempRoot::new("initialized-clean-reserved");
    let migration = LocalDocumentStoreMigration::new(temp.path.clone(), policy());
    assert_eq!(
        migration.execute().unwrap(),
        LocalDocumentStoreMigrationOutcome::NoLegacyData
    );
    DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone())
        .reserve(
            AssetOriginalDeletionOperation::restore(
                AssetOriginalDeletionOperationId::new("clean-restart").unwrap(),
                WorkspaceId::new("workspace-1").unwrap(),
                AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
                1,
                AssetOriginalDeletionState::Reserving,
                None,
            )
            .unwrap(),
        )
        .unwrap();
    let before = migration_profile_bytes(&temp.path);
    assert_eq!(
        migration.execute().unwrap(),
        LocalDocumentStoreMigrationOutcome::NoLegacyData,
        "already initialized bootstrap must remain available for pending deletion repair"
    );
    assert!(migration_profile_bytes(&temp.path) == before);
}

fn migration_authority_fixture(name: &str) -> TempRoot {
    let temp = TempRoot::new(name);
    seed_version_and_pointer(
        &temp.path.join(LEGACY_DOCUMENT_VERSION_ROOT),
        &temp.path.join(LEGACY_DOCUMENT_POINTER_ROOT),
        "version-1",
        1,
        None,
    );
    temp
}

fn migration_profile_bytes(root: &std::path::Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn visit(root: &std::path::Path, path: &std::path::Path, result: &mut Vec<(PathBuf, Vec<u8>)>) {
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            let relative = path.strip_prefix(root).unwrap();
            if relative.starts_with("workspace-mutation-locks") {
                continue;
            }
            if path.is_dir() {
                visit(root, &path, result);
            } else {
                result.push((relative.to_owned(), fs::read(&path).unwrap()));
            }
        }
    }
    let mut result = Vec::new();
    visit(root, root, &mut result);
    result.sort_by(|a, b| a.0.cmp(&b.0));
    result
}

#[test]
fn completed_migration_does_not_compare_advanced_authoritative_store_with_legacy_source() {
    let temp = TempRoot::new("advanced-authoritative");
    seed_version_and_pointer(
        &temp.path.join(LEGACY_DOCUMENT_VERSION_ROOT),
        &temp.path.join(LEGACY_DOCUMENT_POINTER_ROOT),
        "version-1",
        1,
        None,
    );
    let migration = LocalDocumentStoreMigration::new(temp.path.clone(), policy());
    assert_eq!(
        migration.execute().unwrap(),
        LocalDocumentStoreMigrationOutcome::Migrated
    );

    seed_version_and_pointer(
        &temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT),
        &temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT),
        "version-2",
        2,
        Some("version-1"),
    );
    let authoritative_pointer = current_pointer(&temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT));

    assert_eq!(
        migration.execute().unwrap(),
        LocalDocumentStoreMigrationOutcome::AlreadyMigrated
    );
    assert_eq!(
        current_pointer(&temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT)),
        authoritative_pointer
    );
}

#[test]
fn invalid_completed_marker_never_skips_migration_validation() {
    let temp = TempRoot::new("invalid-marker");
    fs::create_dir_all(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT)).unwrap();
    fs::create_dir_all(temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT)).unwrap();
    fs::write(
        temp.path.join(AUTHORITATIVE_DOCUMENT_MIGRATION_MARKER),
        "schema=1\nstate=partial\n",
    )
    .unwrap();

    assert_eq!(
        LocalDocumentStoreMigration::new(temp.path.clone(), policy())
            .execute()
            .unwrap_err(),
        LocalDocumentStoreMigrationError::CorruptedLegacy
    );
}

#[test]
fn completed_marker_requires_both_authoritative_roots() {
    let temp = TempRoot::new("missing-authoritative-root");
    fs::create_dir_all(temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT)).unwrap();
    fs::write(
        temp.path.join(AUTHORITATIVE_DOCUMENT_MIGRATION_MARKER),
        "schema=1\nstate=completed\n",
    )
    .unwrap();

    assert_eq!(
        LocalDocumentStoreMigration::new(temp.path.clone(), policy())
            .execute()
            .unwrap_err(),
        LocalDocumentStoreMigrationError::CorruptedLegacy
    );
}

#[cfg(unix)]
#[test]
fn dangling_legacy_root_symlink_fails_closed_without_initializing_authoritative_roots() {
    use std::os::unix::fs::symlink;

    for legacy_root in [LEGACY_DOCUMENT_VERSION_ROOT, LEGACY_DOCUMENT_POINTER_ROOT] {
        let temp = TempRoot::new("dangling-legacy-root");
        let missing_target = temp.path.join("missing-legacy-target");
        symlink(&missing_target, temp.path.join(legacy_root)).unwrap();

        let result = LocalDocumentStoreMigration::new(temp.path.clone(), policy()).execute();

        assert_eq!(
            result.unwrap_err(),
            LocalDocumentStoreMigrationError::CorruptedLegacy,
            "legacy root {legacy_root} must not be treated as a clean profile"
        );
        assert!(
            fs::symlink_metadata(temp.path.join(legacy_root))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(!missing_target.exists());
        assert!(!temp.path.join(LOCAL_DOCUMENT_VERSION_ROOT).exists());
        assert!(!temp.path.join(LOCAL_DOCUMENT_POINTER_ROOT).exists());
    }
}

fn seed_version_and_pointer(
    version_root: &PathBuf,
    pointer_root: &PathBuf,
    version: &str,
    revision: u64,
    expected: Option<&str>,
) {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let version_id = VersionId::new(version).unwrap();
    let snapshot_ref = DocumentSnapshotRef::new(&format!("snapshot-{revision}")).unwrap();
    let entry = VersionEntry::new(
        version_id.clone(),
        document.clone(),
        snapshot_ref.clone(),
        VersionAuthor::new("local-user").unwrap(),
        VersionSummary::new("Migration fixture").unwrap(),
    )
    .unwrap()
    .with_created_at_epoch_ms(revision)
    .unwrap()
    .with_revision_number(DocumentRevisionNumber::new(revision).unwrap())
    .unwrap();
    let snapshot = VersionSnapshot::with_attachment_state(
        document.clone(),
        snapshot_ref,
        DocumentBody::new("# Migration fixture\n", policy()).unwrap(),
        AttachmentSnapshotState::known(Vec::new()).unwrap(),
    );
    LocalVersionStore::with_body_policy(version_root.clone(), policy())
        .append_version(&workspace, VersionRecord::new(entry, snapshot).unwrap())
        .unwrap();
    let expected = expected.map(|value| VersionId::new(value).unwrap());
    LocalCurrentDocumentVersionPointer::new(pointer_root.clone())
        .compare_and_set_current_version(&workspace, &document, expected.as_ref(), version_id)
        .unwrap();
}

fn current_pointer(root: &PathBuf) -> VersionId {
    LocalCurrentDocumentVersionPointer::new(root.clone())
        .load_current_version(
            &WorkspaceId::new("workspace-1").unwrap(),
            &DocumentId::new("doc-1").unwrap(),
        )
        .unwrap()
        .unwrap()
}

fn policy() -> DocumentBodyPolicy {
    DocumentBodyPolicy::new(1024 * 1024).unwrap()
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(name: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sponzey-cabinet-document-migration-{name}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
