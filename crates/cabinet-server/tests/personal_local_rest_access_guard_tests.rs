use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_ports::{
    knowledge_access_audit::{
        KnowledgeAccessAuditPort, KnowledgeAccessAuditPortError, KnowledgeAccessLatencyBucket,
        KnowledgeAccessOperation, KnowledgeAccessRecord,
    },
    knowledge_access_rate_limit::{
        KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitKey,
        KnowledgeAccessRateLimitPort, KnowledgeAccessRateLimitPortError,
    },
    knowledge_asset_metadata::{
        KnowledgeAssetMetadata, KnowledgeAssetMetadataPort, KnowledgeAssetMetadataPortError,
    },
    knowledge_read::{KnowledgeCurrentDocument, KnowledgeReadPort, KnowledgeReadPortError},
    knowledge_recent_changes::{
        KnowledgeRecentChangesPage, KnowledgeRecentChangesPort, KnowledgeRecentChangesPortError,
    },
    knowledge_related::{KnowledgeRelatedPage, KnowledgeRelatedPort, KnowledgeRelatedPortError},
    knowledge_search::{
        KnowledgeSearchPage, KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchQuery,
    },
    local_bearer_credential::{
        LocalBearerCredentialPortError, LocalBearerCredentialStore, LocalBearerSecret,
        PresentedLocalBearer,
    },
};
use cabinet_server::{
    personal_local_rest_access_guard::{
        PersonalLocalRestAccessGuard, PersonalLocalRestAccessGuardError,
        PersonalLocalRestAccessSuccess,
    },
    personal_local_rest_arguments::PersonalLocalRestArguments,
    personal_local_rest_executor::{
        PersonalLocalRestKnowledgeExecutorError, PersonalLocalRestKnowledgePorts,
    },
    personal_local_rest_request_gate::{
        PersonalLocalRestRequestGate, PersonalLocalRestRequestHeaders,
    },
};
use cabinet_usecases::local_listener_lifecycle::BoundLocalEndpoint;

#[test]
fn denied_and_limited_requests_never_invoke_the_operation_callback() {
    let mut called = false;
    let denied_store = Store(false);
    let denied_rate = Rate::allowed();
    let mut denied_audit = Audit::available();
    let denied = PersonalLocalRestAccessGuard::new(&denied_store, &denied_rate, &mut denied_audit)
        .expect("guard")
        .execute(
            validated_request(),
            KnowledgeAccessOperation::Search,
            || {
                called = true;
                Ok(success())
            },
        );
    assert_eq!(denied, Err(PersonalLocalRestAccessGuardError::Unauthorized));
    assert!(!called);

    let limited_store = Store(true);
    let limited_rate = Rate::limited();
    let mut limited_audit = Audit::available();
    let limited =
        PersonalLocalRestAccessGuard::new(&limited_store, &limited_rate, &mut limited_audit)
            .expect("guard")
            .execute(
                validated_request(),
                KnowledgeAccessOperation::Search,
                || {
                    called = true;
                    Ok(success())
                },
            );
    assert_eq!(
        limited,
        Err(PersonalLocalRestAccessGuardError::RateLimited {
            retry_after_seconds: 30
        })
    );
    assert!(!called);
}

#[test]
fn audit_failure_suppresses_a_successful_operation_result() {
    let mut called = false;
    let store = Store(true);
    let rate = Rate::allowed();
    let mut audit = Audit::unavailable();
    let result = PersonalLocalRestAccessGuard::new(&store, &rate, &mut audit)
        .expect("guard")
        .execute(
            validated_request(),
            KnowledgeAccessOperation::ReadDocument,
            || {
                called = true;
                Ok(success())
            },
        );

    assert_eq!(result, Err(PersonalLocalRestAccessGuardError::Unavailable));
    assert!(called);
}

