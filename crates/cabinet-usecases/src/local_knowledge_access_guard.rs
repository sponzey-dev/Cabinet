use cabinet_ports::{
    knowledge_access_audit::{
        KnowledgeAccessAuditPort, KnowledgeAccessCorrelation, KnowledgeAccessLatencyBucket,
        KnowledgeAccessOperation, KnowledgeAccessOutcome, KnowledgeAccessRecord,
    },
    knowledge_access_rate_limit::{KnowledgeAccessRateLimitKey, KnowledgeAccessRateLimitPort},
    local_bearer_credential::{LocalBearerCredentialStore, PresentedLocalBearer},
};

use crate::{
    check_knowledge_access_rate_limit::{
        CheckKnowledgeAccessRateLimitError, CheckKnowledgeAccessRateLimitInput,
        CheckKnowledgeAccessRateLimitUsecase,
    },
    local_bearer_credential::{
        LocalBearerCredentialLifecycle, LocalBearerCredentialLifecycleError,
        LocalBearerVerification,
    },
    record_knowledge_access::{
        RecordKnowledgeAccessError, RecordKnowledgeAccessInput, RecordKnowledgeAccessUsecase,
    },
};

pub struct LocalKnowledgeAccessRequest {
    bearer: PresentedLocalBearer,
    rate_key: KnowledgeAccessRateLimitKey,
    correlation: KnowledgeAccessCorrelation,
    operation: KnowledgeAccessOperation,
}
impl LocalKnowledgeAccessRequest {
    pub fn new(
        bearer: PresentedLocalBearer,
        rate_key: KnowledgeAccessRateLimitKey,
        correlation: KnowledgeAccessCorrelation,
        operation: KnowledgeAccessOperation,
    ) -> Self {
        Self {
            bearer,
            rate_key,
            correlation,
            operation,
        }
    }
}

pub struct LocalKnowledgeAccessSuccess<T> {
    value: T,
    result_count: u16,
    latency: KnowledgeAccessLatencyBucket,
}
impl<T> LocalKnowledgeAccessSuccess<T> {
    pub fn new(value: T, result_count: u16, latency: KnowledgeAccessLatencyBucket) -> Self {
        Self {
            value,
            result_count,
            latency,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalKnowledgeAccessGuardError {
    AccessDenied,
    CredentialUnavailable,
    CredentialCorrupted,
    RateLimited { retry_after_seconds: u16 },
    RateLimitUnavailable,
    RateLimitCorrupted,
    AuditUnavailable,
    AuditCorrupted,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LocalKnowledgeAccessGuard;
impl LocalKnowledgeAccessGuard {
    pub const fn new() -> Self {
        Self
    }
    pub fn execute<T, E>(
        &self,
        request: LocalKnowledgeAccessRequest,
        credentials: &impl LocalBearerCredentialStore,
        rate_limit: &impl KnowledgeAccessRateLimitPort,
        audit: &mut impl KnowledgeAccessAuditPort,
        action: impl FnOnce() -> Result<LocalKnowledgeAccessSuccess<T>, E>,
    ) -> Result<T, LocalKnowledgeAccessGuardError> {
        match LocalBearerCredentialLifecycle
            .verify(&request.bearer, credentials)
            .map_err(map_credential)?
        {
            LocalBearerVerification::Allowed => {}
            LocalBearerVerification::Denied => {
                return self.fail(
                    request,
                    audit,
                    KnowledgeAccessOutcome::Denied,
                    LocalKnowledgeAccessGuardError::AccessDenied,
                )
            }
        }
        if let Err(error) = CheckKnowledgeAccessRateLimitUsecase::new().execute(
            CheckKnowledgeAccessRateLimitInput::new(request.rate_key.clone(), request.operation),
            rate_limit,
        ) {
            return self.fail(
                request,
                audit,
                KnowledgeAccessOutcome::RateLimited,
                map_rate(error),
            );
        }
        let success = action().map_err(|_| LocalKnowledgeAccessGuardError::AuditCorrupted)?;
        self.record(
            &request,
            audit,
            KnowledgeAccessOutcome::Allowed,
            success.result_count,
            success.latency,
        )?;
        Ok(success.value)
    }
    fn fail<T>(
        &self,
        request: LocalKnowledgeAccessRequest,
        audit: &mut impl KnowledgeAccessAuditPort,
        outcome: KnowledgeAccessOutcome,
        error: LocalKnowledgeAccessGuardError,
    ) -> Result<T, LocalKnowledgeAccessGuardError> {
        self.record(
            &request,
            audit,
            outcome,
            0,
            KnowledgeAccessLatencyBucket::Fast,
        )?;
        Err(error)
    }
    fn record(
        &self,
        request: &LocalKnowledgeAccessRequest,
        audit: &mut impl KnowledgeAccessAuditPort,
        outcome: KnowledgeAccessOutcome,
        result_count: u16,
        latency: KnowledgeAccessLatencyBucket,
    ) -> Result<(), LocalKnowledgeAccessGuardError> {
        RecordKnowledgeAccessUsecase::new()
            .execute(
                RecordKnowledgeAccessInput::new(
                    KnowledgeAccessRecord::new(
                        request.correlation.clone(),
                        request.operation,
                        outcome,
                        result_count,
                        latency,
                    )
                    .map_err(|_| LocalKnowledgeAccessGuardError::AuditCorrupted)?,
                ),
                audit,
            )
            .map_err(map_audit)
    }
}
fn map_credential(error: LocalBearerCredentialLifecycleError) -> LocalKnowledgeAccessGuardError {
    match error {
        LocalBearerCredentialLifecycleError::Unavailable => {
            LocalKnowledgeAccessGuardError::CredentialUnavailable
        }
        LocalBearerCredentialLifecycleError::CorruptedStore => {
            LocalKnowledgeAccessGuardError::CredentialCorrupted
        }
    }
}
fn map_rate(error: CheckKnowledgeAccessRateLimitError) -> LocalKnowledgeAccessGuardError {
    match error {
        CheckKnowledgeAccessRateLimitError::RateLimited {
            retry_after_seconds,
        } => LocalKnowledgeAccessGuardError::RateLimited {
            retry_after_seconds,
        },
        CheckKnowledgeAccessRateLimitError::RateLimitUnavailable => {
            LocalKnowledgeAccessGuardError::RateLimitUnavailable
        }
        CheckKnowledgeAccessRateLimitError::RateLimitCorrupted => {
            LocalKnowledgeAccessGuardError::RateLimitCorrupted
        }
    }
}
fn map_audit(error: RecordKnowledgeAccessError) -> LocalKnowledgeAccessGuardError {
    match error {
        RecordKnowledgeAccessError::AuditUnavailable => {
            LocalKnowledgeAccessGuardError::AuditUnavailable
        }
        RecordKnowledgeAccessError::AuditCorrupted => {
            LocalKnowledgeAccessGuardError::AuditCorrupted
        }
    }
}
