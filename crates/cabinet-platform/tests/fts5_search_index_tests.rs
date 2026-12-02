#![cfg(feature = "p1-fts5")]

use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
use cabinet_adapters::durable_asset_search_projection_work_repository::DurableAssetSearchProjectionWorkRepository;
use cabinet_domain::asset::{
    AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetLifecycleState,
    AssetMediaType, AssetMetadata, AssetPreviewCapability,
};
use cabinet_domain::asset_search_projection_work::{
    AssetMetadataDigest, AssetSearchProjectionWork, AssetSearchTombstone,
};
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    tool::ToolScope,
    user::UserId,
};
use cabinet_domain::{
    document::{DocumentBody, DocumentBodyPolicy, DocumentId, DocumentPath, DocumentTitle},
    workspace::WorkspaceId,
};
use cabinet_platform::fts5_asset_projection_runtime::run_fts5_asset_projection_worker;
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::asset_metadata_catalog::AssetMetadataCatalog;
use cabinet_ports::asset_search_index::{
    AssetSearchIndex, AssetSearchProjectionWriter, AssetSearchQuery,
};
use cabinet_ports::asset_search_projection_work::AssetSearchProjectionWorkRepository;
use cabinet_ports::knowledge_search::{
    KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchQuery, KnowledgeSourceKind,
};
use cabinet_ports::search_index::{
    SearchDocumentRecord, SearchIndex, SearchProjectionTag, SearchQuery,
};
use cabinet_usecases::asset_search_projection_worker::AssetSearchProjectionWorkerPolicy;

#[test]
fn document_projection_readback_requires_exact_content_and_tags() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    let make = |body: &str, tag: &str| SearchDocumentRecord::new(
        DocumentId::new("document").unwrap(), DocumentTitle::new("제목").unwrap(),
        DocumentPath::new("document.md").unwrap(),
        DocumentBody::new(body, DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
    ).with_tags(vec![SearchProjectionTag::new(tag).unwrap()]).unwrap();
    let expected = make("한글 본문", "태그");
    assert!(!index.matches_document_projection(&workspace, &expected).unwrap());
    index.upsert_document(&workspace, expected.clone()).unwrap();
    assert!(index.matches_document_projection(&workspace, &expected).unwrap());
    assert!(!index.matches_document_projection(&workspace, &make("다른 본문", "태그")).unwrap());
    assert!(!index.matches_document_projection(&workspace, &make("한글 본문", "다른태그")).unwrap());
    index.delete_document(&workspace, expected.document_id()).unwrap();
    assert!(!index.matches_document_projection(&workspace, &expected).unwrap());
}

