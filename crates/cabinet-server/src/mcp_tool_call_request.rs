//! Typed decoder for a fixed read-only MCP `tools/call` request.

use serde_json::Value;

use crate::{
    mcp_json_rpc_request::McpJsonRpcRequest,
    mcp_tool_registry::{McpReadOnlyTool, McpToolRegistry},
};

/// A fixed read-only tool selection with arguments visible only to server mappers.
#[derive(Debug, Clone, PartialEq)]
pub struct McpToolCallRequest {
    tool: McpReadOnlyTool,
    arguments: Value,
}

impl McpToolCallRequest {
    /// Decodes one response-required MCP `tools/call` request.
    pub fn from_request(request: McpJsonRpcRequest) -> Result<Self, McpToolCallRequestError> {
        if request.method() != "tools/call" {
            return Err(McpToolCallRequestError::UnsupportedMethod);
        }
        let params = request
            .params()
            .ok_or(McpToolCallRequestError::InvalidArguments)?;
        let name = params
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .ok_or(McpToolCallRequestError::InvalidArguments)?;
        let tool = McpToolRegistry::new()
            .lookup(name)
            .ok_or(McpToolCallRequestError::UnknownTool)?;
        let arguments = params
            .get("arguments")
            .filter(|arguments| arguments.is_object())
            .cloned()
            .ok_or(McpToolCallRequestError::InvalidArguments)?;
        Ok(Self { tool, arguments })
    }

    /// Returns the closed read-only tool selected by this request.
    pub const fn tool(&self) -> McpReadOnlyTool {
        self.tool
    }

    /// Returns raw object arguments only to adjacent server method mappers.
    pub(crate) fn arguments(&self) -> &Value {
        &self.arguments
    }
}

/// Stable reasons a call cannot enter a fixed MCP tool implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpToolCallRequestError {
    /// The JSON-RPC method is not `tools/call`.
    UnsupportedMethod,
    /// The fixed read-only registry does not contain the requested name.
    UnknownTool,
    /// Required method params or arguments are absent or malformed.
    InvalidArguments,
}
