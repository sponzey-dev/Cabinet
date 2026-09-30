use cabinet_usecases::local_listener_lifecycle::{
    transition, BoundLocalEndpoint, LocalListenerLifecycleEffect, LocalListenerLifecycleError,
    LocalListenerLifecycleEvent, LocalListenerLifecycleState,
};

#[test]
fn opt_in_start_prepares_a_credential_before_requesting_a_listener_bind() {
    let preparing = transition(
        LocalListenerLifecycleState::Disabled,
        LocalListenerLifecycleEvent::EnableRequested,
    );

    assert_eq!(
        preparing.next_state(),
        LocalListenerLifecycleState::PreparingCredential
    );
    assert_eq!(
        preparing.effect(),
        Some(LocalListenerLifecycleEffect::PrepareCredential)
    );

    let starting = transition(
        LocalListenerLifecycleState::PreparingCredential,
        LocalListenerLifecycleEvent::CredentialPrepared,
    );
    assert_eq!(starting.next_state(), LocalListenerLifecycleState::Starting);
    assert_eq!(
        starting.effect(),
        Some(LocalListenerLifecycleEffect::BindLoopback)
    );
}

#[test]
fn running_is_entered_only_with_a_validated_bound_endpoint() {
    let endpoint = BoundLocalEndpoint::new("http://127.0.0.1:4242").expect("endpoint");
    let running = transition(
        LocalListenerLifecycleState::Starting,
        LocalListenerLifecycleEvent::BindSucceeded(endpoint.clone()),
    );
    assert_eq!(running.next_state(), LocalListenerLifecycleState::Running);
    assert_eq!(running.bound_endpoint(), Some(&endpoint));
}

#[test]
fn invalid_or_non_loopback_endpoints_are_not_lifecycle_outputs() {
    for endpoint in [
        "http://localhost:4242",
        "http://127.0.0.1:0",
        "http://127.0.0.1:not-a-port",
        "https://127.0.0.1:4242",
    ] {
        assert!(BoundLocalEndpoint::new(endpoint).is_err(), "{endpoint}");
    }
}

#[test]
fn credential_preparation_failure_never_requests_a_bind() {
    let failure = transition(
        LocalListenerLifecycleState::PreparingCredential,
        LocalListenerLifecycleEvent::CredentialPreparationFailed,
    );
    assert_eq!(failure.next_state(), LocalListenerLifecycleState::Failed);
    assert!(failure.effect().is_none());
    assert_eq!(
        failure.error(),
        Some(LocalListenerLifecycleError::CredentialPreparationFailed)
    );
}

#[test]
fn bind_failure_rolls_back_the_partial_start_and_preserves_recovery_on_cleanup_failure() {
    let bind_failure = transition(
        LocalListenerLifecycleState::Starting,
        LocalListenerLifecycleEvent::BindFailed,
    );
    assert_eq!(
        bind_failure.next_state(),
        LocalListenerLifecycleState::RollingBackStart
    );
    assert_eq!(
        bind_failure.effect(),
        Some(LocalListenerLifecycleEffect::AbortStart)
    );

    let rollback_complete = transition(
        LocalListenerLifecycleState::RollingBackStart,
        LocalListenerLifecycleEvent::StartRollbackSucceeded,
    );
    assert_eq!(
        rollback_complete.next_state(),
        LocalListenerLifecycleState::Failed
    );
    assert_eq!(
        rollback_complete.error(),
        Some(LocalListenerLifecycleError::BindFailed)
    );

    let rollback_failed = transition(
        LocalListenerLifecycleState::RollingBackStart,
        LocalListenerLifecycleEvent::StartRollbackFailed,
    );
    assert_eq!(
        rollback_failed.next_state(),
        LocalListenerLifecycleState::RecoveryRequired
    );
    assert_eq!(
        rollback_failed.error(),
        Some(LocalListenerLifecycleError::StartRollbackFailed)
    );
}

#[test]
fn shutdown_failure_never_reports_disabled() {
    let shutdown_failure = transition(
        LocalListenerLifecycleState::Stopping,
        LocalListenerLifecycleEvent::ShutdownFailed,
    );
    assert_eq!(
        shutdown_failure.next_state(),
        LocalListenerLifecycleState::RecoveryRequired
    );

    let retry = transition(
        LocalListenerLifecycleState::RecoveryRequired,
        LocalListenerLifecycleEvent::RetryStopRequested,
    );
    assert_eq!(retry.next_state(), LocalListenerLifecycleState::Stopping);
    assert_eq!(
        retry.effect(),
        Some(LocalListenerLifecycleEffect::StopListener)
    );
}

#[test]
fn credential_rotation_rebuilds_before_returning_to_running() {
    let requested = transition(
        LocalListenerLifecycleState::Running,
        LocalListenerLifecycleEvent::RotateRequested,
    );
    assert_eq!(
        requested.next_state(),
        LocalListenerLifecycleState::RotatingCredential
    );
    assert_eq!(
        requested.effect(),
        Some(LocalListenerLifecycleEffect::RotateCredential)
    );

    let failed = transition(
        LocalListenerLifecycleState::RotatingCredential,
        LocalListenerLifecycleEvent::RotationFailed,
    );
    assert_eq!(failed.next_state(), LocalListenerLifecycleState::Failed);
}
