use cabinet_ports::local_bearer_credential::PresentedLocalBearer;
use cabinet_usecases::local_listener_lifecycle::BoundLocalEndpoint;

/// Untrusted HTTP metadata inspected before a body is parsed or a usecase is invoked.
pub struct PersonalLocalRestRequestHeaders {
    host: Option<String>,
    origin: Option<String>,
    authorization: Option<String>,
    header_bytes: usize,
    declared_body_bytes: usize,
}

impl PersonalLocalRestRequestHeaders {
    pub fn new(
        host: Option<&str>,
        origin: Option<&str>,
        authorization: Option<&str>,
        header_bytes: usize,
        declared_body_bytes: usize,
    ) -> Self {
        Self {
            host: host.map(str::to_string),
            origin: origin.map(str::to_string),
            authorization: authorization.map(str::to_string),
            header_bytes,
            declared_body_bytes,
        }
    }
}

/// Validated request metadata available to the credential guard and body boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedPersonalLocalRestRequest {
    bearer: PresentedLocalBearer,
    declared_body_bytes: usize,
}

impl ValidatedPersonalLocalRestRequest {
    pub fn bearer(&self) -> &PresentedLocalBearer {
        &self.bearer
    }

    pub const fn declared_body_bytes(&self) -> usize {
        self.declared_body_bytes
    }
}

/// Immutable request-header policy for the personal-local REST adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PersonalLocalRestRequestGate;

impl PersonalLocalRestRequestGate {
    pub const MAX_HEADER_BYTES: usize = 16 * 1024;
    pub const MAX_BODY_BYTES: usize = 64 * 1024;

    pub fn validate(
        &self,
        endpoint: &BoundLocalEndpoint,
        headers: PersonalLocalRestRequestHeaders,
    ) -> Result<ValidatedPersonalLocalRestRequest, PersonalLocalRestRequestGateError> {
        if headers.header_bytes > Self::MAX_HEADER_BYTES {
            return Err(PersonalLocalRestRequestGateError::HeadersTooLarge);
        }
        if headers.declared_body_bytes > Self::MAX_BODY_BYTES {
            return Err(PersonalLocalRestRequestGateError::BodyTooLarge);
        }
        if headers.host.as_deref() != Some(expected_host(endpoint)) {
            return Err(PersonalLocalRestRequestGateError::HostRejected);
        }
        if headers.origin.is_some() {
            return Err(PersonalLocalRestRequestGateError::OriginRejected);
        }
        let authorization = headers
            .authorization
            .as_deref()
            .ok_or(PersonalLocalRestRequestGateError::AuthorizationMissing)?;
        let bearer = authorization
            .strip_prefix("Bearer ")
            .and_then(|value| PresentedLocalBearer::new(value).ok())
            .ok_or(PersonalLocalRestRequestGateError::AuthorizationMalformed)?;

        Ok(ValidatedPersonalLocalRestRequest {
            bearer,
            declared_body_bytes: headers.declared_body_bytes,
        })
    }
}

impl Default for PersonalLocalRestRequestGate {
    fn default() -> Self {
        Self
    }
}

/// Stable request-boundary failures with no token, header, body or endpoint detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalLocalRestRequestGateError {
    HeadersTooLarge,
    BodyTooLarge,
    HostRejected,
    OriginRejected,
    AuthorizationMissing,
    AuthorizationMalformed,
}

fn expected_host(endpoint: &BoundLocalEndpoint) -> &str {
    endpoint
        .as_str()
        .strip_prefix("http://")
        .expect("BoundLocalEndpoint always has an HTTP scheme")
}
