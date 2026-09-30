use crate::{
    fts5_search_index::Fts5SearchIndex, recent_changes_timestamp::format_recent_change_timestamp,
};
use cabinet_adapters::{
    durable_asset_metadata_catalog::DurableAssetMetadataCatalog,
    durable_recent_changes_projection::DurableRecentChangesProjection,
    local_document_repository::LocalDocumentRepository,
};
use cabinet_domain::{
    access_context::TrustedAccessContext, asset::AssetLifecycleState,
    projection_work::ProjectionChangeKind, tool::ToolScope,
};
use cabinet_ports::{
    asset_metadata_catalog::{AssetMetadataCatalog, AssetMetadataCatalogError},
    document_repository::{DocumentRepository, DocumentRepositoryError},
    knowledge_recent_changes::{
        KnowledgeChangeKind, KnowledgeChangeTimestamp, KnowledgeRecentChange,
        KnowledgeRecentChangeSourceKind, KnowledgeRecentChangesCursor, KnowledgeRecentChangesPage,
        KnowledgeRecentChangesPort, KnowledgeRecentChangesPortError, KnowledgeRecentChangesRequest,
    },
    knowledge_search::{KnowledgeSearchPortError, KnowledgeSnippet},
};
pub struct Fts5KnowledgeRecentChangesAdapter {
    search: Fts5SearchIndex,
    documents: LocalDocumentRepository,
    changes: DurableRecentChangesProjection,
    assets: Option<DurableAssetMetadataCatalog>,
    #[cfg(test)]
    after_candidate_reads: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
}
impl Fts5KnowledgeRecentChangesAdapter {
    pub fn new(
        search: Fts5SearchIndex,
        documents: LocalDocumentRepository,
        changes: DurableRecentChangesProjection,
    ) -> Self {
        Self {
            search,
            documents,
            changes,
            assets: None,
            #[cfg(test)]
            after_candidate_reads: None,
        }
    }

    /// Adds the current asset catalog used to expose safe asset change summaries.
    pub fn with_asset_catalog(mut self, assets: DurableAssetMetadataCatalog) -> Self {
        self.assets = Some(assets);
        self
    }

