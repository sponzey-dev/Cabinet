use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_ports::{
    knowledge_access_audit::{
        KnowledgeAccessAuditPort, KnowledgeAccessAuditPortError, KnowledgeAccessOperation,
        KnowledgeAccessOutcome, KnowledgeAccessRecord,
    },
    knowledge_access_rate_limit::{
        KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitKey,
        KnowledgeAccessRateLimitPort, KnowledgeAccessRateLimitPortError,
    },
    knowledge_asset_metadata::{
        KnowledgeAssetMediaType, KnowledgeAssetMetadata, KnowledgeAssetMetadataPort,
        KnowledgeAssetMetadataPortError,
    },
    knowledge_read::{
        KnowledgeCurrentDocument, KnowledgeDocumentMarkdown, KnowledgeReadPort,
        KnowledgeReadPortError,
    },
    knowledge_recent_changes::{KnowledgeRecentChangesPort, KnowledgeRecentChangesPortError},
    knowledge_related::{KnowledgeRelatedPort, KnowledgeRelatedPortError},
    knowledge_search::{
        KnowledgePresentationTitle, KnowledgeResourceHandle, KnowledgeSearchPage,
        KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchQuery,
        KnowledgeSourceRevision,
    },
};
use cabinet_server::{
    mcp_knowledge_access_guard::McpKnowledgeAccessGuard,
    mcp_knowledge_session::McpKnowledgeSession, mcp_knowledge_tool_executor::McpKnowledgePorts,
    mcp_stdio_runtime::run_mcp_stdio_session,
};
use std::io::Cursor;

#[test]
fn dispatches_tools_call_only_after_initialization_and_preserves_safe_errors() {
    let ports = SearchPorts;
    let mut session = McpKnowledgeSession::new(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );
    let early = session
        .handle_transport_bytes(
            br#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"cabinet.search_knowledge","arguments":{"text":"cabinet","sources":["document"]}}}"#,
        )
        .expect("early error");
    assert_eq!(early["error"]["code"], -32600);

    initialize(&mut session);
    let result = session
        .handle_transport_bytes(
            br#"{"jsonrpc":"2.0","id":"search","method":"tools/call","params":{"name":"cabinet.search_knowledge","arguments":{"text":"cabinet","sources":["document"]}}}"#,
        )
        .expect("search response");
    assert_eq!(result["id"], "search");
    assert_eq!(
        result["result"]["structuredContent"]["items"],
        serde_json::json!([])
    );

    let unknown = session
        .handle_transport_bytes(
            br#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cabinet.delete_document","arguments":{}}}"#,
        )
        .expect("safe error");
    assert_eq!(unknown["error"]["code"], -32601);
}

#[test]
fn runs_an_operation_capable_knowledge_session_over_the_bounded_stdio_loop() {
    let ports = SearchPorts;
    let mut session = McpKnowledgeSession::new(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );
    let input = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{},\"clientInfo\":{\"name\":\"client\",\"version\":\"1\"}}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"cabinet.search_knowledge\",\"arguments\":{\"text\":\"cabinet\",\"sources\":[\"document\"]}}}\n",
    );
    let mut output = Vec::new();

    run_mcp_stdio_session(&mut session, Cursor::new(input.as_bytes()), &mut output)
        .expect("stdio run");

    let lines = std::str::from_utf8(&output)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1]["id"], 2);
    assert_eq!(
        lines[1]["result"]["structuredContent"]["items"],
        serde_json::json!([])
    );
}

