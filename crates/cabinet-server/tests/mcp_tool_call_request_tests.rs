use cabinet_server::{
    mcp_json_rpc_envelope::McpJsonRpcEnvelope,
    mcp_json_rpc_request::McpJsonRpcRequest,
    mcp_stdio_line::McpStdioLine,
    mcp_tool_call_request::{McpToolCallRequest, McpToolCallRequestError},
    mcp_tool_registry::McpReadOnlyTool,
};

#[test]
fn decodes_a_fixed_read_only_tool_name_with_opaque_object_arguments() {
    let call = McpToolCallRequest::from_request(request(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"cabinet.search_knowledge","arguments":{"text":"cabinet","sources":["document"]}}}"#,
    ))
    .expect("tool call");

    assert_eq!(call.tool(), McpReadOnlyTool::SearchKnowledge);
}

#[test]
fn rejects_unknown_write_and_malformed_tool_call_shapes() {
    assert!(matches!(
        McpToolCallRequest::from_request(request(
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"cabinet.delete_document","arguments":{}}}"#,
        )),
        Err(McpToolCallRequestError::UnknownTool)
    ));
    assert!(matches!(
        McpToolCallRequest::from_request(request(
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"cabinet.read_document","arguments":[]}}"#,
        )),
        Err(McpToolCallRequestError::InvalidArguments)
    ));
    assert!(matches!(
        McpToolCallRequest::from_request(request(
            r#"{"jsonrpc":"2.0","id":1,"method":"resources/read"}"#
        )),
        Err(McpToolCallRequestError::UnsupportedMethod)
    ));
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
