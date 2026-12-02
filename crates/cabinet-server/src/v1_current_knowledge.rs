use cabinet_core::public_knowledge_schema::{PublicKnowledgeError, PublicKnowledgeSchema};
use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_ports::knowledge_read::KnowledgeReadPort;
use cabinet_ports::knowledge_search::KnowledgeResourceHandle;
use cabinet_usecases::read_current_knowledge::{
    ReadCurrentKnowledgeError, ReadCurrentKnowledgeInput, ReadCurrentKnowledgeUsecase,
};

/// Public v1 current-only read request. It accepts an opaque resource handle, never a locator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V1CurrentKnowledgeRequest {
    resource: KnowledgeResourceHandle,
}
impl V1CurrentKnowledgeRequest {
    pub fn new(resource: &str) -> Result<Self, V1CurrentKnowledgeError> {
        KnowledgeResourceHandle::new(resource)
            .map(|resource| Self { resource })
            .map_err(|_| V1CurrentKnowledgeError::InvalidRequest)
    }
}

/// Current canonical Markdown response with no path, storage key or version pointer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V1CurrentKnowledgeResponse {
    resource: String,
    title: String,
    markdown: String,
    source_revision: String,
}
impl V1CurrentKnowledgeResponse {
    pub const fn schema_fields(&self) -> [&'static str; 4] {
        PublicKnowledgeSchema::v1().current_fields()
    }
    pub fn resource(&self) -> &str {
        &self.resource
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn markdown(&self) -> &str {
        &self.markdown
    }
    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }
}

/// Server adapter to the common current-only knowledge read usecase. It does not own a listener.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct V1CurrentKnowledgeUsecaseMapper;
impl V1CurrentKnowledgeUsecaseMapper {
    pub const fn new() -> Self {
        Self
    }
    pub fn execute(
        self,
        context: TrustedAccessContext,
        request: V1CurrentKnowledgeRequest,
        port: &impl KnowledgeReadPort,
    ) -> Result<V1CurrentKnowledgeResponse, V1CurrentKnowledgeError> {
        if context.audience().as_str() != "cabinet-server" {
            return Err(V1CurrentKnowledgeError::AccessDenied);
        }
        let output = ReadCurrentKnowledgeUsecase::new()
            .execute(
                ReadCurrentKnowledgeInput::new(context, request.resource),
                port,
            )
            .map_err(V1CurrentKnowledgeError::from_usecase)?;
        let document = output.document();
        Ok(V1CurrentKnowledgeResponse {
            resource: document.resource().as_str().to_string(),
            title: document.title().as_str().to_string(),
            markdown: document.markdown().as_str().to_string(),
            source_revision: document.source_revision().as_str().to_string(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V1CurrentKnowledgeError {
    InvalidRequest,
    AccessDenied,
    NotFound,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}
impl V1CurrentKnowledgeError {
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
            Self::InvalidRequest => "v1_current_knowledge.invalid_request",
            Self::AccessDenied => "v1_current_knowledge.access_denied",
            Self::NotFound => "v1_current_knowledge.not_found",
            Self::IndexStale => "v1_current_knowledge.index_stale",
            Self::StorageUnavailable => "v1_current_knowledge.storage_unavailable",
            Self::CorruptedProjection => "v1_current_knowledge.corrupted_projection",
        }
    }
    const fn from_usecase(error: ReadCurrentKnowledgeError) -> Self {
        match error {
            ReadCurrentKnowledgeError::AccessDenied => Self::AccessDenied,
            ReadCurrentKnowledgeError::NotFound => Self::NotFound,
            ReadCurrentKnowledgeError::IndexStale => Self::IndexStale,
            ReadCurrentKnowledgeError::StorageUnavailable => Self::StorageUnavailable,
            ReadCurrentKnowledgeError::CorruptedProjection => Self::CorruptedProjection,
        }
    }
}