#[test]
fn warm_reader_does_not_backfill_missing_projection_keys() {
    let root = std::env::temp_dir().join(format!("cabinet-fts5-read-only-backfill-{}", std::process::id()));
    let _ = std::fs::remove_file(&root);
    let workspace = WorkspaceId::new("workspace").unwrap();
    let mut index = Fts5SearchIndex::open(&root).unwrap();
    index.upsert_document(&workspace, SearchDocumentRecord::new(
        DocumentId::new("warm-document").unwrap(), DocumentTitle::new("Warm title").unwrap(),
        DocumentPath::new("warm.md").unwrap(),
        DocumentBody::new("warm needle", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
    )).unwrap();
    drop(index);
    let connection = rusqlite::Connection::open(&root).unwrap();
    connection.execute("DELETE FROM document_projection_keys", []).unwrap();
    drop(connection);
    let before = std::fs::read(&root).unwrap();
    let mut index = Fts5SearchIndex::open_read_only(&root).unwrap();
    assert!(index.needs_key_backfill().unwrap());
    assert_eq!(index.search(&workspace, SearchQuery::new("needle", 10).unwrap()).unwrap().results().len(), 1);
    assert!(index.delete_document(&workspace, &DocumentId::new("warm-document").unwrap()).is_err());
    drop(index);
    assert!(std::fs::read(&root).unwrap() == before, "warm reader must not backfill keys or permit writes");
    let writer = Fts5SearchIndex::open_initialized_writer(&root).unwrap();
    assert!(writer.needs_key_backfill().unwrap(), "scoped writer open must not backfill globally");
    drop(writer);
    assert!(std::fs::read(&root).unwrap() == before);
    std::fs::remove_file(root).unwrap();
}

#[test]
fn read_only_open_does_not_create_missing_index_or_repair_incomplete_schema() {
    let root = std::env::temp_dir().join(format!("cabinet-fts5-read-only-schema-{}", std::process::id()));
    let _ = std::fs::remove_file(&root);
    assert!(Fts5SearchIndex::open_read_only(&root).is_err());
    assert!(Fts5SearchIndex::open_initialized_writer(&root).is_err());
    assert!(!root.exists());
    let connection = rusqlite::Connection::open(&root).unwrap();
    connection.execute("CREATE TABLE unrelated(value TEXT)", []).unwrap();
    drop(connection);
    let before = std::fs::read(&root).unwrap();
    assert!(Fts5SearchIndex::open_read_only(&root).is_err());
    assert!(std::fs::read(&root).unwrap() == before);
    std::fs::remove_file(root).unwrap();
}

#[test]
fn read_only_open_refuses_wal_mode_and_recovery_sidecars_without_mutation() {
    let root = std::env::temp_dir().join(format!("cabinet-fts5-read-only-wal-{}", std::process::id()));
    let _ = std::fs::remove_file(&root);
    drop(Fts5SearchIndex::open(&root).unwrap());
    let mut journal = root.as_os_str().to_os_string();
    journal.push("-journal");
    let journal = std::path::PathBuf::from(journal);
    std::fs::write(&journal, b"synthetic recovery evidence").unwrap();
    let before = std::fs::read(&root).unwrap();
    assert!(Fts5SearchIndex::open_read_only(&root).is_err());
    assert!(std::fs::read(&root).unwrap() == before);
    assert!(std::fs::read(&journal).unwrap() == b"synthetic recovery evidence");
    std::fs::remove_file(journal).unwrap();
    let connection = rusqlite::Connection::open(&root).unwrap();
    connection.pragma_update(None, "journal_mode", "WAL").unwrap();
    drop(connection);
    let before = std::fs::read(&root).unwrap();
    assert!(Fts5SearchIndex::open_read_only(&root).is_err());
    assert!(std::fs::read(&root).unwrap() == before);
    for suffix in ["-wal", "-shm"] {
        let mut sidecar = root.as_os_str().to_os_string(); sidecar.push(suffix);
        assert!(!std::path::PathBuf::from(sidecar).exists());
    }
    std::fs::remove_file(root).unwrap();
}

#[test]
fn fts5_adapter_upserts_searches_and_deletes_through_the_legacy_port() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let mut index = Fts5SearchIndex::in_memory().expect("fts index");
    let record = SearchDocumentRecord::new(
        DocumentId::new("document").unwrap(),
        DocumentTitle::new("Search title").unwrap(),
        DocumentPath::new("search.md").unwrap(),
        DocumentBody::new("indexed phrase", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
    );

    index
        .upsert_document(&workspace, record.clone())
        .expect("upsert");
    assert_eq!(
        index
            .search(&workspace, SearchQuery::new("indexed", 10).unwrap())
            .unwrap()
            .results()
            .len(),
        1
    );
    index
        .delete_document(&workspace, record.document_id())
        .expect("delete");
    assert!(index
        .search(&workspace, SearchQuery::new("indexed", 10).unwrap())
        .unwrap()
        .results()
        .is_empty());
}

#[test]
fn fts5_adapter_batch_upserts_current_documents_in_one_projection_revision() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let policy = DocumentBodyPolicy::new(1024).unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    let initial_revision = index.current_source_revision(&workspace).unwrap();
    let records = (0..2)
        .map(|ordinal| {
            SearchDocumentRecord::new(
                DocumentId::new(&format!("document-{ordinal}")).unwrap(),
                DocumentTitle::new(&format!("Batch title {ordinal}")).unwrap(),
                DocumentPath::new(&format!("batch-{ordinal}.md")).unwrap(),
                DocumentBody::new("batch projection needle", policy).unwrap(),
            )
        })
        .collect::<Vec<_>>();

    index.upsert_documents(&workspace, &records).unwrap();

    assert_eq!(
        index
            .search(&workspace, SearchQuery::new("needle", 10).unwrap())
            .unwrap()
            .results()
            .len(),
        2
    );
    assert_ne!(
        index.current_source_revision(&workspace).unwrap(),
        initial_revision
    );
}

