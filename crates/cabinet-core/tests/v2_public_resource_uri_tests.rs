use cabinet_core::v2_public_resource_uri::{
    V2PublicResourceKind, V2PublicResourceUri, V2PublicResourceUriError,
};
use cabinet_ports::knowledge_search::KnowledgeResourceHandle;

#[test]
fn shared_codec_round_trips_opaque_document_handle_without_exposing_it_in_the_uri() {
    let handle = KnowledgeResourceHandle::new("resource:v1:document_42").expect("handle");
    let uri = V2PublicResourceUri::from_handle(V2PublicResourceKind::Document, &handle);

    assert!(uri.as_str().starts_with("cabinet://knowledge/v2/document/"));
    assert!(!uri.as_str().contains(handle.as_str()));
    assert_eq!(
        V2PublicResourceUri::parse(uri.as_str())
            .expect("parse")
            .decode_for(V2PublicResourceKind::Document)
            .expect("decode"),
        handle
    );
}

#[test]
fn shared_codec_rejects_invalid_and_wrong_kind_uris() {
    assert_eq!(
        V2PublicResourceUri::parse("cabinet://knowledge/v2/document/nope"),
        Err(V2PublicResourceUriError::InvalidUri)
    );
    let handle = KnowledgeResourceHandle::new("resource:v1:asset_42").expect("handle");
    let asset = V2PublicResourceUri::from_handle(V2PublicResourceKind::Asset, &handle);
    assert_eq!(
        asset.decode_for(V2PublicResourceKind::Document),
        Err(V2PublicResourceUriError::WrongKind)
    );
}
