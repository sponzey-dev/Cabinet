use cabinet_domain::{access_context::TrustedAccessContext, tool::ToolScope};
use cabinet_ports::{
    knowledge_asset_metadata::{
        KnowledgeAssetMetadata, KnowledgeAssetMetadataPort, KnowledgeAssetMetadataPortError,
    },
    knowledge_search::KnowledgeResourceHandle,
};

/// Trusted request for current safe asset metadata, never binary content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadCurrentAssetMetadataInput {
    context: TrustedAccessContext,
    resource: KnowledgeResourceHandle,
}

impl ReadCurrentAssetMetadataInput {
    pub fn new(context: TrustedAccessContext, resource: KnowledgeResourceHandle) -> Self {
        Self { context, resource }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadCurrentAssetMetadataOutput {
    asset: KnowledgeAssetMetadata,
}

impl ReadCurrentAssetMetadataOutput {
    pub fn asset(&self) -> &KnowledgeAssetMetadata {
        &self.asset
    }
}

/// Reads current safe asset metadata only after the common read scope is granted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReadCurrentAssetMetadataUsecase;

impl ReadCurrentAssetMetadataUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        input: ReadCurrentAssetMetadataInput,
        metadata_port: &(impl KnowledgeAssetMetadataPort + ?Sized),
    ) -> Result<ReadCurrentAssetMetadataOutput, ReadCurrentAssetMetadataError> {
        if !input.context.allows(ToolScope::Read) {
            return Err(ReadCurrentAssetMetadataError::AccessDenied);
        }
        let asset = metadata_port
            .read_current_asset_metadata(&input.context, &input.resource)
            .map_err(ReadCurrentAssetMetadataError::from_port_error)?;
        Ok(ReadCurrentAssetMetadataOutput { asset })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadCurrentAssetMetadataError {
    AccessDenied,
    NotFound,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}

impl ReadCurrentAssetMetadataError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::AccessDenied => "read_current_asset_metadata.access_denied",
            Self::NotFound => "read_current_asset_metadata.not_found",
            Self::IndexStale => "read_current_asset_metadata.index_stale",
            Self::StorageUnavailable => "read_current_asset_metadata.storage_unavailable",
            Self::CorruptedProjection => "read_current_asset_metadata.corrupted_projection",
        }
    }

    fn from_port_error(error: KnowledgeAssetMetadataPortError) -> Self {
        match error {
            KnowledgeAssetMetadataPortError::NotFound => Self::NotFound,
            KnowledgeAssetMetadataPortError::IndexStale => Self::IndexStale,
            KnowledgeAssetMetadataPortError::StorageUnavailable => Self::StorageUnavailable,
            KnowledgeAssetMetadataPortError::CorruptedProjection => Self::CorruptedProjection,
        }
    }
}
