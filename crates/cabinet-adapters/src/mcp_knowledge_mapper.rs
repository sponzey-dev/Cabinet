use cabinet_core::public_knowledge_schema::PublicKnowledgeError;
use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_ports::knowledge_related::KnowledgeRelatedRequest;
use cabinet_ports::knowledge_search::{
    KnowledgeResourceHandle, KnowledgeSearchCursor, KnowledgeSearchQuery, KnowledgeSourceKind,
};
use cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeInput;
use cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeInput;
use cabinet_usecases::search_knowledge::SearchKnowledgeInput;

/// Untrusted MCP search arguments. Actor, workspace and scopes are deliberately absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSearchArguments {
    text: String,
    sources: Vec<String>,
    limit: usize,
    cursor: Option<String>,
}
impl McpSearchArguments {
    pub fn new(
        text: &str,
        sources: Vec<&str>,
        limit: usize,
        cursor: Option<&str>,
    ) -> Result<Self, McpKnowledgeMapperError> {
        if limit == 0 || limit > 100 || text.trim().is_empty() || sources.is_empty() {
            return Err(McpKnowledgeMapperError::InvalidArguments);
        }
        Ok(Self {
            text: text.to_string(),
            sources: sources.into_iter().map(str::to_string).collect(),
            limit,
            cursor: cursor.map(str::to_string),
        })
    }
}
/// Untrusted MCP read arguments; only an opaque handle is supported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpReadArguments {
    resource: String,
}

/// Untrusted MCP related-knowledge arguments; authority remains outside the payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpRelatedArguments {
    resource: String,
    limit: usize,
}
impl McpRelatedArguments {
    pub fn new(resource: &str, limit: usize) -> Result<Self, McpKnowledgeMapperError> {
        let resource = KnowledgeResourceHandle::new(resource)
            .map_err(|_| McpKnowledgeMapperError::InvalidArguments)?;
        KnowledgeRelatedRequest::new(resource.clone(), limit)
            .map_err(|_| McpKnowledgeMapperError::InvalidArguments)?;
        Ok(Self {
            resource: resource.as_str().to_string(),
            limit,
        })
    }
}
impl McpReadArguments {
    pub fn new(resource: &str) -> Result<Self, McpKnowledgeMapperError> {
        KnowledgeResourceHandle::new(resource)
            .map_err(|_| McpKnowledgeMapperError::InvalidArguments)?;
        Ok(Self {
            resource: resource.to_string(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct McpKnowledgeMapper;
impl McpKnowledgeMapper {
    pub const fn new() -> Self {
        Self
    }
    pub fn map_search(
        &self,
        context: TrustedAccessContext,
        arguments: McpSearchArguments,
    ) -> Result<SearchKnowledgeInput, McpKnowledgeMapperError> {
        validate_mcp_audience(&context)?;
        let sources = arguments
            .sources
            .iter()
            .map(|source| {
                KnowledgeSourceKind::from_key(source)
                    .map_err(|_| McpKnowledgeMapperError::InvalidArguments)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let cursor = arguments
            .cursor
            .as_deref()
            .map(KnowledgeSearchCursor::new)
            .transpose()
            .map_err(|_| McpKnowledgeMapperError::InvalidArguments)?;
        let query = KnowledgeSearchQuery::new(&arguments.text, sources, arguments.limit, cursor)
            .map_err(|_| McpKnowledgeMapperError::InvalidArguments)?;
        Ok(SearchKnowledgeInput::new(context, query))
    }
    pub fn map_read(
        &self,
        context: TrustedAccessContext,
        arguments: McpReadArguments,
    ) -> Result<ReadCurrentKnowledgeInput, McpKnowledgeMapperError> {
        validate_mcp_audience(&context)?;
        let resource = KnowledgeResourceHandle::new(&arguments.resource)
            .map_err(|_| McpKnowledgeMapperError::InvalidArguments)?;
        Ok(ReadCurrentKnowledgeInput::new(context, resource))
    }
    pub fn map_related(
        &self,
        context: TrustedAccessContext,
        arguments: McpRelatedArguments,
    ) -> Result<ListRelatedKnowledgeInput, McpKnowledgeMapperError> {
        validate_mcp_audience(&context)?;
        let resource = KnowledgeResourceHandle::new(&arguments.resource)
            .map_err(|_| McpKnowledgeMapperError::InvalidArguments)?;
        let request = KnowledgeRelatedRequest::new(resource, arguments.limit)
            .map_err(|_| McpKnowledgeMapperError::InvalidArguments)?;
        Ok(ListRelatedKnowledgeInput::new(context, request))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpKnowledgeMapperError {
    InvalidArguments,
    InvalidAudience,
}
impl McpKnowledgeMapperError {
    pub const fn public_error(self) -> PublicKnowledgeError {
        match self {
            Self::InvalidArguments => PublicKnowledgeError::InvalidRequest,
            Self::InvalidAudience => PublicKnowledgeError::AccessDenied,
        }
    }
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidArguments => "mcp_knowledge_mapper.invalid_arguments",
            Self::InvalidAudience => "mcp_knowledge_mapper.invalid_audience",
        }
    }
}

fn validate_mcp_audience(context: &TrustedAccessContext) -> Result<(), McpKnowledgeMapperError> {
    if context.audience().as_str() == "mcp" {
        Ok(())
    } else {
        Err(McpKnowledgeMapperError::InvalidAudience)
    }
}
