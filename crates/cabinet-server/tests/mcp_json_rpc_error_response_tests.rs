use cabinet_server::mcp_json_rpc_response::{
    McpJsonRpcErrorKind, McpJsonRpcErrorResponse, McpJsonRpcRequestId,
};
use serde_json::json;

#[test]
fn renders_a_fixed_method_not_found_error_with_a_valid_correlation_id() {
    let json = McpJsonRpcErrorResponse::new(
        Some(McpJsonRpcRequestId::from_json(json!(9)).expect("id")),
        McpJsonRpcErrorKind::MethodNotFound,
    )
    .as_json();

    assert_eq!(json["jsonrpc"], "2.0");
    assert_eq!(json["id"], 9);
    assert_eq!(json["error"]["code"], -32601);
    assert_eq!(json["error"]["message"], "Method not found");
    assert!(json.get("result").is_none());
    assert!(json["error"].get("data").is_none());
}

#[test]
fn uses_null_id_and_fixed_safe_messages_for_untrusted_or_negotiation_failures() {
    let invalid = McpJsonRpcErrorResponse::new(None, McpJsonRpcErrorKind::InvalidRequest).as_json();
    let version =
        McpJsonRpcErrorResponse::new(None, McpJsonRpcErrorKind::UnsupportedProtocolVersion)
            .as_json();

    assert_eq!(invalid["id"], json!(null));
    assert_eq!(invalid["error"]["code"], -32600);
    assert_eq!(version["error"]["code"], -32602);
    assert_eq!(version["error"]["message"], "Unsupported protocol version");
    assert!(!version.to_string().contains("workspace"));
    assert!(!version.to_string().contains("path"));
}
