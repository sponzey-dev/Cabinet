use cabinet_adapters::{
    durable_document_link_catalog::DurableDocumentLinkCatalog,
    local_current_document_version_pointer::LocalCurrentDocumentVersionPointer,
    local_current_title_navigator_projection::LocalCurrentTitleNavigatorProjection,
    local_document_repository::LocalDocumentRepository,
};
use cabinet_domain::{
    document::{
        DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
    },
    version::{CurrentDocumentSnapshot, VersionId},
    workspace::WorkspaceId,
};
use cabinet_ports::{
    current_document_version::CurrentDocumentVersionPointerPort,
    document_link_catalog::{DocumentLinkCatalog, DocumentLinkCatalogRecord},
    document_navigator::{
        DocumentNavigatorProjectionError, DocumentNavigatorProjectionPort,
        DocumentNavigatorProjectionQuery, NavigatorViewKind,
    },
    document_repository::{CurrentDocumentRecord, DocumentRepository},
};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn current_title_pages_preserve_duplicates_skip_deleted_current_and_do_not_read_bodies_or_history()
{
    let temp = Temp::new();
    for id in ["a", "b", "c"] {
        seed(&temp.0, id, "인수 기준선");
    }
    LocalDocumentRepository::new(temp.0.join("authoring-current"))
        .delete_current(&workspace(), &DocumentId::new("a").unwrap())
        .unwrap();
    fs::write(
        temp.0
            .join("authoring-current/workspace-1/documents/by-id/b/body.md"),
        [0xff],
    )
    .unwrap();
    fs::write(
        temp.0.join("document-versions"),
        "history is deliberately unavailable",
    )
    .unwrap();
    let reader = LocalCurrentTitleNavigatorProjection::new(temp.0.clone(), 10).unwrap();
    let before = tree(&temp.0);
    let first = reader
        .load_navigator_page(&workspace(), &query(0, 1))
        .unwrap();
    assert_eq!(first.items()[0].document_id(), "b");
    assert_eq!(first.next_offset(), Some(1));
    let second = reader
        .load_navigator_page(&workspace(), &query(1, 1))
        .unwrap();
    assert_eq!(second.items()[0].document_id(), "c");
    assert_eq!(second.next_offset(), None);
    assert_eq!(first.items()[0].title(), second.items()[0].title());
    assert_eq!(before, tree(&temp.0));
}

#[test]
fn title_index_cannot_override_current_metadata_or_a_missing_pointer() {
    for missing_pointer in [false, true] {
        let temp = Temp::new();
        seed(&temp.0, "a", "인수 기준선");
        if missing_pointer {
            fs::remove_file(
                temp.0
                    .join("document-current-pointers/776f726b73706163652d31/61/current.pointer"),
            )
            .unwrap();
        } else {
            fs::write(
                temp.0
                    .join("authoring-current/workspace-1/documents/by-id/a/metadata.txt"),
                "id=a\ntitle=바뀐 제목\npath=notes/a.md\n",
            )
            .unwrap();
        }
        let before = tree(&temp.0);
        let result = LocalCurrentTitleNavigatorProjection::new(temp.0.clone(), 10)
            .unwrap()
            .load_navigator_page(&workspace(), &query(0, 8));
        assert_eq!(
            result.err(),
            Some(DocumentNavigatorProjectionError::CorruptedProjection)
        );
        assert_eq!(before, tree(&temp.0));
    }
}

#[test]
fn absent_catalog_distinguishes_new_empty_workspace_from_unavailable_current_index() {
    let temp = Temp::new();
    let reader = LocalCurrentTitleNavigatorProjection::new(temp.0.clone(), 10).unwrap();
    assert!(
        reader
            .load_navigator_page(&workspace(), &query(0, 8))
            .unwrap()
            .items()
            .is_empty()
    );
    seed(&temp.0, "a", "인수 기준선");
    fs::remove_file(
        temp.0
            .join("document-link-catalog/776f726b73706163652d31.snapshot"),
    )
    .unwrap();
    assert_eq!(
        reader.load_navigator_page(&workspace(), &query(0, 8)).err(),
        Some(DocumentNavigatorProjectionError::StorageUnavailable)
    );
}

