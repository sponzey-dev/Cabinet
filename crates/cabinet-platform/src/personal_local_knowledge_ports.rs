//! Personal-local composition of the four current-knowledge query ports.

use std::{path::Path, sync::Mutex};

use cabinet_adapters::{
    durable_asset_metadata_catalog::DurableAssetMetadataCatalog,
    durable_local_link_index::DurableLocalLinkIndex,
    durable_recent_changes_projection::DurableRecentChangesProjection,
    local_document_repository::LocalDocumentRepository,
};
use cabinet_domain::{access_context::TrustedAccessContext, document::DocumentBodyPolicy};
use cabinet_ports::{
    knowledge_asset_metadata::{
        KnowledgeAssetMetadata, KnowledgeAssetMetadataPort, KnowledgeAssetMetadataPortError,
    },
    knowledge_read::{KnowledgeCurrentDocument, KnowledgeReadPort, KnowledgeReadPortError},
    knowledge_recent_changes::{
        KnowledgeRecentChangesPage, KnowledgeRecentChangesPort, KnowledgeRecentChangesPortError,
        KnowledgeRecentChangesRequest,
    },
    knowledge_related::{
        KnowledgeRelatedPage, KnowledgeRelatedPort, KnowledgeRelatedPortError,
        KnowledgeRelatedRequest,
    },
    knowledge_search::{
        KnowledgeResourceHandle, KnowledgeSearchPage, KnowledgeSearchPort,
        KnowledgeSearchPortError, KnowledgeSearchQuery,
    },
};

use crate::{
    fts5_knowledge_asset_metadata::Fts5KnowledgeAssetMetadataAdapter,
    fts5_knowledge_read::Fts5KnowledgeReadAdapter,
    fts5_knowledge_recent_changes::Fts5KnowledgeRecentChangesAdapter,
    fts5_knowledge_related::Fts5KnowledgeRelatedAdapter, fts5_search_index::Fts5SearchIndex,
};

const SELECTED_SEARCH_PROJECTION_FILE: &str = "search-projection.sqlite";

/// Four mutex-protected current-knowledge ports over one desktop-local app-data root.
///
/// Authority stays in the caller's `TrustedAccessContext`; this platform boundary owns only
/// concrete selected-projection, current-document, relation and recent-change adapters.
pub struct PersonalLocalKnowledgePorts {
    search: Mutex<Fts5SearchIndex>,
    read: Mutex<Fts5KnowledgeReadAdapter>,
    related: Mutex<Fts5KnowledgeRelatedAdapter>,
    recent: Mutex<Fts5KnowledgeRecentChangesAdapter>,
    asset_metadata: Mutex<Fts5KnowledgeAssetMetadataAdapter>,
}

impl PersonalLocalKnowledgePorts {
    /// Opens the selected local projections that serve one existing desktop app-data root.
    pub fn open(
        root: &Path,
        body_policy: DocumentBodyPolicy,
    ) -> Result<Self, PersonalLocalKnowledgePortsError> {
        let open_search = || {
            Fts5SearchIndex::open(&root.join(SELECTED_SEARCH_PROJECTION_FILE))
                .map_err(|_| PersonalLocalKnowledgePortsError::SearchProjectionUnavailable)
        };
        let documents =
            LocalDocumentRepository::with_body_policy(root.join("authoring-current"), body_policy);
        Ok(Self {
            search: Mutex::new(open_search()?),
            read: Mutex::new(Fts5KnowledgeReadAdapter::new(
                open_search()?,
                documents.clone(),
            )),
            related: Mutex::new(Fts5KnowledgeRelatedAdapter::new(
                open_search()?,
                DurableLocalLinkIndex::new(root.to_path_buf()),
                documents.clone(),
            )),
            recent: Mutex::new(
                Fts5KnowledgeRecentChangesAdapter::new(
                    open_search()?,
                    documents,
                    DurableRecentChangesProjection::new(root.to_path_buf()),
                )
                .with_asset_catalog(DurableAssetMetadataCatalog::new(root.to_path_buf())),
            ),
            asset_metadata: Mutex::new(Fts5KnowledgeAssetMetadataAdapter::new(
                open_search()?,
                DurableAssetMetadataCatalog::new(root.to_path_buf()),
            )),
        })
    }
}

impl KnowledgeSearchPort for PersonalLocalKnowledgePorts {
    fn search_current(
        &self,
        context: &TrustedAccessContext,
        query: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        self.search
            .lock()
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?
            .search_current(context, query)
    }
}

impl KnowledgeReadPort for PersonalLocalKnowledgePorts {
    fn read_current(
        &self,
        context: &TrustedAccessContext,
        resource: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        self.read
            .lock()
            .map_err(|_| KnowledgeReadPortError::StorageUnavailable)?
            .read_current(context, resource)
    }
}

impl KnowledgeRelatedPort for PersonalLocalKnowledgePorts {
    fn list_current_related(
        &self,
        context: &TrustedAccessContext,
        request: KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError> {
        self.related
            .lock()
            .map_err(|_| KnowledgeRelatedPortError::StorageUnavailable)?
            .list_current_related(context, request)
    }
}

impl KnowledgeRecentChangesPort for PersonalLocalKnowledgePorts {
    fn list_recent_current_changes(
        &self,
        context: &TrustedAccessContext,
        request: KnowledgeRecentChangesRequest,
    ) -> Result<KnowledgeRecentChangesPage, KnowledgeRecentChangesPortError> {
        self.recent
            .lock()
            .map_err(|_| KnowledgeRecentChangesPortError::StorageUnavailable)?
            .list_recent_current_changes(context, request)
    }
}

impl KnowledgeAssetMetadataPort for PersonalLocalKnowledgePorts {
    fn read_current_asset_metadata(
        &self,
        context: &TrustedAccessContext,
        resource: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeAssetMetadata, KnowledgeAssetMetadataPortError> {
        self.asset_metadata
            .lock()
            .map_err(|_| KnowledgeAssetMetadataPortError::StorageUnavailable)?
            .read_current_asset_metadata(context, resource)
    }
}

/// Safe configuration failure while opening the existing desktop-local query projections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalLocalKnowledgePortsError {
    SearchProjectionUnavailable,
}
