use cabinet_core::public_knowledge_schema::{PublicKnowledgeError, PublicKnowledgeSchema};
use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_ports::knowledge_related::KnowledgeRelatedRequest;
use cabinet_ports::knowledge_related::{KnowledgeRelatedPage, KnowledgeRelationKind};
use cabinet_ports::knowledge_search::KnowledgeResourceHandle;
use cabinet_usecases::list_related_knowledge::{
    ListRelatedKnowledgeError, ListRelatedKnowledgeInput,
};

/// Public v1 related request. It permits an opaque resource and bounded page size only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V1RelatedKnowledgeRequest {
    resource: KnowledgeResourceHandle,
    limit: usize,
}
impl V1RelatedKnowledgeRequest {
    pub fn new(resource: &str, limit: usize) -> Result<Self, V1RelatedKnowledgeError> {
        let resource = KnowledgeResourceHandle::new(resource)
            .map_err(|_| V1RelatedKnowledgeError::InvalidRequest)?;
        KnowledgeRelatedRequest::new(resource.clone(), limit)
            .map_err(|_| V1RelatedKnowledgeError::InvalidRequest)?;
        Ok(Self { resource, limit })
    }
}

/// Maps trusted server authority and an untrusted public payload to the common related usecase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct V1RelatedKnowledgeRequestMapper;
impl V1RelatedKnowledgeRequestMapper {
    pub const fn new() -> Self {
        Self
    }
    pub fn map(
        self,
        context: TrustedAccessContext,
        request: V1RelatedKnowledgeRequest,
    ) -> Result<ListRelatedKnowledgeInput, V1RelatedKnowledgeError> {
        if context.audience().as_str() != "cabinet-server" {
            return Err(V1RelatedKnowledgeError::AccessDenied);
        }
        let related = KnowledgeRelatedRequest::new(request.resource, request.limit)
            .map_err(|_| V1RelatedKnowledgeError::InvalidRequest)?;
        Ok(ListRelatedKnowledgeInput::new(context, related))
    }
}

/// Safe v1 relation item. Storage locators and graph-rendering data are not represented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V1RelatedKnowledgeItem {
    resource: String,
    title: String,
    relation_kind: String,
}
impl V1RelatedKnowledgeItem {
    pub fn resource(&self) -> &str {
        &self.resource
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn relation_kind(&self) -> &str {
        &self.relation_kind
    }
}

/// Safe v1 response derived only from the current relation projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V1RelatedKnowledgeResponse {
    items: Vec<V1RelatedKnowledgeItem>,
    source_revision: String,
}
impl V1RelatedKnowledgeResponse {
    pub const fn schema_fields(&self) -> [&'static str; 4] {
        PublicKnowledgeSchema::v1().related_fields()
    }
    pub fn items(&self) -> &[V1RelatedKnowledgeItem] {
        &self.items
    }
    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }
}

/// Converts common safe relation output; HTTP framing remains outside this adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct V1RelatedKnowledgeOutputMapper;
impl V1RelatedKnowledgeOutputMapper {
    pub const fn new() -> Self {
        Self
    }
    pub fn map(self, page: &KnowledgeRelatedPage) -> V1RelatedKnowledgeResponse {
        V1RelatedKnowledgeResponse {
            items: page
                .items()
                .iter()
                .map(|item| V1RelatedKnowledgeItem {
                    resource: item.resource().as_str().to_string(),
                    title: item.title().as_str().to_string(),
                    relation_kind: match item.kind() {
                        KnowledgeRelationKind::OutgoingLink => "outgoing_link".to_string(),
                        KnowledgeRelationKind::IncomingLink => "incoming_link".to_string(),
                    },
                })
                .collect(),
            source_revision: page.source_revision().as_str().to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V1RelatedKnowledgeError {
    InvalidRequest,
    AccessDenied,
    NotFound,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}
impl V1RelatedKnowledgeError {
    pub const fn public_error(self) -> PublicKnowledgeError {
        match self {
            Self::InvalidRequest => PublicKnowledgeError::InvalidRequest,
            Self::AccessDenied => PublicKnowledgeError::AccessDenied,
            Self::NotFound => PublicKnowledgeError::NotFound,
            Self::IndexStale => PublicKnowledgeError::IndexStale,
            Self::StorageUnavailable => PublicKnowledgeError::StorageUnavailable,
            Self::CorruptedProjection => PublicKnowledgeError::CorruptedProjection,
        }
    }
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidRequest => "v1_related_knowledge.invalid_request",
            Self::AccessDenied => "v1_related_knowledge.access_denied",
            Self::NotFound => "v1_related_knowledge.not_found",
            Self::IndexStale => "v1_related_knowledge.index_stale",
            Self::StorageUnavailable => "v1_related_knowledge.storage_unavailable",
            Self::CorruptedProjection => "v1_related_knowledge.corrupted_projection",
        }
    }
    pub const fn from_usecase_error(error: ListRelatedKnowledgeError) -> Self {
        match error {
            ListRelatedKnowledgeError::AccessDenied => Self::AccessDenied,
            ListRelatedKnowledgeError::NotFound => Self::NotFound,
            ListRelatedKnowledgeError::IndexStale => Self::IndexStale,
            ListRelatedKnowledgeError::StorageUnavailable => Self::StorageUnavailable,
            ListRelatedKnowledgeError::CorruptedProjection => Self::CorruptedProjection,
        }
    }
}
