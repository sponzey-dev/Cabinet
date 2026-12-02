use cabinet_server::mcp_stdio_line::{McpStdioLine, McpStdioLineError};

#[test]
fn accepts_one_bounded_utf8_message_and_removes_only_its_terminal_newline() {
    let line =
        McpStdioLine::from_transport_bytes(b"{\"jsonrpc\":\"2.0\",\"method\":\"initialize\"}\r\n")
            .expect("one line");

    assert_eq!(line.as_str(), r#"{"jsonrpc":"2.0","method":"initialize"}"#);
}

#[test]
fn rejects_non_single_or_unbounded_transport_input_before_dispatch() {
    assert_eq!(
        McpStdioLine::from_transport_bytes(b"{\"jsonrpc\":\"2.0\"}\n{\"method\":\"tools/list\"}\n"),
        Err(McpStdioLineError::EmbeddedNewline)
    );
    assert_eq!(
        McpStdioLine::from_transport_bytes(b"\xff\n"),
        Err(McpStdioLineError::InvalidUtf8)
    );
    assert_eq!(
        McpStdioLine::from_transport_bytes(b"\n"),
        Err(McpStdioLineError::Empty)
    );
    assert_eq!(
        McpStdioLine::from_transport_bytes(&vec![b'x'; McpStdioLine::MAX_BYTES + 1]),
        Err(McpStdioLineError::TooLarge)
    );
}
