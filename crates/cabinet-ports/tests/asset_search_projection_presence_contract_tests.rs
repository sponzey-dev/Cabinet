use cabinet_domain::asset::AssetId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_search_index::{AssetSearchError, AssetSearchProjectionPresenceReader};

struct PresenceReader(Result<bool, AssetSearchError>);

impl AssetSearchProjectionPresenceReader for PresenceReader {
    fn contains_asset_projection(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<bool, AssetSearchError> {
        self.0
    }
}

#[test]
fn exact_presence_is_distinct_from_absence_and_index_read_failure() {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();

    assert!(
        PresenceReader(Ok(true))
            .contains_asset_projection(&workspace, &asset)
            .unwrap()
    );
    assert!(
        !PresenceReader(Ok(false))
            .contains_asset_projection(&workspace, &asset)
            .unwrap()
    );
    assert_eq!(
        PresenceReader(Err(AssetSearchError::StorageUnavailable))
            .contains_asset_projection(&workspace, &asset),
        Err(AssetSearchError::StorageUnavailable)
    );
    assert_eq!(
        PresenceReader(Err(AssetSearchError::CorruptedIndex))
            .contains_asset_projection(&workspace, &asset),
        Err(AssetSearchError::CorruptedIndex)
    );
}
