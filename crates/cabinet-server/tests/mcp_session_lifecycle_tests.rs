use cabinet_server::mcp_session_lifecycle::{
    transition, McpSessionEvent, McpSessionLifecycleError, McpSessionState,
};

#[test]
fn opens_operations_only_after_successful_initialize_and_initialized_notification() {
    let initialized = transition(
        McpSessionState::AwaitingInitialize,
        McpSessionEvent::InitializeSucceeded,
    )
    .expect("initialize success");
    assert_eq!(
        initialized.next_state(),
        McpSessionState::AwaitingInitialized
    );

    let operating = transition(
        initialized.next_state(),
        McpSessionEvent::InitializedNotification,
    )
    .expect("initialized notification");
    assert_eq!(operating.next_state(), McpSessionState::Operating);
}

#[test]
fn rejects_out_of_order_activity_and_closes_on_eof_from_every_active_state() {
    assert_eq!(
        transition(
            McpSessionState::AwaitingInitialize,
            McpSessionEvent::OperationRequest,
        ),
        Err(McpSessionLifecycleError::InvalidOrder)
    );
    assert_eq!(
        transition(
            McpSessionState::AwaitingInitialized,
            McpSessionEvent::OperationRequest,
        ),
        Err(McpSessionLifecycleError::InvalidOrder)
    );
    for state in [
        McpSessionState::AwaitingInitialize,
        McpSessionState::AwaitingInitialized,
        McpSessionState::Operating,
    ] {
        assert_eq!(
            transition(state, McpSessionEvent::EndOfInput)
                .expect("EOF")
                .next_state(),
            McpSessionState::Closed
        );
    }
    assert_eq!(
        transition(McpSessionState::Closed, McpSessionEvent::OperationRequest),
        Err(McpSessionLifecycleError::Closed)
    );
}
