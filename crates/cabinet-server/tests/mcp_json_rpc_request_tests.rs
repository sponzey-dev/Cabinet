use cabinet_server::{
    mcp_json_rpc_envelope::McpJsonRpcEnvelope,
    mcp_json_rpc_request::{McpJsonRpcRequest, McpJsonRpcRequestError},
    mcp_stdio_line::McpStdioLine,
};

#[test]
fn decodes_a_response_required_request_with_opaque_object_params() {
    let request = McpJsonRpcRequest::from_envelope(envelope(
        r#"{"jsonrpc":"2.0","id":"request-1","method":"initialize","params":{}}"#,
    ))
    .expect("request");

    assert_eq!(request.method(), "initialize");
    assert_eq!(request.id().as_json(), "request-1");
}

#[test]
fn rejects_notifications_and_invalid_request_shapes_before_dispatch() {
    assert!(matches!(
        McpJsonRpcRequest::from_envelope(envelope(r#"{"jsonrpc":"2.0","method":"initialize"}"#)),
        Err(McpJsonRpcRequestError::Notification)
    ));
    assert!(matches!(
        McpJsonRpcRequest::from_envelope(envelope(r#"{"jsonrpc":"2.0","id":1,"method":""}"#)),
        Err(McpJsonRpcRequestError::InvalidMethod)
    ));
    assert!(matches!(
        McpJsonRpcRequest::from_envelope(envelope(
            r#"{"jsonrpc":"2.0","id":{},"method":"initialize"}"#
        )),
        Err(McpJsonRpcRequestError::InvalidId)
    ));
    assert!(matches!(
        McpJsonRpcRequest::from_envelope(envelope(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":[]}"#
        )),
        Err(McpJsonRpcRequestError::InvalidParams)
    ));
}

fn envelope(value: &str) -> McpJsonRpcEnvelope {
    McpJsonRpcEnvelope::parse(McpStdioLine::from_transport_bytes(value.as_bytes()).expect("line"))
        .expect("envelope")
}
