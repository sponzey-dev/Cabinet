use cabinet_domain::access_context::TrustedAccessContext;

use crate::knowledge_search::{
    KnowledgePresentationTitle, KnowledgeResourceHandle, KnowledgeSourceRevision,
};

pub const MAX_KNOWLEDGE_RELATED_LIMIT: usize = 100;

/// Direction of a current canonical Markdown relation relative to the requested resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeRelationKind {
    OutgoingLink,
    IncomingLink,
}

/// Bounded, transport-neutral request for relations of one current knowledge resource.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeRelatedRequest {
    resource: KnowledgeResourceHandle,
    limit: usize,
}

impl KnowledgeRelatedRequest {
    pub fn new(
        resource: KnowledgeResourceHandle,
        limit: usize,
    ) -> Result<Self, KnowledgeRelatedError> {
        if limit == 0 || limit > MAX_KNOWLEDGE_RELATED_LIMIT {
            return Err(KnowledgeRelatedError::InvalidLimit);
        }
        Ok(Self { resource, limit })
    }

    pub fn resource(&self) -> &KnowledgeResourceHandle {
        &self.resource
    }

    pub const fn limit(&self) -> usize {
        self.limit
    }
}

/// Public-safe related current resource. Paths, internal IDs, version pointers and storage locators
/// are not representable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeRelatedItem {
    resource: KnowledgeResourceHandle,
    title: KnowledgePresentationTitle,
    kind: KnowledgeRelationKind,
}

impl KnowledgeRelatedItem {
    pub fn new(
        resource: KnowledgeResourceHandle,
        title: KnowledgePresentationTitle,
        kind: KnowledgeRelationKind,
    ) -> Self {
        Self {
            resource,
            title,
            kind,
        }
    }

    pub fn resource(&self) -> &KnowledgeResourceHandle {
        &self.resource
    }

    pub fn title(&self) -> &KnowledgePresentationTitle {
        &self.title
    }

    pub const fn kind(&self) -> KnowledgeRelationKind {
        self.kind
    }
}

/// One bounded page derived from a single current relation projection revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeRelatedPage {
    items: Vec<KnowledgeRelatedItem>,
    source_revision: KnowledgeSourceRevision,
}

impl KnowledgeRelatedPage {
    pub fn new(
        items: Vec<KnowledgeRelatedItem>,
        source_revision: KnowledgeSourceRevision,
    ) -> Result<Self, KnowledgeRelatedError> {
        if items.len() > MAX_KNOWLEDGE_RELATED_LIMIT {
            return Err(KnowledgeRelatedError::PageLimitExceeded);
        }
        Ok(Self {
            items,
            source_revision,
        })
    }

    pub fn items(&self) -> &[KnowledgeRelatedItem] {
        &self.items
    }

    pub fn source_revision(&self) -> &KnowledgeSourceRevision {
        &self.source_revision
    }
}

/// Current-only relation boundary.
///
/// Implementations authorize the requested resource and each candidate before materializing a
/// result. Missing, deleted and inaccessible requested resources all return `NotFound`; deleted
/// or inaccessible related candidates are omitted. A stale projection returns `IndexStale` and
/// must not return a partial page.
pub trait KnowledgeRelatedPort {
    fn list_current_related(
        &self,
        context: &TrustedAccessContext,
        request: KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeRelatedPortError {
    NotFound,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}

impl KnowledgeRelatedPortError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotFound => "knowledge_related.not_found",
            Self::IndexStale => "knowledge_related.index_stale",
            Self::StorageUnavailable => "knowledge_related.storage_unavailable",
            Self::CorruptedProjection => "knowledge_related.corrupted_projection",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeRelatedError {
    InvalidLimit,
    PageLimitExceeded,
}

impl KnowledgeRelatedError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidLimit => "knowledge_related.invalid_limit",
            Self::PageLimitExceeded => "knowledge_related.page_limit_exceeded",
        }
    }
}
