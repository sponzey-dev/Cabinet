use cabinet_server::{
    mcp_json_rpc_envelope::McpJsonRpcEnvelope,
    mcp_json_rpc_request::McpJsonRpcRequest,
    mcp_stdio_line::McpStdioLine,
    mcp_tools_list_dispatcher::{McpToolsListDispatcher, McpToolsListDispatcherError},
};

#[test]
fn returns_the_fixed_tool_definitions_with_the_original_request_id() {
    let response = McpToolsListDispatcher::new()
        .dispatch(request(
            r#"{"jsonrpc":"2.0","id":"tools-1","method":"tools/list"}"#,
        ))
        .expect("tools list")
        .as_json();

    assert_eq!(response["id"], "tools-1");
    assert_eq!(response["result"]["tools"].as_array().unwrap().len(), 4);
}

#[test]
fn rejects_unimplemented_pagination_and_non_tools_list_methods() {
    let dispatcher = McpToolsListDispatcher::new();
    assert_eq!(
        dispatcher.dispatch(request(
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"cursor":"x"}}"#,
        )),
        Err(McpToolsListDispatcherError::InvalidToolsListRequest)
    );
    assert_eq!(
        dispatcher.dispatch(request(r#"{"jsonrpc":"2.0","id":1,"method":"tools/call"}"#)),
        Err(McpToolsListDispatcherError::UnsupportedMethod)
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
