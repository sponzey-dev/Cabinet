use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::local_document_store_migration::{
    AUTHORITATIVE_DOCUMENT_MIGRATION_MARKER, LEGACY_DOCUMENT_POINTER_ROOT,
    LEGACY_DOCUMENT_VERSION_ROOT, LocalDocumentStoreMigration, LocalDocumentStoreMigrationError,
    LocalDocumentStoreMigrationOutcome,
};
use cabinet_adapters::local_version_store::VERSION_ENTRY_FILE;
use cabinet_desktop_shell::{
    DesktopDocumentMutationRequestDto, DesktopDocumentMutationRuntime,
    DesktopDocumentQueryRequestDto, DesktopDocumentQueryRuntime, DesktopProjectionRuntime,
};
use cabinet_domain::document::DocumentBodyPolicy;

#[test]
fn clean_profile_initializes_authoritative_document_store_targets() {
    let temp = TempRoot::new("clean");
    let migration = migration(&temp);

    let outcome = migration.execute().expect("clean migration result");

    assert_eq!(outcome, LocalDocumentStoreMigrationOutcome::NoLegacyData);
    assert!(temp.path.join("document-versions").is_dir());
    assert!(temp.path.join("document-current-pointers").is_dir());
}

#[test]
fn clean_startup_projection_reads_revisions_created_after_runtime_construction() {
    let temp = TempRoot::new("clean-projection-runtime");
    migration(&temp).execute().expect("clean initialization");
    let projection =
        DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).expect("projection runtime");
    let mutation =
        DesktopDocumentMutationRuntime::new(temp.path.clone(), 4096).expect("mutation runtime");

    let created = mutation.execute(DesktopDocumentMutationRequestDto::Create {
        operation_id: "clean-operation".into(),
        workspace_id: "workspace-1".into(),
        document_id: "clean-doc".into(),
        body: "Clean profile title\nSearchable body".into(),
        author: "local-user".into(),
        summary: "Create".into(),
    });
    let projected = projection.run_once();

    assert!(created.ok);
    assert!(projected.ok);
    assert_eq!(projected.ready_count, 3);
    assert_eq!(projected.failed_count, 0);
    assert_eq!(
        projection
            .get_freshness("workspace-1", "clean-doc")
            .state
            .as_deref(),
        Some("ready")
    );
}

#[test]
fn migrates_legacy_history_and_pointer_for_authoritative_query_without_changing_source() {
    let temp = TempRoot::new("migrate");
    create_legacy_document(&temp);
    let source_before = tree_snapshot(&temp.path.join(LEGACY_DOCUMENT_VERSION_ROOT));
    let pointer_source_before = tree_snapshot(&temp.path.join(LEGACY_DOCUMENT_POINTER_ROOT));
    let migration = migration(&temp);

    let outcome = migration.execute().expect("migration succeeds");

    assert_eq!(outcome, LocalDocumentStoreMigrationOutcome::Migrated);
    assert_eq!(
        tree_snapshot(&temp.path.join(LEGACY_DOCUMENT_VERSION_ROOT)),
        source_before
    );
    assert_eq!(
        tree_snapshot(&temp.path.join(LEGACY_DOCUMENT_POINTER_ROOT)),
        pointer_source_before
    );
    assert!(
        temp.path
            .join(AUTHORITATIVE_DOCUMENT_MIGRATION_MARKER)
            .exists()
    );
    let query = DesktopDocumentQueryRuntime::new(temp.path.clone(), 4096).unwrap();
    let current = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
    });
    assert!(current.ok);
    assert_eq!(
        current.data.unwrap().body.as_deref(),
        Some("기존 제목\n기존 본문")
    );
    let history = query.execute(DesktopDocumentQueryRequestDto::History {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        cursor: None,
        limit: 10,
    });
    assert_eq!(history.data.unwrap().entries.len(), 1);

    let target_before = tree_snapshot(&temp.path.join("document-versions"));
    assert_eq!(
        migration.execute().unwrap(),
        LocalDocumentStoreMigrationOutcome::AlreadyMigrated
    );
    assert_eq!(
        tree_snapshot(&temp.path.join("document-versions")),
        target_before
    );
}

#[test]
fn resumes_pointer_publish_after_version_only_partial_state() {
    let temp = TempRoot::new("partial");
    create_legacy_document(&temp);
    let migration = migration(&temp);
    assert_eq!(
        migration.execute().unwrap(),
        LocalDocumentStoreMigrationOutcome::Migrated
    );
    fs::remove_dir_all(temp.path.join("document-current-pointers")).unwrap();
    fs::remove_file(temp.path.join(AUTHORITATIVE_DOCUMENT_MIGRATION_MARKER)).unwrap();

    let resumed = migration.execute().expect("partial migration resumes");

    assert_eq!(resumed, LocalDocumentStoreMigrationOutcome::Migrated);
    let query = DesktopDocumentQueryRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(
        query
            .execute(DesktopDocumentQueryRequestDto::Current {
                workspace_id: "workspace-1".into(),
                document_id: "doc-1".into(),
            })
            .ok
    );
}

