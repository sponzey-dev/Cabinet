use cabinet_server::mcp_stdio_runtime::{run_mcp_bootstrap_stdio, McpStdioRuntimeError};
use std::io::Cursor;

#[test]
fn writes_only_json_rpc_response_lines_for_initialize_and_tools_list_then_closes_at_eof() {
    let input = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{},\"clientInfo\":{\"name\":\"client\",\"version\":\"1\"}}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n",
    );
    let mut output = Vec::new();

    run_mcp_bootstrap_stdio(Cursor::new(input.as_bytes()), &mut output).expect("stdio run");

    let lines = std::str::from_utf8(&output)
        .expect("utf8")
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).expect("JSON-RPC line"))
        .collect::<Vec<_>>();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["id"], 1);
    assert_eq!(lines[1]["id"], 2);
    assert!(!std::str::from_utf8(&output)
        .unwrap()
        .contains("Sponzey Cabinet"));
}

#[test]
fn rejects_an_oversized_unterminated_line_without_writing_stdout() {
    let input = vec![b'x'; 256 * 1024 + 3];
    let mut output = Vec::new();

    assert_eq!(
        run_mcp_bootstrap_stdio(Cursor::new(input), &mut output),
        Err(McpStdioRuntimeError::InputTooLarge)
    );
    assert!(output.is_empty());
}
