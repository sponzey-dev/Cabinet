use cabinet_server::{
    mcp_capability_profile::McpCapabilityProfile, mcp_initialize_result::McpInitializeResult,
};

#[test]
fn renders_only_the_fixed_read_only_capabilities_and_safe_server_identity() {
    let json = McpInitializeResult::from_profile(McpCapabilityProfile::current()).as_json();

    assert_eq!(json["protocolVersion"], "2025-11-25");
    assert_eq!(json["capabilities"]["tools"]["listChanged"], false);
    assert_eq!(json["capabilities"]["resources"]["subscribe"], false);
    assert_eq!(json["capabilities"]["resources"]["listChanged"], false);
    assert_eq!(json["serverInfo"]["name"], "sponzey-cabinet");
    assert_eq!(json["serverInfo"]["version"], "0.1.0");
}

#[test]
fn does_not_render_unimplemented_capabilities_or_runtime_details() {
    let encoded = McpInitializeResult::from_profile(McpCapabilityProfile::current())
        .as_json()
        .to_string();

    assert!(!encoded.contains("prompts"));
    assert!(!encoded.contains("logging"));
    assert!(!encoded.contains("tasks"));
    assert!(!encoded.contains("workspace"));
    assert!(!encoded.contains("path"));
}
