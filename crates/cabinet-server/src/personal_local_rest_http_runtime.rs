//! One-request Hyper/Tokio outer boundary for the personal-local REST handler.

use std::{cell::RefCell, convert::Infallible, io::ErrorKind, rc::Rc};

use bytes::Bytes;
use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_ports::{
    knowledge_access_audit::KnowledgeAccessAuditPort,
    knowledge_access_rate_limit::KnowledgeAccessRateLimitPort,
    local_bearer_credential::LocalBearerCredentialStore,
};
use http_body_util::{BodyExt, Full, Limited};
use hyper::{
    body::Incoming, server::conn::http1, service::service_fn, Request, Response, StatusCode,
};
use hyper_util::rt::TokioIo;

use crate::{
    adapter::HttpMethod,
    personal_local_rest_executor::PersonalLocalRestKnowledgePorts,
    personal_local_rest_handler::{PersonalLocalRestHandler, PersonalLocalRestHandlerResponse},
    personal_local_rest_loopback_listener::PersonalLocalRestLoopbackListener,
    personal_local_rest_request_gate::{
        PersonalLocalRestRequestGate, PersonalLocalRestRequestHeaders,
    },
};

/// Serialized single-request HTTP boundary with all authority and port dependencies injected.
pub struct PersonalLocalRestHttpRuntime<'a, C, R, A> {
    listener: &'a PersonalLocalRestLoopbackListener,
    context: TrustedAccessContext,
    credentials: &'a C,
    rate_limit: &'a R,
    audit: &'a mut A,
    ports: PersonalLocalRestKnowledgePorts<'a>,
}

impl<'a, C, R, A> PersonalLocalRestHttpRuntime<'a, C, R, A>
where
    C: LocalBearerCredentialStore,
    R: KnowledgeAccessRateLimitPort,
    A: KnowledgeAccessAuditPort,
{
    pub fn new(
        listener: &'a PersonalLocalRestLoopbackListener,
        context: TrustedAccessContext,
        credentials: &'a C,
        rate_limit: &'a R,
        audit: &'a mut A,
        ports: PersonalLocalRestKnowledgePorts<'a>,
    ) -> Self {
        Self {
            listener,
            context,
            credentials,
            rate_limit,
            audit,
            ports,
        }
    }

    /// Accepts and serves exactly one HTTP/1 connection using the already-bound loopback socket.
    pub fn serve_one(&mut self) -> Result<(), PersonalLocalRestHttpRuntimeError> {
        let listener = self
            .listener
            .try_clone_for_runtime()
            .map_err(|_| PersonalLocalRestHttpRuntimeError::Unavailable)?;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build()
            .map_err(|_| PersonalLocalRestHttpRuntimeError::Unavailable)?;
        let context = self.context.clone();
        let credentials = self.credentials;
        let rate_limit = self.rate_limit;
        let endpoint = self.listener.endpoint().clone();
        let ports = self.ports;
        let audit = Rc::new(RefCell::new(&mut *self.audit));
        runtime.block_on(async move {
            let listener = tokio::net::TcpListener::from_std(listener)
                .map_err(|_| PersonalLocalRestHttpRuntimeError::Unavailable)?;
            let (stream, _) = listener
                .accept()
                .await
                .map_err(|_| PersonalLocalRestHttpRuntimeError::Unavailable)?;
            serve_http1_connection(
                stream,
                endpoint,
                context,
                credentials,
                rate_limit,
                audit,
                ports,
            )
            .await
        })
    }

    /// Handles one already-pending connection without waiting when the listener has no client.
    ///
    /// `Ok(false)` means only that no connection was ready; all HTTP handling is identical to
    /// [`Self::serve_one`].
    pub fn try_serve_one(&mut self) -> Result<bool, PersonalLocalRestHttpRuntimeError> {
        let listener = self
            .listener
            .try_clone_for_runtime()
            .map_err(|_| PersonalLocalRestHttpRuntimeError::Unavailable)?;
        let (stream, _) = match listener.accept() {
            Ok(accepted) => accepted,
            Err(error) if error.kind() == ErrorKind::WouldBlock => return Ok(false),
            Err(_) => return Err(PersonalLocalRestHttpRuntimeError::Unavailable),
        };
        stream
            .set_nonblocking(true)
            .map_err(|_| PersonalLocalRestHttpRuntimeError::Unavailable)?;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build()
            .map_err(|_| PersonalLocalRestHttpRuntimeError::Unavailable)?;
        let context = self.context.clone();
        let credentials = self.credentials;
        let rate_limit = self.rate_limit;
        let endpoint = self.listener.endpoint().clone();
        let ports = self.ports;
        let audit = Rc::new(RefCell::new(&mut *self.audit));
        runtime.block_on(async move {
            let stream = tokio::net::TcpStream::from_std(stream)
                .map_err(|_| PersonalLocalRestHttpRuntimeError::Unavailable)?;
            serve_http1_connection(
                stream,
                endpoint,
                context,
                credentials,
                rate_limit,
                audit,
                ports,
            )
            .await
        })?;
        Ok(true)
    }
}

