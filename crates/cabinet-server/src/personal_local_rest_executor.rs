use crate::personal_local_rest_arguments::PersonalLocalRestArguments;
use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_platform::personal_local_knowledge_ports::PersonalLocalKnowledgePorts;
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

/// Injected common ports for personal-local REST current-knowledge queries.
#[derive(Clone, Copy)]
pub struct PersonalLocalRestKnowledgePorts<'a> {
    search: &'a dyn KnowledgeSearchPort,
    read: &'a dyn KnowledgeReadPort,
    related: &'a dyn KnowledgeRelatedPort,
    recent: &'a dyn KnowledgeRecentChangesPort,
    asset_metadata: Option<&'a dyn KnowledgeAssetMetadataPort>,
}
impl<'a> PersonalLocalRestKnowledgePorts<'a> {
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
    pub fn with_asset_metadata(
        mut self,
        asset_metadata: &'a dyn KnowledgeAssetMetadataPort,
    ) -> Self {
        self.asset_metadata = Some(asset_metadata);
        self
    }

    /// Adapts the desktop process-owned all-operation bundle without reopening storage.
    pub fn from_desktop_current_knowledge(ports: &'a PersonalLocalKnowledgePorts) -> Self {
        Self::new(ports, ports, ports, ports).with_asset_metadata(ports)
    }
}

/// Common-usecase output before REST response serialization.
pub enum PersonalLocalRestKnowledgeExecution {
    Search(KnowledgeSearchPage),
    ReadDocument(KnowledgeCurrentDocument),
    ReadAssetMetadata(KnowledgeAssetMetadata),
    ListRelated(KnowledgeRelatedPage),
    ListRecent(KnowledgeRecentChangesPage),
}

/// REST-only executor: it owns neither protocol parsing nor I/O implementations.
#[derive(Debug, Clone, Copy, Default)]
pub struct PersonalLocalRestKnowledgeExecutor;
impl PersonalLocalRestKnowledgeExecutor {
    pub const fn new() -> Self {
        Self
    }
    pub fn execute(
        &self,
        context: TrustedAccessContext,
        arguments: PersonalLocalRestArguments,
        ports: &PersonalLocalRestKnowledgePorts<'_>,
    ) -> Result<PersonalLocalRestKnowledgeExecution, PersonalLocalRestKnowledgeExecutorError> {
        match arguments {
            PersonalLocalRestArguments::Search(query) => SearchKnowledgeUsecase::new()
                .execute(SearchKnowledgeInput::new(context, query), ports.search)
                .map(|out| PersonalLocalRestKnowledgeExecution::Search(out.page().clone()))
                .map_err(map_search),
            PersonalLocalRestArguments::ReadDocument(resource) => {
                ReadCurrentKnowledgeUsecase::new()
                    .execute(
                        ReadCurrentKnowledgeInput::new(context, resource),
                        ports.read,
                    )
                    .map(|out| {
                        PersonalLocalRestKnowledgeExecution::ReadDocument(out.document().clone())
                    })
                    .map_err(map_read)
            }
            PersonalLocalRestArguments::ReadAssetMetadata(resource) => {
                ReadCurrentAssetMetadataUsecase::new()
                    .execute(
                        ReadCurrentAssetMetadataInput::new(context, resource),
                        ports
                            .asset_metadata
                            .ok_or(PersonalLocalRestKnowledgeExecutorError::StorageUnavailable)?,
                    )
                    .map(|out| {
                        PersonalLocalRestKnowledgeExecution::ReadAssetMetadata(out.asset().clone())
                    })
                    .map_err(map_asset)
            }
            PersonalLocalRestArguments::ListRelated(request) => ListRelatedKnowledgeUsecase::new()
                .execute(
                    ListRelatedKnowledgeInput::new(context, request),
                    ports.related,
                )
                .map(|out| PersonalLocalRestKnowledgeExecution::ListRelated(out.page().clone()))
                .map_err(map_related),
            PersonalLocalRestArguments::ListRecent(request) => {
                ListRecentKnowledgeChangesUsecase::new()
                    .execute(
                        ListRecentKnowledgeChangesInput::new(context, request),
                        ports.recent,
                    )
                    .map(|out| PersonalLocalRestKnowledgeExecution::ListRecent(out.page().clone()))
                    .map_err(map_recent)
            }
        }
    }
}

