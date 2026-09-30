use std::fs;

use cabinet_adapters::local_current_workspace_catalog::LocalCurrentWorkspaceCatalog;
use cabinet_ports::current_workspace_catalog::{
    CurrentWorkspaceCatalog, CurrentWorkspaceCatalogError,
};

#[test]
fn catalog_lists_canonical_current_workspaces_in_stable_order() {
    let root =
        std::env::temp_dir().join(format!("cabinet-workspace-catalog-{}", std::process::id()));
    for workspace in ["workspace-2", "workspace-1"] {
        fs::create_dir_all(root.join("authoring-current").join(workspace)).unwrap();
    }
    let output = LocalCurrentWorkspaceCatalog::new(root.clone())
        .list_current_workspaces(10)
        .expect("list");
    assert_eq!(
        output.iter().map(|item| item.as_str()).collect::<Vec<_>>(),
        ["workspace-1", "workspace-2"]
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn catalog_rejects_zero_or_excess_limit() {
    let root = std::env::temp_dir().join(format!(
        "cabinet-workspace-catalog-limit-{}",
        std::process::id()
    ));
    fs::create_dir_all(root.join("authoring-current/workspace-1")).unwrap();
    fs::create_dir_all(root.join("authoring-current/workspace-2")).unwrap();
    let catalog = LocalCurrentWorkspaceCatalog::new(root.clone());
    assert_eq!(
        catalog.list_current_workspaces(0),
        Err(CurrentWorkspaceCatalogError::InvalidLimit)
    );
    assert_eq!(
        catalog.list_current_workspaces(1),
        Err(CurrentWorkspaceCatalogError::LimitExceeded)
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn catalog_rejects_malformed_workspace_directory() {
    let root = std::env::temp_dir().join(format!(
        "cabinet-workspace-catalog-corrupt-{}",
        std::process::id()
    ));
    fs::create_dir_all(root.join("authoring-current/~")).unwrap();
    let output = LocalCurrentWorkspaceCatalog::new(root.clone()).list_current_workspaces(10);
    assert_eq!(output, Err(CurrentWorkspaceCatalogError::CorruptedRecord));
    let _ = fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn catalog_rejects_symlink_workspace_directory() {
    use std::os::unix::fs::symlink;

    let root = std::env::temp_dir().join(format!(
        "cabinet-workspace-catalog-symlink-{}",
        std::process::id()
    ));
    fs::create_dir_all(root.join("outside")).unwrap();
    fs::create_dir_all(root.join("authoring-current")).unwrap();
    symlink(
        root.join("outside"),
        root.join("authoring-current/workspace-1"),
    )
    .unwrap();
    let output = LocalCurrentWorkspaceCatalog::new(root.clone()).list_current_workspaces(10);
    assert_eq!(output, Err(CurrentWorkspaceCatalogError::CorruptedRecord));
    let _ = fs::remove_dir_all(root);
}
