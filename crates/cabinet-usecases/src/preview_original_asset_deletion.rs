use cabinet_domain::asset::{AssetCatalogRecord, AssetId, CurrentAssetReferenceCounts};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_metadata_catalog::{AssetMetadataCatalog, AssetMetadataCatalogError};
use cabinet_ports::current_asset_reference_reader::{
    CurrentAssetReferenceReader, CurrentAssetReferenceReaderError,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewOriginalAssetDeletionInput {
    workspace_id: WorkspaceId,
    asset_id: AssetId,
}

impl PreviewOriginalAssetDeletionInput {
    /// Lets boundary composition retain the same-workspace snapshot claim for this query.
    pub fn workspace_id(&self) -> &WorkspaceId { &self.workspace_id }

    pub fn new(workspace: &str, asset: &str) -> Result<Self, PreviewOriginalAssetDeletionError> {
        Ok(Self {
            workspace_id: WorkspaceId::new(workspace)
                .map_err(|_| PreviewOriginalAssetDeletionError::InvalidInput)?,
            asset_id: AssetId::from_sha256_hex(asset)
                .map_err(|_| PreviewOriginalAssetDeletionError::InvalidInput)?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewOriginalAssetDeletionOutput {
    record: AssetCatalogRecord,
    reference_counts: CurrentAssetReferenceCounts,
}

impl PreviewOriginalAssetDeletionOutput {
    /// Metadata for the confirmation presentation. The transport must omit internal identity.
    pub fn record(&self) -> &AssetCatalogRecord {
        &self.record
    }

    pub fn expected_asset_version(&self) -> u32 {
        self.record.version()
    }

    pub const fn reference_counts(&self) -> CurrentAssetReferenceCounts {
        self.reference_counts
    }

    /// Advisory only: the destructive command must re-read metadata and references under claim.
    pub const fn deletion_allowed(&self) -> bool {
        self.reference_counts.allows_original_deletion()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewOriginalAssetDeletionError {
    InvalidInput,
    AssetNotFound,
    Metadata(AssetMetadataCatalogError),
    ReferenceRead(CurrentAssetReferenceReaderError),
}

impl PreviewOriginalAssetDeletionError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "asset_deletion_preview.invalid_input",
            Self::AssetNotFound => "asset_deletion_preview.asset_not_found",
            Self::Metadata(error) => error.code(),
            Self::ReferenceRead(error) => error.code(),
        }
    }
}

pub struct PreviewOriginalAssetDeletionUsecase;

impl PreviewOriginalAssetDeletionUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute<M, R>(
        &self,
        input: PreviewOriginalAssetDeletionInput,
        metadata: &M,
        references: &R,
    ) -> Result<PreviewOriginalAssetDeletionOutput, PreviewOriginalAssetDeletionError>
    where
        M: AssetMetadataCatalog,
        R: CurrentAssetReferenceReader,
    {
        let record = metadata
            .get(&input.workspace_id, &input.asset_id)
            .map_err(PreviewOriginalAssetDeletionError::Metadata)?
            .ok_or(PreviewOriginalAssetDeletionError::AssetNotFound)?;
        let reference_counts = references
            .read_current_reference_counts(&input.workspace_id, &input.asset_id)
            .map_err(PreviewOriginalAssetDeletionError::ReferenceRead)?;
        Ok(PreviewOriginalAssetDeletionOutput {
            record,
            reference_counts,
        })
    }
}
