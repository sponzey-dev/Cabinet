use crate::{
    adapter::HttpMethod,
    personal_local_rest_access_guard::{
        PersonalLocalRestAccessGuard, PersonalLocalRestAccessGuardError,
        PersonalLocalRestAccessSuccess,
    },
    personal_local_rest_arguments::PersonalLocalRestArguments,
    personal_local_rest_contract::{personal_local_rest_operation, PersonalLocalRestOperation},
    personal_local_rest_executor::{
        PersonalLocalRestKnowledgeExecution, PersonalLocalRestKnowledgeExecutor,
        PersonalLocalRestKnowledgePorts,
    },
    personal_local_rest_request_gate::{
        PersonalLocalRestRequestGate, PersonalLocalRestRequestHeaders,
        ValidatedPersonalLocalRestRequest,
    },
    personal_local_rest_response::{
        PersonalLocalRestErrorResponse, PersonalLocalRestResponseMapper, PersonalLocalRestStatus,
    },
};
use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_ports::{
    knowledge_access_audit::{
        KnowledgeAccessAuditPort, KnowledgeAccessLatencyBucket, KnowledgeAccessOperation,
        MAX_KNOWLEDGE_ACCESS_RESULT_COUNT,
    },
    knowledge_access_rate_limit::KnowledgeAccessRateLimitPort,
    local_bearer_credential::LocalBearerCredentialStore,
};
use cabinet_usecases::local_listener_lifecycle::BoundLocalEndpoint;
use serde_json::{json, Value};
use std::time::Instant;

/// Minimal response value before an HTTP runtime writes headers or bytes.
pub struct PersonalLocalRestHandlerResponse {
    status_code: u16,
    body: Value,
}
impl PersonalLocalRestHandlerResponse {
    pub const fn status_code(&self) -> u16 {
        self.status_code
    }
    pub fn body(&self) -> &Value {
        &self.body
    }
}
/// Personal-local REST orchestration boundary. Runtime/socket ownership is intentionally separate.
#[derive(Debug, Clone, Copy, Default)]
pub struct PersonalLocalRestHandler;
impl PersonalLocalRestHandler {
    pub const fn new() -> Self {
        Self
    }
    /// Finds only an exact personal-local REST operation; legacy routes never fall through.
    pub fn operation(&self, method: HttpMethod, path: &str) -> Option<PersonalLocalRestOperation> {
        personal_local_rest_operation(method, path)
    }
    /// Applies Host, Origin, bearer and size validation before dispatch dependencies are used.
    pub fn validate_request(
        &self,
        endpoint: &BoundLocalEndpoint,
        headers: PersonalLocalRestRequestHeaders,
    ) -> Result<ValidatedPersonalLocalRestRequest, PersonalLocalRestHandlerResponse> {
        PersonalLocalRestRequestGate::default()
            .validate(endpoint, headers)
            .map_err(|_| PersonalLocalRestHandlerResponse {
                status_code: 400,
                body: json!({"error":{"code":"personal_local_rest.invalid_request"}}),
            })
    }
    /// Rejects all routes absent from the closed personal-local allowlist before execution wiring.
    pub fn reject_unknown_route(&self) -> PersonalLocalRestHandlerResponse {
        PersonalLocalRestHandlerResponse {
            status_code: 404,
            body: json!({"error":{"code":"personal_local_rest.not_found"}}),
        }
    }

