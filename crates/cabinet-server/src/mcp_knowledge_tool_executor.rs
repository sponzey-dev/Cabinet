//! Shared-usecase executor for typed MCP read-only tool arguments.

use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_ports::{
    knowledge_asset_metadata::{KnowledgeAssetMetadata, KnowledgeAssetMetadataPort},
    knowledge_read::{KnowledgeCurrentDocument, KnowledgeReadPort},
    knowledge_recent_changes::{KnowledgeRecentChangesPage, KnowledgeRecentChangesPort},
    knowledge_related::{KnowledgeRelatedPage, KnowledgeRelatedPort},
    knowledge_search::{KnowledgeSearchPage, KnowledgeSearchPort},
};
use cabinet_usecases::{
    list_recent_knowledge_changes::{
        ListRecentKnowledgeChangesInput, ListRecentKnowledgeChangesUsecase,
    },
    list_related_knowledge::{ListRelatedKnowledgeInput, ListRelatedKnowledgeUsecase},
    read_current_asset_metadata::{ReadCurrentAssetMetadataInput, ReadCurrentAssetMetadataUsecase},
    read_current_knowledge::{ReadCurrentKnowledgeInput, ReadCurrentKnowledgeUsecase},
    search_knowledge::{SearchKnowledgeInput, SearchKnowledgeUsecase},
};

use crate::mcp_knowledge_tool_arguments::McpKnowledgeToolArguments;

/// Injected port set for one MCP current-knowledge execution.
pub struct McpKnowledgePorts<'a> {
    search: &'a dyn KnowledgeSearchPort,
    read: &'a dyn KnowledgeReadPort,
    related: &'a dyn KnowledgeRelatedPort,
    recent: &'a dyn KnowledgeRecentChangesPort,
    asset_metadata: Option<&'a dyn KnowledgeAssetMetadataPort>,
}
impl<'a> McpKnowledgePorts<'a> {
    pub fn new(
        search: &'a dyn KnowledgeSearchPort,
        read: &'a dyn KnowledgeReadPort,
        related: &'a dyn KnowledgeRelatedPort,
        recent: &'a dyn KnowledgeRecentChangesPort,
    ) -> Self {
        Self {
            search,
            read,
            related,
            recent,
            asset_metadata: None,
        }
    }

    /// Adds the separate current asset-metadata port for non-binary resource reads.
    pub fn with_asset_metadata(
        mut self,
        asset_metadata: &'a dyn KnowledgeAssetMetadataPort,
    ) -> Self {
        self.asset_metadata = Some(asset_metadata);
        self
    }
}

/// Safe common-usecase output before MCP result serialization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpKnowledgeToolExecution {
    Search(KnowledgeSearchPage),
    ReadDocument(KnowledgeCurrentDocument),
    ReadAssetMetadata(KnowledgeAssetMetadata),
    ListRelated(KnowledgeRelatedPage),
    GetRecentChanges(KnowledgeRecentChangesPage),
}

