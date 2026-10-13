use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use cabinet_domain::asset::{AssetAssociation, AssetId};
use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_association_catalog::{
    AssetAssociationCatalog, AssetAssociationCatalogError, AssetAssociationLinkOutcome, AssetAssociationUnlinkOutcome,
};

#[test]
fn oversized_existing_association_is_not_returned_or_replayed_and_preserves_bytes() {
    let root = temp_root();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let expected = association(&asset, "doc-1");
    let mut catalog = DurableAssetAssociationCatalog::new(root.clone());
    catalog.link(&workspace, expected.clone()).unwrap();
    let asset_root = root.join("assets/associations").join(hex("workspace-1")).join("by-asset").join(asset.as_str());
    let path = asset_root.join(format!("{}.link", hex("doc-1")));
    let original = fs::read_to_string(&path).unwrap();
    let oversized = original.replacen("checksum\t", &("checksum\t".to_owned() + &"0".repeat(16_385 - original.len())), 1);
    assert_eq!(oversized.len(), 16_385);
    fs::write(&path, &oversized).unwrap();
    let mut reopened = DurableAssetAssociationCatalog::new(root.clone());
    let documents = reopened.list_documents(&workspace, &asset, 10);
    let assets = reopened.list_assets(&workspace, &document, 10);
    let count = reopened.reference_count(&workspace, &asset);
    let replay = reopened.link(&workspace, expected);
    let after = fs::read(&path).unwrap();
    fs::remove_dir_all(root).unwrap();
    assert_eq!(documents.err(), Some(AssetAssociationCatalogError::CorruptedRecord));
    assert_eq!(assets.err(), Some(AssetAssociationCatalogError::CorruptedRecord));
    assert_eq!(count.err(), Some(AssetAssociationCatalogError::CorruptedRecord));
    assert_eq!(replay.err(), Some(AssetAssociationCatalogError::CorruptedRecord));
    assert_eq!(after, oversized.as_bytes());
}

