use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_domain::tool::ToolScope;
use cabinet_ports::knowledge_related::{
    KnowledgeRelatedPage, KnowledgeRelatedPort, KnowledgeRelatedPortError, KnowledgeRelatedRequest,
};

/// Application request for one current knowledge resource's authorized relations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListRelatedKnowledgeInput {
    context: TrustedAccessContext,
    request: KnowledgeRelatedRequest,
}

impl ListRelatedKnowledgeInput {
    pub fn new(context: TrustedAccessContext, request: KnowledgeRelatedRequest) -> Self {
        Self { context, request }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListRelatedKnowledgeOutput {
    page: KnowledgeRelatedPage,
}

impl ListRelatedKnowledgeOutput {
    pub fn page(&self) -> &KnowledgeRelatedPage {
        &self.page
    }
}

/// Lists authorized links from the current relation projection, never history relations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListRelatedKnowledgeUsecase;

impl ListRelatedKnowledgeUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        input: ListRelatedKnowledgeInput,
        related_port: &(impl KnowledgeRelatedPort + ?Sized),
    ) -> Result<ListRelatedKnowledgeOutput, ListRelatedKnowledgeError> {
        if !input.context.allows(ToolScope::Read) {
            return Err(ListRelatedKnowledgeError::AccessDenied);
        }
        let page = related_port
            .list_current_related(&input.context, input.request)
            .map_err(ListRelatedKnowledgeError::from_port_error)?;
        Ok(ListRelatedKnowledgeOutput { page })
    }
}

impl Default for ListRelatedKnowledgeUsecase {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListRelatedKnowledgeError {
    AccessDenied,
    NotFound,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}

impl ListRelatedKnowledgeError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::AccessDenied => "list_related_knowledge.access_denied",
            Self::NotFound => "list_related_knowledge.not_found",
            Self::IndexStale => "list_related_knowledge.index_stale",
            Self::StorageUnavailable => "list_related_knowledge.storage_unavailable",
            Self::CorruptedProjection => "list_related_knowledge.corrupted_projection",
        }
    }

    fn from_port_error(error: KnowledgeRelatedPortError) -> Self {
        match error {
            KnowledgeRelatedPortError::NotFound => Self::NotFound,
            KnowledgeRelatedPortError::IndexStale => Self::IndexStale,
            KnowledgeRelatedPortError::StorageUnavailable => Self::StorageUnavailable,
            KnowledgeRelatedPortError::CorruptedProjection => Self::CorruptedProjection,
        }
    }
}