#[test]
fn reads_a_document_resource_uri_only_after_initialization() {
    let ports = ReadPorts;
    let mut session = McpKnowledgeSession::new(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports).with_asset_metadata(&ports),
    );
    initialize(&mut session);
    let uri = V2PublicResourceUri::from_handle(
        V2PublicResourceKind::Document,
        &KnowledgeResourceHandle::new("resource:v1:document-1").unwrap(),
    );

    let response = session
        .handle_transport_bytes(
            format!(
                r#"{{"jsonrpc":"2.0","id":3,"method":"resources/read","params":{{"uri":"{}"}}}}"#,
                uri.as_str()
            )
            .as_bytes(),
        )
        .expect("resource response");

    assert_eq!(response["id"], 3);
    assert_eq!(response["result"]["content"][0]["type"], "resource");
    assert_eq!(
        response["result"]["content"][0]["resource"]["text"],
        "# Cabinet"
    );

    let asset_uri = V2PublicResourceUri::from_handle(
        V2PublicResourceKind::Asset,
        &KnowledgeResourceHandle::new("resource:v1:asset-1").unwrap(),
    );
    let asset_response = session
        .handle_transport_bytes(
            format!(
                r#"{{"jsonrpc":"2.0","id":4,"method":"resources/read","params":{{"uri":"{}"}}}}"#,
                asset_uri.as_str()
            )
            .as_bytes(),
        )
        .expect("asset metadata response");
    let encoded = asset_response.to_string();
    assert_eq!(
        asset_response["result"]["content"][0]["resource"]["mimeType"],
        "application/json"
    );
    assert_eq!(
        asset_response["result"]["structuredContent"]["media_type"],
        "image/png"
    );
    assert!(!encoded.contains("resource:v1:"));
    assert!(!encoded.contains("assetId"));
    assert!(!encoded.contains("path"));
}

#[test]
fn exposes_static_non_enumerating_resource_discovery_after_initialization() {
    let ports = SearchPorts;
    let mut session = McpKnowledgeSession::new(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );
    initialize(&mut session);

    let list = session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","id":5,"method":"resources/list"}"#)
        .expect("resource list");
    assert_eq!(list["result"]["resources"], serde_json::json!([]));

    let templates = session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","id":6,"method":"resources/templates/list"}"#)
        .expect("resource templates");
    let templates = templates["result"]["resourceTemplates"].as_array().unwrap();
    assert_eq!(templates.len(), 2);
    assert_eq!(
        templates[0]["uriTemplate"],
        "cabinet://knowledge/v2/document/{opaque}"
    );
    assert_eq!(
        templates[1]["uriTemplate"],
        "cabinet://knowledge/v2/asset/{opaque}"
    );

    let invalid = session
        .handle_transport_bytes(
            br#"{"jsonrpc":"2.0","id":7,"method":"resources/list","params":{"cursor":"opaque"}}"#,
        )
        .expect("invalid request response");
    assert_eq!(invalid["error"]["code"], -32602);
}

