use cabinet_server::mcp_capability_profile::McpCapabilityProfile;

#[test]
fn declares_only_fixed_read_only_tools_and_resources_for_the_supported_protocol() {
    let profile = McpCapabilityProfile::current();

    assert_eq!(profile.protocol_version(), "2025-11-25");
    assert!(profile.has_tools());
    assert!(profile.has_resources());
    assert!(!profile.tools_list_changed());
    assert!(!profile.resources_list_changed());
    assert!(!profile.resources_subscribe());
}

#[test]
fn does_not_advertise_unimplemented_or_server_initiated_capabilities() {
    let profile = McpCapabilityProfile::current();

    assert!(!profile.has_prompts());
    assert!(!profile.has_logging());
    assert!(!profile.has_completions());
    assert!(!profile.has_tasks());
    assert!(!profile.has_experimental_extensions());
}
