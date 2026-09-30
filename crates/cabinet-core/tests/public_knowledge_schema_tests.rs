use cabinet_core::public_knowledge_schema::{
    PublicKnowledgeError, PublicKnowledgeOperation, PublicKnowledgeSchema,
    PublicKnowledgeSchemaVersion,
};

#[test]
fn v1_catalog_keeps_public_fields_opaque_and_transport_neutral() {
    let schema = PublicKnowledgeSchema::v1();

    assert_eq!(schema.version(), PublicKnowledgeSchemaVersion::V1);
    assert_eq!(schema.version_label(), "v1");
    assert_eq!(
        schema.search_fields(),
        [
            "resource",
            "title",
            "snippet",
            "citation",
            "source",
            "source_revision",
        ]
    );
    assert_eq!(
        schema.current_fields(),
        ["resource", "title", "markdown", "source_revision"]
    );
    assert_eq!(
        schema.related_fields(),
        ["resource", "title", "relation_kind", "source_revision"]
    );
    assert_eq!(
        schema.search_page_fields(),
        ["items", "source_revision", "next_cursor"]
    );
    assert!(schema.uses_opaque_resource_references());
    assert!(!schema.allows_field("path"));
    assert!(!schema.allows_field("document_id"));
    assert!(!schema.allows_field("storage_locator"));
}

#[test]
fn v1_catalog_exposes_only_read_only_knowledge_operations() {
    let schema = PublicKnowledgeSchema::v1();
    assert_eq!(schema.operations().len(), 3);
    assert_eq!(
        schema.operation("search"),
        Some(PublicKnowledgeOperation::Search)
    );
    assert_eq!(
        schema.operation("read_current"),
        Some(PublicKnowledgeOperation::ReadCurrent)
    );
    assert_eq!(
        schema.operation("list_related"),
        Some(PublicKnowledgeOperation::ListRelated)
    );
    assert_eq!(schema.operation("write"), None);
    assert_eq!(schema.operation("unknown"), None);
}

#[test]
fn v1_catalog_has_stable_error_vocabulary_without_transport_prefixes() {
    assert_eq!(
        PublicKnowledgeError::InvalidRequest.key(),
        "invalid_request"
    );
    assert_eq!(PublicKnowledgeError::AccessDenied.key(), "access_denied");
    assert_eq!(PublicKnowledgeError::NotFound.key(), "not_found");
    assert_eq!(PublicKnowledgeError::IndexStale.key(), "index_stale");
    assert_eq!(
        PublicKnowledgeError::StorageUnavailable.key(),
        "storage_unavailable"
    );
    assert_eq!(
        PublicKnowledgeError::CorruptedProjection.key(),
        "corrupted_projection"
    );
}

#[test]
fn v2_catalog_adds_read_only_asset_and_recent_change_contracts_without_mutating_v1() {
    let v1 = PublicKnowledgeSchema::v1();
    let v2 = PublicKnowledgeSchema::v2();

    assert_eq!(v1.version(), PublicKnowledgeSchemaVersion::V1);
    assert_eq!(v1.operations().len(), 3);
    assert_eq!(v2.version(), PublicKnowledgeSchemaVersion::V2);
    assert_eq!(v2.version_label(), "v2");
    assert_eq!(
        v2.operations(),
        [
            PublicKnowledgeOperation::Search,
            PublicKnowledgeOperation::ReadCurrent,
            PublicKnowledgeOperation::ReadAssetMetadata,
            PublicKnowledgeOperation::ListRelated,
            PublicKnowledgeOperation::ListRecentChanges,
        ]
    );
    assert_eq!(
        v2.operation("read_asset_metadata"),
        Some(PublicKnowledgeOperation::ReadAssetMetadata)
    );
    assert_eq!(
        v2.operation("list_recent_changes"),
        Some(PublicKnowledgeOperation::ListRecentChanges)
    );
    assert_eq!(v2.resource_uri_prefix(), Some("cabinet://knowledge/v2/"));
    assert_eq!(
        v2.asset_metadata_fields(),
        [
            "resource",
            "label",
            "media_type",
            "citation",
            "source_revision"
        ]
    );
    assert_eq!(
        v2.recent_change_fields(),
        [
            "resource",
            "summary",
            "change_kind",
            "changed_at",
            "source_revision",
        ]
    );
    assert!(v2.allows_field("media_type"));
    assert!(v2.allows_field("change_kind"));
    assert!(!v2.allows_field("asset_id"));
    assert!(!v2.allows_field("version_id"));
    assert!(!v2.allows_field("storage_path"));
}

#[test]
fn v2_has_safe_transport_error_vocabulary_for_authenticated_read_access() {
    let schema = PublicKnowledgeSchema::v2();

    assert_eq!(
        schema.error_keys(),
        [
            "invalid_request",
            "authentication_required",
            "access_denied",
            "not_found",
            "rate_limited",
            "index_stale",
            "storage_unavailable",
            "audit_unavailable",
            "corrupted_projection",
        ]
    );
    assert_eq!(
        PublicKnowledgeError::AuthenticationRequired.key(),
        "authentication_required"
    );
    assert_eq!(PublicKnowledgeError::RateLimited.key(), "rate_limited");
    assert_eq!(
        PublicKnowledgeError::AuditUnavailable.key(),
        "audit_unavailable"
    );
}
