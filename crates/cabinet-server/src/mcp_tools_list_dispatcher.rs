//! Dispatcher for the fixed one-page MCP `tools/list` response.

use crate::{
    mcp_json_rpc_request::McpJsonRpcRequest, mcp_json_rpc_response::McpJsonRpcSuccessResponse,
    mcp_tools_list_result::McpToolsListResult,
};

/// Dispatches the bundled server's fixed, non-paginated tool discovery operation.
#[derive(Debug, Clone, Copy, Default)]
pub struct McpToolsListDispatcher;

impl McpToolsListDispatcher {
    /// Creates the fixed tools-list dispatcher.
    pub const fn new() -> Self {
        Self
    }

    /// Responds to an exact `tools/list` request with no cursor or extra params.
    pub fn dispatch(
        &self,
        request: McpJsonRpcRequest,
    ) -> Result<McpJsonRpcSuccessResponse, McpToolsListDispatcherError> {
        if request.method() != "tools/list" {
            return Err(McpToolsListDispatcherError::UnsupportedMethod);
        }
        if request
            .params()
            .is_some_and(|params| !params.as_object().is_some_and(|params| params.is_empty()))
        {
            return Err(McpToolsListDispatcherError::InvalidToolsListRequest);
        }
        Ok(McpJsonRpcSuccessResponse::new(
            request.id().clone(),
            McpToolsListResult::new().as_json(),
        ))
    }
}

/// Stable reasons a tools-list request cannot use the fixed bundled registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpToolsListDispatcherError {
    /// No tools-list result is available for this method.
    UnsupportedMethod,
    /// Pagination and arbitrary arguments are not supported for this fixed list.
    InvalidToolsListRequest,
}
