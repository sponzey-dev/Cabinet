use cabinet_domain::{
    asset::AssetId, document::DocumentId, projection_work::ProjectionWorkIdentity,
    workspace::WorkspaceId,
};

/// Write-side current projection used to materialize public recent changes.
///
/// Implementations must reject a replacement with no canonical occurrence time;
/// they must not substitute projection-worker execution time.
pub trait KnowledgeRecentChangesProjectionPort {
    fn replace_current_document_change(
        &mut self,
        identity: ProjectionWorkIdentity,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError>;

    fn remove_current_document_change(
        &mut self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError>;

    fn replace_current_asset_change(
        &mut self,
        workspace_id: &WorkspaceId,
        asset_id: &AssetId,
        change_kind: KnowledgeRecentAssetChangeKind,
        occurred_at_epoch_ms: u64,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError>;

    fn remove_current_asset_change(
        &mut self,
        workspace_id: &WorkspaceId,
        asset_id: &AssetId,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeRecentAssetChangeKind {
    Attached,
    Detached,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeRecentChangesProjectionPortError {
    MissingOccurredAt,
    StorageUnavailable,
    CorruptedProjection,
}
