use cabinet_adapters::tool_mapper::{
    ExternalToolKind, ExternalToolRequest, ToolMapperError, ToolRequestMapper,
};
use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::tool::{ToolOperation, ToolScope};
use cabinet_domain::user::UserId;
use cabinet_domain::workspace::WorkspaceId;

#[test]
fn tool_mapper_maps_mcp_like_search_request_to_internal_request() {
    let external =
        ExternalToolRequest::new(ExternalToolKind::Mcp, "tool.search", "search_retrieval");

    let request = ToolRequestMapper::new()
        .map_request(
            external,
            trusted_context(vec![ToolScope::Read, ToolScope::Search]),
        )
        .expect("mapped request");

    assert_eq!(request.tool_id().as_str(), "tool.search");
    assert_eq!(request.workspace_id(), "workspace-1");
    assert_eq!(request.actor_id(), "actor-1");
    assert_eq!(request.operation(), ToolOperation::SearchRetrieval);
    assert_eq!(
        request.granted_scopes(),
        &[ToolScope::Read, ToolScope::Search]
    );
}

#[test]
fn tool_mapper_maps_api_like_write_suggestion_request_without_direct_write() {
    let external = ExternalToolRequest::new(
        ExternalToolKind::PublicApi,
        "tool.suggest",
        "create_draft_suggestion",
    );

    let request = ToolRequestMapper::new()
        .map_request(external, trusted_context(vec![ToolScope::WriteSuggestion]))
        .expect("mapped request");

    assert_eq!(request.operation(), ToolOperation::CreateDraftSuggestion);
    assert_eq!(request.granted_scopes(), &[ToolScope::WriteSuggestion]);
}

#[test]
fn tool_mapper_rejects_unknown_operation_with_stable_error() {
    let unknown_operation = ToolRequestMapper::new()
        .map_request(
            ExternalToolRequest::new(ExternalToolKind::Mcp, "tool.unknown", "delete_document"),
            trusted_context(vec![ToolScope::Read]),
        )
        .expect_err("unknown operation");

    assert_eq!(unknown_operation, ToolMapperError::UnknownOperation);
    assert_eq!(unknown_operation.code(), "tool_mapper.unknown_operation");
}

#[test]
fn tool_mapper_output_does_not_expose_token_or_credential_fixture() {
    let external =
        ExternalToolRequest::new(ExternalToolKind::Mcp, "tool.read", "read_current_document");

    let request = ToolRequestMapper::new()
        .map_request(external, trusted_context(vec![ToolScope::Read]))
        .expect("mapped request");
    let debug = format!("{request:?}");

    assert!(!debug.contains("provider_api_key_fixture"));
    assert!(!debug.contains("connector_access_token_fixture"));
    assert!(!debug.contains("token"));
    assert!(!debug.contains("credential"));
}

fn trusted_context(scopes: Vec<ToolScope>) -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-client").expect("audience"),
        scopes,
    )
    .expect("trusted context")
}