#[test]
fn rejects_conflicting_target_and_corrupt_or_symlinked_legacy_without_overwrite() {
    let conflict_root = TempRoot::new("conflict");
    create_legacy_document(&conflict_root);
    let authoritative =
        DesktopDocumentMutationRuntime::new(conflict_root.path.clone(), 4096).unwrap();
    assert!(
        authoritative
            .execute(DesktopDocumentMutationRequestDto::Create {
                operation_id: "new-operation".into(),
                workspace_id: "workspace-1".into(),
                document_id: "new-doc".into(),
                body: "새 저장소\n본문".into(),
                author: "local-user".into(),
                summary: "Create".into(),
            })
            .ok
    );
    let target_before = tree_snapshot(&conflict_root.path.join("document-versions"));

    let conflict = migration(&conflict_root).execute().unwrap_err();

    assert_eq!(conflict, LocalDocumentStoreMigrationError::Conflict);
    assert_eq!(
        tree_snapshot(&conflict_root.path.join("document-versions")),
        target_before
    );

    let corrupt_root = TempRoot::new("corrupt");
    create_legacy_document(&corrupt_root);
    corrupt_named_files(
        &corrupt_root.path.join(LEGACY_DOCUMENT_VERSION_ROOT),
        VERSION_ENTRY_FILE,
    );
    assert_eq!(
        migration(&corrupt_root).execute().unwrap_err(),
        LocalDocumentStoreMigrationError::CorruptedLegacy
    );
    assert!(!corrupt_root.path.join("document-versions").exists());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let symlink_root = TempRoot::new("symlink");
        create_legacy_document(&symlink_root);
        symlink(
            symlink_root.path.join(LEGACY_DOCUMENT_VERSION_ROOT),
            symlink_root
                .path
                .join(LEGACY_DOCUMENT_VERSION_ROOT)
                .join("unsafe-link"),
        )
        .unwrap();
        assert_eq!(
            migration(&symlink_root).execute().unwrap_err(),
            LocalDocumentStoreMigrationError::CorruptedLegacy
        );
    }
}

#[test]
fn rejects_a_future_document_store_marker_without_mutating_authoritative_roots() {
    let temp = TempRoot::new("future-marker");
    let migration = migration(&temp);
    assert_eq!(
        migration.execute().unwrap(),
        LocalDocumentStoreMigrationOutcome::NoLegacyData
    );
    fs::write(
        temp.path.join(AUTHORITATIVE_DOCUMENT_MIGRATION_MARKER),
        "schema=999\nstate=completed\n",
    )
    .unwrap();
    let before = tree_snapshot(&temp.path);

    let error = migration.execute().unwrap_err();

    assert_eq!(error, LocalDocumentStoreMigrationError::CorruptedLegacy);
    assert_eq!(error.code(), "document_store_migration.corrupted_legacy");
    assert_eq!(tree_snapshot(&temp.path), before);
}

#[test]
fn desktop_startup_runs_document_store_migration_before_authoritative_runtimes() {
    let source = include_str!("../src/main.rs");
    let migration = source.find("LocalDocumentStoreMigration::new").unwrap();
    let mutation = source.find("DesktopDocumentMutationRuntime::new").unwrap();
    let query = source.find("DesktopDocumentQueryRuntime::new").unwrap();
    assert!(migration < mutation);
    assert!(migration < query);
}

#[test]
fn clean_initialization_and_legacy_migration_read_back_across_process_restart() {
    let clean = TempRoot::new("process-clean");
    run_migration_child(&clean.path, "initialize-clean");
    run_migration_child(&clean.path, "verify-clean");

    let legacy = TempRoot::new("process-legacy");
    create_legacy_document(&legacy);
    run_migration_child(&legacy.path, "migrate-legacy");
    run_migration_child(&legacy.path, "verify-legacy");
}

#[test]
fn migration_process_child_entrypoint() {
    const STAGE_FILE: &str = ".migration-process-stage";
    let profile = std::env::current_dir().expect("child profile");
    let stage_path = profile.join(STAGE_FILE);
    let Ok(stage) = fs::read_to_string(&stage_path) else {
        return;
    };
    let migration =
        LocalDocumentStoreMigration::new(profile.clone(), DocumentBodyPolicy::new(4096).unwrap());

    match stage.trim() {
        "initialize-clean" => assert_eq!(
            migration.execute().expect("clean initialization"),
            LocalDocumentStoreMigrationOutcome::NoLegacyData
        ),
        "verify-clean" => {
            assert!(profile.join("document-versions").is_dir());
            assert!(profile.join("document-current-pointers").is_dir());
            let query = DesktopDocumentQueryRuntime::new(profile.clone(), 4096).unwrap();
            assert!(
                !query
                    .execute(DesktopDocumentQueryRequestDto::Current {
                        workspace_id: "workspace-1".into(),
                        document_id: "missing".into(),
                    })
                    .ok
            );
        }
        "migrate-legacy" => assert_eq!(
            migration.execute().expect("legacy migration"),
            LocalDocumentStoreMigrationOutcome::Migrated
        ),
        "verify-legacy" => {
            let query = DesktopDocumentQueryRuntime::new(profile.clone(), 4096).unwrap();
            let current = query.execute(DesktopDocumentQueryRequestDto::Current {
                workspace_id: "workspace-1".into(),
                document_id: "doc-1".into(),
            });
            assert_eq!(
                current.data.unwrap().body.as_deref(),
                Some("기존 제목\n기존 본문")
            );
        }
        other => panic!("unknown migration test stage: {other}"),
    }
    fs::write(profile.join(".migration-process-result"), "passed").unwrap();
}

