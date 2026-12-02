use cabinet_server::{
    mcp_capability_profile::McpCapabilityProfile,
    mcp_initialize_dispatcher::{McpInitializeDispatcher, McpInitializeDispatcherError},
    mcp_json_rpc_envelope::McpJsonRpcEnvelope,
    mcp_json_rpc_request::McpJsonRpcRequest,
    mcp_stdio_line::McpStdioLine,
};
#[test]
fn initializes_only_for_the_exact_supported_protocol_version() {
    let response = McpInitializeDispatcher::new(McpCapabilityProfile::current())
        .dispatch(request(
            r#"{"jsonrpc":"2.0","id":7,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"client","version":"1"}}}"#,
        ))
        .expect("initialize response")
        .as_json();

    assert_eq!(response["id"], 7);
    assert_eq!(response["result"]["protocolVersion"], "2025-11-25");
}

#[test]
fn rejects_wrong_or_malformed_initialization_and_other_methods() {
    let dispatcher = McpInitializeDispatcher::new(McpCapabilityProfile::current());
    assert_eq!(
        dispatcher.dispatch(request(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
        )),
        Err(McpInitializeDispatcherError::UnsupportedProtocolVersion)
    );
    assert_eq!(
        dispatcher.dispatch(request(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        )),
        Err(McpInitializeDispatcherError::InvalidInitializeRequest)
    );
    assert_eq!(
        dispatcher.dispatch(request(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)),
        Err(McpInitializeDispatcherError::UnsupportedMethod)
    );
}

fn request(value: &str) -> McpJsonRpcRequest {
    McpJsonRpcRequest::from_envelope(
        McpJsonRpcEnvelope::parse(
            McpStdioLine::from_transport_bytes(value.as_bytes()).expect("line"),
        )
        .expect("envelope"),
    )
    .expect("request")
}
