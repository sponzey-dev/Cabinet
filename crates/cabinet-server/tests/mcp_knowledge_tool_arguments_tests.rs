use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_ports::knowledge_search::KnowledgeResourceHandle;
use cabinet_server::{
    mcp_json_rpc_envelope::McpJsonRpcEnvelope,
    mcp_json_rpc_request::McpJsonRpcRequest,
    mcp_knowledge_tool_arguments::{McpKnowledgeToolArguments, McpKnowledgeToolArgumentsError},
    mcp_stdio_line::McpStdioLine,
    mcp_tool_call_request::McpToolCallRequest,
};

#[test]
fn maps_read_document_v2_uri_to_an_opaque_document_resource_handle() {
    let handle = KnowledgeResourceHandle::new("resource:v1:document_42").unwrap();
    let uri = V2PublicResourceUri::from_handle(V2PublicResourceKind::Document, &handle);
    let value = format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"cabinet.read_document","arguments":{{"uri":"{}"}}}}}}"#,
        uri.as_str()
    );

    let arguments = McpKnowledgeToolArguments::from_call(call(&value)).expect("arguments");
    assert_eq!(arguments.resource().unwrap().as_str(), handle.as_str());
}

#[test]
fn rejects_wrong_uri_kind_unknown_fields_and_invalid_search_limit() {
    let asset = V2PublicResourceUri::from_handle(
        V2PublicResourceKind::Asset,
        &KnowledgeResourceHandle::new("resource:v1:asset_42").unwrap(),
    );
    let wrong_uri = format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"cabinet.read_document","arguments":{{"uri":"{}"}}}}}}"#,
        asset.as_str()
    );
    assert!(matches!(
        McpKnowledgeToolArguments::from_call(call(&wrong_uri)),
        Err(McpKnowledgeToolArgumentsError::InvalidArguments)
    ));
    assert!(matches!(
        McpKnowledgeToolArguments::from_call(call(
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"cabinet.search_knowledge","arguments":{"text":"cabinet","sources":["document"],"limit":101}}}"#
        )),
        Err(McpKnowledgeToolArgumentsError::InvalidArguments)
    ));
}

fn call(value: &str) -> McpToolCallRequest {
    McpToolCallRequest::from_request(
        McpJsonRpcRequest::from_envelope(
            McpJsonRpcEnvelope::parse(
                McpStdioLine::from_transport_bytes(value.as_bytes()).unwrap(),
            )
            .unwrap(),
        )
        .unwrap(),
    )
    .unwrap()
}
