use cabinet_core::public_knowledge_schema::PublicKnowledgeSchema;
use cabinet_ports::knowledge_asset_metadata::KnowledgeAssetMetadata;
use cabinet_ports::knowledge_read::KnowledgeCurrentDocument;
use cabinet_ports::knowledge_recent_changes::{
    KnowledgeChangeKind, KnowledgeRecentChangeSourceKind, KnowledgeRecentChangesPage,
};
use cabinet_ports::knowledge_related::{KnowledgeRelatedPage, KnowledgeRelationKind};
use cabinet_ports::knowledge_search::{KnowledgeSearchPage, KnowledgeSourceKind};

use crate::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};

/// Protocol-neutral MCP search output containing only opaque handles and bounded visible values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpKnowledgeSearchOutput {
    items: Vec<McpKnowledgeSearchItem>,
    source_revision: String,
    next_cursor: Option<String>,
}
impl McpKnowledgeSearchOutput {
    pub const fn schema_fields(&self) -> [&'static str; 6] {
        PublicKnowledgeSchema::v1().search_fields()
    }
    pub fn items(&self) -> &[McpKnowledgeSearchItem] {
        &self.items
    }
    pub const fn page_schema_fields(&self) -> [&'static str; 3] {
        PublicKnowledgeSchema::v1().search_page_fields()
    }
    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }
    pub fn next_cursor(&self) -> Option<&str> {
        self.next_cursor.as_deref()
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpKnowledgeSearchItem {
    resource: String,
    title: String,
    snippet: String,
    citation: String,
    source: String,
    source_revision: String,
}
impl McpKnowledgeSearchItem {
    pub fn resource(&self) -> &str {
        &self.resource
    }
}

/// Protocol-neutral MCP current-only document output with no history or storage representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCurrentKnowledgeOutput {
    resource: String,
    title: String,
    markdown: String,
    source_revision: String,
}

/// Protocol-neutral v2 current asset metadata with no binary or storage representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCurrentAssetMetadataOutput {
    resource: String,
    label: String,
    media_type: String,
    citation: String,
    source_revision: String,
}

impl McpCurrentAssetMetadataOutput {
    pub const fn schema_fields(&self) -> [&'static str; 5] {
        PublicKnowledgeSchema::v2().asset_metadata_fields()
    }

    pub fn resource(&self) -> &str {
        &self.resource
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn media_type(&self) -> &str {
        &self.media_type
    }

    pub fn citation(&self) -> &str {
        &self.citation
    }

    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }
}

/// Protocol-neutral v2 current-change page with an opaque continuation handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpRecentKnowledgeChangesOutput {
    items: Vec<McpRecentKnowledgeChangeItem>,
    source_revision: String,
    next_cursor: Option<String>,
}

impl McpRecentKnowledgeChangesOutput {
    pub const fn schema_fields(&self) -> [&'static str; 5] {
        PublicKnowledgeSchema::v2().recent_change_fields()
    }

    pub fn items(&self) -> &[McpRecentKnowledgeChangeItem] {
        &self.items
    }

    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }

    pub fn next_cursor(&self) -> Option<&str> {
        self.next_cursor.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpRecentKnowledgeChangeItem {
    resource: String,
    summary: String,
    change_kind: String,
    changed_at: String,
    source_revision: String,
}

impl McpRecentKnowledgeChangeItem {
    pub fn resource(&self) -> &str {
        &self.resource
    }

    pub fn summary(&self) -> &str {
        &self.summary
    }

    pub fn change_kind(&self) -> &str {
        &self.change_kind
    }

    pub fn changed_at(&self) -> &str {
        &self.changed_at
    }

    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }
}

