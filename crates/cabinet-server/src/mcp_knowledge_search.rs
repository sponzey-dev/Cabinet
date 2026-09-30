use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_ports::knowledge_search::KnowledgeSearchPort;
use cabinet_usecases::search_knowledge::{SearchKnowledgeInput, SearchKnowledgeUsecase};

use crate::v1_knowledge_search::{
    V1KnowledgeSearchError, V1KnowledgeSearchRequest, V1KnowledgeSearchResponse,
    V1KnowledgeSearchSource,
};

/// In-process MCP search tool adapter. Transport bootstrap supplies its trusted context.
#[derive(Debug, Clone, Copy, Default)]
pub struct McpKnowledgeSearchTool;
impl McpKnowledgeSearchTool {
    pub const fn new() -> Self {
        Self
    }
    pub fn request(
        text: &str,
        sources: Vec<V1KnowledgeSearchSource>,
        limit: usize,
        cursor: Option<&str>,
    ) -> Result<V1KnowledgeSearchRequest, V1KnowledgeSearchError> {
        V1KnowledgeSearchRequest::new(text, sources, limit, cursor)
    }
    pub fn execute(
        self,
        context: TrustedAccessContext,
        request: V1KnowledgeSearchRequest,
        port: &impl KnowledgeSearchPort,
    ) -> Result<V1KnowledgeSearchResponse, V1KnowledgeSearchError> {
        if context.audience().as_str() != "mcp" {
            return Err(V1KnowledgeSearchError::AccessDenied);
        }
        let output = SearchKnowledgeUsecase::new()
            .execute(
                SearchKnowledgeInput::new(context, request.into_query()),
                port,
            )
            .map_err(|error| match error {
                cabinet_usecases::search_knowledge::SearchKnowledgeError::AccessDenied => {
                    V1KnowledgeSearchError::AccessDenied
                }
                cabinet_usecases::search_knowledge::SearchKnowledgeError::IndexStale => {
                    V1KnowledgeSearchError::IndexStale
                }
                cabinet_usecases::search_knowledge::SearchKnowledgeError::StorageUnavailable => {
                    V1KnowledgeSearchError::StorageUnavailable
                }
                cabinet_usecases::search_knowledge::SearchKnowledgeError::CorruptedProjection => {
                    V1KnowledgeSearchError::CorruptedProjection
                }
            })?;
        let page = output.page();
        // Reuse the public-safe response contract by mapping through the v1 mapper's schema shape.
        Ok(V1KnowledgeSearchResponse::from_page(page))
    }
}
