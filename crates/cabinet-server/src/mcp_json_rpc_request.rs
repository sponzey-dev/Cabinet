//! Decoder for response-required MCP JSON-RPC requests.

use serde_json::Value;

use crate::{
    mcp_json_rpc_envelope::McpJsonRpcEnvelope,
    mcp_json_rpc_response::{McpJsonRpcRequestId, McpJsonRpcRequestIdError},
};

/// A validated inbound MCP request ready for method-specific decoding.
#[derive(Debug, Clone, PartialEq)]
pub struct McpJsonRpcRequest {
    id: McpJsonRpcRequestId,
    method: String,
    params: Option<Value>,
}

impl McpJsonRpcRequest {
    /// Decodes an object into a request that requires a JSON-RPC response.
    pub fn from_envelope(envelope: McpJsonRpcEnvelope) -> Result<Self, McpJsonRpcRequestError> {
        let value = envelope.value();
        let method = value
            .get("method")
            .and_then(Value::as_str)
            .filter(|method| !method.trim().is_empty())
            .ok_or(McpJsonRpcRequestError::InvalidMethod)?;
        let id = value
            .get("id")
            .ok_or(McpJsonRpcRequestError::Notification)
            .and_then(|id| {
                McpJsonRpcRequestId::from_json(id.clone()).map_err(McpJsonRpcRequestError::from)
            })?;
        let params = value.get("params").cloned();
        if params.as_ref().is_some_and(|params| !params.is_object()) {
            return Err(McpJsonRpcRequestError::InvalidParams);
        }
        Ok(Self {
            id,
            method: method.to_string(),
            params,
        })
    }

    /// Returns the exact request method selected by the client.
    pub fn method(&self) -> &str {
        &self.method
    }

    /// Returns the validated JSON-RPC request identifier.
    pub fn id(&self) -> &McpJsonRpcRequestId {
        &self.id
    }

    /// Returns untrusted params only to method-specific server adapters.
    pub(crate) fn params(&self) -> Option<&Value> {
        self.params.as_ref()
    }
}

/// Stable reasons an inbound envelope is not a response-required MCP request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpJsonRpcRequestError {
    /// The message is a notification with no request identifier.
    Notification,
    /// The method was missing, non-string, or blank.
    InvalidMethod,
    /// The request identifier was not scalar or null.
    InvalidId,
    /// MCP request params must be a JSON object when supplied.
    InvalidParams,
}

impl From<McpJsonRpcRequestIdError> for McpJsonRpcRequestError {
    fn from(_: McpJsonRpcRequestIdError) -> Self {
        Self::InvalidId
    }
}