#[derive(Debug, Clone, Copy, Default)]
pub struct McpKnowledgeToolExecutor;
impl McpKnowledgeToolExecutor {
    pub const fn new() -> Self {
        Self
    }
    pub fn execute(
        &self,
        context: TrustedAccessContext,
        arguments: McpKnowledgeToolArguments,
        ports: &McpKnowledgePorts<'_>,
    ) -> Result<McpKnowledgeToolExecution, McpKnowledgeToolExecutorError> {
        match arguments {
            McpKnowledgeToolArguments::Search(query) => SearchKnowledgeUsecase::new()
                .execute(SearchKnowledgeInput::new(context, query), ports.search)
                .map(|output| McpKnowledgeToolExecution::Search(output.page().clone()))
                .map_err(map_search),
            McpKnowledgeToolArguments::ReadDocument(resource) => ReadCurrentKnowledgeUsecase::new()
                .execute(
                    ReadCurrentKnowledgeInput::new(context, resource),
                    ports.read,
                )
                .map(|output| McpKnowledgeToolExecution::ReadDocument(output.document().clone()))
                .map_err(map_read),
            McpKnowledgeToolArguments::ReadAssetMetadata(resource) => {
                let asset_metadata = ports
                    .asset_metadata
                    .ok_or(McpKnowledgeToolExecutorError::StorageUnavailable)?;
                ReadCurrentAssetMetadataUsecase::new()
                    .execute(
                        ReadCurrentAssetMetadataInput::new(context, resource),
                        asset_metadata,
                    )
                    .map(|output| {
                        McpKnowledgeToolExecution::ReadAssetMetadata(output.asset().clone())
                    })
                    .map_err(map_asset_metadata)
            }
            McpKnowledgeToolArguments::ListRelated(request) => ListRelatedKnowledgeUsecase::new()
                .execute(
                    ListRelatedKnowledgeInput::new(context, request),
                    ports.related,
                )
                .map(|output| McpKnowledgeToolExecution::ListRelated(output.page().clone()))
                .map_err(map_related),
            McpKnowledgeToolArguments::GetRecentChanges(request) => {
                ListRecentKnowledgeChangesUsecase::new()
                    .execute(
                        ListRecentKnowledgeChangesInput::new(context, request),
                        ports.recent,
                    )
                    .map(|output| {
                        McpKnowledgeToolExecution::GetRecentChanges(output.page().clone())
                    })
                    .map_err(map_recent)
            }
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpKnowledgeToolExecutorError {
    AccessDenied,
    NotFound,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}
fn map_search(
    error: cabinet_usecases::search_knowledge::SearchKnowledgeError,
) -> McpKnowledgeToolExecutorError {
    match error {
        cabinet_usecases::search_knowledge::SearchKnowledgeError::AccessDenied => {
            McpKnowledgeToolExecutorError::AccessDenied
        }
        cabinet_usecases::search_knowledge::SearchKnowledgeError::IndexStale => {
            McpKnowledgeToolExecutorError::IndexStale
        }
        cabinet_usecases::search_knowledge::SearchKnowledgeError::StorageUnavailable => {
            McpKnowledgeToolExecutorError::StorageUnavailable
        }
        cabinet_usecases::search_knowledge::SearchKnowledgeError::CorruptedProjection => {
            McpKnowledgeToolExecutorError::CorruptedProjection
        }
    }
}
fn map_read(
    error: cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError,
) -> McpKnowledgeToolExecutorError {
    match error { cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError::AccessDenied => McpKnowledgeToolExecutorError::AccessDenied, cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError::NotFound => McpKnowledgeToolExecutorError::NotFound, cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError::IndexStale => McpKnowledgeToolExecutorError::IndexStale, cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError::StorageUnavailable => McpKnowledgeToolExecutorError::StorageUnavailable, cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError::CorruptedProjection => McpKnowledgeToolExecutorError::CorruptedProjection }
}
fn map_asset_metadata(
    error: cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError,
) -> McpKnowledgeToolExecutorError {
    match error {
        cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError::AccessDenied => McpKnowledgeToolExecutorError::AccessDenied,
        cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError::NotFound => McpKnowledgeToolExecutorError::NotFound,
        cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError::IndexStale => McpKnowledgeToolExecutorError::IndexStale,
        cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError::StorageUnavailable => McpKnowledgeToolExecutorError::StorageUnavailable,
        cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError::CorruptedProjection => McpKnowledgeToolExecutorError::CorruptedProjection,
    }
}
fn map_related(
    error: cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError,
) -> McpKnowledgeToolExecutorError {
    match error { cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError::AccessDenied => McpKnowledgeToolExecutorError::AccessDenied, cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError::NotFound => McpKnowledgeToolExecutorError::NotFound, cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError::IndexStale => McpKnowledgeToolExecutorError::IndexStale, cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError::StorageUnavailable => McpKnowledgeToolExecutorError::StorageUnavailable, cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError::CorruptedProjection => McpKnowledgeToolExecutorError::CorruptedProjection }
}
fn map_recent(
    error: cabinet_usecases::list_recent_knowledge_changes::ListRecentKnowledgeChangesError,
) -> McpKnowledgeToolExecutorError {
    match error { cabinet_usecases::list_recent_knowledge_changes::ListRecentKnowledgeChangesError::AccessDenied => McpKnowledgeToolExecutorError::AccessDenied, cabinet_usecases::list_recent_knowledge_changes::ListRecentKnowledgeChangesError::IndexStale => McpKnowledgeToolExecutorError::IndexStale, cabinet_usecases::list_recent_knowledge_changes::ListRecentKnowledgeChangesError::StorageUnavailable => McpKnowledgeToolExecutorError::StorageUnavailable, cabinet_usecases::list_recent_knowledge_changes::ListRecentKnowledgeChangesError::CorruptedProjection => McpKnowledgeToolExecutorError::CorruptedProjection }
}
