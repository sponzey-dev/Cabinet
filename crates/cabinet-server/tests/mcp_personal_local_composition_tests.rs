use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    document::DocumentBodyPolicy,
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_platform::personal_local_knowledge_ports::PersonalLocalKnowledgePorts;
use cabinet_server::{
    mcp_knowledge_session::McpKnowledgeSession, mcp_knowledge_tool_executor::McpKnowledgePorts,
};

#[test]
fn injects_one_personal_local_port_set_without_exposing_its_app_data_root() {
    let root = TestRoot::new();
    let ports =
        PersonalLocalKnowledgePorts::open(root.path(), DocumentBodyPolicy::new(64 * 1024).unwrap())
            .expect("personal-local ports");
    let mut session = McpKnowledgeSession::new(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );

    initialize(&mut session);
    let response = session
        .handle_transport_bytes(
            br#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"cabinet.search_knowledge","arguments":{"text":"cabinet","sources":["document"]}}}"#,
        )
        .expect("MCP response")
        .to_string();

    assert!(!response.contains(root.path().to_str().unwrap()));
    assert!(!response.contains("authoring-current"));
    assert!(!response.contains("search-projection.sqlite"));
}

fn initialize(session: &mut McpKnowledgeSession<'_>) {
    let _ = session.handle_transport_bytes(br#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"client","version":"1"}}}"#);
    assert!(session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
        .is_none());
}

fn context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("local-user").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        AccessAudience::new("mcp").unwrap(),
        vec![ToolScope::Search, ToolScope::Read, ToolScope::Query],
    )
    .unwrap()
}

struct TestRoot(PathBuf);
impl TestRoot {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-mcp-composition-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn path(&self) -> &std::path::Path {
        &self.0
    }
}
impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
