use std::cell::Cell;

use cabinet_domain::asset::{
    AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
    AssetMetadata, AssetPreviewCapability, CurrentAssetReferenceCounts,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_metadata_catalog::{
    AssetMetadataCatalog, AssetMetadataCatalogError, AssetMetadataPage, AssetMetadataPutOutcome,
};
use cabinet_ports::current_asset_reference_reader::{
    CurrentAssetReferenceReader, CurrentAssetReferenceReaderError,
};
use cabinet_usecases::preview_original_asset_deletion::{
    PreviewOriginalAssetDeletionError, PreviewOriginalAssetDeletionInput,
    PreviewOriginalAssetDeletionUsecase,
};

struct Catalog {
    record: Option<AssetCatalogRecord>,
    error: Option<AssetMetadataCatalogError>,
    reads: Cell<u32>,
}

impl AssetMetadataCatalog for Catalog {
    fn put(
        &mut self,
        _: &WorkspaceId,
        _: AssetCatalogRecord,
    ) -> Result<AssetMetadataPutOutcome, AssetMetadataCatalogError> {
        panic!("preview must not write metadata")
    }

    fn get(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<Option<AssetCatalogRecord>, AssetMetadataCatalogError> {
        self.reads.set(self.reads.get() + 1);
        if let Some(error) = self.error {
            return Err(error);
        }
        Ok(self.record.clone())
    }

    fn list(
        &self,
        _: &WorkspaceId,
        _: Option<&str>,
        _: usize,
    ) -> Result<AssetMetadataPage, AssetMetadataCatalogError> {
        Ok(AssetMetadataPage::new(Vec::new(), None))
    }
}

struct ReferenceReader {
    result: Result<CurrentAssetReferenceCounts, CurrentAssetReferenceReaderError>,
    reads: Cell<u32>,
}

impl CurrentAssetReferenceReader for ReferenceReader {
    fn read_current_reference_counts(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<CurrentAssetReferenceCounts, CurrentAssetReferenceReaderError> {
        self.reads.set(self.reads.get() + 1);
        self.result
    }
}

#[test]
fn preview_allows_only_zero_current_document_and_canvas_references() {
    for counts in [
        CurrentAssetReferenceCounts::new(0, 0),
        CurrentAssetReferenceCounts::new(1, 0),
        CurrentAssetReferenceCounts::new(0, 1),
        CurrentAssetReferenceCounts::new(2, 3),
    ] {
        let catalog = catalog_with_asset();
        let reader = ReferenceReader {
            result: Ok(counts),
            reads: Cell::new(0),
        };

        let preview = PreviewOriginalAssetDeletionUsecase::new()
            .execute(input(), &catalog, &reader)
            .expect("preview");

        assert_eq!(preview.reference_counts(), counts);
        assert_eq!(
            preview.deletion_allowed(),
            counts.allows_original_deletion()
        );
        assert_eq!(preview.expected_asset_version(), 1);
        assert_eq!(preview.record().metadata().byte_size(), 128);
        assert_eq!(catalog.reads.get(), 1);
        assert_eq!(reader.reads.get(), 1);
    }
}

#[test]
fn preview_preserves_reference_query_error_instead_of_reporting_zero_references() {
    let catalog = catalog_with_asset();
    let reader = ReferenceReader {
        result: Err(CurrentAssetReferenceReaderError::ProjectionNotReady),
        reads: Cell::new(0),
    };

    let error = PreviewOriginalAssetDeletionUsecase::new()
        .execute(input(), &catalog, &reader)
        .expect_err("incomplete references cannot be treated as unused");

    assert_eq!(
        error,
        PreviewOriginalAssetDeletionError::ReferenceRead(
            CurrentAssetReferenceReaderError::ProjectionNotReady
        )
    );
    assert_eq!(catalog.reads.get(), 1);
    assert_eq!(reader.reads.get(), 1);
}

#[test]
fn missing_or_unreadable_metadata_stops_before_reference_query() {
    for (catalog, expected) in [
        (
            Catalog {
                record: None,
                error: None,
                reads: Cell::new(0),
            },
            PreviewOriginalAssetDeletionError::AssetNotFound,
        ),
        (
            Catalog {
                record: None,
                error: Some(AssetMetadataCatalogError::StorageUnavailable),
                reads: Cell::new(0),
            },
            PreviewOriginalAssetDeletionError::Metadata(
                AssetMetadataCatalogError::StorageUnavailable,
            ),
        ),
    ] {
        let reader = ReferenceReader {
            result: Ok(CurrentAssetReferenceCounts::new(0, 0)),
            reads: Cell::new(0),
        };
        let result = PreviewOriginalAssetDeletionUsecase::new().execute(input(), &catalog, &reader);

        assert_eq!(result.expect_err("metadata must be readable"), expected);
        assert_eq!(catalog.reads.get(), 1);
        assert_eq!(reader.reads.get(), 0);
    }
}

fn input() -> PreviewOriginalAssetDeletionInput {
    PreviewOriginalAssetDeletionInput::new("workspace-1", &"a".repeat(64)).expect("input")
}

fn catalog_with_asset() -> Catalog {
    Catalog {
        record: Some(asset_record()),
        error: None,
        reads: Cell::new(0),
    }
}

fn asset_record() -> AssetCatalogRecord {
    let metadata = AssetMetadata::new(
        AssetId::from_sha256_hex(&"a".repeat(64)).expect("asset id"),
        AssetFileName::new("diagram.png").expect("file name"),
        AssetMediaType::new("image/png").expect("media type"),
        128,
    )
    .expect("metadata");
    AssetCatalogRecord::new(
        metadata,
        1,
        AssetPreviewCapability::Image,
        AssetExtractionStatus::NotRequested,
    )
    .expect("record")
}
