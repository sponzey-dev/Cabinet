use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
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
    adapter::HttpMethod, personal_local_rest_executor::PersonalLocalRestKnowledgePorts,
    personal_local_rest_handler::PersonalLocalRestHandler,
    personal_local_rest_request_gate::PersonalLocalRestRequestHeaders,
};
use cabinet_usecases::local_listener_lifecycle::BoundLocalEndpoint;
use serde_json::json;
use std::cell::Cell;

#[test]
fn rejects_unknown_route_before_any_rest_execution_dependency_is_required() {
    let response = PersonalLocalRestHandler::new().reject_unknown_route();
    assert_eq!(response.status_code(), 404);
    assert_eq!(
        response.body()["error"]["code"],
        "personal_local_rest.not_found"
    );
}

#[test]
fn turns_request_gate_rejection_into_response_before_dispatch() {
    let response = PersonalLocalRestHandler::new()
        .validate_request(
            &BoundLocalEndpoint::new("http://127.0.0.1:4242").unwrap(),
            PersonalLocalRestRequestHeaders::new(Some("wrong"), None, Some("Bearer abc"), 1, 0),
        )
        .unwrap_err();
    assert_eq!(response.status_code(), 400);
}

#[test]
fn passes_only_validated_loopback_request_to_the_next_handler_step() {
    let result = PersonalLocalRestHandler::new().validate_request(
        &BoundLocalEndpoint::new("http://127.0.0.1:4242").unwrap(),
        PersonalLocalRestRequestHeaders::new(
            Some("127.0.0.1:4242"),
            None,
            Some(&format!("Bearer {}", "a".repeat(32))),
            128,
            0,
        ),
    );
    assert!(matches!(result, Ok(request) if request.declared_body_bytes() == 0));
}

#[test]
fn resolves_only_the_closed_personal_local_allowlist() {
    assert!(PersonalLocalRestHandler::new()
        .operation(HttpMethod::Post, "/api/v2/knowledge/search")
        .is_some());
    assert!(PersonalLocalRestHandler::new()
        .operation(HttpMethod::Post, "/api/v2/review/approve")
        .is_none());
    assert!(PersonalLocalRestHandler::new()
        .operation(HttpMethod::Get, "/api/v2/knowledge/search")
        .is_none());
}

#[test]
fn dispatches_one_validated_allowlisted_search_through_the_injected_common_port() {
    let endpoint = BoundLocalEndpoint::new("http://127.0.0.1:4242").expect("endpoint");
    let ports = SearchPorts::default();
    let credentials = CredentialStore;
    let rate = AllowedRate;
    let mut audit = AvailableAudit;

    let response = PersonalLocalRestHandler::new().handle(
        HttpMethod::Post,
        "/api/v2/knowledge/search",
        &endpoint,
        PersonalLocalRestRequestHeaders::new(
            Some("127.0.0.1:4242"),
            None,
            Some(&format!("Bearer {}", "a".repeat(32))),
            128,
            42,
        ),
        &json!({"text":"cabinet", "sources":["document"], "limit":1}),
        context(),
        &credentials,
        &rate,
        &mut audit,
        &PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );

    assert_eq!(response.status_code(), 200);
    assert_eq!(response.body()["items"][0]["title"], "Found");
    assert_eq!(ports.search_calls.get(), 1);
}

#[test]
fn stops_host_argument_and_credential_failures_before_the_common_search_port() {
    let endpoint = BoundLocalEndpoint::new("http://127.0.0.1:4242").expect("endpoint");
    let ports = SearchPorts::default();
    let credentials = CredentialStore;
    let rate = AllowedRate;
    let mut audit = AvailableAudit;
    let handler = PersonalLocalRestHandler::new();

    let host_failure = handler.handle(
        HttpMethod::Post,
        "/api/v2/knowledge/search",
        &endpoint,
        PersonalLocalRestRequestHeaders::new(
            Some("wrong"),
            None,
            Some(&format!("Bearer {}", "a".repeat(32))),
            128,
            42,
        ),
        &json!({"text":"cabinet", "sources":["document"]}),
        context(),
        &credentials,
        &rate,
        &mut audit,
        &PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );
    assert_eq!(host_failure.status_code(), 400);

    let argument_failure = handler.handle(
        HttpMethod::Post,
        "/api/v2/knowledge/search",
        &endpoint,
        valid_headers(),
        &json!({"text":"cabinet", "sources":["document"], "actor":"injected"}),
        context(),
        &credentials,
        &rate,
        &mut audit,
        &PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );
    assert_eq!(argument_failure.status_code(), 400);

    let denied_credentials = DeniedCredentialStore;
    let credential_failure = handler.handle(
        HttpMethod::Post,
        "/api/v2/knowledge/search",
        &endpoint,
        valid_headers(),
        &json!({"text":"cabinet", "sources":["document"]}),
        context(),
        &denied_credentials,
        &rate,
        &mut audit,
        &PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports),
    );
    assert_eq!(credential_failure.status_code(), 401);
    assert_eq!(ports.search_calls.get(), 0);
}