    #[cfg(test)]
    fn with_after_candidate_reads_for_test(
        mut self,
        hook: std::sync::Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        self.after_candidate_reads = Some(hook);
        self
    }
}
impl KnowledgeRecentChangesPort for Fts5KnowledgeRecentChangesAdapter {
    fn list_recent_current_changes(
        &self,
        context: &TrustedAccessContext,
        request: KnowledgeRecentChangesRequest,
    ) -> Result<KnowledgeRecentChangesPage, KnowledgeRecentChangesPortError> {
        if !context.allows(ToolScope::Query) {
            return Err(KnowledgeRecentChangesPortError::IndexStale);
        }
        let revision = self
            .search
            .current_source_revision(context.workspace())
            .map_err(map_search)?;
        let change_marker = self
            .changes
            .current_snapshot_marker(context.workspace())
            .map_err(map_change)?;
        let offset = request
            .cursor()
            .map(|cursor| decode_cursor(cursor, revision.as_str()))
            .transpose()?
            .unwrap_or(0);
        let mut candidates = Vec::new();
        let mut document_snapshots = Vec::new();
        let mut asset_snapshots = Vec::new();
        for change in self
            .changes
            .list_current_document_changes(context.workspace())
            .map_err(map_change)?
        {
            let Some(resource) = self
                .search
                .resource_for_document(context.workspace(), change.document_id())
                .map_err(map_search)?
            else {
                continue;
            };
            let Some(document) = self
                .documents
                .get_current_by_id(context.workspace(), change.document_id())
                .map_err(map_document)?
            else {
                continue;
            };
            let summary = KnowledgeSnippet::new(document.metadata().title().as_str())
                .map_err(|_| KnowledgeRecentChangesPortError::CorruptedProjection)?;
            let timestamp = KnowledgeChangeTimestamp::new(
                &format_recent_change_timestamp(change.occurred_at_epoch_ms())
                    .ok_or(KnowledgeRecentChangesPortError::CorruptedProjection)?,
            )
            .map_err(|_| KnowledgeRecentChangesPortError::CorruptedProjection)?;
            candidates.push((
                change.occurred_at_epoch_ms(),
                KnowledgeRecentChange::new(
                    resource,
                    KnowledgeRecentChangeSourceKind::Document,
                    summary,
                    map_kind(change.change_kind())?,
                    timestamp,
                    revision.clone(),
                ),
            ));
            document_snapshots.push(document);
        }
        if let Some(assets) = &self.assets {
            for change in self
                .changes
                .list_current_asset_changes(context.workspace())
                .map_err(map_change)?
            {
                let Some(record) = assets
                    .get(context.workspace(), change.asset_id())
                    .map_err(map_catalog)?
                else {
                    continue;
                };
                if matches!(
                    record.lifecycle(),
                    AssetLifecycleState::Archived | AssetLifecycleState::Missing
                ) {
                    continue;
                }
                let Some(resource) = self
                    .search
                    .resource_for_asset(context.workspace(), change.asset_id())
                    .map_err(map_search)?
                else {
                    continue;
                };
                let summary = KnowledgeSnippet::new(record.metadata().file_name().as_str())
                    .map_err(|_| KnowledgeRecentChangesPortError::CorruptedProjection)?;
                let timestamp = KnowledgeChangeTimestamp::new(
                    &format_recent_change_timestamp(change.occurred_at_epoch_ms())
                        .ok_or(KnowledgeRecentChangesPortError::CorruptedProjection)?,
                )
                .map_err(|_| KnowledgeRecentChangesPortError::CorruptedProjection)?;
                let kind = match change.kind() {
                    cabinet_ports::knowledge_recent_changes_projection::KnowledgeRecentAssetChangeKind::Attached => KnowledgeChangeKind::AssetAttached,
                    cabinet_ports::knowledge_recent_changes_projection::KnowledgeRecentAssetChangeKind::Detached => KnowledgeChangeKind::AssetDetached,
                };
                candidates.push((
                    change.occurred_at_epoch_ms(),
                    KnowledgeRecentChange::new(
                        resource,
                        KnowledgeRecentChangeSourceKind::AssetMetadata,
                        summary,
                        kind,
                        timestamp,
                        revision.clone(),
                    ),
                ));
                asset_snapshots.push(record);
            }
        }
        #[cfg(test)]
        if let Some(hook) = &self.after_candidate_reads {
            hook();
        }
        candidates.sort_by(|(left_time, left), (right_time, right)| {
            right_time
                .cmp(left_time)
                .then_with(|| left.resource().as_str().cmp(right.resource().as_str()))
        });
        if offset > candidates.len() {
            return Err(KnowledgeRecentChangesPortError::IndexStale);
        }
        let has_more = candidates.len().saturating_sub(offset) > request.limit();
        let items = candidates
            .into_iter()
            .skip(offset)
            .take(request.limit())
            .map(|(_, item)| item)
            .collect();
        let readback_revision = self
            .search
            .current_source_revision(context.workspace())
            .map_err(map_search)?;
        if readback_revision != revision {
            return Err(KnowledgeRecentChangesPortError::IndexStale);
        }
        if self
            .changes
            .current_snapshot_marker(context.workspace())
            .map_err(map_change)?
            != change_marker
        {
            return Err(KnowledgeRecentChangesPortError::IndexStale);
        }
        for document in document_snapshots {
            if self
                .documents
                .get_current_by_id(context.workspace(), document.document_id())
                .map_err(map_document)?
                .as_ref()
                != Some(&document)
            {
                return Err(KnowledgeRecentChangesPortError::IndexStale);
            }
        }
        if let Some(assets) = &self.assets {
            for asset in asset_snapshots {
                if assets
                    .get(context.workspace(), asset.metadata().id())
                    .map_err(map_catalog)?
                    .as_ref()
                    != Some(&asset)
                {
                    return Err(KnowledgeRecentChangesPortError::IndexStale);
                }
            }
        }
        let next_cursor = has_more
            .then(|| encode_cursor(revision.as_str(), offset + request.limit()))
            .transpose()?;
        KnowledgeRecentChangesPage::new(items, revision, next_cursor)
            .map_err(|_| KnowledgeRecentChangesPortError::CorruptedProjection)
    }
}

