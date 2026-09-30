//! Credential, rate-limit and audit guard for one personal-local REST operation.

use cabinet_ports::{
    knowledge_access_audit::{
        KnowledgeAccessAuditPort, KnowledgeAccessCorrelation, KnowledgeAccessLatencyBucket,
        KnowledgeAccessOperation, KnowledgeAccessOutcome, KnowledgeAccessRecord,
    },
    knowledge_access_rate_limit::{KnowledgeAccessRateLimitKey, KnowledgeAccessRateLimitPort},
    local_bearer_credential::LocalBearerCredentialStore,
};
use cabinet_usecases::{
    check_knowledge_access_rate_limit::{
        CheckKnowledgeAccessRateLimitError, CheckKnowledgeAccessRateLimitInput,
        CheckKnowledgeAccessRateLimitUsecase,
    },
    local_bearer_credential::{
        LocalBearerCredentialLifecycle, LocalBearerCredentialLifecycleError,
        LocalBearerVerification,
    },
    record_knowledge_access::{RecordKnowledgeAccessInput, RecordKnowledgeAccessUsecase},
};

use crate::{
    personal_local_rest_executor::PersonalLocalRestKnowledgeExecutorError,
    personal_local_rest_request_gate::ValidatedPersonalLocalRestRequest,
};

const PERSONAL_LOCAL_REST_RATE_KEY: &str = "rate:v1:personal_local_rest";

/// Adapter-owned result metadata that is safe to persist in content-free audit records.
pub struct PersonalLocalRestAccessSuccess<T> {
    value: T,
    result_count: u16,
    latency: KnowledgeAccessLatencyBucket,
}

impl<T> PersonalLocalRestAccessSuccess<T> {
    pub fn new(value: T, result_count: u16, latency: KnowledgeAccessLatencyBucket) -> Self {
        Self {
            value,
            result_count,
            latency,
        }
    }
}

/// REST adapter guard around shared credential, rate-limit and audit usecases.
///
/// Credential/rate failures stop execution. A common-usecase failure is audited as `Failed` and
/// returned as a stable REST execution category, so response rendering never loses `not_found`
/// or stale-index semantics.
pub struct PersonalLocalRestAccessGuard<'a, C, R, A> {
    credentials: &'a C,
    rate_limit: &'a R,
    audit: &'a mut A,
    rate_key: KnowledgeAccessRateLimitKey,
    next_correlation: u64,
}

