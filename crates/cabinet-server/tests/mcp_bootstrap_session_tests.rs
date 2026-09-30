use cabinet_server::{
    mcp_bootstrap_session::McpBootstrapSession, mcp_session_lifecycle::McpSessionState,
};

#[test]
fn completes_initialize_notification_and_tools_list_over_one_in_memory_session() {
    let mut session = McpBootstrapSession::new();
    let initialized = session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"client","version":"1"}}}"#)
        .expect("response");
    assert_eq!(initialized["id"], 1);
    assert_eq!(session.state(), McpSessionState::AwaitingInitialized);

    assert!(session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
        .is_none());
    assert_eq!(session.state(), McpSessionState::Operating);

    let tools = session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","id":"tools","method":"tools/list"}"#)
        .expect("tools response");
    assert_eq!(tools["id"], "tools");
    assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 4);
}

#[test]
fn returns_safe_errors_for_malformed_out_of_order_and_unknown_input_then_closes_on_eof() {
    let mut session = McpBootstrapSession::new();
    let malformed = session.handle_transport_bytes(b"{").expect("error");
    assert_eq!(malformed["id"], serde_json::Value::Null);
    assert_eq!(malformed["error"]["code"], -32600);

    let early = session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)
        .expect("error");
    assert_eq!(early["id"], 2);
    assert_eq!(early["error"]["code"], -32600);

    let _ = session.handle_transport_bytes(br#"{"jsonrpc":"2.0","id":3,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"client","version":"1"}}}"#);
    let _ = session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    let unknown = session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","id":4,"method":"unknown"}"#)
        .expect("error");
    assert_eq!(unknown["error"]["code"], -32601);

    session.end_of_input().expect("EOF");
    assert_eq!(session.state(), McpSessionState::Closed);
    assert!(session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","id":5,"method":"tools/list"}"#)
        .is_none());
}
