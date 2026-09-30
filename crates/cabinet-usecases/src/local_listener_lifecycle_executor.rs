use crate::local_listener_lifecycle::{
    BoundLocalEndpoint, LocalListenerLifecycleEffect, LocalListenerLifecycleEvent,
};

/// Port implemented by the composition boundary; it owns all listener-related I/O.
pub trait LocalListenerLifecycleEffectExecutor {
    fn prepare_credential(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError>;
    fn bind_loopback(
        &self,
    ) -> Result<BoundLocalEndpoint, LocalListenerLifecycleEffectExecutorError>;
    fn abort_start(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError>;
    fn rotate_credential(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError>;
    fn stop_listener(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError>;
}

/// Stable failure for an external lifecycle effect with no transport detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalListenerLifecycleEffectExecutorError {
    Unavailable,
}

/// Performs exactly one requested boundary effect and returns the event for the pure state machine.
pub fn execute_effect(
    effect: LocalListenerLifecycleEffect,
    executor: &impl LocalListenerLifecycleEffectExecutor,
) -> LocalListenerLifecycleEvent {
    match effect {
        LocalListenerLifecycleEffect::PrepareCredential => match executor.prepare_credential() {
            Ok(()) => LocalListenerLifecycleEvent::CredentialPrepared,
            Err(_) => LocalListenerLifecycleEvent::CredentialPreparationFailed,
        },
        LocalListenerLifecycleEffect::BindLoopback => match executor.bind_loopback() {
            Ok(endpoint) => LocalListenerLifecycleEvent::BindSucceeded(endpoint),
            Err(_) => LocalListenerLifecycleEvent::BindFailed,
        },
        LocalListenerLifecycleEffect::AbortStart => match executor.abort_start() {
            Ok(()) => LocalListenerLifecycleEvent::StartRollbackSucceeded,
            Err(_) => LocalListenerLifecycleEvent::StartRollbackFailed,
        },
        LocalListenerLifecycleEffect::RotateCredential => match executor.rotate_credential() {
            Ok(()) => LocalListenerLifecycleEvent::RotationSucceeded,
            Err(_) => LocalListenerLifecycleEvent::RotationFailed,
        },
        LocalListenerLifecycleEffect::StopListener => match executor.stop_listener() {
            Ok(()) => LocalListenerLifecycleEvent::ShutdownSucceeded,
            Err(_) => LocalListenerLifecycleEvent::ShutdownFailed,
        },
    }
}
