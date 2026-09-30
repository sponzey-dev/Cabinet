#![cfg(feature = "p1-fts5")]

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_projection_work_repository::DurableProjectionWorkRepository;
use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use cabinet_adapters::local_document_repository::LocalDocumentRepository;
use cabinet_adapters::local_markdown_parser::LocalMarkdownParser;
use cabinet_adapters::local_version_store::LocalVersionStore;
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId};
use cabinet_domain::projection_work::{
    ProjectionChangeKind, ProjectionKind, ProjectionWork, ProjectionWorkIdentity,
};
use cabinet_domain::version::VersionId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_platform::fts5_document_projection_runtime::run_fts5_document_projection_worker;
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::current_document_version::{
    CurrentDocumentVersionPointerDeletionPort, CurrentDocumentVersionPointerPort,
};
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_ports::projection_work::ProjectionWorkRepository;
use cabinet_ports::search_index::{SearchIndex, SearchQuery};
use cabinet_usecases::document::{
    CreateDocumentInput, CreateDocumentProductEvent, CreateDocumentUsecase, DocumentChangeEvent,
    DocumentChangeEventPublisher, DocumentProductLogger, UpdateDocumentInput,
    UpdateDocumentUsecase,
};
use cabinet_usecases::projection_worker::ProjectionWorkerPolicy;

#[test]
fn durable_document_work_updates_and_deletes_the_reopened_fts5_projection() {
    let root = TempRoot::new("document-work");
    let body_policy = DocumentBodyPolicy::new(4096).unwrap();
    let workspace = WorkspaceId::new("workspace").unwrap();
    let document = DocumentId::new("document").unwrap();
    let mut documents =
        LocalDocumentRepository::with_body_policy(root.path.join("documents"), body_policy);
    let mut versions = LocalVersionStore::with_body_policy(root.path.join("versions"), body_policy);
    let mut pointer = LocalCurrentDocumentVersionPointer::new(root.path.join("pointers"));
    let mut work = DurableProjectionWorkRepository::new(root.path.join("work"));
    let parser = LocalMarkdownParser::new();
    let mut events = NoopEvents;
    let mut product_log = NoopProductLog;

    CreateDocumentUsecase::new(body_policy)
        .execute(
            CreateDocumentInput::new(
                "workspace",
                "document",
                "note.md",
                "first needle",
                "v1",
                "snapshot-1",
                "author",
                "create",
            ),
            &mut documents,
            &mut versions,
            &mut events,
            &mut product_log,
        )
        .unwrap();
    pointer
        .compare_and_set_current_version(&workspace, &document, None, VersionId::new("v1").unwrap())
        .unwrap();
    work.enqueue(ProjectionWork::pending(identity(
        "v1",
        ProjectionChangeKind::Updated,
    )))
    .unwrap();

    let index_path = root.path.join("search.sqlite");
    let mut index = Fts5SearchIndex::open(&index_path).unwrap();
    assert_eq!(
        run_fts5_document_projection_worker(
            ProjectionWorkerPolicy::new(10, 2).unwrap(),
            &mut work,
            &pointer,
            &documents,
            &versions,
            &parser,
            &mut index
        )
        .unwrap()
        .ready_count(),
        1
    );

    UpdateDocumentUsecase::new(body_policy)
        .execute(
            UpdateDocumentInput::new(
                "workspace",
                "document",
                "second needle",
                "v2",
                "snapshot-2",
                "author",
                "update",
            ),
            &mut documents,
            &mut versions,
            &mut events,
            &mut product_log,
        )
        .unwrap();
    pointer
        .compare_and_set_current_version(
            &workspace,
            &document,
            Some(&VersionId::new("v1").unwrap()),
            VersionId::new("v2").unwrap(),
        )
        .unwrap();
    work.enqueue(ProjectionWork::pending(identity(
        "v2",
        ProjectionChangeKind::Updated,
    )))
    .unwrap();
    assert_eq!(
        run_fts5_document_projection_worker(
            ProjectionWorkerPolicy::new(10, 2).unwrap(),
            &mut work,
            &pointer,
            &documents,
            &versions,
            &parser,
            &mut index
        )
        .unwrap()
        .ready_count(),
        1
    );
    drop(index);

    let mut index = Fts5SearchIndex::open(&index_path).unwrap();
    assert!(
        index
            .search(&workspace, SearchQuery::new("second", 10).unwrap())
            .unwrap()
            .results()
            .len()
            == 1
    );
    documents.delete_current(&workspace, &document).unwrap();
    pointer
        .compare_and_delete_current_version(&workspace, &document, &VersionId::new("v2").unwrap())
        .unwrap();
    work.enqueue(ProjectionWork::pending(identity(
        "v2",
        ProjectionChangeKind::Deleted,
    )))
    .unwrap();
    assert_eq!(
        run_fts5_document_projection_worker(
            ProjectionWorkerPolicy::new(10, 2).unwrap(),
            &mut work,
            &pointer,
            &documents,
            &versions,
            &parser,
            &mut index
        )
        .unwrap()
        .ready_count(),
        1
    );
    drop(index);

    let index = Fts5SearchIndex::open(&index_path).unwrap();
    assert!(index
        .search(&workspace, SearchQuery::new("second", 10).unwrap())
        .unwrap()
        .results()
        .is_empty());
}

fn identity(version: &str, change: ProjectionChangeKind) -> ProjectionWorkIdentity {
    ProjectionWorkIdentity::for_change(
        WorkspaceId::new("workspace").unwrap(),
        DocumentId::new("document").unwrap(),
        VersionId::new(version).unwrap(),
        ProjectionKind::Search,
        change,
    )
}

struct NoopEvents;
impl DocumentChangeEventPublisher for NoopEvents {
    fn publish(&mut self, _: DocumentChangeEvent) {}
}
struct NoopProductLog;
impl DocumentProductLogger for NoopProductLog {
    fn write_product(&mut self, _: CreateDocumentProductEvent) {}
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
            "cabinet-fts5-{name}-{}-{nanos}",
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
