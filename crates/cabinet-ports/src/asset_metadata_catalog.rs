use cabinet_domain::asset::{AssetCatalogRecord, AssetId};
use cabinet_domain::asset_import_operation::AssetImportOperationId;
use cabinet_domain::workspace::WorkspaceId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetMetadataPutOutcome {
    Created,
    AlreadyPresent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetMetadataRemoveOutcome {
    Removed,
    NotPresent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetMetadataArchiveOutcome {
    Archived,
    AlreadyArchived,
    NotPresent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetMetadataPage {
    records: Vec<AssetCatalogRecord>,
    next_cursor: Option<String>,
}
impl AssetMetadataPage {
    pub fn new(records: Vec<AssetCatalogRecord>, next_cursor: Option<String>) -> Self {
        Self {
            records,
            next_cursor,
        }
    }
    pub fn records(&self) -> &[AssetCatalogRecord] {
        &self.records
    }
    pub fn next_cursor(&self) -> Option<&str> {
        self.next_cursor.as_deref()
    }
}

pub trait AssetMetadataCatalog {
    /// Publish metadata with durable compensation ownership in the same atomic record.
    /// Already-present shared records must not have their ownership transferred.
    /// Adapters without ownership storage may publish, but cannot certify cleanup.
    fn put_import_owned(
        &mut self,
        workspace: &WorkspaceId,
        record: AssetCatalogRecord,
        _operation: &AssetImportOperationId,
    ) -> Result<AssetMetadataPutOutcome, AssetMetadataCatalogError> {
        self.put(workspace, record)
    }

    /// Under the caller's retained workspace lease, remove only unchanged metadata
    /// still owned by this exact import attempt. Missing records are idempotent;
    /// legacy/changed/foreign ownership fails closed, without destructive effects.
    fn remove_import_owned(
        &mut self,
        _workspace: &WorkspaceId,
        _asset: &AssetId,
        _operation: &AssetImportOperationId,
    ) -> Result<AssetMetadataRemoveOutcome, AssetMetadataCatalogError> {
        Err(AssetMetadataCatalogError::Conflict)
    }
    fn put(
        &mut self,
        workspace: &WorkspaceId,
        record: AssetCatalogRecord,
    ) -> Result<AssetMetadataPutOutcome, AssetMetadataCatalogError>;
    fn get(
        &self,
        workspace: &WorkspaceId,
        asset_id: &AssetId,
    ) -> Result<Option<AssetCatalogRecord>, AssetMetadataCatalogError>;
    /// Additive explicit deletion boundary. Existing read-only catalog adapters fail closed.
    fn remove(
        &mut self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<AssetMetadataRemoveOutcome, AssetMetadataCatalogError> {
        Err(AssetMetadataCatalogError::Conflict)
    }
    /// Additive explicit lifecycle boundary. Existing catalog adapters fail closed.
    fn archive(
        &mut self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<AssetMetadataArchiveOutcome, AssetMetadataCatalogError> {
        Err(AssetMetadataCatalogError::Conflict)
    }
    fn list(
        &self,
        workspace: &WorkspaceId,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<AssetMetadataPage, AssetMetadataCatalogError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetMetadataCatalogError {
    InvalidLimit,
    InvalidCursor,
    Conflict,
    StorageUnavailable,
    CorruptedRecord,
    UnsupportedSchema,
}
impl AssetMetadataCatalogError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidLimit => "asset_metadata.invalid_limit",
            Self::InvalidCursor => "asset_metadata.invalid_cursor",
            Self::Conflict => "asset_metadata.conflict",
            Self::StorageUnavailable => "asset_metadata.storage_unavailable",
            Self::CorruptedRecord => "asset_metadata.corrupted",
            Self::UnsupportedSchema => "asset_metadata.unsupported_schema",
        }
    }
}
