#![cfg(feature = "p1-fts5")]

use std::{fs, path::PathBuf};

use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    asset::{
        AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetLifecycleState,
        AssetMediaType, AssetMetadata, AssetPreviewCapability,
    },
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_platform::{
    fts5_knowledge_asset_metadata::Fts5KnowledgeAssetMetadataAdapter,
    fts5_search_index::Fts5SearchIndex,
};
use cabinet_ports::{
    asset_metadata_catalog::AssetMetadataCatalog,
    asset_search_index::AssetSearchProjectionWriter,
    knowledge_asset_metadata::{KnowledgeAssetMetadataPort, KnowledgeAssetMetadataPortError},
    knowledge_search::{KnowledgeSearchPort, KnowledgeSearchQuery, KnowledgeSourceKind},
};

#[test]
fn selected_adapter_reads_safe_metadata_from_an_opaque_current_asset_resource() {
    let workspace = WorkspaceId::new("workspace-asset-read").unwrap();
    let record = record();
    let root = temporary_root("available");
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    catalog.put(&workspace, record.clone()).unwrap();
    let mut search = Fts5SearchIndex::in_memory().unwrap();
    search.upsert_asset_projection(&workspace, record).unwrap();
    let resource = search_resource(&search, &workspace);

    let output = Fts5KnowledgeAssetMetadataAdapter::new(search, catalog)
        .read_current_asset_metadata(&read_context(&workspace), &resource)
        .unwrap();

    assert_eq!(output.resource(), &resource);
    assert_eq!(output.label().as_str(), "safe-manual.pdf");
    assert_eq!(output.media_type().as_str(), "application/pdf");
    assert!(output.citation().as_str().starts_with("citation:v1:"));
    assert_ne!(
        output.citation().as_str(),
        format!("citation:v1:{}", "a".repeat(64))
    );
    assert!(output
        .source_revision()
        .as_str()
        .starts_with("source-revision:v1:"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn archived_catalog_record_fails_closed_when_its_search_projection_is_stale() {
    let workspace = WorkspaceId::new("workspace-asset-stale").unwrap();
    let active = record();
    let archived = active
        .clone()
        .with_lifecycle(AssetLifecycleState::Archived)
        .unwrap();
    let root = temporary_root("stale");
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    catalog.put(&workspace, archived).unwrap();
    let mut search = Fts5SearchIndex::in_memory().unwrap();
    search.upsert_asset_projection(&workspace, active).unwrap();
    let resource = search_resource(&search, &workspace);

    let error = Fts5KnowledgeAssetMetadataAdapter::new(search, catalog)
        .read_current_asset_metadata(&read_context(&workspace), &resource)
        .unwrap_err();

    assert_eq!(error, KnowledgeAssetMetadataPortError::IndexStale);
    let _ = fs::remove_dir_all(root);
}

fn search_resource(
    search: &Fts5SearchIndex,
    workspace: &WorkspaceId,
) -> cabinet_ports::knowledge_search::KnowledgeResourceHandle {
    search
        .search_current(
            &search_context(workspace),
            KnowledgeSearchQuery::new("manual", vec![KnowledgeSourceKind::AssetMetadata], 10, None)
                .unwrap(),
        )
        .unwrap()
        .results()[0]
        .resource()
        .clone()
}

fn record() -> AssetCatalogRecord {
    AssetCatalogRecord::new(
        AssetMetadata::new(
            AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
            AssetFileName::new("safe-manual.pdf").unwrap(),
            AssetMediaType::new("application/pdf").unwrap(),
            12,
        )
        .unwrap(),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap()
}

fn read_context(workspace: &WorkspaceId) -> TrustedAccessContext {
    context(workspace, ToolScope::Read)
}

fn search_context(workspace: &WorkspaceId) -> TrustedAccessContext {
    context(workspace, ToolScope::Search)
}

fn context(workspace: &WorkspaceId, scope: ToolScope) -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("owner").unwrap(),
        workspace.clone(),
        AccessAudience::new("test").unwrap(),
        vec![scope],
    )
    .unwrap()
}

fn temporary_root(suffix: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "cabinet-asset-metadata-{}-{}",
        std::process::id(),
        suffix
    ))
}
