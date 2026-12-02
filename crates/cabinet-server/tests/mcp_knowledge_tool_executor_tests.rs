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
        KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchQuery, KnowledgeSourceKind,
    },
};
use cabinet_server::{
    mcp_knowledge_tool_arguments::McpKnowledgeToolArguments,
    mcp_knowledge_tool_executor::{
        McpKnowledgePorts, McpKnowledgeToolExecutor, McpKnowledgeToolExecutorError,
    },
};

#[test]
fn executes_common_search_usecase_through_injected_ports_and_maps_safe_error() {
    let ports = DenyingPorts;
    let arguments = McpKnowledgeToolArguments::Search(
        KnowledgeSearchQuery::new("cabinet", vec![KnowledgeSourceKind::Document], 1, None).unwrap(),
    );
    let context = TrustedAccessContext::new(
        UserId::new("local-user").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        AccessAudience::new("mcp").unwrap(),
        vec![ToolScope::Search, ToolScope::Read, ToolScope::Query],
    )
    .unwrap();
    assert_eq!(
        McpKnowledgeToolExecutor::new().execute(
            context,
            arguments,
            &McpKnowledgePorts::new(&ports, &ports, &ports, &ports)
        ),
        Err(McpKnowledgeToolExecutorError::AccessDenied)
    );
}

struct DenyingPorts;
impl KnowledgeSearchPort for DenyingPorts {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeSearchQuery,
    ) -> Result<cabinet_ports::knowledge_search::KnowledgeSearchPage, KnowledgeSearchPortError>
    {
        Err(KnowledgeSearchPortError::AccessDenied)
    }
}
impl KnowledgeReadPort for DenyingPorts {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        _: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
    ) -> Result<cabinet_ports::knowledge_read::KnowledgeCurrentDocument, KnowledgeReadPortError>
    {
        Err(KnowledgeReadPortError::StorageUnavailable)
    }
}
impl KnowledgeRelatedPort for DenyingPorts {
    fn list_current_related(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_related::KnowledgeRelatedRequest,
    ) -> Result<cabinet_ports::knowledge_related::KnowledgeRelatedPage, KnowledgeRelatedPortError>
    {
        Err(KnowledgeRelatedPortError::StorageUnavailable)
    }
}
impl KnowledgeRecentChangesPort for DenyingPorts {
    fn list_recent_current_changes(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesRequest,
    ) -> Result<
        cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesPage,
        KnowledgeRecentChangesPortError,
    > {
        Err(KnowledgeRecentChangesPortError::StorageUnavailable)
    }
}
