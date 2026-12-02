//! Operation-capable MCP session assembled from protocol lifecycle and injected ports.

use cabinet_domain::access_context::TrustedAccessContext;

use crate::{
    mcp_bootstrap_session::McpBootstrapSession,
    mcp_knowledge_access_guard::McpKnowledgeAccessGuard,
    mcp_knowledge_operation_dispatcher::McpKnowledgeOperationDispatcher,
    mcp_knowledge_tool_executor::McpKnowledgePorts,
    mcp_session_lifecycle::{McpSessionLifecycleError, McpSessionState},
};

/// I/O-free bundled MCP session with read-only operation dispatch injected at composition.
pub struct McpKnowledgeSession<'a> {
    bootstrap: McpBootstrapSession,
    operations: McpKnowledgeOperationDispatcher<'a>,
}

impl<'a> McpKnowledgeSession<'a> {
    /// Creates a session that owns no storage, only trusted authority and port references.
    pub fn new(context: TrustedAccessContext, ports: McpKnowledgePorts<'a>) -> Self {
        Self {
            bootstrap: McpBootstrapSession::new(),
            operations: McpKnowledgeOperationDispatcher::new(context, ports),
        }
    }

    /// Creates a configured personal-local session that cannot disclose operation output before
    /// rate-limit and content-free audit checks complete.
    pub fn with_access_guard(
        context: TrustedAccessContext,
        ports: McpKnowledgePorts<'a>,
        guard: McpKnowledgeAccessGuard<'a>,
    ) -> Self {
        Self {
            bootstrap: McpBootstrapSession::new(),
            operations: McpKnowledgeOperationDispatcher::new(context, ports)
                .with_access_guard(guard),
        }
    }

    /// Returns the current MCP protocol lifecycle state.
    pub const fn state(&self) -> McpSessionState {
        self.bootstrap.state()
    }

    /// Processes one MCP transport frame and dispatches operations only in Operating state.
    pub fn handle_transport_bytes(&mut self, bytes: &[u8]) -> Option<serde_json::Value> {
        let operations = &mut self.operations;
        self.bootstrap
            .handle_transport_bytes_with_operation(bytes, |request| {
                operations
                    .dispatch(request)
                    .map_err(|error| error.json_rpc_error_kind())
            })
    }

    /// Moves the underlying protocol state to its terminal EOF state.
    pub fn end_of_input(&mut self) -> Result<(), McpSessionLifecycleError> {
        self.bootstrap.end_of_input()
    }
}
