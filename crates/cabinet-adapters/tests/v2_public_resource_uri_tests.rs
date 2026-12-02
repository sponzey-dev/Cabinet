use cabinet_adapters::v2_public_resource_uri::{
    V2PublicResourceKind, V2PublicResourceUri, V2PublicResourceUriError,
};
use cabinet_ports::knowledge_search::KnowledgeResourceHandle;

#[test]
fn v2_public_resource_uri_round_trips_document_and_asset_handles_without_exposing_them() {
    let document = KnowledgeResourceHandle::new("resource:v1:document_42").expect("document");
    let asset = KnowledgeResourceHandle::new("resource:v1:asset_42").expect("asset");

    let document_uri = V2PublicResourceUri::from_handle(V2PublicResourceKind::Document, &document);
    let asset_uri = V2PublicResourceUri::from_handle(V2PublicResourceKind::Asset, &asset);

    assert!(
        document_uri
            .as_str()
            .starts_with("cabinet://knowledge/v2/document/")
    );
    assert!(
        asset_uri
            .as_str()
            .starts_with("cabinet://knowledge/v2/asset/")
    );
    assert!(!document_uri.as_str().contains(document.as_str()));
    assert_eq!(
        document_uri
            .decode_for(V2PublicResourceKind::Document)
            .expect("decode"),
        document
    );
    assert_eq!(
        asset_uri
            .decode_for(V2PublicResourceKind::Asset)
            .expect("decode"),
        asset
    );
}

#[test]
fn v2_public_resource_uri_rejects_malformed_oversized_and_wrong_kind_values() {
    for value in [
        "resource:v1:document_42".to_string(),
        "cabinet://knowledge/v2/document/".to_string(),
        "cabinet://knowledge/v2/unknown/6162".to_string(),
        "cabinet://knowledge/v2/document/0".to_string(),
        "cabinet://knowledge/v2/document/zz".to_string(),
        format!("cabinet://knowledge/v2/document/{}", "aa".repeat(600)),
    ] {
        assert_eq!(
            V2PublicResourceUri::parse(&value).expect_err("invalid URI"),
            V2PublicResourceUriError::InvalidUri,
        );
    }

    let asset = KnowledgeResourceHandle::new("resource:v1:asset_42").expect("asset");
    let uri = V2PublicResourceUri::from_handle(V2PublicResourceKind::Asset, &asset);
    assert_eq!(
        uri.decode_for(V2PublicResourceKind::Document)
            .expect_err("wrong kind"),
        V2PublicResourceUriError::WrongKind,
    );
}
