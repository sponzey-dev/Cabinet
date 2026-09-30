use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_ports::knowledge_search::KnowledgeResourceHandle;
use cabinet_server::{
    personal_local_rest_arguments::{PersonalLocalRestArguments, PersonalLocalRestArgumentsError},
    personal_local_rest_contract::PersonalLocalRestOperation,
};
use serde_json::json;

#[test]
fn maps_each_allowlisted_rest_payload_to_a_typed_current_knowledge_input() {
    let document = uri(V2PublicResourceKind::Document, "resource:v1:document_42");
    let asset = uri(V2PublicResourceKind::Asset, "resource:v1:asset_42");

    let search = PersonalLocalRestArguments::from_json(
        PersonalLocalRestOperation::Search,
        &json!({"text":"한글 query","sources":["document"],"limit":20}),
    )
    .expect("search");
    assert!(matches!(search, PersonalLocalRestArguments::Search(_)));

    let read = PersonalLocalRestArguments::from_json(
        PersonalLocalRestOperation::ReadDocument,
        &json!({"uri":document}),
    )
    .expect("document");
    assert_eq!(
        read.resource().expect("resource").as_str(),
        "resource:v1:document_42"
    );

    let asset = PersonalLocalRestArguments::from_json(
        PersonalLocalRestOperation::ReadAssetMetadata,
        &json!({"uri":asset}),
    )
    .expect("asset");
    assert_eq!(
        asset.resource().expect("resource").as_str(),
        "resource:v1:asset_42"
    );

    assert!(matches!(
        PersonalLocalRestArguments::from_json(
            PersonalLocalRestOperation::ListRelated,
            &json!({"uri":document,"limit":10}),
        ),
        Ok(PersonalLocalRestArguments::ListRelated(_))
    ));
    assert!(matches!(
        PersonalLocalRestArguments::from_json(
            PersonalLocalRestOperation::ListRecent,
            &json!({"limit":10,"cursor":"changes:v1:page_2"}),
        ),
        Ok(PersonalLocalRestArguments::ListRecent(_))
    ));
}

#[test]
fn rejects_authority_injection_unknown_fields_wrong_uri_kind_and_invalid_bounds() {
    let asset = uri(V2PublicResourceKind::Asset, "resource:v1:asset_42");
    assert!(matches!(
        PersonalLocalRestArguments::from_json(
            PersonalLocalRestOperation::Search,
            &json!({"text":"query","sources":["document"],"limit":101}),
        ),
        Err(PersonalLocalRestArgumentsError::InvalidRequest)
    ));
    assert!(matches!(
        PersonalLocalRestArguments::from_json(
            PersonalLocalRestOperation::Search,
            &json!({"text":"query","sources":["document"],"workspace":"injected"}),
        ),
        Err(PersonalLocalRestArgumentsError::InvalidRequest)
    ));
    assert!(matches!(
        PersonalLocalRestArguments::from_json(
            PersonalLocalRestOperation::ReadDocument,
            &json!({"uri":asset}),
        ),
        Err(PersonalLocalRestArgumentsError::InvalidRequest)
    ));
}

fn uri(kind: V2PublicResourceKind, handle: &str) -> String {
    V2PublicResourceUri::from_handle(kind, &KnowledgeResourceHandle::new(handle).expect("handle"))
        .as_str()
        .to_string()
}
