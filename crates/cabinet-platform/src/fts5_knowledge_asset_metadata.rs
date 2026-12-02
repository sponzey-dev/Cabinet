use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
use cabinet_domain::{
    access_context::TrustedAccessContext, asset::AssetLifecycleState, tool::ToolScope,
};
use cabinet_ports::{
    asset_metadata_catalog::{AssetMetadataCatalog, AssetMetadataCatalogError},
    knowledge_asset_metadata::{
        KnowledgeAssetMediaType, KnowledgeAssetMetadata, KnowledgeAssetMetadataPort,
        KnowledgeAssetMetadataPortError,
    },
    knowledge_search::{
        KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
        KnowledgeSearchPortError,
    },
};

use crate::fts5_search_index::Fts5SearchIndex;

/// Selected FTS5 opaque asset lookup composed with durable safe metadata reads.
pub struct Fts5KnowledgeAssetMetadataAdapter {
    search: Fts5SearchIndex,
    assets: DurableAssetMetadataCatalog,
}

impl Fts5KnowledgeAssetMetadataAdapter {
    pub fn new(search: Fts5SearchIndex, assets: DurableAssetMetadataCatalog) -> Self {
        Self { search, assets }
    }
}

impl KnowledgeAssetMetadataPort for Fts5KnowledgeAssetMetadataAdapter {
    fn read_current_asset_metadata(
        &self,
        context: &TrustedAccessContext,
        resource: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeAssetMetadata, KnowledgeAssetMetadataPortError> {
        if !context.allows(ToolScope::Read) {
            return Err(KnowledgeAssetMetadataPortError::NotFound);
        }
        let asset_id = self
            .search
            .resolve_asset_resource(context.workspace(), resource)
            .map_err(map_search)?
            .ok_or(KnowledgeAssetMetadataPortError::NotFound)?;
        let record = self
            .assets
            .get(context.workspace(), &asset_id)
            .map_err(map_catalog)?
            .ok_or(KnowledgeAssetMetadataPortError::NotFound)?;
        if matches!(
            record.lifecycle(),
            AssetLifecycleState::Archived | AssetLifecycleState::Missing
        ) {
            return Err(KnowledgeAssetMetadataPortError::IndexStale);
        }
        let citation = citation_for(resource)?;
        Ok(KnowledgeAssetMetadata::new(
            resource.clone(),
            KnowledgePresentationTitle::new(record.metadata().file_name().as_str())
                .map_err(|_| KnowledgeAssetMetadataPortError::CorruptedProjection)?,
            KnowledgeAssetMediaType::new(record.metadata().media_type().as_str())
                .map_err(|_| KnowledgeAssetMetadataPortError::CorruptedProjection)?,
            citation,
            self.search
                .current_source_revision(context.workspace())
                .map_err(map_search)?,
        ))
    }
}

fn citation_for(
    resource: &KnowledgeResourceHandle,
) -> Result<KnowledgeCitationAnchor, KnowledgeAssetMetadataPortError> {
    let suffix = resource
        .as_str()
        .strip_prefix("resource:v1:")
        .ok_or(KnowledgeAssetMetadataPortError::CorruptedProjection)?;
    KnowledgeCitationAnchor::new(&format!("citation:v1:{suffix}"))
        .map_err(|_| KnowledgeAssetMetadataPortError::CorruptedProjection)
}

fn map_search(error: KnowledgeSearchPortError) -> KnowledgeAssetMetadataPortError {
    match error {
        KnowledgeSearchPortError::AccessDenied | KnowledgeSearchPortError::IndexStale => {
            KnowledgeAssetMetadataPortError::IndexStale
        }
        KnowledgeSearchPortError::StorageUnavailable => {
            KnowledgeAssetMetadataPortError::StorageUnavailable
        }
        KnowledgeSearchPortError::CorruptedProjection => {
            KnowledgeAssetMetadataPortError::CorruptedProjection
        }
    }
}

fn map_catalog(error: AssetMetadataCatalogError) -> KnowledgeAssetMetadataPortError {
    match error {
        AssetMetadataCatalogError::StorageUnavailable => {
            KnowledgeAssetMetadataPortError::StorageUnavailable
        }
        AssetMetadataCatalogError::InvalidLimit
        | AssetMetadataCatalogError::InvalidCursor
        | AssetMetadataCatalogError::Conflict
        | AssetMetadataCatalogError::CorruptedRecord
        | AssetMetadataCatalogError::UnsupportedSchema => {
            KnowledgeAssetMetadataPortError::CorruptedProjection
        }
    }
}
