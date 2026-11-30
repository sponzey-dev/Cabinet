use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_backup_package_store::{
    LocalBackupPackagePolicy, LocalBackupPackageStore,
};
use cabinet_domain::backup::{BackupDataClass, BackupJobId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::backup_catalog::{BackupCatalogError, BackupCatalogPort};
use cabinet_ports::backup_package::{BackupPackageStore, BackupPackageStoreError};

const FIXED_CREATED_AT_EPOCH_MS: u64 = 1_784_064_000_000;

fn fixed_clock() -> u64 {
    FIXED_CREATED_AT_EPOCH_MS
}

fn older_clock() -> u64 {
    FIXED_CREATED_AT_EPOCH_MS - 1_000
}

fn newer_clock() -> u64 {
    FIXED_CREATED_AT_EPOCH_MS + 1_000
}

#[test]
fn snapshot_build_rejects_busy_authority_and_admitted_view_requires_exact_origin() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_usecases::workspace_asset_mutation_guard::{
        AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationScope,
    };
    let fixture = Fixture::new("snapshot-admission");
    fixture.seed_complete_workspace();
    let claims = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    let journal = DurableAssetOriginalDeletionOperationRepository::new(fixture.root.clone());
    let guard = AcquireWorkspaceAssetMutationGuardUsecase::new()
        .execute(
            &workspace(),
            WorkspaceAssetMutationScope::WorkspaceSnapshot,
            &claims,
            &journal,
        )
        .unwrap();
    let mut store = fixture.store();
    assert_eq!(
        store.build_package(&workspace(), &package()),
        Err(BackupPackageStoreError::Conflict)
    );
    assert!(!fixture.root.join("backup-packages").exists());
    let clone = LocalWorkspaceMutationClaim::new(fixture.root.clone());
    assert!(matches!(
        store.with_snapshot_admission(&guard, &clone),
        Err(BackupPackageStoreError::Conflict)
    ));
    let foreign = Fixture::new("snapshot-foreign");
    assert!(matches!(
        foreign.store().with_snapshot_admission(&guard, &claims),
        Err(BackupPackageStoreError::Conflict)
    ));
    let mut admitted = store.with_snapshot_admission(&guard, &claims).unwrap();
    assert_eq!(
        admitted.build_package(&WorkspaceId::new("workspace-other").unwrap(), &package()),
        Err(BackupPackageStoreError::Conflict)
    );
    assert!(!fixture.root.join("backup-packages").exists());
    let manifest = admitted.build_package(&workspace(), &package()).unwrap();
    assert!(admitted
        .validate_package(&workspace(), &package(), &manifest)
        .unwrap()
        .is_valid());
    assert_eq!(
        store.inspect_manifest(&workspace(), &package()).unwrap(),
        manifest
    );
}

#[test]
fn snapshot_build_rejects_related_reservation_or_corrupt_journal_but_allows_unrelated_workspace() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository as Journal;
    use cabinet_domain::{
        asset::AssetId,
        asset_original_deletion_operation::{
            AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId,
            AssetOriginalDeletionState,
        },
    };
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    for mode in 0..3 {
        let fixture = Fixture::new(&format!("snapshot-reservation-{mode}"));
        fixture.seed_complete_workspace();
        let reserved_workspace = if mode == 1 {
            WorkspaceId::new("workspace-other").unwrap()
        } else {
            workspace()
        };
        Journal::new(fixture.root.clone())
            .reserve(
                AssetOriginalDeletionOperation::restore(
                    AssetOriginalDeletionOperationId::new("pending-delete").unwrap(),
                    reserved_workspace,
                    AssetId::from_sha256_hex(&"d".repeat(64)).unwrap(),
                    1,
                    AssetOriginalDeletionState::Reserving,
                    None,
                )
                .unwrap(),
            )
            .unwrap();
        if mode == 2 {
            let root = fixture
                .root
                .join("operations/asset-original-deletion/records");
            let directory = fs::read_dir(root).unwrap().next().unwrap().unwrap().path();
            let record = fs::read_dir(directory)
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            fs::write(record, b"synthetic corrupt journal").unwrap();
        }
        let result = fixture.store().build_package(&workspace(), &package());
        if mode == 1 {
            assert!(result.is_ok(), "unrelated reservation: {result:?}");
        } else {
            assert!(result.is_err(), "related/corrupt admission: {result:?}");
            assert!(!fixture.root.join("backup-packages").exists());
        }
    }
}

