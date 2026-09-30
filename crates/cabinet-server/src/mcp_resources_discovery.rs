//! Static, non-enumerating MCP resource discovery for the bundled local server.

use serde_json::{json, Value};

use crate::{
    mcp_json_rpc_request::McpJsonRpcRequest, mcp_json_rpc_response::McpJsonRpcSuccessResponse,
};

/// Dispatches the fixed resource list and resource-template list without storage access.
#[derive(Debug, Clone, Copy, Default)]
pub struct McpResourcesDiscovery;

impl McpResourcesDiscovery {
    /// Creates the static resource discovery dispatcher.
    pub const fn new() -> Self {
        Self
    }

    /// Responds to one exact discovery method with no pagination or arbitrary parameters.
    pub fn dispatch(
        &self,
        request: McpJsonRpcRequest,
    ) -> Result<McpJsonRpcSuccessResponse, McpResourcesDiscoveryError> {
        if request
            .params()
            .is_some_and(|params| !params.as_object().is_some_and(|params| params.is_empty()))
        {
            return Err(McpResourcesDiscoveryError::InvalidRequest);
        }
        let result = match request.method() {
            "resources/list" => json!({"resources": []}),
            "resources/templates/list" => templates(),
            _ => return Err(McpResourcesDiscoveryError::UnsupportedMethod),
        };
        Ok(McpJsonRpcSuccessResponse::new(request.id().clone(), result))
    }
}

fn templates() -> Value {
    json!({"resourceTemplates": [
        {"uriTemplate":"cabinet://knowledge/v2/document/{opaque}", "name":"Current document", "mimeType":"text/markdown"},
        {"uriTemplate":"cabinet://knowledge/v2/asset/{opaque}", "name":"Current asset metadata", "mimeType":"application/json"}
    ]})
}

/// Fixed discovery failure categories that contain no storage or request payload detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpResourcesDiscoveryError {
    UnsupportedMethod,
    InvalidRequest,
}
