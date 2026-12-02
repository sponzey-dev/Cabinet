//! Safe MCP result and resource-link mapper for shared knowledge usecase output.

use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_ports::{
    knowledge_recent_changes::{KnowledgeChangeKind, KnowledgeRecentChangeSourceKind},
    knowledge_related::KnowledgeRelationKind,
    knowledge_search::KnowledgeSourceKind,
};
use serde_json::{json, Value};

use crate::mcp_knowledge_tool_executor::McpKnowledgeToolExecution;

#[derive(Debug, Clone, Copy, Default)]
pub struct McpKnowledgeToolResultMapper;
impl McpKnowledgeToolResultMapper {
    pub const fn new() -> Self {
        Self
    }
    pub fn map(&self, output: McpKnowledgeToolExecution) -> Value {
        match output {
            McpKnowledgeToolExecution::Search(page) => {
                json!({"content": page.results().iter().map(|item| link(item.title().as_str(), uri(kind(item.source_kind()), item.resource()))).collect::<Vec<_>>(), "structuredContent": {"items": page.results().iter().map(|item| json!({"resource": uri(kind(item.source_kind()), item.resource()), "title": item.title().as_str(), "snippet": item.snippet().as_str(), "citation": item.citation().as_str(), "source": source(item.source_kind()), "source_revision": item.source_revision().as_str()})).collect::<Vec<_>>(), "source_revision": page.source_revision().as_str(), "next_cursor": page.next_cursor().map(|cursor| cursor.as_str())}})
            }
            McpKnowledgeToolExecution::ReadDocument(document) => {
                let resource = uri(V2PublicResourceKind::Document, document.resource());
                json!({"content": [{"type":"resource", "resource":{"uri":resource, "mimeType":"text/markdown", "text":document.markdown().as_str()}}], "structuredContent":{"resource":uri(V2PublicResourceKind::Document, document.resource()), "title":document.title().as_str(), "markdown":document.markdown().as_str(), "source_revision":document.source_revision().as_str()}})
            }
            McpKnowledgeToolExecution::ReadAssetMetadata(asset) => {
                let resource = uri(V2PublicResourceKind::Asset, asset.resource());
                let metadata = json!({
                    "resource": resource,
                    "label": asset.label().as_str(),
                    "media_type": asset.media_type().as_str(),
                    "citation": asset.citation().as_str(),
                    "source_revision": asset.source_revision().as_str(),
                });
                json!({"content": [{"type":"resource", "resource":{"uri":metadata["resource"], "mimeType":"application/json", "text":metadata.to_string()}}], "structuredContent":metadata})
            }
            McpKnowledgeToolExecution::ListRelated(page) => {
                json!({"content": page.items().iter().map(|item| link(item.title().as_str(), uri(V2PublicResourceKind::Document, item.resource()))).collect::<Vec<_>>(), "structuredContent":{"items":page.items().iter().map(|item| json!({"resource":uri(V2PublicResourceKind::Document, item.resource()), "title":item.title().as_str(), "relation_kind":relation(item.kind())})).collect::<Vec<_>>(), "source_revision":page.source_revision().as_str()}})
            }
            McpKnowledgeToolExecution::GetRecentChanges(page) => {
                json!({"content":page.items().iter().map(|item| link("Knowledge change", uri(recent_kind(item.source_kind()), item.resource()))).collect::<Vec<_>>(), "structuredContent":{"items":page.items().iter().map(|item| json!({"resource":uri(recent_kind(item.source_kind()), item.resource()), "summary":item.summary().as_str(), "change_kind":change(item.kind()), "changed_at":item.changed_at().as_str(), "source_revision":item.source_revision().as_str()})).collect::<Vec<_>>(), "source_revision":page.source_revision().as_str(), "next_cursor":page.next_cursor().map(|cursor| cursor.as_str())}})
            }
        }
    }
}
fn uri(
    kind: V2PublicResourceKind,
    handle: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
) -> String {
    V2PublicResourceUri::from_handle(kind, handle)
        .as_str()
        .to_string()
}
fn link(name: &str, uri: String) -> Value {
    json!({"type":"resource_link", "name":name, "uri":uri})
}
fn kind(kind: KnowledgeSourceKind) -> V2PublicResourceKind {
    match kind {
        KnowledgeSourceKind::Document => V2PublicResourceKind::Document,
        KnowledgeSourceKind::AssetMetadata => V2PublicResourceKind::Asset,
    }
}
fn recent_kind(kind: KnowledgeRecentChangeSourceKind) -> V2PublicResourceKind {
    match kind {
        KnowledgeRecentChangeSourceKind::Document => V2PublicResourceKind::Document,
        KnowledgeRecentChangeSourceKind::AssetMetadata => V2PublicResourceKind::Asset,
    }
}
fn source(kind: KnowledgeSourceKind) -> &'static str {
    match kind {
        KnowledgeSourceKind::Document => "document",
        KnowledgeSourceKind::AssetMetadata => "asset_metadata",
    }
}
fn relation(kind: KnowledgeRelationKind) -> &'static str {
    match kind {
        KnowledgeRelationKind::OutgoingLink => "outgoing_link",
        KnowledgeRelationKind::IncomingLink => "incoming_link",
    }
}
fn change(kind: KnowledgeChangeKind) -> &'static str {
    match kind {
        KnowledgeChangeKind::Created => "created",
        KnowledgeChangeKind::Updated => "updated",
        KnowledgeChangeKind::Restored => "restored",
        KnowledgeChangeKind::Renamed => "renamed",
        KnowledgeChangeKind::AssetAttached => "asset_attached",
        KnowledgeChangeKind::AssetDetached => "asset_detached",
    }
}
