//! An adapter without durable ownership must not silently fall back to raw removal.
use cabinet_domain::asset::{AssetCatalogRecord, AssetId};
use cabinet_domain::asset_import_operation::AssetImportOperationId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_metadata_catalog::{
    AssetMetadataCatalog, AssetMetadataCatalogError, AssetMetadataPage, AssetMetadataPutOutcome,
};

struct UnsupportedOwnership;
impl AssetMetadataCatalog for UnsupportedOwnership {
    fn put(
        &mut self,
        _: &WorkspaceId,
        _: AssetCatalogRecord,
    ) -> Result<AssetMetadataPutOutcome, AssetMetadataCatalogError> {
        panic!("unexpected put")
    }
    fn get(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<Option<AssetCatalogRecord>, AssetMetadataCatalogError> {
        panic!("unexpected get")
    }
    fn list(
        &self,
        _: &WorkspaceId,
        _: Option<&str>,
        _: usize,
    ) -> Result<AssetMetadataPage, AssetMetadataCatalogError> {
        panic!("unexpected list")
    }
}

#[test]
fn unsupported_import_cleanup_ownership_fails_without_catalog_access() {
    assert_eq!(
        UnsupportedOwnership.remove_import_owned(
            &WorkspaceId::new("workspace-1").unwrap(),
            &AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
            &AssetImportOperationId::new("import-1").unwrap(),
        ),
        Err(AssetMetadataCatalogError::Conflict)
    );
}
