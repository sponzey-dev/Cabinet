use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_domain::tool::ToolScope;
use cabinet_ports::knowledge_search::{
    KnowledgeSearchPage, KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchQuery,
};

/// Application request whose authority is already established outside the public protocol payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchKnowledgeInput {
    context: TrustedAccessContext,
    query: KnowledgeSearchQuery,
}

impl SearchKnowledgeInput {
    pub fn new(context: TrustedAccessContext, query: KnowledgeSearchQuery) -> Self {
        Self { context, query }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchKnowledgeOutput {
    page: KnowledgeSearchPage,
}

impl SearchKnowledgeOutput {
    pub fn page(&self) -> &KnowledgeSearchPage {
        &self.page
    }
}

/// Common current-only knowledge search usecase for UI, REST, MCP and retrieval consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchKnowledgeUsecase;

impl SearchKnowledgeUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        input: SearchKnowledgeInput,
        search_port: &(impl KnowledgeSearchPort + ?Sized),
    ) -> Result<SearchKnowledgeOutput, SearchKnowledgeError> {
        if !input.context.allows(ToolScope::Search) {
            return Err(SearchKnowledgeError::AccessDenied);
        }
        let page = search_port
            .search_current(&input.context, input.query)
            .map_err(SearchKnowledgeError::from_port_error)?;
        Ok(SearchKnowledgeOutput { page })
    }
}

impl Default for SearchKnowledgeUsecase {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchKnowledgeError {
    AccessDenied,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}

impl SearchKnowledgeError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::AccessDenied => "search_knowledge.access_denied",
            Self::IndexStale => "search_knowledge.index_stale",
            Self::StorageUnavailable => "search_knowledge.storage_unavailable",
            Self::CorruptedProjection => "search_knowledge.corrupted_projection",
        }
    }

    fn from_port_error(error: KnowledgeSearchPortError) -> Self {
        match error {
            KnowledgeSearchPortError::AccessDenied => Self::AccessDenied,
            KnowledgeSearchPortError::IndexStale => Self::IndexStale,
            KnowledgeSearchPortError::StorageUnavailable => Self::StorageUnavailable,
            KnowledgeSearchPortError::CorruptedProjection => Self::CorruptedProjection,
        }
    }
}