#[test]
fn title_index_capacity_and_byte_budget_fail_closed_without_repairs() {
    let temp = Temp::new();
    seed(&temp.0, "a", "인수 기준선");
    seed(&temp.0, "b", "인수 기준선");
    let reader = LocalCurrentTitleNavigatorProjection::new(temp.0.clone(), 1).unwrap();
    assert_eq!(
        reader.load_navigator_page(&workspace(), &query(0, 8)).err(),
        Some(DocumentNavigatorProjectionError::CorruptedProjection)
    );
    fs::write(
        temp.0
            .join("document-link-catalog/776f726b73706163652d31.snapshot"),
        vec![b'x'; 32 * 1024],
    )
    .unwrap();
    let before = tree(&temp.0);
    assert_eq!(
        reader.load_navigator_page(&workspace(), &query(0, 8)).err(),
        Some(DocumentNavigatorProjectionError::CorruptedProjection)
    );
    assert_eq!(before, tree(&temp.0));
}

#[cfg(unix)]
#[test]
fn redirected_title_catalog_is_not_followed() {
    let temp = Temp::new();
    seed(&temp.0, "a", "인수 기준선");
    let path = temp
        .0
        .join("document-link-catalog/776f726b73706163652d31.snapshot");
    let foreign = temp.0.join("foreign.snapshot");
    fs::rename(&path, &foreign).unwrap();
    let before = fs::read(&foreign).unwrap();
    std::os::unix::fs::symlink(&foreign, &path).unwrap();
    assert_eq!(
        LocalCurrentTitleNavigatorProjection::new(temp.0.clone(), 10)
            .unwrap()
            .load_navigator_page(&workspace(), &query(0, 8))
            .err(),
        Some(DocumentNavigatorProjectionError::CorruptedProjection)
    );
    assert_eq!(before, fs::read(foreign).unwrap());
}

fn query(offset: u32, limit: u16) -> DocumentNavigatorProjectionQuery {
    DocumentNavigatorProjectionQuery::new(
        NavigatorViewKind::Tree,
        None,
        Some("인수"),
        offset,
        limit,
    )
    .unwrap()
}
fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").unwrap()
}
fn seed(root: &Path, id: &str, title: &str) {
    let id = DocumentId::new(id).unwrap();
    let title = DocumentTitle::new(title).unwrap();
    let path = DocumentPath::new(&format!("notes/{}.md", id.as_str())).unwrap();
    let body = DocumentBody::new(
        &format!("{}\nprivate-body", title.as_str()),
        DocumentBodyPolicy::new(4096).unwrap(),
    )
    .unwrap();
    LocalDocumentRepository::new(root.join("authoring-current"))
        .put_current(
            &workspace(),
            CurrentDocumentRecord::new(
                DocumentMetadata::new(id.clone(), title.clone(), path.clone()).unwrap(),
                CurrentDocumentSnapshot::new(id.clone(), body),
            )
            .unwrap(),
        )
        .unwrap();
    LocalCurrentDocumentVersionPointer::new(root.join("document-current-pointers"))
        .compare_and_set_current_version(&workspace(), &id, None, VersionId::new("v1").unwrap())
        .unwrap();
    DurableDocumentLinkCatalog::new(root.to_path_buf())
        .upsert(
            &workspace(),
            DocumentLinkCatalogRecord::new(id, title, path).unwrap(),
        )
        .unwrap();
}
fn tree(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn visit(path: &Path, root: &Path, result: &mut Vec<(PathBuf, Vec<u8>)>) {
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(&path, root, result);
            } else {
                result.push((
                    path.strip_prefix(root).unwrap().into(),
                    fs::read(path).unwrap(),
                ));
            }
        }
    }
    let mut result = Vec::new();
    visit(root, root, &mut result);
    result.sort();
    result
}
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "cabinet-current-title-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