#[test]
fn durable_fts5_projection_survives_reopen() {
    let root = std::env::temp_dir().join(format!("cabinet-fts5-reopen-{}", std::process::id()));
    let _ = std::fs::remove_file(&root);
    let workspace = WorkspaceId::new("workspace").unwrap();
    {
        let mut index = Fts5SearchIndex::open(&root).unwrap();
        let record = SearchDocumentRecord::new(
            DocumentId::new("document").unwrap(),
            DocumentTitle::new("Durable title").unwrap(),
            DocumentPath::new("durable.md").unwrap(),
            DocumentBody::new("durable body", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
        );
        index.upsert_document(&workspace, record).unwrap();
    }
    let index = Fts5SearchIndex::open(&root).unwrap();
    assert_eq!(
        index
            .search(&workspace, SearchQuery::new("durable", 10).unwrap())
            .unwrap()
            .results()
            .len(),
        1
    );
    let _ = std::fs::remove_file(root);
}

#[test]
fn fts5_adapter_indexes_asset_metadata_without_document_catalog_reads() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let record = AssetCatalogRecord::new(
        AssetMetadata::new(
            asset.clone(),
            AssetFileName::new("searchable-manual.pdf").unwrap(),
            AssetMediaType::new("application/pdf").unwrap(),
            12,
        )
        .unwrap(),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    index.upsert_asset_projection(&workspace, record).unwrap();
    assert_eq!(
        index
            .search_assets(&workspace, AssetSearchQuery::new("manual", 10).unwrap())
            .unwrap()
            .results()
            .len(),
        1
    );
    index.delete_asset_projection(&workspace, &asset).unwrap();
    assert!(index
        .search_assets(&workspace, AssetSearchQuery::new("manual", 10).unwrap())
        .unwrap()
        .results()
        .is_empty());
}

#[test]
fn fts5_batch_asset_upsert_tombstones_archived_asset_and_its_resource() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let asset = AssetId::from_sha256_hex(&"f".repeat(64)).unwrap();
    let active = AssetCatalogRecord::new(
        AssetMetadata::new(
            asset.clone(),
            AssetFileName::new("batch-tombstone-manual.pdf").unwrap(),
            AssetMediaType::new("application/pdf").unwrap(),
            12,
        )
        .unwrap(),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    index
        .upsert_asset_projections(&workspace, &[active.clone()])
        .unwrap();
    let resource = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new(
                "tombstone",
                vec![KnowledgeSourceKind::AssetMetadata],
                10,
                None,
            )
            .unwrap(),
        )
        .unwrap()
        .results()[0]
        .resource()
        .clone();

    let archived = active
        .with_lifecycle(AssetLifecycleState::Archived)
        .unwrap();
    index
        .upsert_asset_projections(&workspace, &[archived])
        .unwrap();

    assert!(index
        .search_assets(&workspace, AssetSearchQuery::new("tombstone", 10).unwrap())
        .unwrap()
        .results()
        .is_empty());
    assert!(index
        .resolve_asset_resource(&workspace, &resource)
        .unwrap()
        .is_none());
}

#[test]
fn fts5_v2_search_returns_safe_asset_metadata_results() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let asset = AssetId::from_sha256_hex(&"e".repeat(64)).unwrap();
    let record = AssetCatalogRecord::new(
        AssetMetadata::new(
            asset.clone(),
            AssetFileName::new("safe-asset-manual.pdf").unwrap(),
            AssetMediaType::new("application/pdf").unwrap(),
            12,
        )
        .unwrap(),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    index.upsert_asset_projection(&workspace, record).unwrap();

    let page = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new("manual", vec![KnowledgeSourceKind::AssetMetadata], 10, None)
                .unwrap(),
        )
        .unwrap();
    assert_eq!(page.results().len(), 1);
    assert_eq!(
        page.results()[0].source_kind(),
        KnowledgeSourceKind::AssetMetadata
    );
    assert!(page.results()[0]
        .resource()
        .as_str()
        .starts_with("resource:v1:"));
    assert!(!page.results()[0]
        .resource()
        .as_str()
        .contains(asset.as_str()));
    assert_eq!(
        index
            .resolve_asset_resource(&workspace, page.results()[0].resource())
            .unwrap(),
        Some(asset)
    );
}

