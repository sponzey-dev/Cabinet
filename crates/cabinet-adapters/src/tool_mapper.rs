use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_domain::tool::{ToolExecutionRequest, ToolId, ToolOperation};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalToolKind {
    Mcp,
    PublicApi,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Untrusted protocol payload; authority is deliberately absent and supplied separately.
pub struct ExternalToolRequest {
    kind: ExternalToolKind,
    tool_id: String,
    operation_key: String,
}

impl ExternalToolRequest {
    pub fn new(kind: ExternalToolKind, tool_id: &str, operation_key: &str) -> Self {
        Self {
            kind,
            tool_id: tool_id.to_string(),
            operation_key: operation_key.to_string(),
        }
    }

    pub const fn kind(&self) -> ExternalToolKind {
        self.kind
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Maps protocol payload with authenticated authority into a tool usecase request.
pub struct ToolRequestMapper;

impl ToolRequestMapper {
    pub const fn new() -> Self {
        Self
    }

    pub fn map_request(
        &self,
        request: ExternalToolRequest,
        trusted_context: TrustedAccessContext,
    ) -> Result<ToolExecutionRequest, ToolMapperError> {
        let operation = parse_operation(&request.operation_key)?;
        ToolExecutionRequest::new(
            ToolId::new(&request.tool_id).map_err(ToolMapperError::from_tool_error)?,
            trusted_context.workspace().as_str(),
            trusted_context.actor().as_str(),
            operation,
            trusted_context.granted_scopes().to_vec(),
        )
        .map_err(ToolMapperError::from_tool_error)
    }
}

impl Default for ToolRequestMapper {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolMapperError {
    UnknownOperation,
    InvalidRequest,
}

impl ToolMapperError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnknownOperation => "tool_mapper.unknown_operation",
            Self::InvalidRequest => "tool_mapper.invalid_request",
        }
    }

    const fn from_tool_error(_error: cabinet_domain::tool::ToolError) -> Self {
        Self::InvalidRequest
    }
}

fn parse_operation(value: &str) -> Result<ToolOperation, ToolMapperError> {
    match value {
        "read_current_document" => Ok(ToolOperation::ReadCurrentDocument),
        "search_retrieval" => Ok(ToolOperation::SearchRetrieval),
        "query_graph" => Ok(ToolOperation::QueryGraph),
        "read_canvas" => Ok(ToolOperation::ReadCanvas),
        "create_ai_answer_job" => Ok(ToolOperation::CreateAiAnswerJob),
        "create_draft_suggestion" => Ok(ToolOperation::CreateDraftSuggestion),
        _ => Err(ToolMapperError::UnknownOperation),
    }
}
