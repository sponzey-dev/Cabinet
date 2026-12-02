//! Typed read-only MCP operation orchestration for tool and document-resource reads.

use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_domain::access_context::TrustedAccessContext;

use crate::{
    mcp_json_rpc_request::McpJsonRpcRequest,
    mcp_json_rpc_response::{McpJsonRpcErrorKind, McpJsonRpcSuccessResponse},
    mcp_knowledge_access_guard::{McpKnowledgeAccessGuard, McpKnowledgeAccessGuardError},
    mcp_knowledge_tool_arguments::{McpKnowledgeToolArguments, McpKnowledgeToolArgumentsError},
    mcp_knowledge_tool_executor::{
        McpKnowledgePorts, McpKnowledgeToolExecutor, McpKnowledgeToolExecutorError,
    },
    mcp_knowledge_tool_result_mapper::McpKnowledgeToolResultMapper,
    mcp_resources_discovery::{McpResourcesDiscovery, McpResourcesDiscoveryError},
    mcp_tool_call_request::{McpToolCallRequest, McpToolCallRequestError},
};

/// I/O-free read-only MCP operation dispatcher with injected current-knowledge ports.
pub struct McpKnowledgeOperationDispatcher<'a> {
    context: TrustedAccessContext,
    ports: McpKnowledgePorts<'a>,
    guard: Option<McpKnowledgeAccessGuard<'a>>,
}

impl<'a> McpKnowledgeOperationDispatcher<'a> {
    /// Creates one dispatcher from trusted authority and composition-owned port implementations.
    pub fn new(context: TrustedAccessContext, ports: McpKnowledgePorts<'a>) -> Self {
        Self {
            context,
            ports,
            guard: None,
        }
    }

    /// Adds the configured personal-local disclosure guard to this session dispatcher.
    pub fn with_access_guard(mut self, guard: McpKnowledgeAccessGuard<'a>) -> Self {
        self.guard = Some(guard);
        self
    }

    /// Executes one validated read-only tool call or document `resources/read` request.
    pub fn dispatch(
        &mut self,
        request: McpJsonRpcRequest,
    ) -> Result<McpJsonRpcSuccessResponse, McpKnowledgeOperationDispatcherError> {
        let id = request.id().clone();
        let arguments = match request.method() {
            "tools/call" => {
                let call = McpToolCallRequest::from_request(request).map_err(map_call_error)?;
                McpKnowledgeToolArguments::from_call(call).map_err(map_arguments_error)?
            }
            "resources/read" => map_resource_read(&request)?,
            "resources/list" | "resources/templates/list" => {
                return McpResourcesDiscovery::new()
                    .dispatch(request)
                    .map_err(map_resource_discovery_error)
            }
            _ => return Err(McpKnowledgeOperationDispatcherError::MethodNotFound),
        };
        let output = match self.guard.as_mut() {
            Some(guard) => guard
                .execute(self.context.clone(), arguments, &self.ports)
                .map_err(map_guard_error)?,
            None => McpKnowledgeToolExecutor::new()
                .execute(self.context.clone(), arguments, &self.ports)
                .map_err(map_execution_error)?,
        };
        Ok(McpJsonRpcSuccessResponse::new(
            id,
            McpKnowledgeToolResultMapper::new().map(output),
        ))
    }
}

fn map_resource_discovery_error(
    error: McpResourcesDiscoveryError,
) -> McpKnowledgeOperationDispatcherError {
    match error {
        McpResourcesDiscoveryError::UnsupportedMethod => {
            McpKnowledgeOperationDispatcherError::MethodNotFound
        }
        McpResourcesDiscoveryError::InvalidRequest => {
            McpKnowledgeOperationDispatcherError::InvalidParams
        }
    }
}

/// Fixed, payload-free outcomes for `tools/call` before JSON-RPC response rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpKnowledgeOperationDispatcherError {
    MethodNotFound,
    InvalidParams,
    AccessDenied,
    NotFound,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}

