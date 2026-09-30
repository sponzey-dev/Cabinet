#![cfg(feature = "p1-fts5")]
use cabinet_adapters::{
    durable_asset_metadata_catalog::DurableAssetMetadataCatalog,
    durable_recent_changes_projection::DurableRecentChangesProjection,
    local_document_repository::LocalDocumentRepository,
};
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    asset::{
        AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
        AssetMetadata, AssetPreviewCapability,
    },
    document::{
        DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
    },
    projection_work::{ProjectionChangeKind, ProjectionKind, ProjectionWorkIdentity},
    tool::ToolScope,
    user::UserId,
    version::{CurrentDocumentSnapshot, VersionId},
    workspace::WorkspaceId,
};
use cabinet_platform::{
    fts5_knowledge_recent_changes::Fts5KnowledgeRecentChangesAdapter,
    fts5_search_index::Fts5SearchIndex,
};
use cabinet_ports::{
    asset_metadata_catalog::AssetMetadataCatalog,
    asset_search_index::AssetSearchProjectionWriter,
    document_repository::{CurrentDocumentRecord, DocumentRepository},
    knowledge_recent_changes::{
        KnowledgeRecentChangesCursor, KnowledgeRecentChangesPort, KnowledgeRecentChangesPortError,
        KnowledgeRecentChangesRequest,
    },
    knowledge_recent_changes_projection::KnowledgeRecentChangesProjectionPort,
    search_index::{SearchDocumentRecord, SearchIndex},
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

static TEMPORARY_ROOT_SEQUENCE: AtomicU64 = AtomicU64::new(0);
#[test]
fn current_fts5_document_change_becomes_a_safe_recent_change() {
    let root = temp();
    let workspace = WorkspaceId::new("workspace").unwrap();
    let id = DocumentId::new("doc").unwrap();
    let mut docs = LocalDocumentRepository::new(root.clone());
    let body = DocumentBody::new("body", DocumentBodyPolicy::new(1024).unwrap()).unwrap();
    let metadata = DocumentMetadata::new(
        id.clone(),
        DocumentTitle::new("Safe title").unwrap(),
        DocumentPath::new("safe.md").unwrap(),
    )
    .unwrap();
    docs.put_current(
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
    let mut changes = DurableRecentChangesProjection::new(root.clone());
    changes
        .replace_current_document_change(
            ProjectionWorkIdentity::for_change(
                workspace.clone(),
                id,
                VersionId::new("v1").unwrap(),
                ProjectionKind::Search,
                ProjectionChangeKind::Updated,
            )
            .with_occurred_at_epoch_ms(1_723_960_000_123)
            .unwrap(),
        )
        .unwrap();
    let page = Fts5KnowledgeRecentChangesAdapter::new(search, docs, changes)
        .list_recent_current_changes(
            &context(workspace),
            KnowledgeRecentChangesRequest::new(10, None).unwrap(),
        )
        .unwrap();
    assert_eq!(page.items().len(), 1);
    assert_eq!(page.items()[0].summary().as_str(), "Safe title");
    assert_eq!(
        page.items()[0].source_kind(),
        cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangeSourceKind::Document
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn current_recent_changes_rejects_an_oversized_opaque_cursor_at_the_public_query_boundary() {
    let root = temp();
    let workspace = WorkspaceId::new("workspace-oversized-cursor").unwrap();
    let adapter = Fts5KnowledgeRecentChangesAdapter::new(
        Fts5SearchIndex::in_memory().unwrap(),
        LocalDocumentRepository::new(root.clone()),
        DurableRecentChangesProjection::new(root.clone()),
    );
    let cursor = KnowledgeRecentChangesCursor::new(&format!("changes:v1:{}", "a".repeat(245)))
        .expect("grammar-valid oversized opaque cursor");

    assert_eq!(
        adapter
            .list_recent_current_changes(
                &context(workspace),
                KnowledgeRecentChangesRequest::new(10, Some(cursor)).unwrap(),
            )
            .expect_err("oversized cursor must fail closed"),
        KnowledgeRecentChangesPortError::IndexStale,
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn current_asset_change_is_merged_with_document_changes_in_newest_first_order() {
    let root = temp();
    let workspace = WorkspaceId::new("workspace-assets").unwrap();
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
    let id = DocumentId::new("older-doc").unwrap();
    let body = DocumentBody::new("body", DocumentBodyPolicy::new(1024).unwrap()).unwrap();
    let metadata = DocumentMetadata::new(
        id.clone(),
        DocumentTitle::new("Older document").unwrap(),
        DocumentPath::new("older.md").unwrap(),
    )
    .unwrap();
    let mut docs = LocalDocumentRepository::new(root.clone());
    docs.put_current(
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
        .upsert_asset_projection(&workspace, asset.clone())
        .unwrap();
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
    let mut changes = DurableRecentChangesProjection::new(root.clone());
    changes
        .replace_current_asset_change(
            &workspace,
            asset.metadata().id(),
            cabinet_ports::knowledge_recent_changes_projection::KnowledgeRecentAssetChangeKind::Attached,
            1_723_960_000_456,
        )
        .unwrap();
    changes
        .replace_current_document_change(
            ProjectionWorkIdentity::for_change(
                workspace.clone(),
                id,
                VersionId::new("v1").unwrap(),
                ProjectionKind::Search,
                ProjectionChangeKind::Updated,
            )
            .with_occurred_at_epoch_ms(1_723_960_000_123)
            .unwrap(),
        )
        .unwrap();

    let adapter =
        Fts5KnowledgeRecentChangesAdapter::new(search, docs, changes).with_asset_catalog(catalog);
    let page = adapter
        .list_recent_current_changes(
            &context(workspace.clone()),
            KnowledgeRecentChangesRequest::new(1, None).unwrap(),
        )
        .unwrap();

    assert_eq!(page.items().len(), 1);
    assert_eq!(page.items()[0].summary().as_str(), "safe-brief.pdf");
    assert_eq!(
        page.items()[0].source_kind(),
        cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangeSourceKind::AssetMetadata
    );
    assert_eq!(
        page.items()[0].kind(),
        cabinet_ports::knowledge_recent_changes::KnowledgeChangeKind::AssetAttached
    );
    let cursor = page.next_cursor().unwrap().clone();
    let second_page = adapter
        .list_recent_current_changes(
            &context(workspace.clone()),
            KnowledgeRecentChangesRequest::new(1, Some(cursor.clone())).unwrap(),
        )
        .unwrap();
    assert_eq!(second_page.items().len(), 1);
    assert_eq!(second_page.items()[0].summary().as_str(), "Older document");
    assert!(second_page.next_cursor().is_none());
    let tampered = KnowledgeRecentChangesCursor::new(&format!("{}0", cursor.as_str())).unwrap();
    assert_eq!(
        adapter
            .list_recent_current_changes(
                &context(workspace),
                KnowledgeRecentChangesRequest::new(1, Some(tampered)).unwrap(),
            )
            .unwrap_err(),
        KnowledgeRecentChangesPortError::IndexStale
    );
    let _ = fs::remove_dir_all(root);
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
fn temp() -> PathBuf {
    std::env::temp_dir().join(format!(
        "cabinet-recent-platform-{}-{}",
        std::process::id(),
        TEMPORARY_ROOT_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ))
}
