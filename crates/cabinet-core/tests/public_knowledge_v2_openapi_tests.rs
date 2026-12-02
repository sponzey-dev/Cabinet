use cabinet_core::public_knowledge_schema::{PublicKnowledgeOperation, PublicKnowledgeSchema};

const OPENAPI: &str = include_str!("../../../contracts/openapi/v2-knowledge.yaml");

#[test]
fn v2_openapi_declares_every_catalogued_read_only_operation_and_resource_uri() {
    let schema = PublicKnowledgeSchema::v2();

    for operation in schema.operations() {
        let path = match operation {
            PublicKnowledgeOperation::Search => "/v2/knowledge/search",
            PublicKnowledgeOperation::ReadCurrent => "/v2/knowledge/current/{resource}",
            PublicKnowledgeOperation::ReadAssetMetadata => "/v2/knowledge/assets/{resource}",
            PublicKnowledgeOperation::ListRelated => "/v2/knowledge/related/{resource}",
            PublicKnowledgeOperation::ListRecentChanges => "/v2/knowledge/changes",
        };
        assert!(OPENAPI.contains(path), "missing declared path {path}");
    }

    for field in schema.asset_metadata_fields() {
        assert!(OPENAPI.contains(field), "missing asset field {field}");
    }
    for field in schema.recent_change_fields() {
        assert!(OPENAPI.contains(field), "missing change field {field}");
    }
    assert!(OPENAPI.contains(
        schema
            .resource_uri_prefix()
            .expect("v2 resource URI prefix")
    ));
    assert!(!OPENAPI.contains("post:"));
    assert!(!OPENAPI.contains("storage_path"));
    assert!(!OPENAPI.contains("document_id"));
    assert!(!OPENAPI.contains("asset_id"));
    assert!(!OPENAPI.contains("version_id"));
}

#[test]
fn v2_openapi_declares_bearer_auth_scopes_and_only_safe_errors() {
    let schema = PublicKnowledgeSchema::v2();

    assert!(OPENAPI.contains("BearerAuth"));
    for scope in ["search", "read", "query"] {
        assert!(OPENAPI.contains(scope), "missing required scope {scope}");
    }
    for key in schema.error_keys() {
        assert!(OPENAPI.contains(key), "missing error key {key}");
    }
    assert!(!OPENAPI.contains("token"));
    assert!(!OPENAPI.contains("stack_trace"));
}
