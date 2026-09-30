//! Deterministic MCP `tools/list` result for the fixed read-only registry.

use cabinet_ports::{
    knowledge_recent_changes::MAX_KNOWLEDGE_RECENT_CHANGES_LIMIT,
    knowledge_related::MAX_KNOWLEDGE_RELATED_LIMIT, knowledge_search::MAX_KNOWLEDGE_SEARCH_LIMIT,
};
use serde_json::{json, Value};

use crate::mcp_tool_registry::{McpReadOnlyTool, McpToolRegistry};

const DOCUMENT_URI_PATTERN: &str = "^cabinet://knowledge/v2/document/[0-9a-f]+$";

/// Safe result payload for MCP tool discovery.
#[derive(Debug, Clone, Copy, Default)]
pub struct McpToolsListResult;

impl McpToolsListResult {
    /// Creates the deterministic result for the bundled registry.
    pub const fn new() -> Self {
        Self
    }

    /// Renders each fixed read-only tool with its bounded input schema.
    pub fn as_json(&self) -> Value {
        let registry = McpToolRegistry::new();
        json!({
            "tools": registry.tools().iter().map(|tool| definition(*tool)).collect::<Vec<_>>(),
        })
    }
}

fn definition(tool: McpReadOnlyTool) -> Value {
    match tool {
        McpReadOnlyTool::SearchKnowledge => json!({
            "name": tool.name(),
            "description": "Searches current local knowledge.",
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "required": ["text", "sources"],
                "properties": {
                    "text": {"type": "string", "minLength": 1},
                    "sources": {
                        "type": "array",
                        "minItems": 1,
                        "items": {"type": "string", "enum": ["document", "asset_metadata"]},
                    },
                    "limit": {"type": "integer", "minimum": 1, "maximum": MAX_KNOWLEDGE_SEARCH_LIMIT},
                    "cursor": {"type": "string", "maxLength": 256},
                },
            },
        }),
        McpReadOnlyTool::ReadDocument => json!({
            "name": tool.name(),
            "description": "Reads one current Markdown document by public URI.",
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "required": ["uri"],
                "properties": {
                    "uri": {"type": "string", "pattern": DOCUMENT_URI_PATTERN},
                },
            },
        }),
        McpReadOnlyTool::ListRelated => json!({
            "name": tool.name(),
            "description": "Lists current document relations by public URI.",
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "required": ["uri", "limit"],
                "properties": {
                    "uri": {"type": "string", "pattern": DOCUMENT_URI_PATTERN},
                    "limit": {"type": "integer", "minimum": 1, "maximum": MAX_KNOWLEDGE_RELATED_LIMIT},
                },
            },
        }),
        McpReadOnlyTool::GetRecentChanges => json!({
            "name": tool.name(),
            "description": "Lists bounded current knowledge changes.",
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "limit": {"type": "integer", "minimum": 1, "maximum": MAX_KNOWLEDGE_RECENT_CHANGES_LIMIT},
                    "cursor": {"type": "string", "maxLength": 256},
                },
            },
        }),
    }
}
