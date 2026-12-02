//! In-memory orchestration of the bundled MCP bootstrap protocol flow.

use serde_json::Value;

use crate::{
    mcp_capability_profile::McpCapabilityProfile,
    mcp_initialize_dispatcher::{McpInitializeDispatcher, McpInitializeDispatcherError},
    mcp_json_rpc_envelope::McpJsonRpcEnvelope,
    mcp_json_rpc_request::{McpJsonRpcRequest, McpJsonRpcRequestError},
    mcp_json_rpc_response::{
        McpJsonRpcErrorKind, McpJsonRpcErrorResponse, McpJsonRpcSuccessResponse,
    },
    mcp_session_lifecycle::{
        transition, McpSessionEvent, McpSessionLifecycleError, McpSessionState,
    },
    mcp_stdio_line::McpStdioLine,
    mcp_tools_list_dispatcher::{McpToolsListDispatcher, McpToolsListDispatcherError},
};

/// Stateful, I/O-free MCP session for initialization and fixed tool discovery.
#[derive(Debug, Clone, Copy)]
pub struct McpBootstrapSession {
    state: McpSessionState,
    initialize: McpInitializeDispatcher,
    tools_list: McpToolsListDispatcher,
}

impl McpBootstrapSession {
    /// Creates a session at the required MCP initialization boundary.
    pub const fn new() -> Self {
        Self {
            state: McpSessionState::AwaitingInitialize,
            initialize: McpInitializeDispatcher::new(McpCapabilityProfile::current()),
            tools_list: McpToolsListDispatcher::new(),
        }
    }

    /// Returns the current protocol lifecycle state.
    pub const fn state(&self) -> McpSessionState {
        self.state
    }

    /// Processes one framed transport input and returns only a protocol response, if required.
    pub fn handle_transport_bytes(&mut self, bytes: &[u8]) -> Option<Value> {
        self.handle_transport_bytes_with_operation(bytes, |_| {
            Err(McpJsonRpcErrorKind::MethodNotFound)
        })
    }

    /// Processes one framed transport input using an injected operation only after initialization.
    pub fn handle_transport_bytes_with_operation<F>(
        &mut self,
        bytes: &[u8],
        operation: F,
    ) -> Option<Value>
    where
        F: FnOnce(McpJsonRpcRequest) -> Result<McpJsonRpcSuccessResponse, McpJsonRpcErrorKind>,
    {
        if self.state == McpSessionState::Closed {
            return None;
        }
        let line = match McpStdioLine::from_transport_bytes(bytes) {
            Ok(line) => line,
            Err(_) => return Some(error(None, McpJsonRpcErrorKind::InvalidRequest)),
        };
        let envelope = match McpJsonRpcEnvelope::parse(line) {
            Ok(envelope) => envelope,
            Err(_) => return Some(error(None, McpJsonRpcErrorKind::InvalidRequest)),
        };
        if is_initialized_notification(&envelope) {
            if let Ok(transition) = transition(self.state, McpSessionEvent::InitializedNotification)
            {
                self.state = transition.next_state();
            }
            return None;
        }
        if is_cancelled_notification(&envelope) {
            return None;
        }
        let request = match McpJsonRpcRequest::from_envelope(envelope) {
            Ok(request) => request,
            Err(McpJsonRpcRequestError::Notification) => return None,
            Err(_) => return Some(error(None, McpJsonRpcErrorKind::InvalidRequest)),
        };
        let id = request.id().clone();
        match self.state {
            McpSessionState::AwaitingInitialize => match self.initialize.dispatch(request) {
                Ok(response) => {
                    match transition(self.state, McpSessionEvent::InitializeSucceeded) {
                        Ok(transition) => {
                            self.state = transition.next_state();
                            Some(response.as_json())
                        }
                        Err(_) => Some(error(Some(id), McpJsonRpcErrorKind::InvalidRequest)),
                    }
                }
                Err(dispatch_error) => Some(error(Some(id), initialize_error_kind(dispatch_error))),
            },
            McpSessionState::AwaitingInitialized => {
                Some(error(Some(id), McpJsonRpcErrorKind::InvalidRequest))
            }
            McpSessionState::Operating if request.method() == "tools/list" => {
                let result = self.tools_list.dispatch(request);
                match result {
                    Ok(response) => Some(response.as_json()),
                    Err(dispatch_error) => {
                        Some(error(Some(id), tools_list_error_kind(dispatch_error)))
                    }
                }
            }
            McpSessionState::Operating => match operation(request) {
                Ok(response) => Some(response.as_json()),
                Err(kind) => Some(error(Some(id), kind)),
            },
            McpSessionState::Closed => None,
        }
    }

    /// Moves the session to its terminal state once stdin reaches EOF.
    pub fn end_of_input(&mut self) -> Result<(), McpSessionLifecycleError> {
        let transition = transition(self.state, McpSessionEvent::EndOfInput)?;
        self.state = transition.next_state();
        Ok(())
    }
}

impl Default for McpBootstrapSession {
    fn default() -> Self {
        Self::new()
    }
}

fn is_initialized_notification(envelope: &McpJsonRpcEnvelope) -> bool {
    envelope.method() == Some("notifications/initialized")
        && envelope.value().get("id").is_none()
        && envelope.value().get("params").is_none()
}

fn is_cancelled_notification(envelope: &McpJsonRpcEnvelope) -> bool {
    envelope.method() == Some("notifications/cancelled")
        && envelope.value().get("id").is_none()
        && envelope
            .value()
            .get("params")
            .is_some_and(serde_json::Value::is_object)
}

fn initialize_error_kind(error: McpInitializeDispatcherError) -> McpJsonRpcErrorKind {
    match error {
        McpInitializeDispatcherError::UnsupportedMethod => McpJsonRpcErrorKind::InvalidRequest,
        McpInitializeDispatcherError::InvalidInitializeRequest => {
            McpJsonRpcErrorKind::InvalidParams
        }
        McpInitializeDispatcherError::UnsupportedProtocolVersion => {
            McpJsonRpcErrorKind::UnsupportedProtocolVersion
        }
    }
}

fn tools_list_error_kind(error: McpToolsListDispatcherError) -> McpJsonRpcErrorKind {
    match error {
        McpToolsListDispatcherError::UnsupportedMethod => McpJsonRpcErrorKind::MethodNotFound,
        McpToolsListDispatcherError::InvalidToolsListRequest => McpJsonRpcErrorKind::InvalidParams,
    }
}

fn error(
    id: Option<crate::mcp_json_rpc_response::McpJsonRpcRequestId>,
    kind: McpJsonRpcErrorKind,
) -> Value {
    McpJsonRpcErrorResponse::new(id, kind).as_json()
}
