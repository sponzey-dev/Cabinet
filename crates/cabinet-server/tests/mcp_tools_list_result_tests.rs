use cabinet_server::mcp_tools_list_result::McpToolsListResult;

#[test]
fn renders_exactly_the_four_approved_read_query_tools_with_object_schemas() {
    let json = McpToolsListResult::new().as_json();
    let tools = json["tools"].as_array().expect("tools array");

    assert_eq!(tools.len(), 4);
    assert_eq!(tools[0]["name"], "cabinet.search_knowledge");
    assert_eq!(tools[1]["name"], "cabinet.read_document");
    assert_eq!(tools[2]["name"], "cabinet.list_related");
    assert_eq!(tools[3]["name"], "cabinet.get_recent_changes");
    assert!(tools
        .iter()
        .all(|tool| tool["inputSchema"]["type"] == "object"));
}

#[test]
fn uses_v2_document_uris_and_bounded_safe_arguments_without_write_or_locator_fields() {
    let encoded = McpToolsListResult::new().as_json().to_string();
    let json = McpToolsListResult::new().as_json();

    assert_eq!(
        json["tools"][1]["inputSchema"]["properties"]["uri"]["pattern"],
        "^cabinet://knowledge/v2/document/[0-9a-f]+$"
    );
    assert_eq!(
        json["tools"][0]["inputSchema"]["properties"]["limit"]["maximum"],
        100
    );
    assert_eq!(
        json["tools"][3]["inputSchema"]["properties"]["limit"]["maximum"],
        100
    );
    assert!(!encoded.contains("write"));
    assert!(!encoded.contains("path"));
    assert!(!encoded.contains("documentId"));
}
