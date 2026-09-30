//! JSON-RPC 2.0 success response rendering for MCP transport adapters.

use serde_json::{json, Value};

/// A validated JSON-RPC request identifier safe to echo in a response.
#[derive(Debug, Clone, PartialEq)]
pub struct McpJsonRpcRequestId(Value);

impl McpJsonRpcRequestId {
    /// Validates a JSON-RPC identifier (string, number, or null).
    pub fn from_json(value: Value) -> Result<Self, McpJsonRpcRequestIdError> {
        if value.is_string() || value.is_number() || value.is_null() {
            Ok(Self(value))
        } else {
            Err(McpJsonRpcRequestIdError::InvalidId)
        }
    }

    /// Returns the ID in its JSON representation for response correlation.
    pub fn as_json(&self) -> Value {
        self.0.clone()
    }
}

/// A stable reason a request identifier cannot be echoed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpJsonRpcRequestIdError {
    /// JSON-RPC IDs must be a string, number, or null.
    InvalidId,
}

/// A JSON-RPC 2.0 response containing a successful result and no error object.
#[derive(Debug, Clone, PartialEq)]
pub struct McpJsonRpcSuccessResponse {
    id: McpJsonRpcRequestId,
    result: Value,
}

impl McpJsonRpcSuccessResponse {
    /// Creates one successful response from a validated request ID and safe result.
    pub fn new(id: McpJsonRpcRequestId, result: Value) -> Self {
        Self { id, result }
    }

    /// Renders the complete JSON-RPC success envelope.
    pub fn as_json(&self) -> Value {
        json!({
            "jsonrpc": "2.0",
            "id": self.id.as_json(),
            "result": self.result,
        })
    }
}

/// Public-safe JSON-RPC failure categories used by the MCP transport adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpJsonRpcErrorKind {
    /// The inbound JSON-RPC request was malformed.
    InvalidRequest,
    /// The method is not offered by the bundled MCP server.
    MethodNotFound,
    /// Method parameters do not satisfy the fixed public contract.
    InvalidParams,
    /// The client requested an MCP protocol revision this server does not support.
    UnsupportedProtocolVersion,
}

impl McpJsonRpcErrorKind {
    const fn code(self) -> i32 {
        match self {
            Self::InvalidRequest => -32600,
            Self::MethodNotFound => -32601,
            Self::InvalidParams | Self::UnsupportedProtocolVersion => -32602,
        }
    }

    const fn message(self) -> &'static str {
        match self {
            Self::InvalidRequest => "Invalid Request",
            Self::MethodNotFound => "Method not found",
            Self::InvalidParams => "Invalid params",
            Self::UnsupportedProtocolVersion => "Unsupported protocol version",
        }
    }
}

/// A JSON-RPC 2.0 error response with no result or untrusted error detail.
#[derive(Debug, Clone, PartialEq)]
pub struct McpJsonRpcErrorResponse {
    id: Option<McpJsonRpcRequestId>,
    kind: McpJsonRpcErrorKind,
}

impl McpJsonRpcErrorResponse {
    /// Creates a safe JSON-RPC error response.
    pub fn new(id: Option<McpJsonRpcRequestId>, kind: McpJsonRpcErrorKind) -> Self {
        Self { id, kind }
    }

    /// Renders the complete JSON-RPC error envelope without arbitrary `data`.
    pub fn as_json(&self) -> Value {
        json!({
            "jsonrpc": "2.0",
            "id": self.id.as_ref().map(McpJsonRpcRequestId::as_json).unwrap_or(Value::Null),
            "error": {
                "code": self.kind.code(),
                "message": self.kind.message(),
            },
        })
    }
}