#[test]
fn fts5_v2_search_mixes_requested_kinds_without_cross_workspace_results() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let other_workspace = WorkspaceId::new("other-workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    index
        .upsert_document(
            &workspace,
            SearchDocumentRecord::new(
                DocumentId::new("document").unwrap(),
                DocumentTitle::new("Shared document").unwrap(),
                DocumentPath::new("shared.md").unwrap(),
                DocumentBody::new("unrelated", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
            ),
        )
        .unwrap();
    for (target_workspace, value) in [(&workspace, "d"), (&other_workspace, "f")] {
        let asset = AssetId::from_sha256_hex(&value.repeat(64)).unwrap();
        let record = AssetCatalogRecord::new(
            AssetMetadata::new(
                asset,
                AssetFileName::new("shared-asset.pdf").unwrap(),
                AssetMediaType::new("application/pdf").unwrap(),
                12,
            )
            .unwrap(),
            1,
            AssetPreviewCapability::Pdf,
            AssetExtractionStatus::NotRequested,
        )
        .unwrap();
        index
            .upsert_asset_projection(target_workspace, record)
            .unwrap();
    }

    let page = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new(
                "shared",
                vec![
                    KnowledgeSourceKind::Document,
                    KnowledgeSourceKind::AssetMetadata,
                ],
                10,
                None,
            )
            .unwrap(),
        )
        .unwrap();
    assert_eq!(page.results().len(), 2);
    assert!(page
        .results()
        .iter()
        .any(|result| result.source_kind() == KnowledgeSourceKind::Document));
    assert!(page
        .results()
        .iter()
        .any(|result| result.source_kind() == KnowledgeSourceKind::AssetMetadata));
}

#[test]
fn fts5_mixed_knowledge_search_ranks_exact_primary_label_before_partial_label() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    index
        .upsert_document(
            &workspace,
            SearchDocumentRecord::new(
                DocumentId::new("partial-document").unwrap(),
                DocumentTitle::new("Needle notes").unwrap(),
                DocumentPath::new("partial.md").unwrap(),
                DocumentBody::new("unrelated", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
            ),
        )
        .unwrap();
    index
        .upsert_asset_projection(
            &workspace,
            AssetCatalogRecord::new(
                AssetMetadata::new(
                    AssetId::from_sha256_hex(&"a".repeat(64)).unwrap(),
                    AssetFileName::new("needle").unwrap(),
                    AssetMediaType::new("application/pdf").unwrap(),
                    12,
                )
                .unwrap(),
                1,
                AssetPreviewCapability::Pdf,
                AssetExtractionStatus::NotRequested,
            )
            .unwrap(),
        )
        .unwrap();
    let page = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new(
                "needle",
                vec![
                    KnowledgeSourceKind::Document,
                    KnowledgeSourceKind::AssetMetadata,
                ],
                10,
                None,
            )
            .unwrap(),
        )
        .unwrap();

    assert_eq!(
        page.results()
            .iter()
            .map(|result| (result.source_kind(), result.title().as_str()))
            .collect::<Vec<_>>(),
        vec![
            (KnowledgeSourceKind::AssetMetadata, "needle"),
            (KnowledgeSourceKind::Document, "Needle notes"),
        ]
    );
}

#[test]
fn fts5_mixed_tiered_search_cursor_traverses_each_result_once() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    for (id, title) in [
        ("exact-document", "Needle"),
        ("partial-document", "Needle notes"),
    ] {
        index
            .upsert_document(
                &workspace,
                SearchDocumentRecord::new(
                    DocumentId::new(id).unwrap(),
                    DocumentTitle::new(title).unwrap(),
                    DocumentPath::new(&format!("{id}.md")).unwrap(),
                    DocumentBody::new("unrelated", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
                ),
            )
            .unwrap();
    }
    for (value, file_name) in [("a", "needle"), ("b", "Needle appendix")] {
        index
            .upsert_asset_projection(
                &workspace,
                AssetCatalogRecord::new(
                    AssetMetadata::new(
                        AssetId::from_sha256_hex(&value.repeat(64)).unwrap(),
                        AssetFileName::new(file_name).unwrap(),
                        AssetMediaType::new("application/pdf").unwrap(),
                        12,
                    )
                    .unwrap(),
                    1,
                    AssetPreviewCapability::Pdf,
                    AssetExtractionStatus::NotRequested,
                )
                .unwrap(),
            )
            .unwrap();
    }
    let query = |cursor| {
        KnowledgeSearchQuery::new(
            "needle",
            vec![
                KnowledgeSourceKind::Document,
                KnowledgeSourceKind::AssetMetadata,
            ],
            2,
            cursor,
        )
        .unwrap()
    };

    let first = index.search_current(&context, query(None)).unwrap();
    let second = index
        .search_current(&context, query(first.next_cursor().cloned()))
        .unwrap();

    assert_eq!(
        first
            .results()
            .iter()
            .chain(second.results())
            .map(|result| (result.source_kind(), result.title().as_str()))
            .collect::<Vec<_>>(),
        vec![
            (KnowledgeSourceKind::AssetMetadata, "needle"),
            (KnowledgeSourceKind::Document, "Needle"),
            (KnowledgeSourceKind::AssetMetadata, "Needle appendix"),
            (KnowledgeSourceKind::Document, "Needle notes"),
        ]
    );
    assert!(second.next_cursor().is_none());
}

