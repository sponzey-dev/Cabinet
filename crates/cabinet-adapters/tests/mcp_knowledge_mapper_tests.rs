use cabinet_adapters::mcp_knowledge_mapper::McpRelatedArguments;
use cabinet_adapters::mcp_knowledge_mapper::{
    McpKnowledgeMapper, McpKnowledgeMapperError, McpReadArguments, McpSearchArguments,
};
use cabinet_core::public_knowledge_schema::PublicKnowledgeError;
use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::tool::ToolScope;
use cabinet_domain::user::UserId;
use cabinet_domain::workspace::WorkspaceId;

#[test]
fn mcp_mapper_keeps_authority_out_of_read_and_search_arguments() {
    let context = context();
    McpKnowledgeMapper::new()
        .map_search(
            context.clone(),
            McpSearchArguments::new("Cabinet", vec!["document"], 20, None).expect("args"),
        )
        .expect("search");
    McpKnowledgeMapper::new()
        .map_read(
            context,
            McpReadArguments::new("resource:v1:document_42").expect("args"),
        )
        .expect("read");
}

#[test]
fn mcp_mapper_rejects_unbounded_search_and_raw_locator() {
    assert_eq!(
        McpSearchArguments::new("query", vec!["document"], 101, None).expect_err("limit"),
        McpKnowledgeMapperError::InvalidArguments
    );
    assert_eq!(
        McpReadArguments::new("docs/private.md").expect_err("raw path"),
        McpKnowledgeMapperError::InvalidArguments
    );
}

#[test]
fn mcp_invalid_arguments_have_the_shared_public_error_meaning() {
    assert_eq!(
        McpKnowledgeMapperError::InvalidArguments.public_error(),
        PublicKnowledgeError::InvalidRequest
    );
}

#[test]
fn mcp_related_mapper_accepts_only_an_opaque_resource_and_bounded_limit() {
    McpKnowledgeMapper::new()
        .map_related(
            context(),
            McpRelatedArguments::new("resource:v1:document_42", 20).expect("args"),
        )
        .expect("related input");
    assert!(McpRelatedArguments::new("docs/private.md", 20).is_err());
    assert!(McpRelatedArguments::new("resource:v1:document_42", 0).is_err());
    assert!(McpRelatedArguments::new("resource:v1:document_42", 101).is_err());
}

#[test]
fn mcp_mapper_rejects_a_trusted_context_for_another_protocol_audience() {
    let wrong_context = TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-server").expect("audience"),
        vec![ToolScope::Read, ToolScope::Search],
    )
    .expect("context");
    assert_eq!(
        McpKnowledgeMapper::new()
            .map_search(
                wrong_context,
                McpSearchArguments::new("Cabinet", vec!["document"], 20, None).expect("args"),
            )
            .expect_err("wrong audience"),
        McpKnowledgeMapperError::InvalidAudience
    );
}

fn context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("mcp").expect("audience"),
        vec![ToolScope::Read],
    )
    .expect("context")
}