#[test]
fn ignores_cancelled_notification_without_changing_lifecycle_or_blocking_later_reads() {
    let ports = SearchPorts;
    let mut session = McpKnowledgeSession::new(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );
    initialize(&mut session);

    assert!(session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":"untrusted-request","reason":"untrusted reason"}}"#)
        .is_none());
    assert_eq!(
        session.state(),
        cabinet_server::mcp_session_lifecycle::McpSessionState::Operating
    );
    let read = session
        .handle_transport_bytes(br#"{"jsonrpc":"2.0","id":8,"method":"resources/list"}"#)
        .expect("later read");
    assert_eq!(read["id"], 8);
    assert_eq!(read["result"]["resources"], serde_json::json!([]));
}

#[test]
fn fails_closed_without_resource_content_when_rate_or_audit_guard_cannot_authorize_disclosure() {
    let ports = ReadPorts;
    let rate_limit = GuardRateLimit::limited();
    let mut audit = GuardAudit::available();
    let guard = McpKnowledgeAccessGuard::new(&rate_limit, &mut audit).expect("trusted guard");
    let mut session = McpKnowledgeSession::with_access_guard(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports).with_asset_metadata(&ports),
        guard,
    );
    initialize(&mut session);

    let uri = V2PublicResourceUri::from_handle(
        V2PublicResourceKind::Document,
        &KnowledgeResourceHandle::new("resource:v1:document-1").unwrap(),
    );
    let rate_limited = session
        .handle_transport_bytes(
            format!(
                r#"{{"jsonrpc":"2.0","id":9,"method":"resources/read","params":{{"uri":"{}"}}}}"#,
                uri.as_str()
            )
            .as_bytes(),
        )
        .expect("rate-limited response")
        .to_string();
    assert!(rate_limited.contains("error"));
    assert!(!rate_limited.contains("# Cabinet"));
    drop(session);
    assert_eq!(audit.records.len(), 1);
    assert_eq!(
        audit.records[0].operation(),
        KnowledgeAccessOperation::ReadDocument
    );
    assert_eq!(
        audit.records[0].outcome(),
        KnowledgeAccessOutcome::RateLimited
    );
    let rate_limit = GuardRateLimit::allowed();
    let mut audit = GuardAudit::unavailable();
    let guard = McpKnowledgeAccessGuard::new(&rate_limit, &mut audit).expect("trusted guard");
    let mut session = McpKnowledgeSession::with_access_guard(
        context(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports).with_asset_metadata(&ports),
        guard,
    );
    initialize(&mut session);
    let audit_failed = session
        .handle_transport_bytes(
            format!(
                r#"{{"jsonrpc":"2.0","id":10,"method":"resources/read","params":{{"uri":"{}"}}}}"#,
                uri.as_str()
            )
            .as_bytes(),
        )
        .expect("audit failure response")
        .to_string();
    assert!(audit_failed.contains("error"));
    assert!(!audit_failed.contains("# Cabinet"));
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

struct ReadPorts;
impl KnowledgeSearchPort for ReadPorts {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        panic!("must not call")
    }
}
impl KnowledgeReadPort for ReadPorts {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        resource: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        Ok(KnowledgeCurrentDocument::new(
            resource.clone(),
            KnowledgePresentationTitle::new("Architecture").unwrap(),
            KnowledgeDocumentMarkdown::new("# Cabinet").unwrap(),
            KnowledgeSourceRevision::new("source-revision:v1:read").unwrap(),
        ))
    }
}
impl KnowledgeAssetMetadataPort for ReadPorts {
    fn read_current_asset_metadata(
        &self,
        _: &TrustedAccessContext,
        resource: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeAssetMetadata, KnowledgeAssetMetadataPortError> {
        Ok(KnowledgeAssetMetadata::new(
            resource.clone(),
            KnowledgePresentationTitle::new("diagram.png").unwrap(),
            KnowledgeAssetMediaType::new("image/png").unwrap(),
            cabinet_ports::knowledge_search::KnowledgeCitationAnchor::new("citation:v1:asset-1")
                .unwrap(),
            KnowledgeSourceRevision::new("source-revision:v1:asset").unwrap(),
        ))
    }
}
impl KnowledgeRelatedPort for ReadPorts {
    fn list_current_related(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_related::KnowledgeRelatedRequest,
    ) -> Result<cabinet_ports::knowledge_related::KnowledgeRelatedPage, KnowledgeRelatedPortError>
    {
        panic!("must not call")
    }
}
impl KnowledgeRecentChangesPort for ReadPorts {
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

struct GuardRateLimit {
    decision: KnowledgeAccessRateLimitDecision,
}
impl GuardRateLimit {
    fn allowed() -> Self {
        Self {
            decision: KnowledgeAccessRateLimitDecision::Allowed,
        }
    }
    fn limited() -> Self {
        Self {
            decision: KnowledgeAccessRateLimitDecision::limited(30).unwrap(),
        }
    }
}
impl KnowledgeAccessRateLimitPort for GuardRateLimit {
    fn check_knowledge_access_rate_limit(
        &self,
        _: &KnowledgeAccessRateLimitKey,
        _: KnowledgeAccessOperation,
    ) -> Result<KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitPortError> {
        Ok(self.decision)
    }
}

struct GuardAudit {
    unavailable: bool,
    records: Vec<KnowledgeAccessRecord>,
}
impl GuardAudit {
    fn available() -> Self {
        Self {
            unavailable: false,
            records: vec![],
        }
    }
    fn unavailable() -> Self {
        Self {
            unavailable: true,
            records: vec![],
        }
    }
}
impl KnowledgeAccessAuditPort for GuardAudit {
    fn append_knowledge_access(
        &mut self,
        record: KnowledgeAccessRecord,
    ) -> Result<(), KnowledgeAccessAuditPortError> {
        if self.unavailable {
            return Err(KnowledgeAccessAuditPortError::StorageUnavailable);
        }
        self.records.push(record);
        Ok(())
    }
}
