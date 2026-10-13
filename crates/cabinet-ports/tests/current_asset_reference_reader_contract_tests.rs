use cabinet_domain::asset::{AssetId, CurrentAssetReferenceCounts};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::current_asset_reference_reader::{
    CurrentAssetReferenceReader, CurrentAssetReferenceReaderError,
};

struct CompleteSnapshotReader;

impl CurrentAssetReferenceReader for CompleteSnapshotReader {
    fn read_current_reference_counts(
        &self,
        _workspace_id: &WorkspaceId,
        _asset_id: &AssetId,
    ) -> Result<CurrentAssetReferenceCounts, CurrentAssetReferenceReaderError> {
        Ok(CurrentAssetReferenceCounts::new(2, 1))
    }
}

#[test]
fn reader_returns_current_reference_policy_value() {
    let workspace = WorkspaceId::new("workspace-a").expect("workspace");
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).expect("asset");

    let counts = CompleteSnapshotReader
        .read_current_reference_counts(&workspace, &asset)
        .expect("complete current snapshot");

    assert_eq!(counts.document_references(), 2);
    assert_eq!(counts.canvas_references(), 1);
    assert!(!counts.allows_original_deletion());
}

#[test]
fn incomplete_current_reference_sources_have_stable_fail_closed_errors() {
    let cases = [
        (
            CurrentAssetReferenceReaderError::ProjectionNotReady,
            "current_asset_reference_reader.projection_not_ready",
        ),
        (
            CurrentAssetReferenceReaderError::LimitExceeded,
            "current_asset_reference_reader.limit_exceeded",
        ),
        (
            CurrentAssetReferenceReaderError::Conflict,
            "current_asset_reference_reader.conflict",
        ),
        (
            CurrentAssetReferenceReaderError::StorageUnavailable,
            "current_asset_reference_reader.storage_unavailable",
        ),
        (
            CurrentAssetReferenceReaderError::CorruptedSource,
            "current_asset_reference_reader.corrupted_source",
        ),
        (
            CurrentAssetReferenceReaderError::UnsupportedSchema,
            "current_asset_reference_reader.unsupported_schema",
        ),
    ];

    for (error, expected_code) in cases {
        assert_eq!(error.code(), expected_code);
    }
}
