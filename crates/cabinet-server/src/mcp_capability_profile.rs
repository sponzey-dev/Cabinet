//! Fixed initialize capability profile for the bundled read-only MCP server.

/// Immutable capability declaration for the supported MCP protocol revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpCapabilityProfile;

impl McpCapabilityProfile {
    /// The newest MCP revision intentionally supported by the bundled server.
    pub const PROTOCOL_VERSION: &'static str = "2025-11-25";

    /// Returns the fixed profile used in every successful initialization.
    pub const fn current() -> Self {
        Self
    }

    /// Returns the MCP protocol revision selected by this server.
    pub const fn protocol_version(&self) -> &'static str {
        Self::PROTOCOL_VERSION
    }

    /// The bundled server offers the fixed read-only tool registry.
    pub const fn has_tools(&self) -> bool {
        true
    }

    /// The bundled server offers current document and asset resources.
    pub const fn has_resources(&self) -> bool {
        true
    }

    /// Tool availability never changes during one bundled server process.
    pub const fn tools_list_changed(&self) -> bool {
        false
    }

    /// Resource availability is not broadcast as a mutable list.
    pub const fn resources_list_changed(&self) -> bool {
        false
    }

    /// Resource subscriptions are outside the personal-local read-only scope.
    pub const fn resources_subscribe(&self) -> bool {
        false
    }

    /// Prompt templates are not provided.
    pub const fn has_prompts(&self) -> bool {
        false
    }

    /// Server-to-client logging messages are not provided.
    pub const fn has_logging(&self) -> bool {
        false
    }

    /// Argument completion is not provided.
    pub const fn has_completions(&self) -> bool {
        false
    }

    /// Long-running task operations are not provided.
    pub const fn has_tasks(&self) -> bool {
        false
    }

    /// No non-standard capability extensions are advertised.
    pub const fn has_experimental_extensions(&self) -> bool {
        false
    }
}