impl McpKnowledgeOperationDispatcherError {
    /// Converts internal execution categories to the existing payload-free JSON-RPC catalog.
    pub(crate) const fn json_rpc_error_kind(self) -> McpJsonRpcErrorKind {
        match self {
            Self::MethodNotFound => McpJsonRpcErrorKind::MethodNotFound,
            Self::InvalidParams => McpJsonRpcErrorKind::InvalidParams,
            Self::AccessDenied
            | Self::NotFound
            | Self::IndexStale
            | Self::StorageUnavailable
            | Self::CorruptedProjection => McpJsonRpcErrorKind::InvalidRequest,
        }
    }
}

fn map_call_error(error: McpToolCallRequestError) -> McpKnowledgeOperationDispatcherError {
    match error {
        McpToolCallRequestError::UnsupportedMethod | McpToolCallRequestError::UnknownTool => {
            McpKnowledgeOperationDispatcherError::MethodNotFound
        }
        McpToolCallRequestError::InvalidArguments => {
            McpKnowledgeOperationDispatcherError::InvalidParams
        }
    }
}

fn map_arguments_error(_: McpKnowledgeToolArgumentsError) -> McpKnowledgeOperationDispatcherError {
    McpKnowledgeOperationDispatcherError::InvalidParams
}

fn map_resource_read(
    request: &McpJsonRpcRequest,
) -> Result<McpKnowledgeToolArguments, McpKnowledgeOperationDispatcherError> {
    let params = request
        .params()
        .filter(|params| {
            params
                .as_object()
                .is_some_and(|object| object.len() == 1 && object.contains_key("uri"))
        })
        .ok_or(McpKnowledgeOperationDispatcherError::InvalidParams)?;
    let uri = params
        .get("uri")
        .and_then(serde_json::Value::as_str)
        .filter(|uri| !uri.trim().is_empty())
        .ok_or(McpKnowledgeOperationDispatcherError::InvalidParams)?;
    let uri = V2PublicResourceUri::parse(uri)
        .map_err(|_| McpKnowledgeOperationDispatcherError::InvalidParams)?;
    if let Ok(resource) = uri.decode_for(V2PublicResourceKind::Document) {
        return Ok(McpKnowledgeToolArguments::ReadDocument(resource));
    }
    uri.decode_for(V2PublicResourceKind::Asset)
        .map(McpKnowledgeToolArguments::ReadAssetMetadata)
        .map_err(|_| McpKnowledgeOperationDispatcherError::InvalidParams)
}

fn map_execution_error(
    error: McpKnowledgeToolExecutorError,
) -> McpKnowledgeOperationDispatcherError {
    match error {
        McpKnowledgeToolExecutorError::AccessDenied => {
            McpKnowledgeOperationDispatcherError::AccessDenied
        }
        McpKnowledgeToolExecutorError::NotFound => McpKnowledgeOperationDispatcherError::NotFound,
        McpKnowledgeToolExecutorError::IndexStale => {
            McpKnowledgeOperationDispatcherError::IndexStale
        }
        McpKnowledgeToolExecutorError::StorageUnavailable => {
            McpKnowledgeOperationDispatcherError::StorageUnavailable
        }
        McpKnowledgeToolExecutorError::CorruptedProjection => {
            McpKnowledgeOperationDispatcherError::CorruptedProjection
        }
    }
}

fn map_guard_error(error: McpKnowledgeAccessGuardError) -> McpKnowledgeOperationDispatcherError {
    match error {
        McpKnowledgeAccessGuardError::Execution(error) => map_execution_error(error),
        McpKnowledgeAccessGuardError::RateLimited
        | McpKnowledgeAccessGuardError::RateLimitUnavailable
        | McpKnowledgeAccessGuardError::RateLimitCorrupted
        | McpKnowledgeAccessGuardError::AuditUnavailable
        | McpKnowledgeAccessGuardError::AuditCorrupted => {
            McpKnowledgeOperationDispatcherError::StorageUnavailable
        }
    }
}
