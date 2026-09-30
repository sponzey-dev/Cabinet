use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use std::{
    cell::Cell,
    io::{Read, Write},
    net::TcpStream,
    thread,
    time::Duration,
};

use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_ports::{
    knowledge_access_audit::{
        KnowledgeAccessAuditPort, KnowledgeAccessAuditPortError, KnowledgeAccessRecord,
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
    knowledge_recent_changes::{
        KnowledgeChangeKind, KnowledgeChangeTimestamp, KnowledgeRecentChange,
        KnowledgeRecentChangeSourceKind, KnowledgeRecentChangesPage, KnowledgeRecentChangesPort,
        KnowledgeRecentChangesPortError,
    },
    knowledge_related::{
        KnowledgeRelatedItem, KnowledgeRelatedPage, KnowledgeRelatedPort,
        KnowledgeRelatedPortError, KnowledgeRelationKind,
    },
    knowledge_search::{
        KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
        KnowledgeSearchPage, KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchQuery,
        KnowledgeSearchResult, KnowledgeSnippet, KnowledgeSourceKind, KnowledgeSourceRevision,
    },
    local_bearer_credential::{
        LocalBearerCredentialPortError, LocalBearerCredentialStore, LocalBearerSecret,
        PresentedLocalBearer,
    },
};
use cabinet_server::{
    personal_local_rest_executor::PersonalLocalRestKnowledgePorts,
    personal_local_rest_http_runtime::PersonalLocalRestHttpRuntime,
    personal_local_rest_loopback_listener::PersonalLocalRestLoopbackListener,
};

#[test]
fn nonblocking_rest_step_returns_without_waiting_when_no_client_is_connected() {
    let listener = PersonalLocalRestLoopbackListener::bind().expect("bind");
    let credentials = Credentials;
    let rate_limit = AllowedRate;
    let mut audit = Audit;
    let ports = NoCallPorts;

    let served = PersonalLocalRestHttpRuntime::new(
        &listener,
        context(),
        &credentials,
        &rate_limit,
        &mut audit,
        PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports),
    )
    .try_serve_one()
    .expect("nonblocking step");

    assert!(!served);
}

#[test]
fn nonblocking_rest_step_uses_the_same_safe_handler_when_a_client_is_pending() {
    let listener = PersonalLocalRestLoopbackListener::bind().expect("bind");
    let address = listener
        .endpoint()
        .as_str()
        .strip_prefix("http://")
        .expect("scheme")
        .to_string();
    let client = thread::spawn(move || {
        let mut stream = TcpStream::connect(address).expect("connect");
        stream
            .write_all(
                format!(
                    "POST /api/v2/review/approve HTTP/1.1\r\nHost: 127.0.0.1:1\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}",
                    "a".repeat(32)
                )
                .as_bytes(),
            )
            .expect("request");
        let mut response = String::new();
        stream.read_to_string(&mut response).expect("response");
        response
    });
    let credentials = Credentials;
    let rate_limit = AllowedRate;
    let mut audit = Audit;
    let ports = NoCallPorts;
    let mut runtime = PersonalLocalRestHttpRuntime::new(
        &listener,
        context(),
        &credentials,
        &rate_limit,
        &mut audit,
        PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );

    let served = (0..100).any(|_| match runtime.try_serve_one() {
        Ok(true) => true,
        Ok(false) => {
            thread::sleep(Duration::from_millis(1));
            false
        }
        Err(_) => panic!("nonblocking step"),
    });

    assert!(
        served,
        "client was not accepted before bounded retry elapsed"
    );
    let response = client.join().expect("client");
    assert!(response.starts_with("HTTP/1.1 404"));
    assert!(response.contains("personal_local_rest.not_found"));
}

#[test]
fn actual_loopback_http_client_gets_closed_route_response_from_the_personal_local_boundary() {
    let listener = PersonalLocalRestLoopbackListener::bind().expect("bind");
    let address = listener
        .endpoint()
        .as_str()
        .strip_prefix("http://")
        .expect("scheme")
        .to_string();
    let client = thread::spawn(move || {
        let mut stream = TcpStream::connect(address).expect("connect");
        stream.write_all(format!("POST /api/v2/review/approve HTTP/1.1\r\nHost: 127.0.0.1:1\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}", "a".repeat(32)).as_bytes()).expect("request");
        let mut response = String::new();
        stream.read_to_string(&mut response).expect("response");
        response
    });
    let credentials = Credentials;
    let rate_limit = AllowedRate;
    let mut audit = Audit;
    let ports = NoCallPorts;
    PersonalLocalRestHttpRuntime::new(
        &listener,
        context(),
        &credentials,
        &rate_limit,
        &mut audit,
        PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports),
    )
    .serve_one()
    .expect("serve one");

    let response = client.join().expect("client");
    assert!(response.starts_with("HTTP/1.1 404"));
    assert!(response.contains("personal_local_rest.not_found"));
    assert!(!response.contains("review"));
}

