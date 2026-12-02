use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_ports::{
    knowledge_read::{KnowledgeReadPort, KnowledgeReadPortError},
    knowledge_recent_changes::{KnowledgeRecentChangesPort, KnowledgeRecentChangesPortError},
    knowledge_related::{KnowledgeRelatedPort, KnowledgeRelatedPortError},
    knowledge_search::{
        KnowledgeSearchPage, KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchQuery,
        KnowledgeSourceRevision,
    },
};
use cabinet_server::{
    mcp_json_rpc_envelope::McpJsonRpcEnvelope,
    mcp_json_rpc_request::McpJsonRpcRequest,
    mcp_knowledge_operation_dispatcher::{
        McpKnowledgeOperationDispatcher, McpKnowledgeOperationDispatcherError,
    },
    mcp_knowledge_tool_executor::McpKnowledgePorts,
    mcp_stdio_line::McpStdioLine,
};

#[test]
fn rejects_unknown_tools_before_any_injected_port_is_called() {
    let ports = NoCallPorts;
    let mut dispatcher = McpKnowledgeOperationDispatcher::new(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );
    let request = request(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"cabinet.delete_document","arguments":{}}}"#,
    );
    assert_eq!(
        dispatcher.dispatch(request),
        Err(McpKnowledgeOperationDispatcherError::MethodNotFound)
    );
}

#[test]
fn rejects_malformed_arguments_before_any_injected_port_is_called() {
    let ports = NoCallPorts;
    let mut dispatcher = McpKnowledgeOperationDispatcher::new(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );
    let request = request(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"cabinet.search_knowledge","arguments":{"text":"cabinet"}}}"#,
    );

    assert_eq!(
        dispatcher.dispatch(request),
        Err(McpKnowledgeOperationDispatcherError::InvalidParams)
    );
}

#[test]
fn executes_a_valid_search_through_the_shared_usecase_and_correlates_the_result() {
    let ports = SearchPorts;
    let mut dispatcher = McpKnowledgeOperationDispatcher::new(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );
    let request = request(
        r#"{"jsonrpc":"2.0","id":"search-1","method":"tools/call","params":{"name":"cabinet.search_knowledge","arguments":{"text":"cabinet","sources":["document"]}}}"#,
    );

    let response = dispatcher
        .dispatch(request)
        .expect("successful tool call")
        .as_json();

    assert_eq!(response["id"], "search-1");
    assert_eq!(
        response["result"]["structuredContent"]["items"],
        serde_json::json!([])
    );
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
fn request(value: &str) -> McpJsonRpcRequest {
    McpJsonRpcRequest::from_envelope(
        McpJsonRpcEnvelope::parse(McpStdioLine::from_transport_bytes(value.as_bytes()).unwrap())
            .unwrap(),
    )
    .unwrap()
}
struct NoCallPorts;
impl KnowledgeSearchPort for NoCallPorts {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeSearchQuery,
    ) -> Result<cabinet_ports::knowledge_search::KnowledgeSearchPage, KnowledgeSearchPortError>
    {
        panic!("must not call")
    }
}
impl KnowledgeReadPort for NoCallPorts {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        _: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
    ) -> Result<cabinet_ports::knowledge_read::KnowledgeCurrentDocument, KnowledgeReadPortError>
    {
        panic!("must not call")
    }
}
impl KnowledgeRelatedPort for NoCallPorts {
    fn list_current_related(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_related::KnowledgeRelatedRequest,
    ) -> Result<cabinet_ports::knowledge_related::KnowledgeRelatedPage, KnowledgeRelatedPortError>
    {
        panic!("must not call")
    }
}
impl KnowledgeRecentChangesPort for NoCallPorts {
    fn list_recent_current_changes(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesRequest,
    ) -> Result<
        cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesPage,
        KnowledgeRecentChangesPortError,
    > {
        panic!("must not call")
    }
}

struct SearchPorts;
impl KnowledgeSearchPort for SearchPorts {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        Ok(KnowledgeSearchPage::new(
            vec![],
            KnowledgeSourceRevision::new("source-revision:v1:search").unwrap(),
            None,
        )
        .unwrap())
    }
}
impl KnowledgeReadPort for SearchPorts {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        _: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
    ) -> Result<cabinet_ports::knowledge_read::KnowledgeCurrentDocument, KnowledgeReadPortError>
    {
        panic!("must not call")
    }
}
impl KnowledgeRelatedPort for SearchPorts {
    fn list_current_related(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_related::KnowledgeRelatedRequest,
    ) -> Result<cabinet_ports::knowledge_related::KnowledgeRelatedPage, KnowledgeRelatedPortError>
    {
        panic!("must not call")
    }
}
impl KnowledgeRecentChangesPort for SearchPorts {
    fn list_recent_current_changes(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesRequest,
    ) -> Result<
        cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesPage,
        KnowledgeRecentChangesPortError,
    > {
        panic!("must not call")
    }
}
