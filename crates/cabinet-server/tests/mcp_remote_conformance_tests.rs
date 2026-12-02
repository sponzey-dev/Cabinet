use cabinet_server::{
    mcp_remote_conformance::ListenerFreeRemoteMcpConformance, mcp_tool_registry::McpToolRegistry,
};

#[test]
fn future_remote_adapter_is_limited_to_the_current_read_only_protocol_contract() {
    let contract = ListenerFreeRemoteMcpConformance::current();
    let registry = McpToolRegistry::new();

    assert_eq!(contract.protocol_version(), "2025-11-25");
    assert_eq!(contract.tools(), registry.tools());
    assert!(contract.has_resources());
    assert!(!contract.allows_listener());
    assert!(!contract.allows_transport_authority());
}

#[test]
fn conformance_contract_does_not_expand_server_initiated_or_write_capabilities() {
    let contract = ListenerFreeRemoteMcpConformance::current();

    assert!(!contract.has_prompts());
    assert!(!contract.has_logging());
    assert!(!contract.has_tasks());
    assert!(!contract.allows_write_tools());
}
