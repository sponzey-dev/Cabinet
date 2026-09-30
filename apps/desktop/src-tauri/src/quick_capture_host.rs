#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickCaptureHostState {
    Stopped,
    Running,
    ShortcutUnavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutRegistrationError {
    Collision,
    Unavailable,
}

pub trait ShortcutRegistry {
    fn register_quick_capture(&mut self) -> Result<(), ShortcutRegistrationError>;
    fn unregister_quick_capture(&mut self);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickCaptureWindowAction {
    CreateAndFocus,
    FocusExisting,
}

#[derive(Default)]
pub struct SingleQuickCaptureWindow {
    exists: bool,
}
impl SingleQuickCaptureWindow {
    pub fn request_open(&mut self) -> QuickCaptureWindowAction {
        if self.exists {
            QuickCaptureWindowAction::FocusExisting
        } else {
            self.exists = true;
            QuickCaptureWindowAction::CreateAndFocus
        }
    }
    pub fn on_explicit_quit(&mut self) {
        self.exists = false;
    }
}

pub struct QuickCaptureHost<R> {
    registry: R,
    state: QuickCaptureHostState,
}

impl<R: ShortcutRegistry> QuickCaptureHost<R> {
    pub fn new(registry: R) -> Self {
        Self {
            registry,
            state: QuickCaptureHostState::Stopped,
        }
    }

    pub fn start(&mut self) -> QuickCaptureHostState {
        self.state = match self.registry.register_quick_capture() {
            Ok(()) => QuickCaptureHostState::Running,
            Err(ShortcutRegistrationError::Collision | ShortcutRegistrationError::Unavailable) => {
                QuickCaptureHostState::ShortcutUnavailable
            }
        };
        self.state
    }

    pub fn on_main_window_closed(&self) -> QuickCaptureHostState {
        self.state
    }

    pub fn on_explicit_quit(&mut self) -> QuickCaptureHostState {
        if self.state == QuickCaptureHostState::Running {
            self.registry.unregister_quick_capture();
        }
        self.state = QuickCaptureHostState::Stopped;
        self.state
    }

    pub const fn state(&self) -> QuickCaptureHostState {
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy)]
    struct FakeRegistry {
        result: Result<(), ShortcutRegistrationError>,
        unregisters: usize,
    }
    impl ShortcutRegistry for FakeRegistry {
        fn register_quick_capture(&mut self) -> Result<(), ShortcutRegistrationError> {
            self.result
        }
        fn unregister_quick_capture(&mut self) {
            self.unregisters += 1;
        }
    }

    #[test]
    fn main_window_close_keeps_running_shortcut_but_explicit_quit_unregisters_it() {
        let mut host = QuickCaptureHost::new(FakeRegistry {
            result: Ok(()),
            unregisters: 0,
        });
        assert_eq!(host.start(), QuickCaptureHostState::Running);
        assert_eq!(host.on_main_window_closed(), QuickCaptureHostState::Running);
        assert_eq!(host.on_explicit_quit(), QuickCaptureHostState::Stopped);
        assert_eq!(host.registry.unregisters, 1);
    }

    #[test]
    fn collision_keeps_the_app_running_without_a_shortcut_registration() {
        let mut host = QuickCaptureHost::new(FakeRegistry {
            result: Err(ShortcutRegistrationError::Collision),
            unregisters: 0,
        });
        assert_eq!(host.start(), QuickCaptureHostState::ShortcutUnavailable);
        assert_eq!(host.on_explicit_quit(), QuickCaptureHostState::Stopped);
        assert_eq!(host.registry.unregisters, 0);
    }

    #[test]
    fn repeated_shortcut_and_status_requests_focus_one_window() {
        let mut window = SingleQuickCaptureWindow::default();
        assert_eq!(
            window.request_open(),
            QuickCaptureWindowAction::CreateAndFocus
        );
        assert_eq!(
            window.request_open(),
            QuickCaptureWindowAction::FocusExisting
        );
        window.on_explicit_quit();
        assert_eq!(
            window.request_open(),
            QuickCaptureWindowAction::CreateAndFocus
        );
    }
}
