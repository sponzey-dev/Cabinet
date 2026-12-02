//! Closed registry for the bundled read-only MCP tool surface.
//!
//! This module deliberately owns names only. JSON-RPC dispatch, capability
//! checks, and use-case execution remain separate transport and composition
//! concerns.

/// One of the bundled MCP tools that may query local knowledge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpReadOnlyTool {
    /// Searches current local knowledge using the safe public search contract.
    SearchKnowledge,
    /// Reads one current document using an opaque public handle.
    ReadDocument,
    /// Lists safe current relations for one opaque public handle.
    ListRelated,
    /// Lists bounded recent changes in current local knowledge.
    GetRecentChanges,
}

impl McpReadOnlyTool {
    /// Returns the stable public MCP method name for this tool.
    pub const fn name(self) -> &'static str {
        match self {
            Self::SearchKnowledge => "cabinet.search_knowledge",
            Self::ReadDocument => "cabinet.read_document",
            Self::ListRelated => "cabinet.list_related",
            Self::GetRecentChanges => "cabinet.get_recent_changes",
        }
    }
}

/// Closed, transport-free registry for the bundled MCP read-only tools.
#[derive(Debug, Clone, Copy, Default)]
pub struct McpToolRegistry;

impl McpToolRegistry {
    const TOOLS: [McpReadOnlyTool; 4] = [
        McpReadOnlyTool::SearchKnowledge,
        McpReadOnlyTool::ReadDocument,
        McpReadOnlyTool::ListRelated,
        McpReadOnlyTool::GetRecentChanges,
    ];

    /// Creates the fixed bundled registry.
    pub const fn new() -> Self {
        Self
    }

    /// Returns every public tool in deterministic presentation order.
    pub const fn tools(&self) -> &'static [McpReadOnlyTool] {
        &Self::TOOLS
    }

    /// Resolves an exact public name, rejecting unknown and write-capable names.
    pub fn lookup(&self, name: &str) -> Option<McpReadOnlyTool> {
        Self::TOOLS.into_iter().find(|tool| tool.name() == name)
    }
}