fn encode_cursor(
    revision: &str,
    offset: usize,
) -> Result<KnowledgeRecentChangesCursor, KnowledgeRecentChangesPortError> {
    let body = format!("{revision}|{offset}");
    let encoded = format!(
        "changes:v1:{}",
        hex(&format!("{body}|{:016x}", cursor_checksum(&body)))
    );
    KnowledgeRecentChangesCursor::new(&encoded)
        .map_err(|_| KnowledgeRecentChangesPortError::CorruptedProjection)
}

fn decode_cursor(
    cursor: &KnowledgeRecentChangesCursor,
    expected_revision: &str,
) -> Result<usize, KnowledgeRecentChangesPortError> {
    let payload = cursor
        .revision_bound_handle()
        .strip_prefix("changes:v1:")
        .and_then(unhex)
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .ok_or(KnowledgeRecentChangesPortError::IndexStale)?;
    let mut fields = payload.rsplitn(2, '|');
    let checksum = fields
        .next()
        .and_then(|value| u64::from_str_radix(value, 16).ok())
        .ok_or(KnowledgeRecentChangesPortError::IndexStale)?;
    let body = fields
        .next()
        .ok_or(KnowledgeRecentChangesPortError::IndexStale)?;
    if cursor_checksum(body) != checksum {
        return Err(KnowledgeRecentChangesPortError::IndexStale);
    }
    let (revision, offset) = body
        .rsplit_once('|')
        .ok_or(KnowledgeRecentChangesPortError::IndexStale)?;
    if revision != expected_revision {
        return Err(KnowledgeRecentChangesPortError::IndexStale);
    }
    offset
        .parse()
        .map_err(|_| KnowledgeRecentChangesPortError::IndexStale)
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn unhex(value: &str) -> Option<Vec<u8>> {
    if value.len() % 2 != 0 {
        return None;
    }
    (0..value.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&value[index..index + 2], 16).ok())
        .collect()
}

fn cursor_checksum(value: &str) -> u64 {
    value
        .as_bytes()
        .iter()
        .fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        })
}
fn map_kind(
    value: ProjectionChangeKind,
) -> Result<KnowledgeChangeKind, KnowledgeRecentChangesPortError> {
    Ok(match value {
        ProjectionChangeKind::Created => KnowledgeChangeKind::Created,
        ProjectionChangeKind::Updated => KnowledgeChangeKind::Updated,
        ProjectionChangeKind::Restored => KnowledgeChangeKind::Restored,
        ProjectionChangeKind::Renamed => KnowledgeChangeKind::Renamed,
        ProjectionChangeKind::AssetAttached => KnowledgeChangeKind::AssetAttached,
        ProjectionChangeKind::AssetDetached => KnowledgeChangeKind::AssetDetached,
        ProjectionChangeKind::Deleted => {
            return Err(KnowledgeRecentChangesPortError::CorruptedProjection)
        }
    })
}
fn map_search(value: KnowledgeSearchPortError) -> KnowledgeRecentChangesPortError {
    match value {
        KnowledgeSearchPortError::StorageUnavailable => {
            KnowledgeRecentChangesPortError::StorageUnavailable
        }
        _ => KnowledgeRecentChangesPortError::IndexStale,
    }
}
fn map_change(
    _:cabinet_ports::knowledge_recent_changes_projection::KnowledgeRecentChangesProjectionPortError,
) -> KnowledgeRecentChangesPortError {
    KnowledgeRecentChangesPortError::CorruptedProjection
}
fn map_document(value: DocumentRepositoryError) -> KnowledgeRecentChangesPortError {
    match value {
        DocumentRepositoryError::StorageUnavailable => {
            KnowledgeRecentChangesPortError::StorageUnavailable
        }
        _ => KnowledgeRecentChangesPortError::CorruptedProjection,
    }
}