fn hex(value: &str) -> String {
    value.as_bytes().iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn genuine_missing_associations_and_invalid_limits_keep_existing_semantics() {
    let root = temp_root();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let mut catalog = DurableAssetAssociationCatalog::new(root.clone());
    assert!(catalog.list_assets(&workspace, &document, 10).unwrap().is_empty());
    assert!(catalog.list_documents(&workspace, &asset, 10).unwrap().is_empty());
    assert_eq!(catalog.reference_count(&workspace, &asset).unwrap(), 0);
    assert_eq!(catalog.unlink(&workspace, &asset, &document).unwrap(), AssetAssociationUnlinkOutcome::NotLinked);
    for limit in [0, 501] {
        assert_eq!(catalog.list_assets(&workspace, &document, limit).err(), Some(AssetAssociationCatalogError::InvalidLimit));
        assert_eq!(catalog.list_documents(&workspace, &asset, limit).err(), Some(AssetAssociationCatalogError::InvalidLimit));
    }
    assert!(!root.join("assets").exists());
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn every_association_namespace_level_rejects_redirects_before_any_effect() {
    for level in ["root", "assets", "associations", "workspace", "by-asset", "asset"] {
        let outer = temp_root();
        let root = outer.join("owned-app");
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
        let document = DocumentId::new("doc-1").unwrap();
        let mut catalog = DurableAssetAssociationCatalog::new(root.clone());
        catalog.link(&workspace, association(&asset, "doc-1")).unwrap();
        let workspace_path = root.join("assets/associations").join(hex("workspace-1"));
        let asset_path = workspace_path.join("by-asset").join(asset.as_str());
        let namespace = match level {
            "root" => root.clone(),
            "assets" => root.join("assets"),
            "associations" => root.join("assets/associations"),
            "workspace" => workspace_path,
            "by-asset" => asset_path.parent().unwrap().to_path_buf(),
            "asset" => asset_path.clone(),
            _ => unreachable!(),
        };
        let target = outer.join("owned-target");
        let old_path = asset_path.join(format!("{}.link", hex("doc-1")));
        let new_path = asset_path.join(format!("{}.link", hex("doc-2")));
        let target_old = target.join(old_path.strip_prefix(&namespace).unwrap());
        let target_new = target.join(new_path.strip_prefix(&namespace).unwrap());
        fs::rename(&namespace, &target).unwrap();
        std::os::unix::fs::symlink(&target, &namespace).unwrap();
        let before = fs::read(&target_old).unwrap();
        for limit in [0, 501] {
            assert_eq!(catalog.list_assets(&workspace, &document, limit).err(), Some(AssetAssociationCatalogError::InvalidLimit));
            assert_eq!(catalog.list_documents(&workspace, &asset, limit).err(), Some(AssetAssociationCatalogError::InvalidLimit));
        }
        let corrupt = Some(AssetAssociationCatalogError::CorruptedRecord);
        assert_eq!(catalog.list_assets(&workspace, &document, 10).err(), corrupt, "level={level}");
        assert_eq!(catalog.list_documents(&workspace, &asset, 10).err(), corrupt, "level={level}");
        assert_eq!(catalog.reference_count(&workspace, &asset).err(), corrupt, "level={level}");
        assert_eq!(catalog.link(&workspace, association(&asset, "doc-2")).err(), corrupt, "level={level}");
        assert_eq!(catalog.unlink(&workspace, &asset, &document).err(), corrupt, "level={level}");
        assert_eq!(fs::read(&target_old).unwrap(), before);
        assert!(!target_new.exists());
        fs::remove_dir_all(outer).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn dangling_association_is_not_empty_or_replaced_or_unlinked() {
    let root = temp_root();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let expected = association(&asset, "doc-1");
    let mut catalog = DurableAssetAssociationCatalog::new(root.clone());
    catalog.link(&workspace, expected.clone()).unwrap();
    let path = root.join("assets/associations").join(hex("workspace-1")).join("by-asset").join(asset.as_str()).join(format!("{}.link", hex("doc-1")));
    fs::remove_file(&path).unwrap();
    let target = root.join("owned-missing-target");
    std::os::unix::fs::symlink(&target, &path).unwrap();
    let assets = catalog.list_assets(&workspace, &document, 10);
    let linked = catalog.link(&workspace, expected);
    let unlinked = catalog.unlink(&workspace, &asset, &document);
    let preserved = fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink());
    assert!(!target.exists());
    fs::remove_dir_all(root).unwrap();
    let corrupt = Some(AssetAssociationCatalogError::CorruptedRecord);
    assert_eq!((assets.err(), linked.err(), unlinked.err(), preserved), (corrupt, corrupt, corrupt, true));
}

#[cfg(unix)]
#[test]
fn redirected_association_namespace_does_not_read_link_or_unlink_target() {
    let root = temp_root();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let mut catalog = DurableAssetAssociationCatalog::new(root.clone());
    catalog.link(&workspace, association(&asset, "doc-1")).unwrap();
    let namespace = root.join("assets/associations").join(hex("workspace-1"));
    let target = root.join("owned-redirect-target");
    fs::rename(&namespace, &target).unwrap();
    std::os::unix::fs::symlink(&target, &namespace).unwrap();
    let target_path = target.join("by-asset").join(asset.as_str()).join(format!("{}.link", hex("doc-1")));
    let before = fs::read(&target_path).unwrap();
    let documents = catalog.list_documents(&workspace, &asset, 10);
    let linked = catalog.link(&workspace, association(&asset, "doc-2"));
    let unlinked = catalog.unlink(&workspace, &asset, &document);
    let after = fs::read(&target_path).ok();
    let new_target = target.join("by-asset").join(asset.as_str()).join(format!("{}.link", hex("doc-2"))).exists();
    fs::remove_dir_all(root).unwrap();
    let corrupt = Some(AssetAssociationCatalogError::CorruptedRecord);
    assert_eq!((documents.err(), linked.err(), unlinked.err(), after.is_some(), new_target), (corrupt, corrupt, corrupt, true, false));
    assert_eq!(after, Some(before));
    assert!(!new_target);
}

#[test]
fn mismatched_association_path_is_not_returned_replayed_or_unlinked() {
    let root = temp_root();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let mut catalog = DurableAssetAssociationCatalog::new(root.clone());
    catalog.link(&workspace, association(&asset, "doc-1")).unwrap();
    catalog.link(&workspace, association(&asset, "doc-2")).unwrap();
    let asset_root = root.join("assets/associations").join(hex("workspace-1")).join("by-asset").join(asset.as_str());
    let path = asset_root.join(format!("{}.link", hex("doc-1")));
    let before = fs::read(asset_root.join(format!("{}.link", hex("doc-2")))).unwrap();
    fs::write(&path, &before).unwrap();
    let documents = catalog.list_documents(&workspace, &asset, 10);
    let assets = catalog.list_assets(&workspace, &document, 10);
    let linked = catalog.link(&workspace, association(&asset, "doc-1"));
    let unlinked = catalog.unlink(&workspace, &asset, &document);
    let after = fs::read(&path).ok();
    fs::remove_dir_all(root).unwrap();
    let corrupt = Some(AssetAssociationCatalogError::CorruptedRecord);
    assert_eq!((documents.err(), assets.err(), linked.err(), unlinked.err(), after.is_some()), (corrupt, corrupt, corrupt, corrupt, true));
    assert_eq!(after, Some(before));
}

#[test]
fn association_read_budget_accepts_exact_and_near_boundary_with_unicode() {
    for size in [16_383, 16_384] {
        let root = temp_root();
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
        let document = DocumentId::new("doc-1").unwrap();
        let expected = AssetAssociation::new(asset.clone(), document.clone(), "첨부 📎").unwrap();
        let mut catalog = DurableAssetAssociationCatalog::new(root.clone());
        catalog.link(&workspace, expected.clone()).unwrap();
        let path = root.join("assets/associations").join(hex("workspace-1")).join("by-asset").join(asset.as_str()).join(format!("{}.link", hex("doc-1")));
        let original = fs::read_to_string(&path).unwrap();
        let padded = original.replacen("checksum\t", &("checksum\t".to_owned() + &"0".repeat(size - original.len())), 1);
        fs::write(&path, &padded).unwrap();
        let mut reopened = DurableAssetAssociationCatalog::new(root.clone());
        assert_eq!(reopened.list_documents(&workspace, &asset, 10).unwrap(), vec![expected.clone()]);
        assert_eq!(reopened.list_assets(&workspace, &document, 10).unwrap(), vec![expected.clone()]);
        assert_eq!(reopened.reference_count(&workspace, &asset).unwrap(), 1);
        assert_eq!(reopened.link(&workspace, expected.clone()).unwrap(), AssetAssociationLinkOutcome::AlreadyLinked);
        assert_eq!(reopened.list_workspace_associations_complete(&workspace, 10).unwrap(), vec![expected]);
        assert_eq!(fs::read(&path).unwrap(), padded.as_bytes());
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn redirected_association_leaf_is_not_read_or_replayed() {
    let root = temp_root();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let document = DocumentId::new("doc-1").unwrap();
    let expected = association(&asset, "doc-1");
    let mut catalog = DurableAssetAssociationCatalog::new(root.clone());
    catalog.link(&workspace, expected.clone()).unwrap();
    let path = root.join("assets/associations").join(hex("workspace-1")).join("by-asset").join(asset.as_str()).join(format!("{}.link", hex("doc-1")));
    let target = root.join("owned-target");
    fs::rename(&path, &target).unwrap();
    let before = fs::read(&target).unwrap();
    std::os::unix::fs::symlink(&target, &path).unwrap();
    assert_eq!(catalog.list_documents(&workspace, &asset, 10).err(), Some(AssetAssociationCatalogError::CorruptedRecord));
    assert_eq!(catalog.list_assets(&workspace, &document, 10).err(), Some(AssetAssociationCatalogError::CorruptedRecord));
    assert_eq!(catalog.reference_count(&workspace, &asset).err(), Some(AssetAssociationCatalogError::CorruptedRecord));
    assert_eq!(catalog.link(&workspace, expected).err(), Some(AssetAssociationCatalogError::CorruptedRecord));
    assert_eq!(fs::read(&target).unwrap(), before);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn occupied_association_directory_preserves_storage_unavailable_semantics() {
    let root = temp_root();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let expected = association(&asset, "doc-1");
    let mut catalog = DurableAssetAssociationCatalog::new(root.clone());
    catalog.link(&workspace, expected.clone()).unwrap();
    let path = root.join("assets/associations").join(hex("workspace-1")).join("by-asset").join(asset.as_str()).join(format!("{}.link", hex("doc-1")));
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    let documents = catalog.list_documents(&workspace, &asset, 10);
    let replay = catalog.link(&workspace, expected);
    assert!(path.is_dir());
    fs::remove_dir_all(root).unwrap();
    assert_eq!(documents.err(), Some(AssetAssociationCatalogError::StorageUnavailable));
    assert_eq!(replay.err(), Some(AssetAssociationCatalogError::StorageUnavailable));
}

#[test]
fn complete_association_snapshot_rejects_invalid_limits_before_storage_reads() {
    use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError;
    let root = temp_root();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let catalog = DurableAssetAssociationCatalog::new(root.clone());
    for limit in [0, 50_001] {
        assert_eq!(
            catalog.list_workspace_associations_complete(&workspace, limit),
            Err(CurrentAssetReferenceReaderError::LimitExceeded)
        );
    }
    assert!(!root.join("assets").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn association_catalog_links_same_asset_to_two_documents_and_survives_restart() {
    let root = temp_root();
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).expect("asset");
    let mut catalog = DurableAssetAssociationCatalog::new(root.clone());
    assert_eq!(
        catalog
            .link(&workspace, association(&asset, "doc-1"))
            .expect("link one"),
        AssetAssociationLinkOutcome::Linked
    );
    assert_eq!(
        catalog
            .link(&workspace, association(&asset, "doc-2"))
            .expect("link two"),
        AssetAssociationLinkOutcome::Linked
    );
    assert_eq!(
        catalog
            .link(&workspace, association(&asset, "doc-1"))
            .expect("duplicate"),
        AssetAssociationLinkOutcome::AlreadyLinked
    );
    let mut restarted = DurableAssetAssociationCatalog::new(root.clone());
    assert_eq!(
        restarted
            .reference_count(&workspace, &asset)
            .expect("count"),
        2
    );
    assert_eq!(
        restarted
            .list_documents(&workspace, &asset, 10)
            .expect("documents")
            .len(),
        2
    );
    assert_eq!(
        restarted
            .list_assets(&workspace, &DocumentId::new("doc-1").expect("doc"), 10)
            .expect("assets")
            .len(),
        1
    );
    assert_eq!(
        restarted
            .unlink(&workspace, &asset, &DocumentId::new("doc-1").expect("doc"))
            .expect("unlink"),
        AssetAssociationUnlinkOutcome::Unlinked
    );
    assert_eq!(
        restarted
            .unlink(&workspace, &asset, &DocumentId::new("doc-1").expect("doc"))
            .expect("idempotent"),
        AssetAssociationUnlinkOutcome::NotLinked
    );
    assert_eq!(
        restarted
            .reference_count(&workspace, &asset)
            .expect("remaining"),
        1
    );
    let _ = fs::remove_dir_all(root);
}

fn association(asset: &AssetId, document: &str) -> AssetAssociation {
    AssetAssociation::new(
        asset.clone(),
        DocumentId::new(document).expect("document"),
        "Reference",
    )
    .expect("association")
}
fn temp_root() -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!(
        "sponzey-associations-{}-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap_or("fixture"),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("root");
    root
}