#[cfg(unix)]
#[test]
fn snapshot_build_rejects_redirected_source_parent_and_package_parent() {
    use std::os::unix::fs::symlink;
    for destination in [false, true] {
        let fixture = Fixture::new("snapshot-parent-link");
        fixture.seed_complete_workspace();
        let foreign = Fixture::new("snapshot-parent-target");
        if destination {
            symlink(&foreign.root, fixture.root.join("backup-packages")).unwrap();
        } else {
            let source = fixture.root.join("assets");
            let target = foreign.root.join("moved-assets");
            fs::rename(&source, &target).unwrap();
            symlink(&target, &source).unwrap();
        }
        let entries_before = fs::read_dir(&foreign.root).unwrap().count();
        assert_eq!(
            fixture.store().build_package(&workspace(), &package()),
            Err(BackupPackageStoreError::CorruptedPackage)
        );
        assert_eq!(fs::read_dir(&foreign.root).unwrap().count(), entries_before);
        assert!(!fixture.package_root().exists());
    }
}

#[test]
fn catalog_pages_newest_first_and_survives_adapter_restart() {
    let fixture = Fixture::new("catalog-restart");
    fixture.seed_complete_workspace();
    fixture
        .store_with_clock(older_clock)
        .build_package(&workspace(), &BackupJobId::new("backup-old").unwrap())
        .unwrap();
    fixture
        .store_with_clock(newer_clock)
        .build_package(&workspace(), &BackupJobId::new("backup-new").unwrap())
        .unwrap();

    let first = fixture
        .store()
        .list_backup_packages(&workspace(), None, 1)
        .unwrap();
    assert_eq!(first.records()[0].package_id().as_str(), "backup-new");
    assert_eq!(first.next_cursor(), Some("1"));

    let second = fixture
        .store()
        .list_backup_packages(&workspace(), first.next_cursor(), 1)
        .unwrap();
    assert_eq!(second.records()[0].package_id().as_str(), "backup-old");
    assert_eq!(second.next_cursor(), None);

    let restarted = fixture
        .store()
        .list_backup_packages(&workspace(), None, 1)
        .unwrap();
    assert_eq!(restarted, first);
}

#[test]
fn catalog_rejects_noncanonical_cursor_and_corrupt_package_entry() {
    let fixture = Fixture::new("catalog-corrupt");
    fixture.seed_complete_workspace();
    fixture
        .store_with_clock(fixed_clock)
        .build_package(&workspace(), &package())
        .unwrap();

    assert_eq!(
        fixture
            .store()
            .list_backup_packages(&workspace(), Some("01"), 1),
        Err(BackupCatalogError::InvalidCursor),
    );
    fs::write(fixture.package_root().join("manifest.tsv"), b"corrupt").unwrap();
    assert_eq!(
        fixture.store().list_backup_packages(&workspace(), None, 10),
        Err(BackupCatalogError::CorruptedCatalog),
    );
}

#[cfg(unix)]
#[test]
fn catalog_rejects_redirected_workspace_directory() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new("catalog-redirected-workspace");
    let outside = fixture.root.join("outside-catalog");
    fs::create_dir_all(&outside).unwrap();
    let workspace_root = fixture.package_root().parent().unwrap().to_path_buf();
    fs::create_dir_all(workspace_root.parent().unwrap()).unwrap();
    symlink(&outside, &workspace_root).unwrap();

    assert_eq!(
        fixture.store().list_backup_packages(&workspace(), None, 1),
        Err(BackupCatalogError::CorruptedCatalog),
    );
}