#[test]
fn fts5_mixed_knowledge_search_ranks_exact_tag_before_body_only_match() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    index
        .upsert_document(
            &workspace,
            SearchDocumentRecord::new(
                DocumentId::new("body-document").unwrap(),
                DocumentTitle::new("A body document").unwrap(),
                DocumentPath::new("body.md").unwrap(),
                DocumentBody::new("needle in body", DocumentBodyPolicy::new(1024).unwrap())
                    .unwrap(),
            ),
        )
        .unwrap();
    index
        .upsert_document(
            &workspace,
            SearchDocumentRecord::new(
                DocumentId::new("tagged-document").unwrap(),
                DocumentTitle::new("Z tagged document").unwrap(),
                DocumentPath::new("tagged.md").unwrap(),
                DocumentBody::new("unrelated", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
            )
            .with_tags(vec![SearchProjectionTag::new("needle").unwrap()])
            .unwrap(),
        )
        .unwrap();

    let page = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new(
                "needle",
                vec![
                    KnowledgeSourceKind::Document,
                    KnowledgeSourceKind::AssetMetadata,
                ],
                10,
                None,
            )
            .unwrap(),
        )
        .unwrap();
    assert_eq!(
        page.results()
            .iter()
            .map(|result| result.title().as_str())
            .collect::<Vec<_>>(),
        vec!["Z tagged document", "A body document"]
    );
}

#[test]
fn fts5_document_only_knowledge_search_ranks_exact_tag_before_body_only_match() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    for (id, title, body, tags) in [
        ("body-document", "A body document", "needle in body", vec![]),
        (
            "tag-document",
            "Z tag document",
            "unrelated",
            vec!["needle"],
        ),
    ] {
        let record = SearchDocumentRecord::new(
            DocumentId::new(id).unwrap(),
            DocumentTitle::new(title).unwrap(),
            DocumentPath::new(&format!("{id}.md")).unwrap(),
            DocumentBody::new(body, DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
        )
        .with_tags(
            tags.into_iter()
                .map(|tag| SearchProjectionTag::new(tag).unwrap())
                .collect(),
        )
        .unwrap();
        index.upsert_document(&workspace, record).unwrap();
    }

    let page = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new("needle", vec![KnowledgeSourceKind::Document], 10, None)
                .unwrap(),
        )
        .unwrap();
    assert_eq!(
        page.results()
            .iter()
            .map(|result| result.title().as_str())
            .collect::<Vec<_>>(),
        vec!["Z tag document", "A body document"]
    );
}

#[test]
fn fts5_asset_only_knowledge_search_ranks_exact_filename_before_media_type_match() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    for (value, file_name) in [("a", "unrelated"), ("b", "pdf")] {
        index
            .upsert_asset_projection(
                &workspace,
                AssetCatalogRecord::new(
                    AssetMetadata::new(
                        AssetId::from_sha256_hex(&value.repeat(64)).unwrap(),
                        AssetFileName::new(file_name).unwrap(),
                        AssetMediaType::new("application/pdf").unwrap(),
                        12,
                    )
                    .unwrap(),
                    1,
                    AssetPreviewCapability::Pdf,
                    AssetExtractionStatus::NotRequested,
                )
                .unwrap(),
            )
            .unwrap();
    }

    let page = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new("pdf", vec![KnowledgeSourceKind::AssetMetadata], 10, None)
                .unwrap(),
        )
        .unwrap();
    assert_eq!(
        page.results()
            .iter()
            .map(|result| result.title().as_str())
            .collect::<Vec<_>>(),
        vec!["pdf", "unrelated"]
    );
}

