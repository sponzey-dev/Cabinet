use cabinet_server::mcp_json_rpc_response::{
    McpJsonRpcRequestId, McpJsonRpcRequestIdError, McpJsonRpcSuccessResponse,
};
use serde_json::json;

#[test]
fn renders_a_json_rpc_success_envelope_with_the_original_safe_scalar_id() {
    let response = McpJsonRpcSuccessResponse::new(
        McpJsonRpcRequestId::from_json(json!(42)).expect("numeric ID"),
        json!({"ok": true}),
    );

    assert_eq!(
        response.as_json(),
        json!({"jsonrpc": "2.0", "id": 42, "result": {"ok": true}})
    );
    assert!(response.as_json().get("error").is_none());
}

#[test]
fn preserves_string_and_null_ids_but_rejects_non_scalar_ids() {
    assert_eq!(
        McpJsonRpcRequestId::from_json(json!("request-1"))
            .expect("string")
            .as_json(),
        json!("request-1")
    );
    assert_eq!(
        McpJsonRpcRequestId::from_json(json!(null))
            .expect("null")
            .as_json(),
        json!(null)
    );
    assert_eq!(
        McpJsonRpcRequestId::from_json(json!({"id": 1})),
        Err(McpJsonRpcRequestIdError::InvalidId)
    );
    assert_eq!(
        McpJsonRpcRequestId::from_json(json!(true)),
        Err(McpJsonRpcRequestIdError::InvalidId)
    );
}
