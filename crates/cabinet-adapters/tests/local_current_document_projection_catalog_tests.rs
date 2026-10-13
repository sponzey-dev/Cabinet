use std::fs;

use cabinet_adapters::local_current_document_projection_catalog::LocalCurrentDocumentProjectionCatalog;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::current_document_projection_catalog::CurrentDocumentProjectionCatalog;
use cabinet_ports::current_document_projection_catalog::CurrentDocumentProjectionCatalogError;

#[cfg(unix)]
#[test]
fn redirected_current_pointer_directory_cannot_supply_catalog_version() {
    assert_pointer_redirect_rejected(true);
}

#[cfg(unix)]
#[test]
fn redirected_current_pointer_file_cannot_supply_catalog_version() {
    assert_pointer_redirect_rejected(false);
}

#[cfg(unix)]
fn assert_pointer_redirect_rejected(directory: bool) {
    use std::os::unix::fs::symlink;
    let root = unique_root("pointer-redirect");
    fs::create_dir_all(root.join("authoring-current/workspace-1/documents/by-id/doc-1")).unwrap();
    let parent = root.join("document-current-pointers").join(hex("workspace-1")).join(hex("doc-1"));
    let foreign = root.join("foreign");
    fs::create_dir_all(&foreign).unwrap();
    let bytes = format!("schema=1\nversion={}\n", hex("v1"));
    if directory {
        fs::write(foreign.join("current.pointer"), &bytes).unwrap();
        fs::create_dir_all(parent.parent().unwrap()).unwrap();
        symlink(&foreign, &parent).unwrap();
    } else {
        fs::create_dir_all(&parent).unwrap();
        fs::write(foreign.join("current.pointer"), &bytes).unwrap();
        symlink(foreign.join("current.pointer"), parent.join("current.pointer")).unwrap();
    }
    assert_eq!(LocalCurrentDocumentProjectionCatalog::new(root.clone())
        .list_current_projection_identities(&WorkspaceId::new("workspace-1").unwrap(), 10),
        Err(CurrentDocumentProjectionCatalogError::CorruptedRecord));
    assert_eq!(fs::read_to_string(foreign.join("current.pointer")).unwrap(), bytes);
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn redirected_catalog_ancestor_cannot_certify_an_empty_workspace() {
    use std::os::unix::fs::symlink;
    let root = unique_root("redirected");
    let foreign = root.join("foreign-empty");
    fs::create_dir_all(&foreign).unwrap();
    symlink(&foreign, root.join("authoring-current")).unwrap();
    let result = LocalCurrentDocumentProjectionCatalog::new(root.clone())
        .list_current_projection_identities(&WorkspaceId::new("workspace-1").unwrap(), 10);
    assert_eq!(result, Err(CurrentDocumentProjectionCatalogError::CorruptedRecord));
    assert_eq!(fs::read_dir(&foreign).unwrap().count(), 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_fresh_catalog_is_empty_but_excess_documents_are_not_partial() {
    let root = unique_root("bounded");
    let catalog = LocalCurrentDocumentProjectionCatalog::new(root.clone());
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    assert_eq!(catalog.list_current_projection_identities(&workspace, 1).unwrap(), Vec::new());
    for document in ["doc-1", "doc-2"] {
        fs::create_dir_all(root.join("authoring-current/workspace-1/documents/by-id").join(document)).unwrap();
    }
    assert_eq!(catalog.list_current_projection_identities(&workspace, 1),
        Err(CurrentDocumentProjectionCatalogError::LimitExceeded));
    fs::remove_dir_all(root).unwrap();
}

fn unique_root(label: &str) -> std::path::PathBuf {
    // Parallel redirect fixtures must not share a path when clock readings coincide.
    let nonce = uuid::Uuid::new_v4();
    std::env::temp_dir().join(format!("cabinet-projection-catalog-{label}-{}-{nonce}", std::process::id()))
}

#[test]
fn catalog_lists_stable_document_and_current_version_identities() {
    let root = unique_root("stable-identities");
    let workspace = hex("workspace-1");
    for (document, version) in [("doc-2", "v2"), ("doc-1", "v1")] {
        fs::create_dir_all(
            root.join("authoring-current")
                .join("workspace-1")
                .join("documents/by-id")
                .join(document),
        )
        .unwrap();
        let pointer = root
            .join("document-current-pointers")
            .join(&workspace)
            .join(hex(document))
            .join("current.pointer");
        fs::create_dir_all(pointer.parent().unwrap()).unwrap();
        fs::write(pointer, format!("schema=1\nversion={}\n", hex(version))).unwrap();
    }
    let output = LocalCurrentDocumentProjectionCatalog::new(root.clone())
        .list_current_projection_identities(&WorkspaceId::new("workspace-1").unwrap(), 10)
        .expect("list");
    assert_eq!(
        output
            .iter()
            .map(|item| (item.document_id().as_str(), item.version_id().as_str()))
            .collect::<Vec<_>>(),
        [("doc-1", "v1"), ("doc-2", "v2")]
    );
    let _ = fs::remove_dir_all(root);
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