/// Protocol-neutral MCP relation output from the current projection only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpRelatedKnowledgeOutput {
    items: Vec<McpRelatedKnowledgeItem>,
    source_revision: String,
}
impl McpRelatedKnowledgeOutput {
    pub const fn schema_fields(&self) -> [&'static str; 4] {
        PublicKnowledgeSchema::v1().related_fields()
    }
    pub fn items(&self) -> &[McpRelatedKnowledgeItem] {
        &self.items
    }
    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpRelatedKnowledgeItem {
    resource: String,
    title: String,
    relation_kind: String,
}
impl McpRelatedKnowledgeItem {
    pub fn resource(&self) -> &str {
        &self.resource
    }
}
impl McpCurrentKnowledgeOutput {
    pub const fn schema_fields(&self) -> [&'static str; 4] {
        PublicKnowledgeSchema::v1().current_fields()
    }
    pub fn resource(&self) -> &str {
        &self.resource
    }
}

/// Maps common search output; transport framing and listener ownership remain outside this adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct McpKnowledgeOutputMapper;
impl McpKnowledgeOutputMapper {
    pub const fn new() -> Self {
        Self
    }
    pub fn map_search(&self, page: &KnowledgeSearchPage) -> McpKnowledgeSearchOutput {
        McpKnowledgeSearchOutput {
            items: page
                .results()
                .iter()
                .map(|result| McpKnowledgeSearchItem {
                    resource: result.resource().as_str().to_string(),
                    title: result.title().as_str().to_string(),
                    snippet: result.snippet().as_str().to_string(),
                    citation: result.citation().as_str().to_string(),
                    source: match result.source_kind() {
                        KnowledgeSourceKind::Document => "document".to_string(),
                        KnowledgeSourceKind::AssetMetadata => "asset_metadata".to_string(),
                    },
                    source_revision: result.source_revision().as_str().to_string(),
                })
                .collect(),
            source_revision: page.source_revision().as_str().to_string(),
            next_cursor: page.next_cursor().map(|cursor| cursor.as_str().to_string()),
        }
    }
    pub fn map_current(&self, document: &KnowledgeCurrentDocument) -> McpCurrentKnowledgeOutput {
        McpCurrentKnowledgeOutput {
            resource: document.resource().as_str().to_string(),
            title: document.title().as_str().to_string(),
            markdown: document.markdown().as_str().to_string(),
            source_revision: document.source_revision().as_str().to_string(),
        }
    }

    pub fn map_asset_metadata(
        &self,
        asset: &KnowledgeAssetMetadata,
    ) -> McpCurrentAssetMetadataOutput {
        McpCurrentAssetMetadataOutput {
            resource: V2PublicResourceUri::from_handle(
                V2PublicResourceKind::Asset,
                asset.resource(),
            )
            .as_str()
            .to_string(),
            label: asset.label().as_str().to_string(),
            media_type: asset.media_type().as_str().to_string(),
            citation: asset.citation().as_str().to_string(),
            source_revision: asset.source_revision().as_str().to_string(),
        }
    }

    pub fn map_recent_changes(
        &self,
        page: &KnowledgeRecentChangesPage,
    ) -> McpRecentKnowledgeChangesOutput {
        McpRecentKnowledgeChangesOutput {
            items: page
                .items()
                .iter()
                .map(|item| McpRecentKnowledgeChangeItem {
                    resource: V2PublicResourceUri::from_handle(
                        match item.source_kind() {
                            KnowledgeRecentChangeSourceKind::Document => {
                                V2PublicResourceKind::Document
                            }
                            KnowledgeRecentChangeSourceKind::AssetMetadata => {
                                V2PublicResourceKind::Asset
                            }
                        },
                        item.resource(),
                    )
                    .as_str()
                    .to_string(),
                    summary: item.summary().as_str().to_string(),
                    change_kind: match item.kind() {
                        KnowledgeChangeKind::Created => "created",
                        KnowledgeChangeKind::Updated => "updated",
                        KnowledgeChangeKind::Restored => "restored",
                        KnowledgeChangeKind::Renamed => "renamed",
                        KnowledgeChangeKind::AssetAttached => "asset_attached",
                        KnowledgeChangeKind::AssetDetached => "asset_detached",
                    }
                    .to_string(),
                    changed_at: item.changed_at().as_str().to_string(),
                    source_revision: item.source_revision().as_str().to_string(),
                })
                .collect(),
            source_revision: page.source_revision().as_str().to_string(),
            next_cursor: page.next_cursor().map(|cursor| cursor.as_str().to_string()),
        }
    }
    pub fn map_related(&self, page: &KnowledgeRelatedPage) -> McpRelatedKnowledgeOutput {
        McpRelatedKnowledgeOutput {
            items: page
                .items()
                .iter()
                .map(|item| McpRelatedKnowledgeItem {
                    resource: item.resource().as_str().to_string(),
                    title: item.title().as_str().to_string(),
                    relation_kind: match item.kind() {
                        KnowledgeRelationKind::OutgoingLink => "outgoing_link".to_string(),
                        KnowledgeRelationKind::IncomingLink => "incoming_link".to_string(),
                    },
                })
                .collect(),
            source_revision: page.source_revision().as_str().to_string(),
        }
    }
}
