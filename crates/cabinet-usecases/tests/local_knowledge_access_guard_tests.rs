use cabinet_ports::{
    knowledge_access_audit::{
        KnowledgeAccessCorrelation, KnowledgeAccessLatencyBucket, KnowledgeAccessOperation,
    },
    knowledge_access_rate_limit::{
        KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitKey,
        KnowledgeAccessRateLimitPort, KnowledgeAccessRateLimitPortError,
    },
    local_bearer_credential::{
        LocalBearerCredentialPortError, LocalBearerCredentialStore, LocalBearerSecret,
        PresentedLocalBearer,
    },
};
use cabinet_usecases::local_knowledge_access_guard::{
    LocalKnowledgeAccessGuard, LocalKnowledgeAccessGuardError, LocalKnowledgeAccessRequest,
    LocalKnowledgeAccessSuccess,
};

#[test]
fn audit_failure_suppresses_success_payload() {
    let error = LocalKnowledgeAccessGuard::new()
        .execute(
            request(),
            &Store(true),
            &Rate::allowed(),
            &mut Audit::unavailable(),
            || {
                Ok::<_, ()>(LocalKnowledgeAccessSuccess::new(
                    "private payload",
                    1,
                    KnowledgeAccessLatencyBucket::Fast,
                ))
            },
        )
        .unwrap_err();
    assert_eq!(error, LocalKnowledgeAccessGuardError::AuditUnavailable);
}

#[test]
fn denied_or_limited_access_never_invokes_callback() {
    let mut called = false;
    let denied = LocalKnowledgeAccessGuard::new().execute(
        request(),
        &Store(false),
        &Rate::allowed(),
        &mut Audit::available(),
        || {
            called = true;
            Ok::<_, ()>(success())
        },
    );
    assert_eq!(
        denied.unwrap_err(),
        LocalKnowledgeAccessGuardError::AccessDenied
    );
    assert!(!called);
    let limited = LocalKnowledgeAccessGuard::new().execute(
        request(),
        &Store(true),
        &Rate::limited(),
        &mut Audit::available(),
        || {
            called = true;
            Ok::<_, ()>(success())
        },
    );
    assert_eq!(
        limited.unwrap_err(),
        LocalKnowledgeAccessGuardError::RateLimited {
            retry_after_seconds: 30
        }
    );
    assert!(!called);
}

fn request() -> LocalKnowledgeAccessRequest {
    LocalKnowledgeAccessRequest::new(
        PresentedLocalBearer::new(&"a".repeat(32)).unwrap(),
        KnowledgeAccessRateLimitKey::new("rate:v1:client").unwrap(),
        KnowledgeAccessCorrelation::new("correlation:v1:request").unwrap(),
        KnowledgeAccessOperation::Search,
    )
}
fn success() -> LocalKnowledgeAccessSuccess<&'static str> {
    LocalKnowledgeAccessSuccess::new("payload", 1, KnowledgeAccessLatencyBucket::Fast)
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
        Self(KnowledgeAccessRateLimitDecision::limited(30).unwrap())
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
impl cabinet_ports::knowledge_access_audit::KnowledgeAccessAuditPort for Audit {
    fn append_knowledge_access(
        &mut self,
        _: cabinet_ports::knowledge_access_audit::KnowledgeAccessRecord,
    ) -> Result<(), cabinet_ports::knowledge_access_audit::KnowledgeAccessAuditPortError> {
        if self.0 {
            Err(cabinet_ports::knowledge_access_audit::KnowledgeAccessAuditPortError::StorageUnavailable)
        } else {
            Ok(())
        }
    }
}
