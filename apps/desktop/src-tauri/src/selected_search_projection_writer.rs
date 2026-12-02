//! Selected projection effects reopen an initialized writer only inside admitted worker calls.
//! The runtime owns Root/Doc admission and retains it through work/readback; this adapter
//! must not be passed to an unguarded worker. Idle handles remain genuinely read-only.
//! Exact asset-field readback delegates to that reader; it does not infer canonical versions.

use cabinet_domain::{
    asset::{AssetCatalogRecord, AssetId, AssetMetadata},
    document::DocumentId,
    workspace::WorkspaceId,
};
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::{
    asset_search_index::{
        AssetSearchError, AssetSearchProjectionPresenceReader, AssetSearchProjectionRecordReader,
        AssetSearchProjectionWriter,
    },
    search_index::{SearchDocumentRecord, SearchIndex, SearchIndexError, SearchPage, SearchQuery},
};
use std::path::PathBuf;

pub(crate) struct SelectedSearchProjectionWriter {
    path: PathBuf,
    reader: Fts5SearchIndex,
}

impl SelectedSearchProjectionWriter {
    pub(crate) fn list_projected_assets(&self, workspace: &WorkspaceId, limit: usize) -> Result<Vec<AssetId>, AssetSearchError> {
        self.reader.list_projected_assets(workspace, limit)
    }
    pub(crate) fn list_projected_documents(&self, workspace: &WorkspaceId, limit: usize) -> Result<Vec<DocumentId>, SearchIndexError> {
        self.reader.list_projected_documents(workspace, limit)
    }
    pub(crate) fn matches_document_projection(&self, workspace: &WorkspaceId, record: &SearchDocumentRecord) -> Result<bool, SearchIndexError> {
        self.reader.matches_document_projection(workspace, record)
    }
    /// Receives an admitted initialized reader after any required whole-store backfill.
    /// Construction does no I/O; each effect requires the caller's live scoped authority.
    pub(crate) fn new(path: PathBuf, reader: Fts5SearchIndex) -> Self {
        Self { path, reader }
    }

    fn writer(&self) -> Result<Fts5SearchIndex, SearchIndexError> {
        super::validate_selected_search_namespace(
            self.path
                .parent()
                .ok_or(SearchIndexError::StorageUnavailable)?,
        )
        .map_err(|_| SearchIndexError::StorageUnavailable)?;
        Fts5SearchIndex::open_initialized_writer(&self.path)
    }
}

impl SearchIndex for SelectedSearchProjectionWriter {
    fn upsert_document(
        &mut self,
        workspace: &WorkspaceId,
        record: SearchDocumentRecord,
    ) -> Result<(), SearchIndexError> {
        self.writer()?.upsert_document(workspace, record)
    }

    fn delete_document(
        &mut self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<(), SearchIndexError> {
        self.writer()?.delete_document(workspace, document)
    }

    fn search(
        &self,
        workspace: &WorkspaceId,
        query: SearchQuery,
    ) -> Result<SearchPage, SearchIndexError> {
        self.reader.search(workspace, query)
    }
}

impl AssetSearchProjectionWriter for SelectedSearchProjectionWriter {
    fn upsert_asset_projection(
        &mut self,
        workspace: &WorkspaceId,
        record: AssetCatalogRecord,
    ) -> Result<(), AssetSearchError> {
        self.writer()
            .map_err(|_| AssetSearchError::StorageUnavailable)?
            .upsert_asset_projection(workspace, record)
    }

    fn delete_asset_projection(
        &mut self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<(), AssetSearchError> {
        self.writer()
            .map_err(|_| AssetSearchError::StorageUnavailable)?
            .delete_asset_projection(workspace, asset)
    }
}

impl AssetSearchProjectionPresenceReader for SelectedSearchProjectionWriter {
    fn contains_asset_projection(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<bool, AssetSearchError> {
        self.reader.contains_asset_projection(workspace, asset)
    }
}

impl AssetSearchProjectionRecordReader for SelectedSearchProjectionWriter {
    fn read_asset_projection(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<Option<AssetMetadata>, AssetSearchError> {
        self.reader.read_asset_projection(workspace, asset)
    }
}