#[test]
fn durable_asset_work_updates_and_tombstones_the_fts5_asset_projection() {
    let root = std::env::temp_dir().join(format!("cabinet-fts5-asset-work-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let asset = AssetId::from_sha256_hex(&"b".repeat(64)).unwrap();
    let record = AssetCatalogRecord::new(
        AssetMetadata::new(
            asset.clone(),
            AssetFileName::new("durable-manual.pdf").unwrap(),
            AssetMediaType::new("application/pdf").unwrap(),
            12,
        )
        .unwrap(),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap();
    let mut metadata = DurableAssetMetadataCatalog::new(root.clone());
    metadata.put(&workspace, record).unwrap();
    let mut queue = DurableAssetSearchProjectionWorkRepository::new(root.clone());
    queue
        .enqueue(AssetSearchProjectionWork::upsert(
            workspace.clone(),
            asset.clone(),
            AssetMetadataDigest::from_sha256_hex(&"c".repeat(64)).unwrap(),
        ))
        .unwrap();
    let mut index = Fts5SearchIndex::open(&root.join("search.sqlite")).unwrap();
    assert_eq!(
        run_fts5_asset_projection_worker(
            AssetSearchProjectionWorkerPolicy::new(10, 3).unwrap(),
            &mut queue,
            &metadata,
            &mut index,
        )
        .unwrap()
        .ready_count(),
        1
    );
    assert_eq!(
        index
            .search_assets(&workspace, AssetSearchQuery::new("durable", 10).unwrap())
            .unwrap()
            .results()
            .len(),
        1
    );
    let resource = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new(
                "durable",
                vec![KnowledgeSourceKind::AssetMetadata],
                10,
                None,
            )
            .unwrap(),
        )
        .unwrap()
        .results()[0]
        .resource()
        .clone();
    drop(index);
    let mut index = Fts5SearchIndex::open(&root.join("search.sqlite")).unwrap();
    assert_eq!(
        index.resolve_asset_resource(&workspace, &resource).unwrap(),
        Some(asset.clone())
    );

    metadata.archive(&workspace, &asset).unwrap();
    queue
        .enqueue(AssetSearchProjectionWork::delete(
            workspace.clone(),
            asset.clone(),
            AssetSearchTombstone::from_sha256_hex(&"d".repeat(64)).unwrap(),
        ))
        .unwrap();
    assert_eq!(
        run_fts5_asset_projection_worker(
            AssetSearchProjectionWorkerPolicy::new(10, 3).unwrap(),
            &mut queue,
            &metadata,
            &mut index,
        )
        .unwrap()
        .ready_count(),
        1
    );
    assert!(index
        .search_assets(&workspace, AssetSearchQuery::new("durable", 10).unwrap())
        .unwrap()
        .results()
        .is_empty());
    assert!(index
        .resolve_asset_resource(&workspace, &resource)
        .unwrap()
        .is_none());
    drop(index);
    let index = Fts5SearchIndex::open(&root.join("search.sqlite")).unwrap();
    assert!(index
        .search_assets(&workspace, AssetSearchQuery::new("durable", 10).unwrap())
        .unwrap()
        .results()
        .is_empty());
    assert!(index
        .resolve_asset_resource(&workspace, &resource)
        .unwrap()
        .is_none());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn fts5_adapter_keeps_same_terms_isolated_by_workspace() {
    let first = WorkspaceId::new("first").unwrap();
    let second = WorkspaceId::new("second").unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    let record = |id: &str| {
        SearchDocumentRecord::new(
            DocumentId::new(id).unwrap(),
            DocumentTitle::new("Shared phrase").unwrap(),
            DocumentPath::new("shared.md").unwrap(),
            DocumentBody::new("isolated needle", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
        )
    };
    index.upsert_document(&first, record("first-doc")).unwrap();
    index
        .upsert_document(&second, record("second-doc"))
        .unwrap();

    let results = index
        .search(&first, SearchQuery::new("needle", 10).unwrap())
        .unwrap();
    assert_eq!(results.results().len(), 1);
    assert_eq!(results.results()[0].document_id().as_str(), "first-doc");
}

#[test]
fn fts5_adapter_treats_fts_syntax_characters_as_plain_search_text() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let index = Fts5SearchIndex::in_memory().unwrap();

    assert!(index
        .search(&workspace, SearchQuery::new("\"", 10).unwrap())
        .is_ok());
}

#[test]
fn fts5_adapter_searches_parser_derived_tags_without_a_body_match() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    let record = SearchDocumentRecord::new(
        DocumentId::new("document").unwrap(),
        DocumentTitle::new("Unrelated title").unwrap(),
        DocumentPath::new("unrelated.md").unwrap(),
        DocumentBody::new("unrelated body", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
    )
    .with_tags(vec![SearchProjectionTag::new("research/search").unwrap()])
    .unwrap();
    index.upsert_document(&workspace, record).unwrap();

    let page = index
        .search(&workspace, SearchQuery::new("research/search", 10).unwrap())
        .unwrap();
    assert_eq!(page.results().len(), 1);
    assert_eq!(page.results()[0].title().as_str(), "Unrelated title");
}

#[test]
fn fts5_adapter_exposes_only_safe_current_knowledge_results() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    index
        .upsert_document(
            &workspace,
            SearchDocumentRecord::new(
                DocumentId::new("document").unwrap(),
                DocumentTitle::new("Safe title").unwrap(),
                DocumentPath::new("safe.md").unwrap(),
                DocumentBody::new("safe needle", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
            ),
        )
        .unwrap();

    let page = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new("needle", vec![KnowledgeSourceKind::Document], 10, None)
                .unwrap(),
        )
        .unwrap();
    assert_eq!(page.results().len(), 1);
    assert!(page.results()[0]
        .resource()
        .as_str()
        .starts_with("resource:v1:"));
}

#[test]
fn fts5_v2_document_body_match_returns_bounded_plain_context_snippet() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    index
        .upsert_document(
            &workspace,
            SearchDocumentRecord::new(
                DocumentId::new("document").unwrap(),
                DocumentTitle::new("Display title").unwrap(),
                DocumentPath::new("private-path.md").unwrap(),
                DocumentBody::new(
                    "# Heading\nBefore context has needle inside a matching sentence. After context.",
                    DocumentBodyPolicy::new(1024).unwrap(),
                )
                .unwrap(),
            ),
        )
        .unwrap();

    let page = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new("needle", vec![KnowledgeSourceKind::Document], 10, None)
                .unwrap(),
        )
        .unwrap();
    let snippet = page.results()[0].snippet().as_str();
    assert!(snippet.contains("needle"));
    assert_ne!(snippet, "Display title");
    assert!(!snippet.contains("#"));
    assert!(!snippet.contains("private-path.md"));
    assert!(snippet.chars().count() <= 240);
}