#[test]
fn actual_loopback_http_client_gets_request_gate_rejection_before_common_port_execution() {
    let listener = PersonalLocalRestLoopbackListener::bind().expect("bind");
    let address = listener
        .endpoint()
        .as_str()
        .strip_prefix("http://")
        .expect("scheme")
        .to_string();
    let client = thread::spawn(move || {
        let body = r#"{"text":"cabinet","sources":["document"]}"#;
        let mut stream = TcpStream::connect(address).expect("connect");
        stream
            .write_all(
                format!(
                    "POST /api/v2/knowledge/search HTTP/1.1\r\nHost: wrong\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    "a".repeat(32),
                    body.len(),
                )
                .as_bytes(),
            )
            .expect("request");
        let mut response = String::new();
        stream.read_to_string(&mut response).expect("response");
        response
    });
    let credentials = Credentials;
    let rate_limit = AllowedRate;
    let mut audit = Audit;
    let ports = NoCallPorts;
    PersonalLocalRestHttpRuntime::new(
        &listener,
        context(),
        &credentials,
        &rate_limit,
        &mut audit,
        PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports),
    )
    .serve_one()
    .expect("serve one");

    let response = client.join().expect("client");
    assert!(response.starts_with("HTTP/1.1 400"));
    assert!(response.contains("personal_local_rest.invalid_request"));
}

fn context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("local-user").expect("user"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-server").expect("audience"),
        vec![ToolScope::Search, ToolScope::Read, ToolScope::Query],
    )
    .expect("context")
}

