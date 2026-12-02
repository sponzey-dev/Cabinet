use cabinet_server::adapter::HttpMethod;
use cabinet_server::personal_local_rest_contract::{
    personal_local_rest_openapi, personal_local_rest_routes,
};

#[test]
fn personal_local_registry_is_an_exact_read_only_five_operation_allowlist() {
    let routes = personal_local_rest_routes();
    let actual = routes
        .routes()
        .iter()
        .map(|route| (route.method(), route.path(), route.route_id()))
        .collect::<Vec<_>>();

    assert_eq!(
        actual,
        vec![
            (
                HttpMethod::Post,
                "/api/v2/knowledge/search",
                "personal_local_knowledge.search",
            ),
            (
                HttpMethod::Post,
                "/api/v2/knowledge/documents/read",
                "personal_local_knowledge.read_document",
            ),
            (
                HttpMethod::Post,
                "/api/v2/knowledge/assets/metadata/read",
                "personal_local_knowledge.read_asset_metadata",
            ),
            (
                HttpMethod::Post,
                "/api/v2/knowledge/related",
                "personal_local_knowledge.list_related",
            ),
            (
                HttpMethod::Get,
                "/api/v2/knowledge/recent",
                "personal_local_knowledge.list_recent",
            ),
        ]
    );

    assert!(!routes.contains(HttpMethod::Post, "/api/documents/doc-1/publish"));
    assert!(!routes.contains(HttpMethod::Post, "/mcp"));
    assert!(!routes.contains(HttpMethod::Post, "/api/v2/knowledge/write"));
}

#[test]
fn openapi_matches_the_closed_registry_and_requires_the_local_bearer() {
    let openapi = personal_local_rest_openapi();
    let paths = openapi["paths"].as_object().expect("paths object");

    assert_eq!(paths.len(), 5);
    assert!(paths.contains_key("/api/v2/knowledge/search"));
    assert!(paths.contains_key("/api/v2/knowledge/documents/read"));
    assert!(paths.contains_key("/api/v2/knowledge/assets/metadata/read"));
    assert!(paths.contains_key("/api/v2/knowledge/related"));
    assert!(paths.contains_key("/api/v2/knowledge/recent"));
    assert_eq!(
        openapi["components"]["securitySchemes"]["localBearer"]["scheme"],
        "bearer"
    );

    for path in paths.values() {
        for operation in path.as_object().expect("path item").values() {
            assert_eq!(
                operation["security"][0]["localBearer"],
                serde_json::json!([])
            );
        }
    }
}
