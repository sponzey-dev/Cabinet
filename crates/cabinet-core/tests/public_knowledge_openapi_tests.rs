use cabinet_core::public_knowledge_schema::PublicKnowledgeSchema;

const OPENAPI: &str = include_str!("../../../contracts/openapi/v1-knowledge.yaml");

#[test]
fn openapi_declares_only_catalogued_read_only_knowledge_operations_and_safe_fields() {
    let schema = PublicKnowledgeSchema::v1();

    for operation in schema.operations() {
        let path = match operation {
            cabinet_core::public_knowledge_schema::PublicKnowledgeOperation::Search => {
                "/v1/knowledge/search"
            }
            cabinet_core::public_knowledge_schema::PublicKnowledgeOperation::ReadCurrent => {
                "/v1/knowledge/current/{resource}"
            }
            cabinet_core::public_knowledge_schema::PublicKnowledgeOperation::ListRelated => {
                "/v1/knowledge/related/{resource}"
            }
            cabinet_core::public_knowledge_schema::PublicKnowledgeOperation::ReadAssetMetadata
            | cabinet_core::public_knowledge_schema::PublicKnowledgeOperation::ListRecentChanges => {
                panic!("v1 must not expose v2-only operations")
            }
        };
        assert!(OPENAPI.contains(path), "missing declared path {path}");
    }
    for field in schema.search_fields() {
        assert!(OPENAPI.contains(field), "missing search field {field}");
    }
    for field in schema.current_fields() {
        assert!(OPENAPI.contains(field), "missing current field {field}");
    }
    for field in schema.related_fields() {
        assert!(OPENAPI.contains(field), "missing related field {field}");
    }
    assert!(!OPENAPI.contains("/write"));
    assert!(!OPENAPI.contains("post:"));
    assert!(!OPENAPI.contains("storage_locator"));
    assert!(!OPENAPI.contains("document_id"));
}

#[test]
fn openapi_declares_the_stable_public_error_vocabulary_without_raw_details() {
    for key in [
        "invalid_request",
        "access_denied",
        "not_found",
        "index_stale",
        "storage_unavailable",
        "corrupted_projection",
    ] {
        assert!(OPENAPI.contains(key), "missing error key {key}");
    }
    assert!(OPENAPI.contains("PublicKnowledgeError"));
    assert!(!OPENAPI.contains("storage_path"));
    assert!(!OPENAPI.contains("stack_trace"));
}
