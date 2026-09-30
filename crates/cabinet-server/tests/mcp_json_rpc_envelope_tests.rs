use cabinet_server::mcp_json_rpc_envelope::{McpJsonRpcEnvelope, McpJsonRpcEnvelopeError};
use cabinet_server::mcp_stdio_line::McpStdioLine;

#[test]
fn accepts_a_json_rpc_2_request_object_without_exposing_the_payload() {
    let envelope = McpJsonRpcEnvelope::parse(line(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#,
    ))
    .expect("JSON-RPC request");

    assert_eq!(envelope.method(), Some("tools/list"));
}

#[test]
fn rejects_invalid_non_object_or_wrong_version_messages_before_dispatch() {
    assert!(matches!(
        McpJsonRpcEnvelope::parse(line("{")),
        Err(McpJsonRpcEnvelopeError::InvalidJson)
    ));
    assert!(matches!(
        McpJsonRpcEnvelope::parse(line("[]")),
        Err(McpJsonRpcEnvelopeError::NotObject)
    ));
    assert!(matches!(
        McpJsonRpcEnvelope::parse(line(r#"{"method":"tools/list"}"#)),
        Err(McpJsonRpcEnvelopeError::UnsupportedVersion)
    ));
    assert!(matches!(
        McpJsonRpcEnvelope::parse(line(r#"{"jsonrpc":"1.0","method":"tools/list"}"#)),
        Err(McpJsonRpcEnvelopeError::UnsupportedVersion)
    ));
}

fn line(value: &str) -> McpStdioLine {
    McpStdioLine::from_transport_bytes(value.as_bytes()).expect("test line")
}
