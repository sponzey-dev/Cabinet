use cabinet_ports::knowledge_access_audit::KnowledgeAccessOperation;
use cabinet_ports::knowledge_access_rate_limit::{
    KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitKey, KnowledgeAccessRateLimitPort,
    KnowledgeAccessRateLimitPortError,
};
use cabinet_usecases::check_knowledge_access_rate_limit::{
    CheckKnowledgeAccessRateLimitError, CheckKnowledgeAccessRateLimitInput,
    CheckKnowledgeAccessRateLimitUsecase,
};

#[test]
fn shared_rate_limit_allows_a_safe_opaque_client_key() {
    let output = CheckKnowledgeAccessRateLimitUsecase::new()
        .execute(
            CheckKnowledgeAccessRateLimitInput::new(
                KnowledgeAccessRateLimitKey::new("rate:v1:client_1").unwrap(),
                KnowledgeAccessOperation::Search,
            ),
            &FakePort::allowed(),
        )
        .unwrap();

    assert_eq!(output.decision(), KnowledgeAccessRateLimitDecision::Allowed);
}

#[test]
fn shared_rate_limit_stops_before_transport_can_call_knowledge_io() {
    let error = CheckKnowledgeAccessRateLimitUsecase::new()
        .execute(
            CheckKnowledgeAccessRateLimitInput::new(
                KnowledgeAccessRateLimitKey::new("rate:v1:client_1").unwrap(),
                KnowledgeAccessOperation::Search,
            ),
            &FakePort::limited(),
        )
        .unwrap_err();

    assert_eq!(
        error,
        CheckKnowledgeAccessRateLimitError::RateLimited {
            retry_after_seconds: 30
        }
    );
}

#[test]
fn rate_limit_contract_rejects_sensitive_or_unbounded_keys_and_retries() {
    assert!(KnowledgeAccessRateLimitKey::new("token:secret").is_err());
    assert!(KnowledgeAccessRateLimitKey::new("rate:v1:query_text").is_err());
    assert!(KnowledgeAccessRateLimitDecision::limited(0).is_err());
    assert!(KnowledgeAccessRateLimitDecision::limited(3_601).is_err());
}

struct FakePort(KnowledgeAccessRateLimitDecision);

impl FakePort {
    fn allowed() -> Self {
        Self(KnowledgeAccessRateLimitDecision::Allowed)
    }
    fn limited() -> Self {
        Self(KnowledgeAccessRateLimitDecision::limited(30).unwrap())
    }
}

impl KnowledgeAccessRateLimitPort for FakePort {
    fn check_knowledge_access_rate_limit(
        &self,
        _: &KnowledgeAccessRateLimitKey,
        _: KnowledgeAccessOperation,
    ) -> Result<KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitPortError> {
        Ok(self.0)
    }
}