#[test]
fn fts5_v2_document_snippet_normalizes_korean_markdown_links_with_unicode_boundaries() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let long_prefix = "🙂".repeat(260);
    let body =
        format!("{long_prefix} [검색 결과](private-path.md)와 한글 needle 문맥을 확인합니다.");
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    index
        .upsert_document(
            &workspace,
            SearchDocumentRecord::new(
                DocumentId::new("document").unwrap(),
                DocumentTitle::new("Korean context").unwrap(),
                DocumentPath::new("private-path.md").unwrap(),
                DocumentBody::new(&body, DocumentBodyPolicy::new(4096).unwrap()).unwrap(),
            ),
        )
        .unwrap();

    let page = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new("검색", vec![KnowledgeSourceKind::Document], 10, None)
                .unwrap(),
        )
        .unwrap();
    let snippet = page.results()[0].snippet().as_str();
    assert!(snippet.contains("검색 결과"));
    assert!(!snippet.contains('['));
    assert!(!snippet.contains(']'));
    assert!(!snippet.contains("private-path.md"));
    assert!(snippet.chars().count() <= 240);
}

#[test]
fn fts5_mutation_changes_the_safe_source_revision() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    let query = || {
        KnowledgeSearchQuery::new("needle", vec![KnowledgeSourceKind::Document], 10, None).unwrap()
    };
    let before = index
        .search_current(&context, query())
        .unwrap()
        .source_revision()
        .clone();
    index
        .upsert_document(
            &workspace,
            SearchDocumentRecord::new(
                DocumentId::new("document").unwrap(),
                DocumentTitle::new("Safe title").unwrap(),
                DocumentPath::new("safe.md").unwrap(),
                DocumentBody::new("needle", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
            ),
        )
        .unwrap();
    assert_ne!(
        index
            .search_current(&context, query())
            .unwrap()
            .source_revision(),
        &before
    );
}

