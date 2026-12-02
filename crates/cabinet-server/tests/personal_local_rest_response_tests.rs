use cabinet_ports::{
    knowledge_asset_metadata::{KnowledgeAssetMediaType, KnowledgeAssetMetadata},
    knowledge_read::{KnowledgeCurrentDocument, KnowledgeDocumentMarkdown},
    knowledge_recent_changes::{
        KnowledgeChangeKind, KnowledgeChangeTimestamp, KnowledgeRecentChange,
        KnowledgeRecentChangeSourceKind, KnowledgeRecentChangesPage,
    },
    knowledge_related::{KnowledgeRelatedItem, KnowledgeRelatedPage, KnowledgeRelationKind},
    knowledge_search::{
        KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
        KnowledgeSearchPage, KnowledgeSearchResult, KnowledgeSnippet, KnowledgeSourceKind,
        KnowledgeSourceRevision,
    },
};
use cabinet_server::{
    personal_local_rest_access_guard::PersonalLocalRestAccessGuardError,
    personal_local_rest_arguments::PersonalLocalRestArgumentsError,
    personal_local_rest_executor::PersonalLocalRestKnowledgeExecution,
    personal_local_rest_executor::PersonalLocalRestKnowledgeExecutorError,
    personal_local_rest_response::{PersonalLocalRestResponseMapper, PersonalLocalRestStatus},
};

#[test]
fn maps_all_rest_failure_families_to_content_free_status_and_code() {
    let mapper = PersonalLocalRestResponseMapper::new();
    assert_eq!(
        mapper
            .argument_error(PersonalLocalRestArgumentsError::InvalidRequest)
            .status(),
        PersonalLocalRestStatus::BadRequest
    );
    assert_eq!(
        mapper
            .access_error(PersonalLocalRestAccessGuardError::Unauthorized)
            .code(),
        "personal_local_rest.unauthorized"
    );
    assert_eq!(
        mapper
            .access_error(PersonalLocalRestAccessGuardError::RateLimited {
                retry_after_seconds: 1
            })
            .status(),
        PersonalLocalRestStatus::TooManyRequests
    );
    assert_eq!(
        mapper
            .execution_error(PersonalLocalRestKnowledgeExecutorError::NotFound)
            .status(),
        PersonalLocalRestStatus::NotFound
    );
    assert_eq!(
        mapper
            .execution_error(PersonalLocalRestKnowledgeExecutorError::AccessDenied)
            .status(),
        PersonalLocalRestStatus::Forbidden
    );
    assert_eq!(
        mapper
            .execution_error(PersonalLocalRestKnowledgeExecutorError::IndexStale)
            .status(),
        PersonalLocalRestStatus::Conflict
    );
    assert_eq!(
        mapper
            .execution_error(PersonalLocalRestKnowledgeExecutorError::StorageUnavailable)
            .status(),
        PersonalLocalRestStatus::InternalServerError
    );
}

#[test]
fn renders_recent_asset_change_with_asset_uri_and_change_kind() {
    let result = PersonalLocalRestResponseMapper::new().success(
        PersonalLocalRestKnowledgeExecution::ListRecent(
            KnowledgeRecentChangesPage::new(
                vec![KnowledgeRecentChange::new(
                    KnowledgeResourceHandle::new("resource:v1:asset_42").unwrap(),
                    KnowledgeRecentChangeSourceKind::AssetMetadata,
                    KnowledgeSnippet::new("Attached").unwrap(),
                    KnowledgeChangeKind::AssetAttached,
                    KnowledgeChangeTimestamp::new("2026-08-30T12:00:00Z").unwrap(),
                    KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
                )],
                KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
                None,
            )
            .unwrap(),
        ),
    );
    assert!(result["items"][0]["resource"]
        .as_str()
        .unwrap()
        .starts_with("cabinet://knowledge/v2/asset/"));
    assert_eq!(result["items"][0]["change_kind"], "asset_attached");
    assert!(!result.to_string().contains("resource:v1:"));
}

#[test]
fn renders_search_result_with_v2_uri_and_safe_search_fields() {
    let result = PersonalLocalRestResponseMapper::new().success(
        PersonalLocalRestKnowledgeExecution::Search(
            KnowledgeSearchPage::new(
                vec![KnowledgeSearchResult::new(
                    KnowledgeResourceHandle::new("resource:v1:document_42").unwrap(),
                    KnowledgePresentationTitle::new("Found").unwrap(),
                    KnowledgeSnippet::new("Safe snippet").unwrap(),
                    KnowledgeCitationAnchor::new("citation:v1:42").unwrap(),
                    KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
                    KnowledgeSourceKind::Document,
                )],
                KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
                None,
            )
            .unwrap(),
        ),
    );
    assert!(result["items"][0]["resource"]
        .as_str()
        .unwrap()
        .starts_with("cabinet://knowledge/v2/document/"));
    assert_eq!(result["items"][0]["source"], "document");
    assert!(!result.to_string().contains("resource:v1:"));
}

#[test]
fn renders_related_items_with_document_uri_and_relation_kind() {
    let result = PersonalLocalRestResponseMapper::new().success(
        PersonalLocalRestKnowledgeExecution::ListRelated(
            KnowledgeRelatedPage::new(
                vec![KnowledgeRelatedItem::new(
                    KnowledgeResourceHandle::new("resource:v1:document_42").unwrap(),
                    KnowledgePresentationTitle::new("Related").unwrap(),
                    KnowledgeRelationKind::OutgoingLink,
                )],
                KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
            )
            .unwrap(),
        ),
    );
    assert!(result["items"][0]["resource"]
        .as_str()
        .unwrap()
        .starts_with("cabinet://knowledge/v2/document/"));
    assert_eq!(result["items"][0]["relation_kind"], "outgoing_link");
    assert!(!result.to_string().contains("resource:v1:"));
}

#[test]
fn renders_asset_metadata_with_asset_v2_uri_without_binary_or_locator_fields() {
    let result = PersonalLocalRestResponseMapper::new().success(
        PersonalLocalRestKnowledgeExecution::ReadAssetMetadata(KnowledgeAssetMetadata::new(
            KnowledgeResourceHandle::new("resource:v1:asset_42").unwrap(),
            KnowledgePresentationTitle::new("Diagram").unwrap(),
            KnowledgeAssetMediaType::new("image/png").unwrap(),
            KnowledgeCitationAnchor::new("citation:v1:42").unwrap(),
            KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
        )),
    );
    let encoded = result.to_string();
    assert!(result["resource"]
        .as_str()
        .unwrap()
        .starts_with("cabinet://knowledge/v2/asset/"));
    assert!(!encoded.contains("resource:v1:"));
    assert!(!encoded.contains("path"));
    assert!(!encoded.contains("bytes"));
}

#[test]
fn renders_document_with_v2_uri_without_opaque_handle_or_storage_fields() {
    let result = PersonalLocalRestResponseMapper::new().success(
        PersonalLocalRestKnowledgeExecution::ReadDocument(KnowledgeCurrentDocument::new(
            KnowledgeResourceHandle::new("resource:v1:document_42").unwrap(),
            KnowledgePresentationTitle::new("Architecture").unwrap(),
            KnowledgeDocumentMarkdown::new("# Cabinet").unwrap(),
            KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
        )),
    );
    let encoded = result.to_string();
    assert!(result["resource"]
        .as_str()
        .unwrap()
        .starts_with("cabinet://knowledge/v2/document/"));
    assert!(!encoded.contains("resource:v1:"));
    assert!(!encoded.contains("path"));
    assert!(!encoded.contains("documentId"));
}
