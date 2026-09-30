use cabinet_server::mcp_tool_registry::{McpReadOnlyTool, McpToolRegistry};
#[test]
fn exposes_only_the_four_approved_read_query_tools() {
 let registry = McpToolRegistry::new();
 assert_eq!(registry.tools(), &[McpReadOnlyTool::SearchKnowledge, McpReadOnlyTool::ReadDocument, McpReadOnlyTool::ListRelated, McpReadOnlyTool::GetRecentChanges]);
 assert_eq!(registry.lookup("cabinet.search_knowledge"), Some(McpReadOnlyTool::SearchKnowledge));
 assert!(registry.lookup("cabinet.delete_document").is_none());
 assert!(registry.lookup("capture_note").is_none());
}
