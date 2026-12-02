//! Deterministic lifecycle ordering for one bundled MCP stdio session.

/// Lifecycle states required by MCP initialization and stdio shutdown ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpSessionState {
    /// The server accepts only a response-required `initialize` request.
    AwaitingInitialize,
    /// The server returned initialize success and waits for `notifications/initialized`.
    AwaitingInitialized,
    /// Normal MCP operations may be dispatched.
    Operating,
    /// EOF was observed and no further activity is valid.
    Closed,
}

/// Events classified by the MCP transport adapter without carrying payload data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpSessionEvent {
    /// A valid initialize request received a successful response.
    InitializeSucceeded,
    /// The client confirms initialization completion.
    InitializedNotification,
    /// A response-required non-initialize operation was received.
    OperationRequest,
    /// The stdio input stream reached EOF.
    EndOfInput,
}

/// Successful pure transition result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpSessionTransition {
    next_state: McpSessionState,
}

impl McpSessionTransition {
    /// Returns the state to persist for the next inbound event.
    pub const fn next_state(self) -> McpSessionState {
        self.next_state
    }
}

/// Stable reasons an event cannot advance the MCP session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpSessionLifecycleError {
    /// The event is not permitted until the required prior lifecycle event arrives.
    InvalidOrder,
    /// The stdio session is terminal after EOF.
    Closed,
}

/// Resolves the next lifecycle state without doing I/O or dispatching any method.
pub const fn transition(
    state: McpSessionState,
    event: McpSessionEvent,
) -> Result<McpSessionTransition, McpSessionLifecycleError> {
    match (state, event) {
        (McpSessionState::Closed, _) => Err(McpSessionLifecycleError::Closed),
        (_, McpSessionEvent::EndOfInput) => Ok(McpSessionTransition {
            next_state: McpSessionState::Closed,
        }),
        (McpSessionState::AwaitingInitialize, McpSessionEvent::InitializeSucceeded) => {
            Ok(McpSessionTransition {
                next_state: McpSessionState::AwaitingInitialized,
            })
        }
        (McpSessionState::AwaitingInitialized, McpSessionEvent::InitializedNotification) => {
            Ok(McpSessionTransition {
                next_state: McpSessionState::Operating,
            })
        }
        (McpSessionState::Operating, McpSessionEvent::OperationRequest) => {
            Ok(McpSessionTransition {
                next_state: McpSessionState::Operating,
            })
        }
        _ => Err(McpSessionLifecycleError::InvalidOrder),
    }
}
