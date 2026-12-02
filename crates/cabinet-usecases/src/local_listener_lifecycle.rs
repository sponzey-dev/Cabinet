/// Validated endpoint produced only by a successful personal-local loopback bind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundLocalEndpoint(String);

impl BoundLocalEndpoint {
    pub fn new(value: &str) -> Result<Self, BoundLocalEndpointError> {
        const PREFIX: &str = "http://127.0.0.1:";

        let Some(port) = value.strip_prefix(PREFIX) else {
            return Err(BoundLocalEndpointError::Invalid);
        };
        if port.is_empty() || !port.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(BoundLocalEndpointError::Invalid);
        }
        match port.parse::<u16>() {
            Ok(1..) => Ok(Self(value.to_string())),
            _ => Err(BoundLocalEndpointError::Invalid),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundLocalEndpointError {
    Invalid,
}

/// Pure lifecycle state for the opt-in personal-local listener.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalListenerLifecycleState {
    Disabled,
    PreparingCredential,
    Starting,
    Running,
    RollingBackStart,
    RotatingCredential,
    Stopping,
    Failed,
    RecoveryRequired,
}

/// Events reported by a listener executor; none performs I/O here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalListenerLifecycleEvent {
    EnableRequested,
    CredentialPrepared,
    CredentialPreparationFailed,
    BindSucceeded(BoundLocalEndpoint),
    BindFailed,
    StartRollbackSucceeded,
    StartRollbackFailed,
    RotateRequested,
    RotationSucceeded,
    RotationFailed,
    DisableRequested,
    ShutdownSucceeded,
    ShutdownFailed,
    RetryStopRequested,
}

/// Boundary work requested by a valid transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalListenerLifecycleEffect {
    PrepareCredential,
    BindLoopback,
    AbortStart,
    RotateCredential,
    StopListener,
}

/// Stable, content-free transition failure meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalListenerLifecycleError {
    CredentialPreparationFailed,
    BindFailed,
    StartRollbackFailed,
    RotationFailed,
    ShutdownFailed,
    InvalidTransition,
}

/// Deterministic transition output for the runtime executor and product log mapper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalListenerLifecycleTransition {
    next_state: LocalListenerLifecycleState,
    effect: Option<LocalListenerLifecycleEffect>,
    error: Option<LocalListenerLifecycleError>,
    bound_endpoint: Option<BoundLocalEndpoint>,
}

impl LocalListenerLifecycleTransition {
    fn new(
        next_state: LocalListenerLifecycleState,
        effect: Option<LocalListenerLifecycleEffect>,
        error: Option<LocalListenerLifecycleError>,
        bound_endpoint: Option<BoundLocalEndpoint>,
    ) -> Self {
        Self {
            next_state,
            effect,
            error,
            bound_endpoint,
        }
    }

    pub const fn next_state(&self) -> LocalListenerLifecycleState {
        self.next_state
    }

    pub const fn effect(&self) -> Option<LocalListenerLifecycleEffect> {
        self.effect
    }

    pub const fn error(&self) -> Option<LocalListenerLifecycleError> {
        self.error
    }

    pub fn bound_endpoint(&self) -> Option<&BoundLocalEndpoint> {
        self.bound_endpoint.as_ref()
    }
}

/// Decides lifecycle state without credentials, binding, stopping, logging or configuration I/O.
pub fn transition(
    state: LocalListenerLifecycleState,
    event: LocalListenerLifecycleEvent,
) -> LocalListenerLifecycleTransition {
    use LocalListenerLifecycleEffect::{
        AbortStart, BindLoopback, PrepareCredential, RotateCredential, StopListener,
    };
    use LocalListenerLifecycleEvent::*;
    use LocalListenerLifecycleState::*;

    match (state, event) {
        (Disabled, EnableRequested) => LocalListenerLifecycleTransition::new(
            PreparingCredential,
            Some(PrepareCredential),
            None,
            None,
        ),
        (PreparingCredential, CredentialPrepared) => {
            LocalListenerLifecycleTransition::new(Starting, Some(BindLoopback), None, None)
        }
        (PreparingCredential, CredentialPreparationFailed) => {
            LocalListenerLifecycleTransition::new(
                Failed,
                None,
                Some(LocalListenerLifecycleError::CredentialPreparationFailed),
                None,
            )
        }
        (Starting, BindSucceeded(endpoint)) => {
            LocalListenerLifecycleTransition::new(Running, None, None, Some(endpoint))
        }
        (Starting, BindFailed) => {
            LocalListenerLifecycleTransition::new(RollingBackStart, Some(AbortStart), None, None)
        }
        (RollingBackStart, StartRollbackSucceeded) => LocalListenerLifecycleTransition::new(
            Failed,
            None,
            Some(LocalListenerLifecycleError::BindFailed),
            None,
        ),
        (RollingBackStart, StartRollbackFailed) => LocalListenerLifecycleTransition::new(
            RecoveryRequired,
            None,
            Some(LocalListenerLifecycleError::StartRollbackFailed),
            None,
        ),
        (Running, RotateRequested) => LocalListenerLifecycleTransition::new(
            RotatingCredential,
            Some(RotateCredential),
            None,
            None,
        ),
        (RotatingCredential, RotationSucceeded) => {
            LocalListenerLifecycleTransition::new(Running, None, None, None)
        }
        (RotatingCredential, RotationFailed) => LocalListenerLifecycleTransition::new(
            Failed,
            None,
            Some(LocalListenerLifecycleError::RotationFailed),
            None,
        ),
        (Running, DisableRequested) => {
            LocalListenerLifecycleTransition::new(Stopping, Some(StopListener), None, None)
        }
        (Stopping, ShutdownSucceeded) => {
            LocalListenerLifecycleTransition::new(Disabled, None, None, None)
        }
        (Stopping, ShutdownFailed) => LocalListenerLifecycleTransition::new(
            RecoveryRequired,
            None,
            Some(LocalListenerLifecycleError::ShutdownFailed),
            None,
        ),
        (RecoveryRequired, RetryStopRequested) => {
            LocalListenerLifecycleTransition::new(Stopping, Some(StopListener), None, None)
        }
        (Failed, DisableRequested) => {
            LocalListenerLifecycleTransition::new(Disabled, None, None, None)
        }
        (current, _) => LocalListenerLifecycleTransition::new(
            current,
            None,
            Some(LocalListenerLifecycleError::InvalidTransition),
            None,
        ),
    }
}