async fn serve_http1_connection<C, R, A>(
    stream: tokio::net::TcpStream,
    endpoint: cabinet_usecases::local_listener_lifecycle::BoundLocalEndpoint,
    context: TrustedAccessContext,
    credentials: &C,
    rate_limit: &R,
    audit: Rc<RefCell<&mut A>>,
    ports: PersonalLocalRestKnowledgePorts<'_>,
) -> Result<(), PersonalLocalRestHttpRuntimeError>
where
    C: LocalBearerCredentialStore,
    R: KnowledgeAccessRateLimitPort,
    A: KnowledgeAccessAuditPort,
{
    http1::Builder::new()
        .serve_connection(
            TokioIo::new(stream),
            service_fn(move |request| {
                let context = context.clone();
                let endpoint = endpoint.clone();
                let audit = Rc::clone(&audit);
                let ports = ports;
                async move {
                    Ok::<_, Infallible>(
                        handle_request(
                            request,
                            &endpoint,
                            context,
                            credentials,
                            rate_limit,
                            &audit,
                            &ports,
                        )
                        .await,
                    )
                }
            }),
        )
        .await
        .map_err(|_| PersonalLocalRestHttpRuntimeError::Unavailable)
}

async fn handle_request<C, R, A>(
    request: Request<Incoming>,
    endpoint: &cabinet_usecases::local_listener_lifecycle::BoundLocalEndpoint,
    context: TrustedAccessContext,
    credentials: &C,
    rate_limit: &R,
    audit: &RefCell<&mut A>,
    ports: &PersonalLocalRestKnowledgePorts<'_>,
) -> Response<Full<Bytes>>
where
    C: LocalBearerCredentialStore,
    R: KnowledgeAccessRateLimitPort,
    A: KnowledgeAccessAuditPort,
{
    let (parts, body) = request.into_parts();
    let declared_body_bytes = parts
        .headers
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let body = match Limited::new(body, PersonalLocalRestRequestGate::MAX_BODY_BYTES)
        .collect()
        .await
    {
        Ok(body) => body.to_bytes(),
        Err(_) => return error_response(400, "personal_local_rest.invalid_request"),
    };
    let headers = PersonalLocalRestRequestHeaders::new(
        parts
            .headers
            .get("host")
            .and_then(|value| value.to_str().ok()),
        parts
            .headers
            .get("origin")
            .and_then(|value| value.to_str().ok()),
        parts
            .headers
            .get("authorization")
            .and_then(|value| value.to_str().ok()),
        parts
            .headers
            .iter()
            .map(|(name, value)| name.as_str().len() + value.as_bytes().len() + 4)
            .sum(),
        declared_body_bytes.max(body.len()),
    );
    let body = match if body.is_empty() {
        Ok(serde_json::json!({}))
    } else {
        serde_json::from_slice(&body)
    } {
        Ok(body) => body,
        Err(_) => return error_response(400, "personal_local_rest.invalid_request"),
    };
    let response = PersonalLocalRestHandler::new().handle(
        method(&parts.method),
        parts.uri.path(),
        endpoint,
        headers,
        &body,
        context,
        credentials,
        rate_limit,
        &mut **audit.borrow_mut(),
        ports,
    );
    into_http_response(response)
}

fn method(method: &hyper::Method) -> HttpMethod {
    match *method {
        hyper::Method::GET => HttpMethod::Get,
        hyper::Method::POST => HttpMethod::Post,
        hyper::Method::PUT => HttpMethod::Put,
        _ => HttpMethod::Delete,
    }
}

fn into_http_response(response: PersonalLocalRestHandlerResponse) -> Response<Full<Bytes>> {
    Response::builder()
        .status(response.status_code())
        .header("content-type", "application/json")
        .body(Full::new(Bytes::from(response.body().to_string())))
        .unwrap_or_else(|_| error_response(500, "personal_local_rest.unavailable"))
}

fn error_response(status: u16, code: &'static str) -> Response<Full<Bytes>> {
    Response::builder()
        .status(StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR))
        .header("content-type", "application/json")
        .body(Full::new(Bytes::from(format!(
            "{{\"error\":{{\"code\":\"{code}\"}}}}"
        ))))
        .expect("fixed HTTP response")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalLocalRestHttpRuntimeError {
    Unavailable,
}