#[cfg(unix)]
#[test]
fn catalog_rejects_redirected_manifest() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new("catalog-redirected-manifest");
    fixture.seed_complete_workspace();
    fixture.store().build_package(&workspace(), &package()).unwrap();
    let manifest = fixture.package_root().join("manifest.tsv");
    let outside = fixture.root.join("outside-manifest");
    fs::rename(&manifest, &outside).unwrap();
    symlink(&outside, &manifest).unwrap();

    assert_eq!(
        fixture.store().list_backup_packages(&workspace(), None, 1),
        Err(BackupCatalogError::CorruptedCatalog),
    );
}

#[cfg(unix)]
#[test]
fn catalog_rejects_symlink_package_without_following_it() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new("catalog-symlink");
    let external = fixture.root.join("outside");
    fs::create_dir_all(&external).unwrap();
    fs::write(external.join("manifest.tsv"), b"outside").unwrap();
    let package_root = fixture.package_root();
    fs::create_dir_all(package_root.parent().unwrap()).unwrap();
    symlink(&external, &package_root).unwrap();

    assert_eq!(
        fixture.store().list_backup_packages(&workspace(), None, 10),
        Err(BackupCatalogError::CorruptedCatalog),
    );
    assert_eq!(fs::read(external.join("manifest.tsv")).unwrap(), b"outside");
}

#[test]
fn package_build_covers_authoritative_data_and_validates_after_restart() {
    let fixture = Fixture::new("complete");
    fixture.seed_complete_workspace();
    let source_before = fixture.source_fingerprint();
    let workspace = workspace();
    let package = package();

    let manifest = fixture
        .store()
        .build_package(&workspace, &package)
        .expect("build package");

    for data_class in BackupDataClass::ALL {
        let entry = manifest.entry(data_class).expect("required entry");
        assert_eq!(
            entry.record_count(),
            if data_class == BackupDataClass::CurrentDocuments {
                2
            } else {
                1
            },
            "{data_class:?}"
        );
        assert!(entry.byte_count() > 0);
    }
    assert!(package_root(&fixture)
        .join("data/current_documents/.version-pointers/doc/current.pointer")
        .is_file());
    assert_eq!(fixture.source_fingerprint(), source_before);
    let package_root = fixture.package_root();
    assert!(package_root.join("manifest.tsv").is_file());
    assert!(!package_root.join("data/graph-projections").exists());
    assert!(!package_root.join("data/search-projections").exists());

    let mut restarted = fixture.store();
    let inspected = restarted
        .inspect_manifest(&workspace, &package)
        .expect("inspect after restart");
    assert_eq!(inspected, manifest);
    assert!(restarted
        .validate_package(&workspace, &package, &inspected)
        .expect("validate")
        .is_valid());
}

#[test]
fn backup_after_asset_deletion_omits_bytes_and_preserves_existing_export() {
    let fixture = Fixture::new("deleted-asset-backups");
    fixture.seed_complete_workspace();
    let workspace = workspace();
    let before_delete = BackupJobId::new("backup-before-delete").expect("package id");
    let after_delete = BackupJobId::new("backup-after-delete").expect("package id");
    let mut store = fixture.store_with_clock(fixed_clock);

    store
        .build_package(&workspace, &before_delete)
        .expect("initial backup");
    let prior_export = collect_package_files(&fixture.package_root_for(&before_delete));

    let workspace_hex = hex(workspace.as_str());
    fs::remove_file(
        fixture
            .root
            .join("assets/objects")
            .join(&workspace_hex)
            .join("aa/asset.bin"),
    )
    .expect("remove deleted asset bytes");
    fs::remove_file(
        fixture
            .root
            .join("assets/metadata")
            .join(&workspace_hex)
            .join("asset.asset"),
    )
    .expect("remove deleted asset metadata");
    fs::remove_file(
        fixture
            .root
            .join("assets/associations")
            .join(&workspace_hex)
            .join("by-asset/asset/doc.link"),
    )
    .expect("remove deleted asset association");

    let manifest = store
        .build_package(&workspace, &after_delete)
        .expect("backup after deletion");
    let asset_objects = manifest
        .entry(BackupDataClass::AssetObjects)
        .expect("asset objects entry");
    assert_eq!(asset_objects.record_count(), 0);
    assert_eq!(asset_objects.byte_count(), 0);
    assert!(collect_package_files(
        &fixture
            .package_root_for(&after_delete)
            .join("data/asset_objects")
    )
    .is_empty());
    assert_eq!(
        collect_package_files(&fixture.package_root_for(&before_delete)),
        prior_export,
        "a previously created export is an immutable snapshot"
    );
}

