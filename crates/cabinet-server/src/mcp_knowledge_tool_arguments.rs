//! Semantic argument mapper from fixed MCP tool calls to common knowledge values.

use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_ports::{
    knowledge_recent_changes::{KnowledgeRecentChangesCursor, KnowledgeRecentChangesRequest},
    knowledge_related::KnowledgeRelatedRequest,
    knowledge_search::{
        KnowledgeResourceHandle, KnowledgeSearchCursor, KnowledgeSearchQuery, KnowledgeSourceKind,
    },
};
use serde_json::Value;

use crate::{mcp_tool_call_request::McpToolCallRequest, mcp_tool_registry::McpReadOnlyTool};

const DEFAULT_LIMIT: usize = 20;

/// Typed common knowledge inputs decoded from one fixed MCP tool call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpKnowledgeToolArguments {
    Search(KnowledgeSearchQuery),
    ReadDocument(KnowledgeResourceHandle),
    ReadAssetMetadata(KnowledgeResourceHandle),
    ListRelated(KnowledgeRelatedRequest),
    GetRecentChanges(KnowledgeRecentChangesRequest),
}

impl McpKnowledgeToolArguments {
    /// Validates a fixed tool's untrusted JSON object into port-level input values.
    pub fn from_call(call: McpToolCallRequest) -> Result<Self, McpKnowledgeToolArgumentsError> {
        match call.tool() {
            McpReadOnlyTool::SearchKnowledge => map_search(call.arguments()),
            McpReadOnlyTool::ReadDocument => map_document(call.arguments()).map(Self::ReadDocument),
            McpReadOnlyTool::ListRelated => map_related(call.arguments()),
            McpReadOnlyTool::GetRecentChanges => map_recent(call.arguments()),
        }
    }

    /// Returns the current document resource for document-only operations.
    pub fn resource(&self) -> Option<&KnowledgeResourceHandle> {
        match self {
            Self::ReadDocument(resource) | Self::ReadAssetMetadata(resource) => Some(resource),
            Self::ListRelated(request) => Some(request.resource()),
            Self::Search(_) | Self::GetRecentChanges(_) => None,
        }
    }
}

/// Stable public-safe failure for any malformed MCP tool argument object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpKnowledgeToolArgumentsError {
    InvalidArguments,
}

fn map_search(args: &Value) -> Result<McpKnowledgeToolArguments, McpKnowledgeToolArgumentsError> {
    allow_only(args, &["text", "sources", "limit", "cursor"])?;
    let text = string(args, "text")?;
    let source_values = args
        .get("sources")
        .and_then(Value::as_array)
        .ok_or(McpKnowledgeToolArgumentsError::InvalidArguments)?;
    let sources = source_values
        .iter()
        .map(|value| {
            let source = value
                .as_str()
                .ok_or(McpKnowledgeToolArgumentsError::InvalidArguments)?;
            KnowledgeSourceKind::from_key(source)
                .map_err(|_| McpKnowledgeToolArgumentsError::InvalidArguments)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let limit = limit(args)?;
    let cursor = optional_string(args, "cursor")?
        .map(KnowledgeSearchCursor::new)
        .transpose()
        .map_err(|_| McpKnowledgeToolArgumentsError::InvalidArguments)?;
    KnowledgeSearchQuery::new(text, sources, limit, cursor)
        .map(McpKnowledgeToolArguments::Search)
        .map_err(|_| McpKnowledgeToolArgumentsError::InvalidArguments)
}

fn map_document(args: &Value) -> Result<KnowledgeResourceHandle, McpKnowledgeToolArgumentsError> {
    allow_only(args, &["uri"])?;
    V2PublicResourceUri::parse(string(args, "uri")?)
        .and_then(|uri| uri.decode_for(V2PublicResourceKind::Document))
        .map_err(|_| McpKnowledgeToolArgumentsError::InvalidArguments)
}

fn map_related(args: &Value) -> Result<McpKnowledgeToolArguments, McpKnowledgeToolArgumentsError> {
    allow_only(args, &["uri", "limit"])?;
    let resource = map_document_uri(string(args, "uri")?)?;
    let limit = required_limit(args)?;
    KnowledgeRelatedRequest::new(resource, limit)
        .map(McpKnowledgeToolArguments::ListRelated)
        .map_err(|_| McpKnowledgeToolArgumentsError::InvalidArguments)
}

fn map_recent(args: &Value) -> Result<McpKnowledgeToolArguments, McpKnowledgeToolArgumentsError> {
    allow_only(args, &["limit", "cursor"])?;
    let cursor = optional_string(args, "cursor")?
        .map(KnowledgeRecentChangesCursor::new)
        .transpose()
        .map_err(|_| McpKnowledgeToolArgumentsError::InvalidArguments)?;
    KnowledgeRecentChangesRequest::new(limit(args)?, cursor)
        .map(McpKnowledgeToolArguments::GetRecentChanges)
        .map_err(|_| McpKnowledgeToolArgumentsError::InvalidArguments)
}

fn map_document_uri(
    value: &str,
) -> Result<KnowledgeResourceHandle, McpKnowledgeToolArgumentsError> {
    V2PublicResourceUri::parse(value)
        .and_then(|uri| uri.decode_for(V2PublicResourceKind::Document))
        .map_err(|_| McpKnowledgeToolArgumentsError::InvalidArguments)
}
fn allow_only(args: &Value, keys: &[&str]) -> Result<(), McpKnowledgeToolArgumentsError> {
    args.as_object()
        .filter(|object| object.keys().all(|key| keys.contains(&key.as_str())))
        .map(|_| ())
        .ok_or(McpKnowledgeToolArgumentsError::InvalidArguments)
}
fn string<'a>(args: &'a Value, key: &str) -> Result<&'a str, McpKnowledgeToolArgumentsError> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or(McpKnowledgeToolArgumentsError::InvalidArguments)
}
fn optional_string<'a>(
    args: &'a Value,
    key: &str,
) -> Result<Option<&'a str>, McpKnowledgeToolArgumentsError> {
    args.get(key)
        .map(|value| {
            value
                .as_str()
                .ok_or(McpKnowledgeToolArgumentsError::InvalidArguments)
        })
        .transpose()
}
fn limit(args: &Value) -> Result<usize, McpKnowledgeToolArgumentsError> {
    args.get("limit")
        .map(|value| {
            value
                .as_u64()
                .and_then(|value| usize::try_from(value).ok())
                .ok_or(McpKnowledgeToolArgumentsError::InvalidArguments)
        })
        .transpose()
        .map(|value| value.unwrap_or(DEFAULT_LIMIT))
}
fn required_limit(args: &Value) -> Result<usize, McpKnowledgeToolArgumentsError> {
    args.get("limit")
        .ok_or(McpKnowledgeToolArgumentsError::InvalidArguments)?;
    limit(args)
}