#[test]
fn dispatches_each_remaining_read_query_route_to_its_own_common_port() {
    let endpoint = BoundLocalEndpoint::new("http://127.0.0.1:4242").expect("endpoint");
    let ports = AllOperationPorts::default();
    let credentials = CredentialStore;
    let rate = AllowedRate;
    let mut audit = AvailableAudit;
    let handler = PersonalLocalRestHandler::new();
    let document_uri = public_uri(V2PublicResourceKind::Document, "resource:v1:document_42");
    let asset_uri = public_uri(V2PublicResourceKind::Asset, "resource:v1:asset_42");

    let document = handler.handle(
        HttpMethod::Post,
        "/api/v2/knowledge/documents/read",
        &endpoint,
        valid_headers(),
        &json!({"uri":document_uri.clone()}),
        context(),
        &credentials,
        &rate,
        &mut audit,
        &PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports)
            .with_asset_metadata(&ports),
    );
    let asset = handler.handle(
        HttpMethod::Post,
        "/api/v2/knowledge/assets/metadata/read",
        &endpoint,
        valid_headers(),
        &json!({"uri":asset_uri}),
        context(),
        &credentials,
        &rate,
        &mut audit,
        &PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports)
            .with_asset_metadata(&ports),
    );
    let related = handler.handle(
        HttpMethod::Post,
        "/api/v2/knowledge/related",
        &endpoint,
        valid_headers(),
        &json!({"uri":document_uri, "limit":1}),
        context(),
        &credentials,
        &rate,
        &mut audit,
        &PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports)
            .with_asset_metadata(&ports),
    );
    let recent = handler.handle(
        HttpMethod::Get,
        "/api/v2/knowledge/recent",
        &endpoint,
        valid_headers(),
        &json!({"limit":1}),
        context(),
        &credentials,
        &rate,
        &mut audit,
        &PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports)
            .with_asset_metadata(&ports),
    );

    assert_eq!(document.status_code(), 200);
    assert_eq!(asset.status_code(), 200);
    assert_eq!(related.status_code(), 200);
    assert_eq!(recent.status_code(), 200);
    assert_eq!(ports.read_calls.get(), 1);
    assert_eq!(ports.asset_calls.get(), 1);
    assert_eq!(ports.related_calls.get(), 1);
    assert_eq!(ports.recent_calls.get(), 1);
    assert!(!document.body().to_string().contains("resource:v1:"));
    assert!(!asset.body().to_string().contains("resource:v1:"));
    assert!(!related.body().to_string().contains("resource:v1:"));
    assert!(!recent.body().to_string().contains("resource:v1:"));
}

