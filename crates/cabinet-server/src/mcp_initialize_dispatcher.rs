//! Bootstrap-only dispatcher for the MCP `initialize` request.

use serde_json::Value;

use crate::{
    mcp_capability_profile::McpCapabilityProfile, mcp_initialize_result::McpInitializeResult,
    mcp_json_rpc_request::McpJsonRpcRequest, mcp_json_rpc_response::McpJsonRpcSuccessResponse,
};

/// Dispatches only the first, response-required MCP initialization request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpInitializeDispatcher {
    profile: McpCapabilityProfile,
}

impl McpInitializeDispatcher {
    /// Creates a dispatcher for one immutable supported capability profile.
    pub const fn new(profile: McpCapabilityProfile) -> Self {
        Self { profile }
    }

    /// Validates and answers one `initialize` request.
    pub fn dispatch(
        &self,
        request: McpJsonRpcRequest,
    ) -> Result<McpJsonRpcSuccessResponse, McpInitializeDispatcherError> {
        if request.method() != "initialize" {
            return Err(McpInitializeDispatcherError::UnsupportedMethod);
        }
        let params = request
            .params()
            .ok_or(McpInitializeDispatcherError::InvalidInitializeRequest)?;
        let version = params
            .get("protocolVersion")
            .and_then(Value::as_str)
            .ok_or(McpInitializeDispatcherError::InvalidInitializeRequest)?;
        if version != self.profile.protocol_version() {
            return Err(McpInitializeDispatcherError::UnsupportedProtocolVersion);
        }
        validate_required_client_fields(params)?;
        Ok(McpJsonRpcSuccessResponse::new(
            request.id().clone(),
            McpInitializeResult::from_profile(self.profile).as_json(),
        ))
    }
}

/// Stable reasons initialization cannot enter the MCP operation phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpInitializeDispatcherError {
    /// No initialize operation is available for this method name.
    UnsupportedMethod,
    /// Required initialize parameters were malformed or absent.
    InvalidInitializeRequest,
    /// The client requested a protocol revision this process does not support.
    UnsupportedProtocolVersion,
}

fn validate_required_client_fields(params: &Value) -> Result<(), McpInitializeDispatcherError> {
    if !params.get("capabilities").is_some_and(Value::is_object) {
        return Err(McpInitializeDispatcherError::InvalidInitializeRequest);
    }
    let Some(client_info) = params.get("clientInfo") else {
        return Err(McpInitializeDispatcherError::InvalidInitializeRequest);
    };
    let has_name = client_info
        .get("name")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty());
    let has_version = client_info
        .get("version")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty());
    if has_name && has_version {
        Ok(())
    } else {
        Err(McpInitializeDispatcherError::InvalidInitializeRequest)
    }
}