#[test]
fn actual_loopback_http_client_reads_all_five_current_knowledge_operations() {
    let ports = AllPorts::default();
    let document_uri = public_uri(V2PublicResourceKind::Document, "resource:v1:document_42");
    let asset_uri = public_uri(V2PublicResourceKind::Asset, "resource:v1:asset_42");
    let responses = [
        request_success(
            &ports,
            "POST",
            "/api/v2/knowledge/search",
            r#"{"text":"cabinet","sources":["document"],"limit":1}"#,
        ),
        request_success(
            &ports,
            "POST",
            "/api/v2/knowledge/documents/read",
            &format!(r#"{{"uri":"{document_uri}"}}"#),
        ),
        request_success(
            &ports,
            "POST",
            "/api/v2/knowledge/assets/metadata/read",
            &format!(r#"{{"uri":"{asset_uri}"}}"#),
        ),
        request_success(
            &ports,
            "POST",
            "/api/v2/knowledge/related",
            &format!(r#"{{"uri":"{document_uri}","limit":1}}"#),
        ),
        request_success(&ports, "GET", "/api/v2/knowledge/recent", ""),
    ];
    assert!(responses
        .iter()
        .all(|response| response.starts_with("HTTP/1.1 200")));
    assert!(responses
        .iter()
        .all(|response| response.contains("cabinet://knowledge/v2/")));
    assert!(responses
        .iter()
        .all(|response| !response.contains("resource:v1:")));
    assert_eq!(
        (
            ports.search.get(),
            ports.read.get(),
            ports.asset.get(),
            ports.related.get(),
            ports.recent.get()
        ),
        (1, 1, 1, 1, 1)
    );
}

fn request_success(ports: &AllPorts, method: &str, path: &str, body: &str) -> String {
    let listener = PersonalLocalRestLoopbackListener::bind().expect("bind");
    let address = listener
        .endpoint()
        .as_str()
        .strip_prefix("http://")
        .expect("scheme")
        .to_string();
    let host = address.clone();
    let method = method.to_string();
    let path = path.to_string();
    let body = body.to_string();
    let client = thread::spawn(move || {
        let mut stream = TcpStream::connect(address).expect("connect");
        stream.write_all(format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", "a".repeat(32), body.len()).as_bytes()).expect("request");
        let mut response = String::new();
        stream.read_to_string(&mut response).expect("response");
        response
    });
    let credentials = Credentials;
    let rate_limit = AllowedRate;
    let mut audit = Audit;
    PersonalLocalRestHttpRuntime::new(
        &listener,
        context(),
        &credentials,
        &rate_limit,
        &mut audit,
        PersonalLocalRestKnowledgePorts::new(ports, ports, ports, ports).with_asset_metadata(ports),
    )
    .serve_one()
    .expect("serve one");
    client.join().expect("client")
}

fn public_uri(kind: V2PublicResourceKind, resource: &str) -> String {
    V2PublicResourceUri::from_handle(
        kind,
        &KnowledgeResourceHandle::new(resource).expect("resource"),
    )
    .as_str()
    .to_string()
}
struct Credentials;
impl LocalBearerCredentialStore for Credentials {
    fn replace(&mut self, _: LocalBearerSecret) -> Result<(), LocalBearerCredentialPortError> {
        Ok(())
    }
    fn matches(&self, _: &PresentedLocalBearer) -> Result<bool, LocalBearerCredentialPortError> {
        Ok(true)
    }
    fn revoke(&mut self) -> Result<(), LocalBearerCredentialPortError> {
        Ok(())
    }
}
struct AllowedRate;
impl KnowledgeAccessRateLimitPort for AllowedRate {
    fn check_knowledge_access_rate_limit(
        &self,
        _: &KnowledgeAccessRateLimitKey,
        _: cabinet_ports::knowledge_access_audit::KnowledgeAccessOperation,
    ) -> Result<KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitPortError> {
        Ok(KnowledgeAccessRateLimitDecision::Allowed)
    }
}
struct Audit;
impl KnowledgeAccessAuditPort for Audit {
    fn append_knowledge_access(
        &mut self,
        _: KnowledgeAccessRecord,
    ) -> Result<(), KnowledgeAccessAuditPortError> {
        Ok(())
    }
}
struct NoCallPorts;
impl KnowledgeSearchPort for NoCallPorts {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        Err(KnowledgeSearchPortError::StorageUnavailable)
    }
}
impl KnowledgeReadPort for NoCallPorts {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        _: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        Err(KnowledgeReadPortError::StorageUnavailable)
    }
}
impl KnowledgeRelatedPort for NoCallPorts {
    fn list_current_related(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_related::KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError> {
        Err(KnowledgeRelatedPortError::StorageUnavailable)
    }
}
impl KnowledgeRecentChangesPort for NoCallPorts {
    fn list_recent_current_changes(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesRequest,
    ) -> Result<KnowledgeRecentChangesPage, KnowledgeRecentChangesPortError> {
        Err(KnowledgeRecentChangesPortError::StorageUnavailable)
    }
}
impl KnowledgeAssetMetadataPort for NoCallPorts {
    fn read_current_asset_metadata(
        &self,
        _: &TrustedAccessContext,
        _: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
    ) -> Result<KnowledgeAssetMetadata, KnowledgeAssetMetadataPortError> {
        Err(KnowledgeAssetMetadataPortError::StorageUnavailable)
    }
}

#[derive(Default)]
struct AllPorts {
    search: Cell<u8>,
    read: Cell<u8>,
    asset: Cell<u8>,
    related: Cell<u8>,
    recent: Cell<u8>,
}
impl KnowledgeSearchPort for AllPorts {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        self.search.set(1);
        KnowledgeSearchPage::new(
            vec![KnowledgeSearchResult::new(
                KnowledgeResourceHandle::new("resource:v1:document_42").unwrap(),
                KnowledgePresentationTitle::new("Found").unwrap(),
                KnowledgeSnippet::new("Safe").unwrap(),
                KnowledgeCitationAnchor::new("citation:v1:42").unwrap(),
                KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
                KnowledgeSourceKind::Document,
            )],
            KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
            None,
        )
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)
    }
}
impl KnowledgeReadPort for AllPorts {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        _: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        self.read.set(1);
        Ok(KnowledgeCurrentDocument::new(
            KnowledgeResourceHandle::new("resource:v1:document_42").unwrap(),
            KnowledgePresentationTitle::new("Document").unwrap(),
            KnowledgeDocumentMarkdown::new("# Document").unwrap(),
            KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
        ))
    }
}
impl KnowledgeAssetMetadataPort for AllPorts {
    fn read_current_asset_metadata(
        &self,
        _: &TrustedAccessContext,
        _: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeAssetMetadata, KnowledgeAssetMetadataPortError> {
        self.asset.set(1);
        Ok(KnowledgeAssetMetadata::new(
            KnowledgeResourceHandle::new("resource:v1:asset_42").unwrap(),
            KnowledgePresentationTitle::new("Diagram").unwrap(),
            KnowledgeAssetMediaType::new("image/png").unwrap(),
            KnowledgeCitationAnchor::new("citation:v1:42").unwrap(),
            KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
        ))
    }
}
impl KnowledgeRelatedPort for AllPorts {
    fn list_current_related(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_related::KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError> {
        self.related.set(1);
        KnowledgeRelatedPage::new(
            vec![KnowledgeRelatedItem::new(
                KnowledgeResourceHandle::new("resource:v1:document_42").unwrap(),
                KnowledgePresentationTitle::new("Related").unwrap(),
                KnowledgeRelationKind::OutgoingLink,
            )],
            KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
        )
        .map_err(|_| KnowledgeRelatedPortError::CorruptedProjection)
    }
}
impl KnowledgeRecentChangesPort for AllPorts {
    fn list_recent_current_changes(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesRequest,
    ) -> Result<KnowledgeRecentChangesPage, KnowledgeRecentChangesPortError> {
        self.recent.set(1);
        KnowledgeRecentChangesPage::new(
            vec![KnowledgeRecentChange::new(
                KnowledgeResourceHandle::new("resource:v1:asset_42").unwrap(),
                KnowledgeRecentChangeSourceKind::AssetMetadata,
                KnowledgeSnippet::new("Attached").unwrap(),
                KnowledgeChangeKind::AssetAttached,
                KnowledgeChangeTimestamp::new("2026-08-30T12:00:00Z").unwrap(),
                KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
            )],
            KnowledgeSourceRevision::new("source-revision:v1:42").unwrap(),
            None,
        )
        .map_err(|_| KnowledgeRecentChangesPortError::CorruptedProjection)
    }
}
