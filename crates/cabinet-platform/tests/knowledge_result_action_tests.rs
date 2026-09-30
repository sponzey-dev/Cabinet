use cabinet_platform::knowledge_result_action::{
    document_markdown_resource, route_knowledge_result, KnowledgeResultAction,
    KnowledgeResultActionError,
};
use cabinet_ports::knowledge_search::{
    KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
    KnowledgeSearchResult, KnowledgeSnippet, KnowledgeSourceKind, KnowledgeSourceRevision,
};

#[test]
fn asset_result_routes_to_local_asset_action_without_exposing_its_resource_payload() {
    let result = result(KnowledgeSourceKind::AssetMetadata);
    let action = route_knowledge_result(&result);
    assert_eq!(
        action,
        KnowledgeResultAction::OpenAssetMetadata {
            resource: result.resource().clone()
        }
    );
    assert!(!format!("{action:?}").contains("asset-raw-id"));
    assert_eq!(
        document_markdown_resource(&action),
        Err(KnowledgeResultActionError::AssetMetadataIsNotMarkdown)
    );
}

#[test]
fn document_result_routes_only_to_current_markdown_read() {
    let result = result(KnowledgeSourceKind::Document);
    assert!(matches!(
        route_knowledge_result(&result),
        KnowledgeResultAction::ReadCurrentMarkdown { .. }
    ));
}

fn result(source_kind: KnowledgeSourceKind) -> KnowledgeSearchResult {
    KnowledgeSearchResult::new(
        KnowledgeResourceHandle::new("resource:v1:opaque_asset_1").unwrap(),
        KnowledgePresentationTitle::new("Safe title").unwrap(),
        KnowledgeSnippet::new("Safe snippet").unwrap(),
        KnowledgeCitationAnchor::new("citation:v1:opaque_1").unwrap(),
        KnowledgeSourceRevision::new("source-revision:v1:opaque_1").unwrap(),
        source_kind,
    )
}