    /// Orchestrates one transport-neutral, bounded REST request with all dependencies injected.
    ///
    /// The exact route and request gate run before argument parsing, credential verification or
    /// common-usecase I/O. Socket accept/write and desktop composition remain outside this type.
    #[allow(clippy::too_many_arguments)]
    pub fn handle<C, R, A>(
        &self,
        method: HttpMethod,
        path: &str,
        endpoint: &BoundLocalEndpoint,
        headers: PersonalLocalRestRequestHeaders,
        body: &Value,
        context: TrustedAccessContext,
        credentials: &C,
        rate_limit: &R,
        audit: &mut A,
        ports: &PersonalLocalRestKnowledgePorts<'_>,
    ) -> PersonalLocalRestHandlerResponse
    where
        C: LocalBearerCredentialStore,
        R: KnowledgeAccessRateLimitPort,
        A: KnowledgeAccessAuditPort,
    {
        let Some(operation) = self.operation(method, path) else {
            return self.reject_unknown_route();
        };
        let request = match self.validate_request(endpoint, headers) {
            Ok(request) => request,
            Err(response) => return response,
        };
        let arguments = match PersonalLocalRestArguments::from_json(operation, body) {
            Ok(arguments) => arguments,
            Err(error) => {
                return error_response(PersonalLocalRestResponseMapper::new().argument_error(error))
            }
        };
        let mut guard = match PersonalLocalRestAccessGuard::new(credentials, rate_limit, audit) {
            Ok(guard) => guard,
            Err(_) => {
                return error_response(
                    PersonalLocalRestResponseMapper::new()
                        .access_error(PersonalLocalRestAccessGuardError::Unavailable),
                )
            }
        };
        let started = Instant::now();
        let output = guard.execute(request, audit_operation(operation), || {
            PersonalLocalRestKnowledgeExecutor::new()
                .execute(context, arguments, ports)
                .map(|output| {
                    let count = result_count(&output);
                    PersonalLocalRestAccessSuccess::new(output, count, elapsed_bucket(started))
                })
        });
        match output {
            Ok(output) => PersonalLocalRestHandlerResponse {
                status_code: 200,
                body: PersonalLocalRestResponseMapper::new().success(output),
            },
            Err(error) => {
                error_response(PersonalLocalRestResponseMapper::new().access_error(error))
            }
        }
    }
}

fn error_response(error: PersonalLocalRestErrorResponse) -> PersonalLocalRestHandlerResponse {
    PersonalLocalRestHandlerResponse {
        status_code: match error.status() {
            PersonalLocalRestStatus::BadRequest => 400,
            PersonalLocalRestStatus::Unauthorized => 401,
            PersonalLocalRestStatus::Forbidden => 403,
            PersonalLocalRestStatus::NotFound => 404,
            PersonalLocalRestStatus::Conflict => 409,
            PersonalLocalRestStatus::TooManyRequests => 429,
            PersonalLocalRestStatus::InternalServerError => 500,
        },
        body: error.body(),
    }
}

fn audit_operation(operation: PersonalLocalRestOperation) -> KnowledgeAccessOperation {
    match operation {
        PersonalLocalRestOperation::Search => KnowledgeAccessOperation::Search,
        PersonalLocalRestOperation::ReadDocument => KnowledgeAccessOperation::ReadDocument,
        PersonalLocalRestOperation::ReadAssetMetadata => {
            KnowledgeAccessOperation::ReadAssetMetadata
        }
        PersonalLocalRestOperation::ListRelated => KnowledgeAccessOperation::ListRelated,
        PersonalLocalRestOperation::ListRecent => KnowledgeAccessOperation::ListRecentChanges,
    }
}

fn result_count(output: &PersonalLocalRestKnowledgeExecution) -> u16 {
    let count = match output {
        PersonalLocalRestKnowledgeExecution::Search(page) => page.results().len(),
        PersonalLocalRestKnowledgeExecution::ReadDocument(_)
        | PersonalLocalRestKnowledgeExecution::ReadAssetMetadata(_) => 1,
        PersonalLocalRestKnowledgeExecution::ListRelated(page) => page.items().len(),
        PersonalLocalRestKnowledgeExecution::ListRecent(page) => page.items().len(),
    };
    u16::try_from(count)
        .unwrap_or(MAX_KNOWLEDGE_ACCESS_RESULT_COUNT)
        .min(MAX_KNOWLEDGE_ACCESS_RESULT_COUNT)
}

fn elapsed_bucket(started: Instant) -> KnowledgeAccessLatencyBucket {
    KnowledgeAccessLatencyBucket::from_elapsed_ms(started.elapsed().as_millis() as u64)
}