impl<'a, C, R, A> PersonalLocalRestAccessGuard<'a, C, R, A>
where
    C: LocalBearerCredentialStore,
    R: KnowledgeAccessRateLimitPort,
    A: KnowledgeAccessAuditPort,
{
    /// Creates a guard with an adapter-owned fixed rate-limit key.
    pub fn new(
        credentials: &'a C,
        rate_limit: &'a R,
        audit: &'a mut A,
    ) -> Result<Self, PersonalLocalRestAccessGuardConfigurationError> {
        Ok(Self {
            credentials,
            rate_limit,
            audit,
            rate_key: KnowledgeAccessRateLimitKey::new(PERSONAL_LOCAL_REST_RATE_KEY)
                .map_err(|_| PersonalLocalRestAccessGuardConfigurationError::InvalidTrustedKey)?,
            next_correlation: 1,
        })
    }

    /// Authorizes, executes and audits one typed operation before its result can be serialized.
    pub fn execute<T>(
        &mut self,
        request: ValidatedPersonalLocalRestRequest,
        operation: KnowledgeAccessOperation,
        action: impl FnOnce() -> Result<
            PersonalLocalRestAccessSuccess<T>,
            PersonalLocalRestKnowledgeExecutorError,
        >,
    ) -> Result<T, PersonalLocalRestAccessGuardError> {
        let correlation = self.next_correlation()?;
        match LocalBearerCredentialLifecycle
            .verify(request.bearer(), self.credentials)
            .map_err(map_credential)?
        {
            LocalBearerVerification::Allowed => {}
            LocalBearerVerification::Denied => {
                self.record(
                    correlation,
                    operation,
                    KnowledgeAccessOutcome::Denied,
                    0,
                    KnowledgeAccessLatencyBucket::Fast,
                )?;
                return Err(PersonalLocalRestAccessGuardError::Unauthorized);
            }
        }

        if let Err(error) = CheckKnowledgeAccessRateLimitUsecase::new().execute(
            CheckKnowledgeAccessRateLimitInput::new(self.rate_key.clone(), operation),
            self.rate_limit,
        ) {
            return self.rate_failure(correlation, operation, error);
        }

        match action() {
            Ok(success) => {
                self.record(
                    correlation,
                    operation,
                    KnowledgeAccessOutcome::Allowed,
                    success.result_count,
                    success.latency,
                )?;
                Ok(success.value)
            }
            Err(error) => {
                self.record(
                    correlation,
                    operation,
                    KnowledgeAccessOutcome::Failed,
                    0,
                    KnowledgeAccessLatencyBucket::Fast,
                )?;
                Err(PersonalLocalRestAccessGuardError::Execution(error))
            }
        }
    }

    fn rate_failure<T>(
        &mut self,
        correlation: KnowledgeAccessCorrelation,
        operation: KnowledgeAccessOperation,
        error: CheckKnowledgeAccessRateLimitError,
    ) -> Result<T, PersonalLocalRestAccessGuardError> {
        let outcome = match error {
            CheckKnowledgeAccessRateLimitError::RateLimited { .. } => {
                KnowledgeAccessOutcome::RateLimited
            }
            CheckKnowledgeAccessRateLimitError::RateLimitUnavailable
            | CheckKnowledgeAccessRateLimitError::RateLimitCorrupted => {
                KnowledgeAccessOutcome::Failed
            }
        };
        self.record(
            correlation,
            operation,
            outcome,
            0,
            KnowledgeAccessLatencyBucket::Fast,
        )?;
        Err(map_rate(error))
    }

    fn next_correlation(
        &mut self,
    ) -> Result<KnowledgeAccessCorrelation, PersonalLocalRestAccessGuardError> {
        let number = self.next_correlation;
        self.next_correlation = self
            .next_correlation
            .checked_add(1)
            .ok_or(PersonalLocalRestAccessGuardError::Unavailable)?;
        KnowledgeAccessCorrelation::new(&format!("correlation:v1:personal_local_rest_{number}"))
            .map_err(|_| PersonalLocalRestAccessGuardError::Unavailable)
    }

    fn record(
        &mut self,
        correlation: KnowledgeAccessCorrelation,
        operation: KnowledgeAccessOperation,
        outcome: KnowledgeAccessOutcome,
        result_count: u16,
        latency: KnowledgeAccessLatencyBucket,
    ) -> Result<(), PersonalLocalRestAccessGuardError> {
        let record =
            KnowledgeAccessRecord::new(correlation, operation, outcome, result_count, latency)
                .map_err(|_| PersonalLocalRestAccessGuardError::Unavailable)?;
        RecordKnowledgeAccessUsecase::new()
            .execute(RecordKnowledgeAccessInput::new(record), self.audit)
            .map_err(|_| PersonalLocalRestAccessGuardError::Unavailable)
    }
}

/// Guard construction cannot expose a caller-provided rate key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalLocalRestAccessGuardConfigurationError {
    InvalidTrustedKey,
}

/// Stable REST authorization and execution failures with no request or content detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalLocalRestAccessGuardError {
    Unauthorized,
    RateLimited { retry_after_seconds: u16 },
    Unavailable,
    Execution(PersonalLocalRestKnowledgeExecutorError),
}

fn map_credential(_: LocalBearerCredentialLifecycleError) -> PersonalLocalRestAccessGuardError {
    PersonalLocalRestAccessGuardError::Unavailable
}

fn map_rate(error: CheckKnowledgeAccessRateLimitError) -> PersonalLocalRestAccessGuardError {
    match error {
        CheckKnowledgeAccessRateLimitError::RateLimited {
            retry_after_seconds,
        } => PersonalLocalRestAccessGuardError::RateLimited {
            retry_after_seconds,
        },
        CheckKnowledgeAccessRateLimitError::RateLimitUnavailable
        | CheckKnowledgeAccessRateLimitError::RateLimitCorrupted => {
            PersonalLocalRestAccessGuardError::Unavailable
        }
    }
}