/// Stable content-free current-knowledge execution failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalLocalRestKnowledgeExecutorError {
    AccessDenied,
    NotFound,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}
fn map_search(
    error: cabinet_usecases::search_knowledge::SearchKnowledgeError,
) -> PersonalLocalRestKnowledgeExecutorError {
    match error {
        cabinet_usecases::search_knowledge::SearchKnowledgeError::AccessDenied => {
            PersonalLocalRestKnowledgeExecutorError::AccessDenied
        }
        cabinet_usecases::search_knowledge::SearchKnowledgeError::IndexStale => {
            PersonalLocalRestKnowledgeExecutorError::IndexStale
        }
        cabinet_usecases::search_knowledge::SearchKnowledgeError::StorageUnavailable => {
            PersonalLocalRestKnowledgeExecutorError::StorageUnavailable
        }
        cabinet_usecases::search_knowledge::SearchKnowledgeError::CorruptedProjection => {
            PersonalLocalRestKnowledgeExecutorError::CorruptedProjection
        }
    }
}
fn map_read(
    error: cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError,
) -> PersonalLocalRestKnowledgeExecutorError {
    match error { cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError::AccessDenied => PersonalLocalRestKnowledgeExecutorError::AccessDenied, cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError::NotFound => PersonalLocalRestKnowledgeExecutorError::NotFound, cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError::IndexStale => PersonalLocalRestKnowledgeExecutorError::IndexStale, cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError::StorageUnavailable => PersonalLocalRestKnowledgeExecutorError::StorageUnavailable, cabinet_usecases::read_current_knowledge::ReadCurrentKnowledgeError::CorruptedProjection => PersonalLocalRestKnowledgeExecutorError::CorruptedProjection }
}
fn map_asset(
    error: cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError,
) -> PersonalLocalRestKnowledgeExecutorError {
    match error { cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError::AccessDenied => PersonalLocalRestKnowledgeExecutorError::AccessDenied, cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError::NotFound => PersonalLocalRestKnowledgeExecutorError::NotFound, cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError::IndexStale => PersonalLocalRestKnowledgeExecutorError::IndexStale, cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError::StorageUnavailable => PersonalLocalRestKnowledgeExecutorError::StorageUnavailable, cabinet_usecases::read_current_asset_metadata::ReadCurrentAssetMetadataError::CorruptedProjection => PersonalLocalRestKnowledgeExecutorError::CorruptedProjection }
}
fn map_related(
    error: cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError,
) -> PersonalLocalRestKnowledgeExecutorError {
    match error { cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError::AccessDenied => PersonalLocalRestKnowledgeExecutorError::AccessDenied, cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError::NotFound => PersonalLocalRestKnowledgeExecutorError::NotFound, cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError::IndexStale => PersonalLocalRestKnowledgeExecutorError::IndexStale, cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError::StorageUnavailable => PersonalLocalRestKnowledgeExecutorError::StorageUnavailable, cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError::CorruptedProjection => PersonalLocalRestKnowledgeExecutorError::CorruptedProjection }
}
fn map_recent(
    error: cabinet_usecases::list_recent_knowledge_changes::ListRecentKnowledgeChangesError,
) -> PersonalLocalRestKnowledgeExecutorError {
    match error { cabinet_usecases::list_recent_knowledge_changes::ListRecentKnowledgeChangesError::AccessDenied => PersonalLocalRestKnowledgeExecutorError::AccessDenied, cabinet_usecases::list_recent_knowledge_changes::ListRecentKnowledgeChangesError::IndexStale => PersonalLocalRestKnowledgeExecutorError::IndexStale, cabinet_usecases::list_recent_knowledge_changes::ListRecentKnowledgeChangesError::StorageUnavailable => PersonalLocalRestKnowledgeExecutorError::StorageUnavailable, cabinet_usecases::list_recent_knowledge_changes::ListRecentKnowledgeChangesError::CorruptedProjection => PersonalLocalRestKnowledgeExecutorError::CorruptedProjection }
}
