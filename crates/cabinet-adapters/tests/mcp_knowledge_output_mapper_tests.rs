use cabinet_adapters::mcp_knowledge_output_mapper::McpKnowledgeOutputMapper;
use cabinet_core::public_knowledge_schema::PublicKnowledgeSchema;
use cabinet_ports::knowledge_asset_metadata::{KnowledgeAssetMediaType, KnowledgeAssetMetadata};
use cabinet_ports::knowledge_read::{KnowledgeCurrentDocument, KnowledgeDocumentMarkdown};
use cabinet_ports::knowledge_recent_changes::{
    KnowledgeChangeKind, KnowledgeChangeTimestamp, KnowledgeRecentChange,
    KnowledgeRecentChangeSourceKind, KnowledgeRecentChangesCursor, KnowledgeRecentChangesPage,
};
use cabinet_ports::knowledge_related::{
    KnowledgeRelatedItem, KnowledgeRelatedPage, KnowledgeRelationKind,
};
use cabinet_ports::knowledge_search::{
    KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
    KnowledgeSearchPage, KnowledgeSearchResult, KnowledgeSnippet, KnowledgeSourceKind,
    KnowledgeSourceRevision,
};

#[test]
fn mcp_search_output_snapshot_contains_only_safe_opaque_and_visible_fields() {
    let page = KnowledgeSearchPage::new(
        vec![KnowledgeSearchResult::new(
            KnowledgeResourceHandle::new("resource:v1:document_42").expect("resource"),
            KnowledgePresentationTitle::new("Safe title").expect("title"),
            KnowledgeSnippet::new("Safe snippet").expect("snippet"),
            KnowledgeCitationAnchor::new("citation:v1:anchor_1").expect("citation"),
            KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
            KnowledgeSourceKind::Document,
        )],
        KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
        Some(
            cabinet_ports::knowledge_search::KnowledgeSearchCursor::new("search:v1:page_2")
                .expect("cursor"),
        ),
    )
    .expect("page");
    let output = McpKnowledgeOutputMapper::new().map_search(&page);
    assert_eq!(
        output.schema_fields(),
        PublicKnowledgeSchema::v1().search_fields()
    );
    assert_eq!(output.items()[0].resource(), "resource:v1:document_42");
    assert_eq!(
        output.page_schema_fields(),
        PublicKnowledgeSchema::v1().search_page_fields()
    );
    assert_eq!(output.source_revision(), "source-revision:v1:projection_8");
    assert_eq!(output.next_cursor(), Some("search:v1:page_2"));
}

#[test]
fn mcp_current_read_snapshot_contains_only_current_safe_fields() {
    let document = KnowledgeCurrentDocument::new(
        KnowledgeResourceHandle::new("resource:v1:document_42").expect("resource"),
        KnowledgePresentationTitle::new("Safe title").expect("title"),
        KnowledgeDocumentMarkdown::new("# Safe").expect("markdown"),
        KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
    );
    let output = McpKnowledgeOutputMapper::new().map_current(&document);
    assert_eq!(
        output.schema_fields(),
        PublicKnowledgeSchema::v1().current_fields()
    );
    assert_eq!(output.resource(), "resource:v1:document_42");
}

#[test]
fn mcp_related_output_snapshot_contains_only_safe_current_relation_fields() {
    let page = KnowledgeRelatedPage::new(
        vec![KnowledgeRelatedItem::new(
            KnowledgeResourceHandle::new("resource:v1:document_17").expect("resource"),
            KnowledgePresentationTitle::new("Related note").expect("title"),
            KnowledgeRelationKind::OutgoingLink,
        )],
        KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
    )
    .expect("page");
    let output = McpKnowledgeOutputMapper::new().map_related(&page);
    assert_eq!(
        output.schema_fields(),
        PublicKnowledgeSchema::v1().related_fields()
    );
    assert_eq!(output.items()[0].resource(), "resource:v1:document_17");
}

#[test]
fn mcp_v2_asset_metadata_output_uses_only_the_catalogued_safe_fields() {
    let asset = KnowledgeAssetMetadata::new(
        KnowledgeResourceHandle::new("resource:v1:asset_42").expect("resource"),
        KnowledgePresentationTitle::new("Safe manual.pdf").expect("label"),
        KnowledgeAssetMediaType::new("application/pdf").expect("media type"),
        KnowledgeCitationAnchor::new("citation:v1:asset_42").expect("citation"),
        KnowledgeSourceRevision::new("source-revision:v1:projection_9").expect("revision"),
    );

    let output = McpKnowledgeOutputMapper::new().map_asset_metadata(&asset);

    assert_eq!(
        output.schema_fields(),
        PublicKnowledgeSchema::v2().asset_metadata_fields()
    );
    assert_eq!(
        output.resource(),
        "cabinet://knowledge/v2/asset/7265736f757263653a76313a61737365745f3432"
    );
    assert_eq!(output.label(), "Safe manual.pdf");
    assert_eq!(output.media_type(), "application/pdf");
    assert_eq!(output.citation(), "citation:v1:asset_42");
    assert_eq!(output.source_revision(), "source-revision:v1:projection_9");
    assert!(!format!("{output:?}").contains("asset-id"));
}

#[test]
fn mcp_v2_recent_changes_output_preserves_opaque_pagination_and_safe_change_fields() {
    let revision =
        KnowledgeSourceRevision::new("source-revision:v1:projection_9").expect("revision");
    let page = KnowledgeRecentChangesPage::new(
        vec![
            KnowledgeRecentChange::new(
                KnowledgeResourceHandle::new("resource:v1:document_42").expect("resource"),
                KnowledgeRecentChangeSourceKind::Document,
                KnowledgeSnippet::new("Updated safe title").expect("summary"),
                KnowledgeChangeKind::Updated,
                KnowledgeChangeTimestamp::new("2026-08-27T12:00:00Z").expect("changed at"),
                revision.clone(),
            ),
            KnowledgeRecentChange::new(
                KnowledgeResourceHandle::new("resource:v1:asset_42").expect("resource"),
                KnowledgeRecentChangeSourceKind::AssetMetadata,
                KnowledgeSnippet::new("Attached safe manual").expect("summary"),
                KnowledgeChangeKind::AssetAttached,
                KnowledgeChangeTimestamp::new("2026-08-27T11:00:00Z").expect("changed at"),
                revision.clone(),
            ),
        ],
        revision,
        Some(KnowledgeRecentChangesCursor::new("changes:v1:page_2").expect("cursor")),
    )
    .expect("page");

    let output = McpKnowledgeOutputMapper::new().map_recent_changes(&page);

    assert_eq!(
        output.schema_fields(),
        PublicKnowledgeSchema::v2().recent_change_fields()
    );
    assert_eq!(
        output.items()[0].resource(),
        "cabinet://knowledge/v2/document/7265736f757263653a76313a646f63756d656e745f3432"
    );
    assert_eq!(output.items()[0].summary(), "Updated safe title");
    assert_eq!(
        output.items()[1].resource(),
        "cabinet://knowledge/v2/asset/7265736f757263653a76313a61737365745f3432"
    );
    assert_eq!(output.items()[1].change_kind(), "asset_attached");
    assert_eq!(output.items()[0].change_kind(), "updated");
    assert_eq!(output.items()[0].changed_at(), "2026-08-27T12:00:00Z");
    assert_eq!(
        output.items()[0].source_revision(),
        "source-revision:v1:projection_9"
    );
    assert_eq!(output.source_revision(), "source-revision:v1:projection_9");
    assert_eq!(output.next_cursor(), Some("changes:v1:page_2"));
}