fn run_migration_child(profile: &Path, stage: &str) {
    fs::write(profile.join(".migration-process-stage"), stage).unwrap();
    let output = Command::new(std::env::current_exe().expect("test executable"))
        .arg("--exact")
        .arg("migration_process_child_entrypoint")
        .arg("--nocapture")
        .current_dir(profile)
        .output()
        .expect("run migration child process");
    assert!(
        output.status.success(),
        "stage {stage} failed: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert_eq!(
        fs::read_to_string(profile.join(".migration-process-result")).unwrap(),
        "passed"
    );
    fs::remove_file(profile.join(".migration-process-stage")).unwrap();
    fs::remove_file(profile.join(".migration-process-result")).unwrap();
}

fn migration(temp: &TempRoot) -> LocalDocumentStoreMigration {
    LocalDocumentStoreMigration::new(temp.path.clone(), DocumentBodyPolicy::new(4096).unwrap())
}

fn create_legacy_document(temp: &TempRoot) {
    use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
    use cabinet_adapters::local_document_repository::LocalDocumentRepository;
    use cabinet_adapters::local_version_store::LocalVersionStore;
    use cabinet_domain::document::{DocumentBody, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle};
    use cabinet_domain::version::{CurrentDocumentSnapshot, DocumentSnapshotRef, VersionAuthor, VersionEntry, VersionId, VersionSummary};
    use cabinet_domain::workspace::WorkspaceId;
    use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
    use cabinet_ports::document_repository::{CurrentDocumentRecord, DocumentRepository};
    use cabinet_ports::version_store::{VersionRecord, VersionSnapshot, VersionStore};
    // A migration fixture must contain the actual old layout, not new canonical API writes.
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let version = VersionId::new("legacy-v1").unwrap();
    let reference = DocumentSnapshotRef::new("snapshot:legacy-v1").unwrap();
    let body = DocumentBody::new("기존 제목\n기존 본문", DocumentBodyPolicy::new(4096).unwrap()).unwrap();
    LocalVersionStore::new(temp.path.join(LEGACY_DOCUMENT_VERSION_ROOT)).append_version(&workspace,
        VersionRecord::new(VersionEntry::new(version.clone(), document.clone(), reference.clone(),
            VersionAuthor::new("local-user").unwrap(), VersionSummary::new("Create").unwrap()).unwrap(),
            VersionSnapshot::new(document.clone(), reference, body.clone())).unwrap()).unwrap();
    LocalCurrentDocumentVersionPointer::new(temp.path.join(LEGACY_DOCUMENT_POINTER_ROOT))
        .compare_and_set_current_version(&workspace, &document, None, version).unwrap();
    LocalDocumentRepository::new(temp.path.join("authoring-current")).put_current(&workspace,
        CurrentDocumentRecord::new(DocumentMetadata::new(document.clone(), DocumentTitle::from_markdown_body(&body),
            DocumentPath::new("notes/legacy.md").unwrap()).unwrap(),
            CurrentDocumentSnapshot::new(document, body)).unwrap()).unwrap();
    assert!(temp.path.join(LEGACY_DOCUMENT_POINTER_ROOT).exists());
}

fn tree_snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut output = Vec::new();
    collect_tree(root, root, &mut output);
    output.sort_by(|left, right| left.0.cmp(&right.0));
    output
}

fn collect_tree(root: &Path, current: &Path, output: &mut Vec<(PathBuf, Vec<u8>)>) {
    for entry in fs::read_dir(current).expect("read tree") {
        let path = entry.expect("tree entry").path();
        if path.is_dir() {
            collect_tree(root, &path, output);
        } else {
            output.push((
                path.strip_prefix(root).unwrap().to_path_buf(),
                fs::read(path).expect("read file"),
            ));
        }
    }
}

fn corrupt_named_files(root: &Path, file_name: &str) {
    for entry in fs::read_dir(root).expect("read legacy") {
        let path = entry.expect("legacy entry").path();
        if path.is_dir() {
            corrupt_named_files(&path, file_name);
        } else if path.file_name().and_then(|value| value.to_str()) == Some(file_name) {
            fs::write(path, "corrupted\n").unwrap();
        }
    }
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-document-migration-{name}-{}-{nanos}",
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