fn map_catalog(value: AssetMetadataCatalogError) -> KnowledgeRecentChangesPortError {
    match value {
        AssetMetadataCatalogError::StorageUnavailable => {
            KnowledgeRecentChangesPortError::StorageUnavailable
        }
        AssetMetadataCatalogError::InvalidLimit
        | AssetMetadataCatalogError::InvalidCursor
        | AssetMetadataCatalogError::Conflict
        | AssetMetadataCatalogError::CorruptedRecord
        | AssetMetadataCatalogError::UnsupportedSchema => {
            KnowledgeRecentChangesPortError::CorruptedProjection
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cabinet_domain::{
        access_context::{AccessAudience, TrustedAccessContext},
        asset::{
            AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
            AssetMetadata, AssetPreviewCapability,
        },
        document::{
            DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath,
            DocumentTitle,
        },
        projection_work::{ProjectionKind, ProjectionWorkIdentity},
        user::UserId,
        version::{CurrentDocumentSnapshot, VersionId},
        workspace::WorkspaceId,
    };
    use cabinet_ports::{
        asset_metadata_catalog::AssetMetadataCatalog,
        asset_search_index::AssetSearchProjectionWriter,
        document_repository::{CurrentDocumentRecord, DocumentRepository},
        knowledge_recent_changes::{
            KnowledgeRecentChangesPort, KnowledgeRecentChangesPortError,
            KnowledgeRecentChangesRequest,
        },
        knowledge_recent_changes_projection::KnowledgeRecentChangesProjectionPort,
        search_index::{SearchDocumentRecord, SearchIndex},
    };
    use std::{
        path::PathBuf,
        sync::{Arc, Mutex},
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn rejects_a_change_projection_mutation_after_candidate_reads() {
        let root = temporary_root();
        let workspace = WorkspaceId::new("snapshot-workspace").unwrap();
        let id = DocumentId::new("snapshot-document").unwrap();
        let body = DocumentBody::new("body", DocumentBodyPolicy::new(1024).unwrap()).unwrap();
        let metadata = DocumentMetadata::new(
            id.clone(),
            DocumentTitle::new("Safe title").unwrap(),
            DocumentPath::new("safe.md").unwrap(),
        )
        .unwrap();
        let mut documents = LocalDocumentRepository::new(root.clone());
        documents
            .put_current(
                &workspace,
                CurrentDocumentRecord::new(
                    metadata.clone(),
                    CurrentDocumentSnapshot::new(id.clone(), body.clone()),
                )
                .unwrap(),
            )
            .unwrap();
        let mut search = Fts5SearchIndex::in_memory().unwrap();
        search
            .upsert_document(
                &workspace,
                SearchDocumentRecord::new(
                    id.clone(),
                    metadata.title().clone(),
                    metadata.path().clone(),
                    body,
                ),
            )
            .unwrap();
        let changes = Arc::new(Mutex::new(DurableRecentChangesProjection::new(
            root.clone(),
        )));
        changes
            .lock()
            .unwrap()
            .replace_current_document_change(identity(&workspace, &id, 10))
            .unwrap();
        let writer = Arc::clone(&changes);
        let workspace_for_hook = workspace.clone();
        let id_for_hook = id.clone();
        let adapter = Fts5KnowledgeRecentChangesAdapter::new(
            search,
            documents,
            changes.lock().unwrap().clone(),
        )
        .with_after_candidate_reads_for_test(Arc::new(move || {
            writer
                .lock()
                .unwrap()
                .replace_current_document_change(identity(&workspace_for_hook, &id_for_hook, 20))
                .unwrap();
        }));

        assert_eq!(
            adapter
                .list_recent_current_changes(
                    &context(workspace),
                    KnowledgeRecentChangesRequest::new(10, None).unwrap(),
                )
                .unwrap_err(),
            KnowledgeRecentChangesPortError::IndexStale
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_a_document_catalog_mutation_after_candidate_reads() {
        let root = temporary_root();
        let workspace = WorkspaceId::new("document-snapshot-workspace").unwrap();
        let id = DocumentId::new("document-snapshot-document").unwrap();
        let body = DocumentBody::new("body", DocumentBodyPolicy::new(1024).unwrap()).unwrap();
        let metadata = DocumentMetadata::new(
            id.clone(),
            DocumentTitle::new("Safe title").unwrap(),
            DocumentPath::new("safe.md").unwrap(),
        )
        .unwrap();
        let mut documents = LocalDocumentRepository::new(root.clone());
        documents
            .put_current(
                &workspace,
                CurrentDocumentRecord::new(
                    metadata.clone(),
                    CurrentDocumentSnapshot::new(id.clone(), body.clone()),
                )
                .unwrap(),
            )
            .unwrap();
        let mut search = Fts5SearchIndex::in_memory().unwrap();
        search
            .upsert_document(
                &workspace,
                SearchDocumentRecord::new(
                    id.clone(),
                    metadata.title().clone(),
                    metadata.path().clone(),
                    body.clone(),
                ),
            )
            .unwrap();
        let mut changes = DurableRecentChangesProjection::new(root.clone());
        changes
            .replace_current_document_change(identity(&workspace, &id, 10))
            .unwrap();
        let root_for_hook = root.clone();
        let workspace_for_hook = workspace.clone();
        let id_for_hook = id.clone();
        let adapter = Fts5KnowledgeRecentChangesAdapter::new(search, documents, changes)
            .with_after_candidate_reads_for_test(Arc::new(move || {
                let updated_metadata = DocumentMetadata::new(
                    id_for_hook.clone(),
                    DocumentTitle::new("Changed title").unwrap(),
                    DocumentPath::new("safe.md").unwrap(),
                )
                .unwrap();
                LocalDocumentRepository::new(root_for_hook.clone())
                    .put_current(
                        &workspace_for_hook,
                        CurrentDocumentRecord::new(
                            updated_metadata,
                            CurrentDocumentSnapshot::new(id_for_hook.clone(), body.clone()),
                        )
                        .unwrap(),
                    )
                    .unwrap();
            }));

        assert_eq!(
            adapter
                .list_recent_current_changes(
                    &context(workspace),
                    KnowledgeRecentChangesRequest::new(10, None).unwrap(),
                )
                .unwrap_err(),
            KnowledgeRecentChangesPortError::IndexStale
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_an_asset_catalog_mutation_after_candidate_reads() {
        let root = temporary_root();
        let workspace = WorkspaceId::new("asset-snapshot-workspace").unwrap();
        let asset = AssetCatalogRecord::new(
            AssetMetadata::new(
                AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
                AssetFileName::new("safe-brief.pdf").unwrap(),
                AssetMediaType::new("application/pdf").unwrap(),
                12,
            )
            .unwrap(),
            1,
            AssetPreviewCapability::Pdf,
            AssetExtractionStatus::NotRequested,
        )
        .unwrap();
        let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
        catalog.put(&workspace, asset.clone()).unwrap();
        let mut search = Fts5SearchIndex::in_memory().unwrap();
        search
            .upsert_asset_projection(&workspace, asset.clone())
            .unwrap();
        let mut changes = DurableRecentChangesProjection::new(root.clone());
        changes
            .replace_current_asset_change(
                &workspace,
                asset.metadata().id(),
                cabinet_ports::knowledge_recent_changes_projection::KnowledgeRecentAssetChangeKind::Attached,
                10,
            )
            .unwrap();
        let root_for_hook = root.clone();
        let workspace_for_hook = workspace.clone();
        let asset_id_for_hook = asset.metadata().id().clone();
        let adapter = Fts5KnowledgeRecentChangesAdapter::new(
            search,
            LocalDocumentRepository::new(root.clone()),
            changes,
        )
        .with_asset_catalog(catalog)
        .with_after_candidate_reads_for_test(Arc::new(move || {
            DurableAssetMetadataCatalog::new(root_for_hook.clone())
                .archive(&workspace_for_hook, &asset_id_for_hook)
                .unwrap();
        }));

        assert_eq!(
            adapter
                .list_recent_current_changes(
                    &context(workspace),
                    KnowledgeRecentChangesRequest::new(10, None).unwrap(),
                )
                .unwrap_err(),
            KnowledgeRecentChangesPortError::IndexStale
        );
        let _ = std::fs::remove_dir_all(root);
    }

    fn identity(
        workspace: &WorkspaceId,
        id: &DocumentId,
        occurred_at: u64,
    ) -> ProjectionWorkIdentity {
        ProjectionWorkIdentity::for_change(
            workspace.clone(),
            id.clone(),
            VersionId::new("v1").unwrap(),
            ProjectionKind::Search,
            ProjectionChangeKind::Updated,
        )
        .with_occurred_at_epoch_ms(occurred_at)
        .unwrap()
    }

    fn context(workspace: WorkspaceId) -> TrustedAccessContext {
        TrustedAccessContext::new(
            UserId::new("owner").unwrap(),
            workspace,
            AccessAudience::new("test").unwrap(),
            vec![ToolScope::Query],
        )
        .unwrap()
    }

    fn temporary_root() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("cabinet-recent-snapshot-{nonce}"))
    }
}
