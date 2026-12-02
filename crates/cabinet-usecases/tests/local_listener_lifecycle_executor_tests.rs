use cabinet_usecases::local_listener_lifecycle::{
    BoundLocalEndpoint, LocalListenerLifecycleEffect, LocalListenerLifecycleEvent,
};
use cabinet_usecases::local_listener_lifecycle_executor::{
    execute_effect, LocalListenerLifecycleEffectExecutor, LocalListenerLifecycleEffectExecutorError,
};
#[test]
fn maps_each_boundary_result_to_the_matching_lifecycle_event() {
    assert_eq!(
        execute_effect(
            LocalListenerLifecycleEffect::PrepareCredential,
            &Fake::success()
        ),
        LocalListenerLifecycleEvent::CredentialPrepared
    );
    assert_eq!(
        execute_effect(LocalListenerLifecycleEffect::BindLoopback, &Fake::success()),
        LocalListenerLifecycleEvent::BindSucceeded(
            BoundLocalEndpoint::new("http://127.0.0.1:4343").expect("endpoint")
        )
    );
    assert_eq!(
        execute_effect(LocalListenerLifecycleEffect::AbortStart, &Fake::failing()),
        LocalListenerLifecycleEvent::StartRollbackFailed
    );
    assert_eq!(
        execute_effect(
            LocalListenerLifecycleEffect::RotateCredential,
            &Fake::failing()
        ),
        LocalListenerLifecycleEvent::RotationFailed
    );
    assert_eq!(
        execute_effect(LocalListenerLifecycleEffect::StopListener, &Fake::success()),
        LocalListenerLifecycleEvent::ShutdownSucceeded
    );
}
struct Fake(bool);

impl Fake {
    fn success() -> Self {
        Self(false)
    }

    fn failing() -> Self {
        Self(true)
    }
}

impl LocalListenerLifecycleEffectExecutor for Fake {
    fn prepare_credential(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError> {
        self.result()
    }
    fn bind_loopback(
        &self,
    ) -> Result<BoundLocalEndpoint, LocalListenerLifecycleEffectExecutorError> {
        self.result()?;
        BoundLocalEndpoint::new("http://127.0.0.1:4343")
            .map_err(|_| LocalListenerLifecycleEffectExecutorError::Unavailable)
    }
    fn abort_start(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError> {
        self.result()
    }
    fn rotate_credential(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError> {
        self.result()
    }
    fn stop_listener(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError> {
        self.result()
    }
}
impl Fake {
    fn result(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError> {
        if self.0 {
            Err(LocalListenerLifecycleEffectExecutorError::Unavailable)
        } else {
            Ok(())
        }
    }
}