#[test]
fn preserves_a_common_usecase_failure_after_a_successful_credential_and_rate_check() {
    let store = Store(true);
    let rate = Rate::allowed();
    let mut audit = Audit::available();
    let ports = IndexStalePorts;
    let result = PersonalLocalRestAccessGuard::new(&store, &rate, &mut audit)
        .expect("guard")
        .execute(
            validated_request(),
            KnowledgeAccessOperation::Search,
            || {
                cabinet_server::personal_local_rest_executor::PersonalLocalRestKnowledgeExecutor::new()
                    .execute(
                        context(),
                        PersonalLocalRestArguments::Search(
                            KnowledgeSearchQuery::new(
                                "cabinet",
                                vec![cabinet_ports::knowledge_search::KnowledgeSourceKind::Document],
                                1,
                                None,
                            )
                            .expect("query"),
                        ),
                        &PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports),
                    )
                    .map(|output| {
                        PersonalLocalRestAccessSuccess::new(
                            output,
                            0,
                            KnowledgeAccessLatencyBucket::Fast,
                        )
                    })
            },
        );

    assert!(matches!(
        result,
        Err(PersonalLocalRestAccessGuardError::Execution(
            PersonalLocalRestKnowledgeExecutorError::IndexStale
        ))
    ));
}

fn validated_request(
) -> cabinet_server::personal_local_rest_request_gate::ValidatedPersonalLocalRestRequest {
    let endpoint = BoundLocalEndpoint::new("http://127.0.0.1:4242").expect("endpoint");
    PersonalLocalRestRequestGate::default()
        .validate(
            &endpoint,
            PersonalLocalRestRequestHeaders::new(
                Some("127.0.0.1:4242"),
                None,
                Some(&format!("Bearer {}", "a".repeat(32))),
                128,
                64,
            ),
        )
        .expect("validated request")
}

fn success() -> PersonalLocalRestAccessSuccess<&'static str> {
    PersonalLocalRestAccessSuccess::new("safe", 1, KnowledgeAccessLatencyBucket::Fast)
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

struct Store(bool);
impl LocalBearerCredentialStore for Store {
    fn replace(&mut self, _: LocalBearerSecret) -> Result<(), LocalBearerCredentialPortError> {
        Ok(())
    }
    fn matches(&self, _: &PresentedLocalBearer) -> Result<bool, LocalBearerCredentialPortError> {
        Ok(self.0)
    }
    fn revoke(&mut self) -> Result<(), LocalBearerCredentialPortError> {
        Ok(())
    }
}

struct Rate(KnowledgeAccessRateLimitDecision);
impl Rate {
    fn allowed() -> Self {
        Self(KnowledgeAccessRateLimitDecision::Allowed)
    }
    fn limited() -> Self {
        Self(KnowledgeAccessRateLimitDecision::limited(30).expect("limit"))
    }
}
impl KnowledgeAccessRateLimitPort for Rate {
    fn check_knowledge_access_rate_limit(
        &self,
        _: &KnowledgeAccessRateLimitKey,
        _: KnowledgeAccessOperation,
    ) -> Result<KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitPortError> {
        Ok(self.0)
    }
}

struct Audit(bool);
impl Audit {
    fn available() -> Self {
        Self(false)
    }
    fn unavailable() -> Self {
        Self(true)
    }
}
impl KnowledgeAccessAuditPort for Audit {
    fn append_knowledge_access(
        &mut self,
        _: KnowledgeAccessRecord,
    ) -> Result<(), KnowledgeAccessAuditPortError> {
        if self.0 {
            Err(KnowledgeAccessAuditPortError::StorageUnavailable)
        } else {
            Ok(())
        }
    }
}

struct IndexStalePorts;
impl KnowledgeSearchPort for IndexStalePorts {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        Err(KnowledgeSearchPortError::IndexStale)
    }
}
impl KnowledgeReadPort for IndexStalePorts {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        _: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        Err(KnowledgeReadPortError::StorageUnavailable)
    }
}
impl KnowledgeAssetMetadataPort for IndexStalePorts {
    fn read_current_asset_metadata(
        &self,
        _: &TrustedAccessContext,
        _: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
    ) -> Result<KnowledgeAssetMetadata, KnowledgeAssetMetadataPortError> {
        Err(KnowledgeAssetMetadataPortError::StorageUnavailable)
    }
}
impl KnowledgeRelatedPort for IndexStalePorts {
    fn list_current_related(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_related::KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError> {
        Err(KnowledgeRelatedPortError::StorageUnavailable)
    }
}
impl KnowledgeRecentChangesPort for IndexStalePorts {
    fn list_recent_current_changes(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesRequest,
    ) -> Result<KnowledgeRecentChangesPage, KnowledgeRecentChangesPortError> {
        Err(KnowledgeRecentChangesPortError::StorageUnavailable)
    }
}
