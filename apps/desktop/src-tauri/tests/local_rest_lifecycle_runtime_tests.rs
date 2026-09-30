use cabinet_desktop_shell::{
    DesktopLocalRestLifecycleCommand, DesktopLocalRestLifecycleRuntime,
    DesktopLocalRestLifecycleStatus,
};
use cabinet_usecases::{
    local_listener_lifecycle::BoundLocalEndpoint,
    local_listener_lifecycle_executor::{
        LocalListenerLifecycleEffectExecutor, LocalListenerLifecycleEffectExecutorError,
    },
};

#[test]
fn desktop_lifecycle_publishes_an_actual_bound_endpoint_only_while_running() {
    let runtime = DesktopLocalRestLifecycleRuntime::new(Effects::bound());

    let enabled = runtime.execute(DesktopLocalRestLifecycleCommand::Enable);
    assert_eq!(
        enabled,
        DesktopLocalRestLifecycleStatus::running("http://127.0.0.1:43123")
    );

    let disabled = runtime.execute(DesktopLocalRestLifecycleCommand::Disable);
    assert_eq!(disabled, DesktopLocalRestLifecycleStatus::disabled());
    assert_eq!(
        runtime.status(),
        DesktopLocalRestLifecycleStatus::disabled()
    );
}

#[test]
fn desktop_lifecycle_rolls_back_a_failed_bind_without_leaking_an_endpoint() {
    let runtime = DesktopLocalRestLifecycleRuntime::new(Effects::bind_fails());

    assert_eq!(
        runtime.execute(DesktopLocalRestLifecycleCommand::Enable),
        DesktopLocalRestLifecycleStatus::failed("bind_failed")
    );
    assert_eq!(
        runtime.status(),
        DesktopLocalRestLifecycleStatus::failed("bind_failed")
    );
}

#[test]
fn desktop_lifecycle_keeps_running_only_after_a_successful_rotation() {
    let runtime = DesktopLocalRestLifecycleRuntime::new(Effects::rotate_fails());
    assert_eq!(
        runtime.execute(DesktopLocalRestLifecycleCommand::Enable),
        DesktopLocalRestLifecycleStatus::running("http://127.0.0.1:43123")
    );

    assert_eq!(
        runtime.execute(DesktopLocalRestLifecycleCommand::Rotate),
        DesktopLocalRestLifecycleStatus::failed("rotation_failed")
    );
}

#[test]
fn desktop_lifecycle_keeps_the_published_endpoint_after_a_successful_rotation() {
    let runtime = DesktopLocalRestLifecycleRuntime::new(Effects::bound());
    let endpoint = runtime
        .execute(DesktopLocalRestLifecycleCommand::Enable)
        .endpoint()
        .expect("enabled endpoint")
        .to_string();

    let rotated = runtime.execute(DesktopLocalRestLifecycleCommand::Rotate);
    assert_eq!(rotated.state(), "running");
    assert_eq!(rotated.endpoint(), Some(endpoint.as_str()));
}

#[derive(Clone, Copy)]
struct Effects {
    bind_fails: bool,
    rotate_fails: bool,
}

impl Effects {
    const fn bound() -> Self {
        Self {
            bind_fails: false,
            rotate_fails: false,
        }
    }

    const fn bind_fails() -> Self {
        Self {
            bind_fails: true,
            rotate_fails: false,
        }
    }

    const fn rotate_fails() -> Self {
        Self {
            bind_fails: false,
            rotate_fails: true,
        }
    }
}

impl LocalListenerLifecycleEffectExecutor for Effects {
    fn prepare_credential(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError> {
        Ok(())
    }

    fn bind_loopback(
        &self,
    ) -> Result<BoundLocalEndpoint, LocalListenerLifecycleEffectExecutorError> {
        (!self.bind_fails)
            .then(|| BoundLocalEndpoint::new("http://127.0.0.1:43123").unwrap())
            .ok_or(LocalListenerLifecycleEffectExecutorError::Unavailable)
    }

    fn abort_start(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError> {
        Ok(())
    }

    fn rotate_credential(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError> {
        (!self.rotate_fails)
            .then_some(())
            .ok_or(LocalListenerLifecycleEffectExecutorError::Unavailable)
    }

    fn stop_listener(&self) -> Result<(), LocalListenerLifecycleEffectExecutorError> {
        Ok(())
    }
}
