//! Safe JSON result mapper for a successful MCP `initialize` request.

use serde_json::{json, Value};

use crate::mcp_capability_profile::McpCapabilityProfile;

/// Result payload for a successful MCP initialization, before JSON-RPC wrapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpInitializeResult {
    profile: McpCapabilityProfile,
}

impl McpInitializeResult {
    /// Creates the result payload from the fixed bundled capability profile.
    pub const fn from_profile(profile: McpCapabilityProfile) -> Self {
        Self { profile }
    }

    /// Renders the standard result object without a JSON-RPC response envelope.
    pub fn as_json(&self) -> Value {
        json!({
            "protocolVersion": self.profile.protocol_version(),
            "capabilities": {
                "tools": {
                    "listChanged": self.profile.tools_list_changed(),
                },
                "resources": {
                    "subscribe": self.profile.resources_subscribe(),
                    "listChanged": self.profile.resources_list_changed(),
                },
            },
            "serverInfo": {
                "name": "sponzey-cabinet",
                "version": env!("CARGO_PKG_VERSION"),
            },
        })
    }
}
