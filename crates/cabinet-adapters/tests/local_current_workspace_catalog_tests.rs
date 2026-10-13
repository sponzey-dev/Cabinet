use std::fs;

use cabinet_adapters::local_current_workspace_catalog::LocalCurrentWorkspaceCatalog;
use cabinet_ports::current_workspace_catalog::{
    CurrentWorkspaceCatalog, CurrentWorkspaceCatalogError,
};

#[cfg(unix)]
#[test]
fn search_recovery_union_quota_counts_unique_workspaces_across_both_sources() {
    use cabinet_adapters::local_current_workspace_catalog::LocalSearchRecoveryWorkspaceCatalog;
    let root = std::env::temp_dir().join(format!(
        "cabinet-recovery-union-quota-{}",
        uuid::Uuid::new_v4()
    ));
    for value in ["one", "three"] {
        fs::create_dir_all(root.join("authoring-current").join(value)).unwrap();
    }
    for value in ["one", "two"] {
        let encoded: String = value.bytes().map(|b| format!("{b:02x}")).collect();
        fs::create_dir_all(root.join("assets/metadata").join(encoded)).unwrap();
    }
    let result = LocalSearchRecoveryWorkspaceCatalog::new(root.clone()).list_current_workspaces(2);
    fs::remove_dir_all(root).unwrap();
    assert_eq!(result, Err(CurrentWorkspaceCatalogError::LimitExceeded));
}

#[cfg(unix)]
#[test]
fn search_recovery_union_includes_metadata_only_and_deduplicates_shared_workspace() {
    use cabinet_adapters::local_current_workspace_catalog::LocalSearchRecoveryWorkspaceCatalog;
    let root =
        std::env::temp_dir().join(format!("cabinet-recovery-union-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(root.join("authoring-current/one")).unwrap();
    for value in ["one", "two"] {
        let encoded: String = value.bytes().map(|b| format!("{b:02x}")).collect();
        fs::create_dir_all(root.join("assets/metadata").join(encoded)).unwrap();
    }
    let catalog = LocalSearchRecoveryWorkspaceCatalog::new(root.clone());
    let result = catalog.list_current_workspaces(2).unwrap();
    fs::remove_dir_all(root).unwrap();
    assert_eq!(
        result.iter().map(|w| w.as_str()).collect::<Vec<_>>(),
        vec!["one", "two"]
    );
}

#[cfg(unix)]
#[test]
fn catalog_rejects_redirected_app_root() {
    assert_redirected_catalog_is_rejected(true);
}

#[cfg(unix)]
#[test]
fn catalog_rejects_redirected_current_namespace() {
    assert_redirected_catalog_is_rejected(false);
}

#[cfg(unix)]
fn assert_redirected_catalog_is_rejected(root_alias: bool) {
    let root =
        std::env::temp_dir().join(format!("cabinet-workspace-parent-{}", uuid::Uuid::new_v4()));
    let real = root.join("real");
    let app = root.join("app");
    fs::create_dir_all(real.join("authoring-current/workspace-1")).unwrap();
    if root_alias {
        std::os::unix::fs::symlink(&real, &app).unwrap();
    } else {
        fs::create_dir(&app).unwrap();
        std::os::unix::fs::symlink(
            real.join("authoring-current"),
            app.join("authoring-current"),
        )
        .unwrap();
    }
    let output = LocalCurrentWorkspaceCatalog::new(app).list_current_workspaces(10);
    // Remove only this unique owned fixture before asserting the expected RED.
    fs::remove_dir_all(root).unwrap();
    assert_eq!(output, Err(CurrentWorkspaceCatalogError::CorruptedRecord));
}

#[test]
fn catalog_rejects_duplicate_decoded_workspace_namespaces() {
    let root =
        std::env::temp_dir().join(format!("cabinet-workspace-alias-{}", uuid::Uuid::new_v4()));
    for name in ["workspace-1", "~77orkspace-1"] {
        fs::create_dir_all(root.join("authoring-current").join(name)).unwrap();
    }
    let output = LocalCurrentWorkspaceCatalog::new(root.clone()).list_current_workspaces(10);
    fs::remove_dir_all(root).unwrap();
    assert_eq!(output, Err(CurrentWorkspaceCatalogError::CorruptedRecord));
}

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