#[test]
fn keeps_common_execution_categories_as_safe_handler_statuses() {
    let endpoint = BoundLocalEndpoint::new("http://127.0.0.1:4242").expect("endpoint");
    let credentials = CredentialStore;
    let rate = AllowedRate;
    let handler = PersonalLocalRestHandler::new();
    let stale_ports = SearchPorts::with_failure(SearchFailure::IndexStale);
    let unavailable_ports = SearchPorts::with_failure(SearchFailure::StorageUnavailable);
    let access_denied_ports = SearchPorts::with_failure(SearchFailure::AccessDenied);
    let missing_ports = AllOperationPorts::with_missing_document();
    let document_uri = public_uri(V2PublicResourceKind::Document, "resource:v1:document_42");

    let mut stale_audit = AvailableAudit;
    let stale = handler.handle(
        HttpMethod::Post,
        "/api/v2/knowledge/search",
        &endpoint,
        valid_headers(),
        &json!({"text":"cabinet", "sources":["document"]}),
        context(),
        &credentials,
        &rate,
        &mut stale_audit,
        &PersonalLocalRestKnowledgePorts::new(
            &stale_ports,
            &stale_ports,
            &stale_ports,
            &stale_ports,
        ),
    );
    let mut unavailable_audit = AvailableAudit;
    let unavailable = handler.handle(
        HttpMethod::Post,
        "/api/v2/knowledge/search",
        &endpoint,
        valid_headers(),
        &json!({"text":"cabinet", "sources":["document"]}),
        context(),
        &credentials,
        &rate,
        &mut unavailable_audit,
        &PersonalLocalRestKnowledgePorts::new(
            &unavailable_ports,
            &unavailable_ports,
            &unavailable_ports,
            &unavailable_ports,
        ),
    );
    let mut missing_audit = AvailableAudit;
    let missing = handler.handle(
        HttpMethod::Post,
        "/api/v2/knowledge/documents/read",
        &endpoint,
        valid_headers(),
        &json!({"uri":document_uri}),
        context(),
        &credentials,
        &rate,
        &mut missing_audit,
        &PersonalLocalRestKnowledgePorts::new(
            &missing_ports,
            &missing_ports,
            &missing_ports,
            &missing_ports,
        ),
    );
    let mut access_denied_audit = AvailableAudit;
    let access_denied = handler.handle(
        HttpMethod::Post,
        "/api/v2/knowledge/search",
        &endpoint,
        valid_headers(),
        &json!({"text":"cabinet", "sources":["document"]}),
        context(),
        &credentials,
        &rate,
        &mut access_denied_audit,
        &PersonalLocalRestKnowledgePorts::new(
            &access_denied_ports,
            &access_denied_ports,
            &access_denied_ports,
            &access_denied_ports,
        ),
    );

    assert_eq!(stale.status_code(), 409);
    assert_eq!(
        stale.body()["error"]["code"],
        "personal_local_rest.index_stale"
    );
    assert_eq!(unavailable.status_code(), 500);
    assert_eq!(
        unavailable.body()["error"]["code"],
        "personal_local_rest.unavailable"
    );
    assert_eq!(missing.status_code(), 404);
    assert_eq!(
        missing.body()["error"]["code"],
        "personal_local_rest.not_found"
    );
    assert_eq!(access_denied.status_code(), 403);
    assert_eq!(
        access_denied.body()["error"]["code"],
        "personal_local_rest.forbidden"
    );
}

fn valid_headers() -> PersonalLocalRestRequestHeaders {
    PersonalLocalRestRequestHeaders::new(
        Some("127.0.0.1:4242"),
        None,
        Some(&format!("Bearer {}", "a".repeat(32))),
        128,
        42,
    )
}