#[test]
fn package_creation_time_is_injected_persisted_and_legacy_compatible() {
    let fixture = Fixture::new("creation-time");
    fixture.seed_complete_workspace();
    let mut store = fixture.store_with_clock(fixed_clock);

    let manifest = store
        .build_package(&workspace(), &package())
        .expect("build timestamped package");
    assert_eq!(
        manifest.created_at_epoch_ms(),
        Some(FIXED_CREATED_AT_EPOCH_MS)
    );
    let manifest_path = fixture.package_root().join("manifest.tsv");
    let persisted = fs::read_to_string(&manifest_path).expect("timestamped manifest");
    assert!(persisted.contains(&format!(
        "created_at_epoch_ms\t{FIXED_CREATED_AT_EPOCH_MS}\n"
    )));
    assert_eq!(
        fixture
            .store()
            .inspect_manifest(&workspace(), &package())
            .expect("inspect after restart")
            .created_at_epoch_ms(),
        Some(FIXED_CREATED_AT_EPOCH_MS)
    );

    let legacy = persisted
        .lines()
        .filter(|line| !line.starts_with("created_at_epoch_ms\t"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    fs::write(&manifest_path, legacy).expect("legacy manifest");
    assert_eq!(
        fixture
            .store()
            .inspect_manifest(&workspace(), &package())
            .expect("inspect legacy manifest")
            .created_at_epoch_ms(),
        None
    );
}

#[test]
fn schema_one_package_without_capture_metadata_remains_valid() {
    let fixture = Fixture::new("legacy-capture-absence");
    fixture.seed_complete_workspace();
    let manifest = fixture
        .store()
        .build_package(&workspace(), &package())
        .expect("package");
    let package_root = fixture.package_root();
    fs::remove_dir_all(package_root.join("data/capture_inbox_metadata")).unwrap();
    let manifest_path = package_root.join("manifest.tsv");
    let manifest_text = fs::read_to_string(&manifest_path).unwrap();
    let legacy = manifest_text
        .replace("schema\t2\n", "schema\t1\n")
        .lines()
        .filter(|line| !line.contains("capture_inbox_metadata"))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(&manifest_path, format!("{legacy}\n")).unwrap();

    let mut restarted = fixture.store();
    let inspected = restarted
        .inspect_manifest(&workspace(), &package())
        .unwrap();
    assert_eq!(inspected.schema_version(), 1);
    assert!(inspected
        .entry(BackupDataClass::CaptureInboxMetadata)
        .is_none());
    assert!(restarted
        .validate_package(&workspace(), &package(), &inspected)
        .unwrap()
        .is_valid());
    assert_eq!(manifest.schema_version(), 2);
}

#[test]
fn unsupported_future_manifest_fails_closed_without_mutating_authoritative_workspace() {
    let fixture = Fixture::new("future-schema");
    fixture.seed_complete_workspace();
    let mut store = fixture.store();
    store
        .build_package(&workspace(), &package())
        .expect("build current schema package");
    let authoritative_before = fixture.source_fingerprint();
    let manifest_path = fixture.package_root().join("manifest.tsv");
    let current_manifest = fs::read_to_string(&manifest_path).expect("current manifest");
    let future_manifest = current_manifest.replacen("schema\t2\n", "schema\t3\n", 1);
    assert_ne!(future_manifest, current_manifest);
    fs::write(&manifest_path, &future_manifest).expect("write unsupported manifest");

    let inspected = fixture.store().inspect_manifest(&workspace(), &package());

    assert_eq!(inspected, Err(BackupPackageStoreError::CorruptedPackage));
    assert_eq!(fixture.source_fingerprint(), authoritative_before);
    assert_eq!(fs::read_to_string(manifest_path).unwrap(), future_manifest);
}

#[test]
fn package_validation_detects_asset_object_tampering() {
    let fixture = Fixture::new("tamper");
    fixture.seed_complete_workspace();
    let workspace = workspace();
    let package = package();
    let mut store = fixture.store();
    let manifest = store
        .build_package(&workspace, &package)
        .expect("build package");
    let object = only_file(&fixture.package_root().join("data/asset_objects"));
    fs::write(object, b"tampered bytes").expect("tamper package object");

    let validation = store
        .validate_package(&workspace, &package, &manifest)
        .expect("validation result");

    assert!(!validation.is_valid());
    assert_eq!(
        validation.error_code(),
        Some("BACKUP_PACKAGE_CHECKSUM_MISMATCH")
    );
}

#[test]
fn package_publish_rejects_existing_identity_without_overwrite() {
    let fixture = Fixture::new("conflict");
    fixture.seed_complete_workspace();
    let mut store = fixture.store();
    store
        .build_package(&workspace(), &package())
        .expect("first package");
    let manifest_before = fs::read(fixture.package_root().join("manifest.tsv")).expect("manifest");

    assert_eq!(
        store.build_package(&workspace(), &package()),
        Err(BackupPackageStoreError::Conflict)
    );
    assert_eq!(
        fs::read(fixture.package_root().join("manifest.tsv")).expect("manifest remains"),
        manifest_before
    );
}

#[test]
fn package_discard_removes_published_package_and_is_idempotent() {
    let fixture = Fixture::new("discard");
    fixture.seed_complete_workspace();
    let mut store = fixture.store();
    store
        .build_package(&workspace(), &package())
        .expect("build package");
    assert!(fixture.package_root().is_dir());

    let mut restarted = fixture.store();
    restarted
        .discard_package(&workspace(), &package())
        .expect("discard package after restart");
    assert!(!fixture.package_root().exists());

    restarted
        .discard_package(&workspace(), &package())
        .expect("repeated discard is idempotent");
}

#[cfg(unix)]
#[test]
fn package_discard_rejects_symlink_package_root_without_following_it() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new("discard-symlink");
    let external = fixture.root.join("outside");
    fs::create_dir_all(&external).expect("external directory");
    fs::write(external.join("keep.txt"), b"keep").expect("external file");
    let package_root = fixture.package_root();
    fs::create_dir_all(package_root.parent().expect("package parent")).expect("package parent");
    symlink(&external, &package_root).expect("package symlink");

    assert_eq!(
        fixture.store().discard_package(&workspace(), &package()),
        Err(BackupPackageStoreError::CorruptedPackage)
    );
    assert_eq!(
        fs::read(external.join("keep.txt")).expect("external remains"),
        b"keep"
    );
}

#[cfg(unix)]
#[test]
fn package_build_rejects_symlink_in_authoritative_source() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new("symlink");
    fixture.seed_complete_workspace();
    let external = fixture.root.join("outside-secret.txt");
    fs::write(&external, b"must not be copied").expect("external file");
    let link = fixture
        .root
        .join("authoring-current")
        .join("workspace-1")
        .join("documents/unsafe-link");
    symlink(&external, &link).expect("source symlink");

    assert_eq!(
        fixture.store().build_package(&workspace(), &package()),
        Err(BackupPackageStoreError::CorruptedPackage)
    );
    assert!(!fixture.package_root().exists());
}

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "cabinet-backup-package-{name}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&root).expect("fixture root");
        Self { root }
    }

    fn store(&self) -> LocalBackupPackageStore {
        LocalBackupPackageStore::new(
            self.root.clone(),
            LocalBackupPackagePolicy::new(100, 1024 * 1024).expect("policy"),
        )
    }

    fn store_with_clock(&self, clock: fn() -> u64) -> LocalBackupPackageStore {
        LocalBackupPackageStore::with_clock(
            self.root.clone(),
            LocalBackupPackagePolicy::new(100, 1024 * 1024).expect("policy"),
            clock,
        )
    }

    fn seed_complete_workspace(&self) {
        let workspace_hex = hex("workspace-1");
        self.write(
            "authoring-current/workspace-1/documents/by-id/doc/body.md",
            b"# current document",
        );
        self.write(
            &format!("document-current-pointers/{workspace_hex}/doc/current.pointer"),
            b"schema=1\nversion=7631\n",
        );
        self.write(
            "document-versions/workspace-1/documents/doc/history.txt",
            b"version-1",
        );
        self.write(
            &format!("canvases/{workspace_hex}/canvas/current.canvas"),
            b"schema\t1\ncanvas",
        );
        self.write(
            &format!("assets/metadata/{workspace_hex}/asset.asset"),
            b"schema\t1\nmetadata",
        );
        self.write(
            &format!("assets/objects/{workspace_hex}/aa/asset.bin"),
            b"asset object bytes",
        );
        self.write(
            &format!("assets/associations/{workspace_hex}/by-asset/asset/doc.link"),
            b"schema\t1\nassociation",
        );
        self.write(
            &format!("capture-note/inbox/{workspace_hex}/capture.json"),
            b"{\"schema_version\":1}",
        );
        self.write(
            &format!("graph-projections/{workspace_hex}/doc.snapshot"),
            b"rebuildable graph projection",
        );
        self.write(
            &format!("search-projections/{workspace_hex}.snapshot"),
            b"rebuildable search projection",
        );
    }

    fn write(&self, relative: &str, bytes: &[u8]) {
        let path = self.root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("source parent");
        fs::write(path, bytes).expect("source file");
    }

    fn package_root(&self) -> PathBuf {
        self.package_root_for(&package())
    }

    fn package_root_for(&self, package: &BackupJobId) -> PathBuf {
        self.root
            .join("backup-packages")
            .join(hex("workspace-1"))
            .join(hex(package.as_str()))
    }

    fn source_fingerprint(&self) -> Vec<(String, Vec<u8>)> {
        let mut values = Vec::new();
        for root in [
            "authoring-current",
            "document-versions",
            "canvases",
            "assets",
        ] {
            collect_files(&self.root.join(root), &self.root, &mut values);
        }
        values.sort_by(|left, right| left.0.cmp(&right.0));
        values
    }
}

fn package_root(fixture: &Fixture) -> PathBuf {
    fixture.package_root()
}

fn collect_package_files(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut values = Vec::new();
    collect_files(root, root, &mut values);
    values.sort_by(|left, right| left.0.cmp(&right.0));
    values
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn collect_files(root: &Path, base: &Path, values: &mut Vec<(String, Vec<u8>)>) {
    if !root.exists() {
        return;
    }
    for entry in fs::read_dir(root).expect("read fixture") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            collect_files(&path, base, values);
        } else {
            values.push((
                path.strip_prefix(base)
                    .expect("relative")
                    .to_string_lossy()
                    .to_string(),
                fs::read(path).expect("read source"),
            ));
        }
    }
}

fn only_file(root: &Path) -> PathBuf {
    let mut files = Vec::new();
    collect_paths(root, &mut files);
    assert_eq!(files.len(), 1);
    files.remove(0)
}

fn collect_paths(root: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(root).expect("read package class") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            collect_paths(&path, files);
        } else {
            files.push(path);
        }
    }
}

fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").expect("workspace")
}

fn package() -> BackupJobId {
    BackupJobId::new("package-1").expect("package")
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
