//! JSON-RPC 2.0 envelope validation for an already bounded MCP stdio line.
//!
//! Dispatch, method authorization, and every side effect remain outside this
//! adapter boundary.

use serde_json::Value;

use crate::mcp_stdio_line::McpStdioLine;

/// A parsed JSON-RPC 2.0 object whose raw payload remains encapsulated.
#[derive(Debug, Clone)]
pub struct McpJsonRpcEnvelope {
    value: Value,
}

impl McpJsonRpcEnvelope {
    /// Parses a single validated transport line as a JSON-RPC 2.0 object.
    pub fn parse(line: McpStdioLine) -> Result<Self, McpJsonRpcEnvelopeError> {
        let value: Value = serde_json::from_str(line.as_str())
            .map_err(|_| McpJsonRpcEnvelopeError::InvalidJson)?;
        if !value.is_object() {
            return Err(McpJsonRpcEnvelopeError::NotObject);
        }
        if value.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
            return Err(McpJsonRpcEnvelopeError::UnsupportedVersion);
        }
        Ok(Self { value })
    }

    /// Returns the candidate method when the envelope represents a request or notification.
    pub fn method(&self) -> Option<&str> {
        self.value.get("method").and_then(Value::as_str)
    }

    /// Exposes the parsed object only to adjacent server adapter mappers.
    pub(crate) fn value(&self) -> &Value {
        &self.value
    }
}

/// Stable reasons an inbound payload cannot enter MCP method dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpJsonRpcEnvelopeError {
    /// The line did not contain valid JSON.
    InvalidJson,
    /// JSON was valid but was not an object message.
    NotObject,
    /// The JSON-RPC version was missing or unsupported.
    UnsupportedVersion,
}