fn public_uri(kind: V2PublicResourceKind, raw: &str) -> String {
    V2PublicResourceUri::from_handle(kind, &KnowledgeResourceHandle::new(raw).expect("resource"))
        .as_str()
        .to_string()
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

struct CredentialStore;
impl LocalBearerCredentialStore for CredentialStore {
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

struct DeniedCredentialStore;
impl LocalBearerCredentialStore for DeniedCredentialStore {
    fn replace(&mut self, _: LocalBearerSecret) -> Result<(), LocalBearerCredentialPortError> {
        Ok(())
    }
    fn matches(&self, _: &PresentedLocalBearer) -> Result<bool, LocalBearerCredentialPortError> {
        Ok(false)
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

struct AvailableAudit;
impl KnowledgeAccessAuditPort for AvailableAudit {
    fn append_knowledge_access(
        &mut self,
        _: KnowledgeAccessRecord,
    ) -> Result<(), KnowledgeAccessAuditPortError> {
        Ok(())
    }
}

struct SearchPorts {
    search_calls: Cell<u8>,
    failure: Option<SearchFailure>,
}

impl Default for SearchPorts {
    fn default() -> Self {
        Self {
            search_calls: Cell::new(0),
            failure: None,
        }
    }
}

#[derive(Clone, Copy)]
enum SearchFailure {
    AccessDenied,
    IndexStale,
    StorageUnavailable,
}

impl SearchPorts {
    fn with_failure(failure: SearchFailure) -> Self {
        Self {
            search_calls: Cell::new(0),
            failure: Some(failure),
        }
    }
}

struct AllOperationPorts {
    read_calls: Cell<u8>,
    asset_calls: Cell<u8>,
    related_calls: Cell<u8>,
    recent_calls: Cell<u8>,
    missing_document: bool,
}

impl Default for AllOperationPorts {
    fn default() -> Self {
        Self {
            read_calls: Cell::new(0),
            asset_calls: Cell::new(0),
            related_calls: Cell::new(0),
            recent_calls: Cell::new(0),
            missing_document: false,
        }
    }
}

impl AllOperationPorts {
    fn with_missing_document() -> Self {
        Self {
            missing_document: true,
            ..Self::default()
        }
    }
}

impl KnowledgeSearchPort for AllOperationPorts {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        Err(KnowledgeSearchPortError::StorageUnavailable)
    }
}

impl KnowledgeReadPort for AllOperationPorts {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        _: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        self.read_calls.set(self.read_calls.get() + 1);
        if self.missing_document {
            return Err(KnowledgeReadPortError::NotFound);
        }
        Ok(KnowledgeCurrentDocument::new(
            KnowledgeResourceHandle::new("resource:v1:document_42").expect("resource"),
            KnowledgePresentationTitle::new("Document").expect("title"),
            KnowledgeDocumentMarkdown::new("# Document").expect("markdown"),
            KnowledgeSourceRevision::new("source-revision:v1:42").expect("revision"),
        ))
    }
}

impl KnowledgeAssetMetadataPort for AllOperationPorts {
    fn read_current_asset_metadata(
        &self,
        _: &TrustedAccessContext,
        _: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeAssetMetadata, KnowledgeAssetMetadataPortError> {
        self.asset_calls.set(self.asset_calls.get() + 1);
        Ok(KnowledgeAssetMetadata::new(
            KnowledgeResourceHandle::new("resource:v1:asset_42").expect("resource"),
            KnowledgePresentationTitle::new("Diagram").expect("label"),
            KnowledgeAssetMediaType::new("image/png").expect("media type"),
            KnowledgeCitationAnchor::new("citation:v1:42").expect("citation"),
            KnowledgeSourceRevision::new("source-revision:v1:42").expect("revision"),
        ))
    }
}

impl KnowledgeRelatedPort for AllOperationPorts {
    fn list_current_related(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_related::KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError> {
        self.related_calls.set(self.related_calls.get() + 1);
        KnowledgeRelatedPage::new(
            vec![KnowledgeRelatedItem::new(
                KnowledgeResourceHandle::new("resource:v1:document_43").expect("resource"),
                KnowledgePresentationTitle::new("Related").expect("title"),
                KnowledgeRelationKind::OutgoingLink,
            )],
            KnowledgeSourceRevision::new("source-revision:v1:42").expect("revision"),
        )
        .map_err(|_| KnowledgeRelatedPortError::CorruptedProjection)
    }
}

impl KnowledgeRecentChangesPort for AllOperationPorts {
    fn list_recent_current_changes(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesRequest,
    ) -> Result<KnowledgeRecentChangesPage, KnowledgeRecentChangesPortError> {
        self.recent_calls.set(self.recent_calls.get() + 1);
        KnowledgeRecentChangesPage::new(
            vec![KnowledgeRecentChange::new(
                KnowledgeResourceHandle::new("resource:v1:asset_42").expect("resource"),
                KnowledgeRecentChangeSourceKind::AssetMetadata,
                KnowledgeSnippet::new("Attached").expect("summary"),
                KnowledgeChangeKind::AssetAttached,
                KnowledgeChangeTimestamp::new("2026-08-30T12:00:00Z").expect("timestamp"),
                KnowledgeSourceRevision::new("source-revision:v1:42").expect("revision"),
            )],
            KnowledgeSourceRevision::new("source-revision:v1:42").expect("revision"),
            None,
        )
        .map_err(|_| KnowledgeRecentChangesPortError::CorruptedProjection)
    }
}
impl KnowledgeSearchPort for SearchPorts {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        self.search_calls.set(self.search_calls.get() + 1);
        if let Some(failure) = self.failure {
            return Err(match failure {
                SearchFailure::AccessDenied => KnowledgeSearchPortError::AccessDenied,
                SearchFailure::IndexStale => KnowledgeSearchPortError::IndexStale,
                SearchFailure::StorageUnavailable => KnowledgeSearchPortError::StorageUnavailable,
            });
        }
        Ok(KnowledgeSearchPage::new(
            vec![KnowledgeSearchResult::new(
                KnowledgeResourceHandle::new("resource:v1:document_42").expect("resource"),
                KnowledgePresentationTitle::new("Found").expect("title"),
                KnowledgeSnippet::new("Safe snippet").expect("snippet"),
                KnowledgeCitationAnchor::new("citation:v1:42").expect("citation"),
                KnowledgeSourceRevision::new("source-revision:v1:42").expect("revision"),
                KnowledgeSourceKind::Document,
            )],
            KnowledgeSourceRevision::new("source-revision:v1:42").expect("revision"),
            None,
        )
        .expect("page"))
    }
}
impl KnowledgeReadPort for SearchPorts {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        _: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        Err(KnowledgeReadPortError::StorageUnavailable)
    }
}
impl KnowledgeRelatedPort for SearchPorts {
    fn list_current_related(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_related::KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError> {
        Err(KnowledgeRelatedPortError::StorageUnavailable)
    }
}
impl KnowledgeRecentChangesPort for SearchPorts {
    fn list_recent_current_changes(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesRequest,
    ) -> Result<KnowledgeRecentChangesPage, KnowledgeRecentChangesPortError> {
        Err(KnowledgeRecentChangesPortError::StorageUnavailable)
    }
}