#[test]
fn fts5_knowledge_search_uses_opaque_revision_bound_search_after_cursors() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    for (id, title) in [("doc-a", "Alpha"), ("doc-b", "Bravo"), ("doc-c", "Charlie")] {
        index
            .upsert_document(
                &workspace,
                SearchDocumentRecord::new(
                    DocumentId::new(id).unwrap(),
                    DocumentTitle::new(title).unwrap(),
                    DocumentPath::new(&format!("{id}.md")).unwrap(),
                    DocumentBody::new("needle", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
                ),
            )
            .unwrap();
    }

    let first = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new("needle", vec![KnowledgeSourceKind::Document], 2, None)
                .unwrap(),
        )
        .unwrap();
    let cursor = first.next_cursor().cloned().expect("next cursor");
    assert_eq!(first.results().len(), 2);
    assert!(cursor.as_str().starts_with("search:v1:"));
    assert!(!cursor.as_str().contains("doc-c"));

    let second = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new(
                "needle",
                vec![KnowledgeSourceKind::Document],
                2,
                Some(cursor),
            )
            .unwrap(),
        )
        .unwrap();
    assert_eq!(second.results().len(), 1);
    assert_eq!(second.results()[0].title().as_str(), "Charlie");
    assert!(second.next_cursor().is_none());
}

#[test]
fn fts5_document_only_knowledge_search_pages_by_relevance_tier_and_title() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    for (id, title) in [("doc-c", "Charlie"), ("doc-a", "Alpha"), ("doc-b", "Bravo")] {
        index
            .upsert_document(
                &workspace,
                SearchDocumentRecord::new(
                    DocumentId::new(id).unwrap(),
                    DocumentTitle::new(title).unwrap(),
                    DocumentPath::new(&format!("{id}.md")).unwrap(),
                    DocumentBody::new("needle", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
                ),
            )
            .unwrap();
    }

    let first = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new("needle", vec![KnowledgeSourceKind::Document], 2, None)
                .unwrap(),
        )
        .unwrap();
    let second = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new(
                "needle",
                vec![KnowledgeSourceKind::Document],
                2,
                first.next_cursor().cloned(),
            )
            .unwrap(),
        )
        .unwrap();

    assert_eq!(first.results()[0].title().as_str(), "Alpha");
    assert_eq!(first.results()[1].title().as_str(), "Bravo");
    assert_eq!(second.results()[0].title().as_str(), "Charlie");
}

#[test]
fn fts5_knowledge_search_rejects_a_cursor_after_workspace_mutation() {
    let workspace = WorkspaceId::new("workspace").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    for (id, title) in [("doc-a", "Alpha"), ("doc-b", "Bravo")] {
        index
            .upsert_document(
                &workspace,
                SearchDocumentRecord::new(
                    DocumentId::new(id).unwrap(),
                    DocumentTitle::new(title).unwrap(),
                    DocumentPath::new(&format!("{id}.md")).unwrap(),
                    DocumentBody::new("needle", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
                ),
            )
            .unwrap();
    }
    let cursor = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new("needle", vec![KnowledgeSourceKind::Document], 1, None)
                .unwrap(),
        )
        .unwrap()
        .next_cursor()
        .cloned()
        .expect("next cursor");
    index
        .upsert_document(
            &workspace,
            SearchDocumentRecord::new(
                DocumentId::new("doc-c").unwrap(),
                DocumentTitle::new("Charlie").unwrap(),
                DocumentPath::new("doc-c.md").unwrap(),
                DocumentBody::new("needle", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
            ),
        )
        .unwrap();

    let error = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new(
                "needle",
                vec![KnowledgeSourceKind::Document],
                1,
                Some(cursor),
            )
            .unwrap(),
        )
        .unwrap_err();
    assert_eq!(error, KnowledgeSearchPortError::IndexStale);
}
