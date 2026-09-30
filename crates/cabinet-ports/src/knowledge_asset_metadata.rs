use cabinet_domain::access_context::TrustedAccessContext;

use crate::knowledge_search::{
    KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
    KnowledgeSourceRevision,
};

const MAX_MEDIA_TYPE_LENGTH: usize = 127;

/// Bounded public-safe media type; it never carries an object-store locator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeAssetMediaType(String);

impl KnowledgeAssetMediaType {
    pub fn new(value: &str) -> Result<Self, KnowledgeAssetMetadataError> {
        let value = value.trim();
        let mut parts = value.split('/');
        if value.is_empty()
            || value.len() > MAX_MEDIA_TYPE_LENGTH
            || parts.next().is_none_or(str::is_empty)
            || parts.next().is_none_or(str::is_empty)
            || parts.next().is_some()
            || value.contains(';')
            || value.chars().any(char::is_control)
        {
            return Err(KnowledgeAssetMetadataError::InvalidMediaType);
        }
        Ok(Self(value.to_ascii_lowercase()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Current public-safe asset metadata. Binary bytes, asset IDs and paths are not representable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeAssetMetadata {
    resource: KnowledgeResourceHandle,
    label: KnowledgePresentationTitle,
    media_type: KnowledgeAssetMediaType,
    citation: KnowledgeCitationAnchor,
    source_revision: KnowledgeSourceRevision,
}

impl KnowledgeAssetMetadata {
    pub fn new(
        resource: KnowledgeResourceHandle,
        label: KnowledgePresentationTitle,
        media_type: KnowledgeAssetMediaType,
        citation: KnowledgeCitationAnchor,
        source_revision: KnowledgeSourceRevision,
    ) -> Self {
        Self {
            resource,
            label,
            media_type,
            citation,
            source_revision,
        }
    }

    pub fn resource(&self) -> &KnowledgeResourceHandle {
        &self.resource
    }

    pub fn label(&self) -> &KnowledgePresentationTitle {
        &self.label
    }

    pub fn media_type(&self) -> &KnowledgeAssetMediaType {
        &self.media_type
    }

    pub fn citation(&self) -> &KnowledgeCitationAnchor {
        &self.citation
    }

    pub fn source_revision(&self) -> &KnowledgeSourceRevision {
        &self.source_revision
    }
}

/// Resolves one opaque resource to current safe metadata after trusted read policy is applied.
pub trait KnowledgeAssetMetadataPort {
    fn read_current_asset_metadata(
        &self,
        context: &TrustedAccessContext,
        resource: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeAssetMetadata, KnowledgeAssetMetadataPortError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeAssetMetadataPortError {
    NotFound,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}

impl KnowledgeAssetMetadataPortError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotFound => "knowledge_asset_metadata.not_found",
            Self::IndexStale => "knowledge_asset_metadata.index_stale",
            Self::StorageUnavailable => "knowledge_asset_metadata.storage_unavailable",
            Self::CorruptedProjection => "knowledge_asset_metadata.corrupted_projection",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeAssetMetadataError {
    InvalidMediaType,
}

impl KnowledgeAssetMetadataError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidMediaType => "knowledge_asset_metadata.invalid_media_type",
        }
    }
}
