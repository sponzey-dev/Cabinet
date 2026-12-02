use cabinet_ports::{
    knowledge_read::{KnowledgeCurrentDocument, KnowledgeDocumentMarkdown},
    knowledge_search::{
        KnowledgePresentationTitle, KnowledgeResourceHandle, KnowledgeSourceRevision,
    },
};
use cabinet_server::{
    mcp_knowledge_tool_executor::McpKnowledgeToolExecution,
    mcp_knowledge_tool_result_mapper::McpKnowledgeToolResultMapper,
};

#[test]
fn renders_current_document_as_v2_embedded_resource_without_opaque_handle_or_locator() {
    let result = McpKnowledgeToolResultMapper::new().map(McpKnowledgeToolExecution::ReadDocument(
        KnowledgeCurrentDocument::new(
            KnowledgeResourceHandle::new("resource:v1:document_42").unwrap(),
            KnowledgePresentationTitle::new("Architecture").unwrap(),
            KnowledgeDocumentMarkdown::new("# Cabinet").unwrap(),
            KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
        ),
    ));
    let encoded = result.to_string();
    assert_eq!(result["content"][0]["type"], "resource");
    assert_eq!(
        result["content"][0]["resource"]["uri"]
            .as_str()
            .unwrap()
            .starts_with("cabinet://knowledge/v2/document/"),
        true
    );
    assert!(!encoded.contains("resource:v1:"));
    assert!(!encoded.contains("path"));
    assert!(!encoded.contains("documentId"));
}
