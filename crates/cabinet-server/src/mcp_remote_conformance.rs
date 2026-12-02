//! Listener-free contract for a future remote MCP transport adapter.
//!
//! This is deliberately not a listener, route, credential parser, or authority mapper. A future
//! transport must explicitly compose those boundaries before it can use this fixed protocol view.

use crate::{mcp_capability_profile::McpCapabilityProfile, mcp_tool_registry::McpReadOnlyTool};

/// Immutable MCP surface a future remote adapter may conform to without changing current scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListenerFreeRemoteMcpConformance {
    profile: McpCapabilityProfile,
}

impl ListenerFreeRemoteMcpConformance {
    /// Returns the same fixed public protocol profile used by the bundled stdio session.
    pub const fn current() -> Self {
        Self {
            profile: McpCapabilityProfile::current(),
        }
    }

    pub const fn protocol_version(&self) -> &'static str {
        self.profile.protocol_version()
    }

    /// Reuses the closed bundled read-only registry rather than creating a remote variant.
    pub const fn tools(&self) -> &'static [McpReadOnlyTool] {
        crate::mcp_tool_registry::McpToolRegistry::new().tools()
    }

    pub const fn has_resources(&self) -> bool {
        self.profile.has_resources()
    }

    /// Binding a socket remains outside this conformance-only contract.
    pub const fn allows_listener(&self) -> bool {
        false
    }

    /// Transport credentials or remote identity cannot be inferred from protocol conformance.
    pub const fn allows_transport_authority(&self) -> bool {
        false
    }

    pub const fn has_prompts(&self) -> bool {
        self.profile.has_prompts()
    }

    pub const fn has_logging(&self) -> bool {
        self.profile.has_logging()
    }

    pub const fn has_tasks(&self) -> bool {
        self.profile.has_tasks()
    }

    /// The shared registry has no write operation variant.
    pub const fn allows_write_tools(&self) -> bool {
        false
    }
}
