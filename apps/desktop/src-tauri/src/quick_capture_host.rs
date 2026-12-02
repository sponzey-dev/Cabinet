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

pub fn restore_main_window(
    show: impl FnOnce() -> Result<(), ()>,
    focus: impl FnOnce() -> Result<(), ()>,
) -> Result<(), ()> {
    show()?;
    focus()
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
    use std::cell::Cell;

    struct FakeWindow {
        label: &'static str,
        visible: Cell<bool>,
        calls: Cell<usize>,
        failure: Option<&'static str>,
    }
    impl QuickCaptureDismissWindow for FakeWindow {
        fn label(&self) -> &str {
            self.label
        }
        fn hide(&self) -> Result<(), QuickCaptureDismissError> {
            self.calls.set(self.calls.get() + 1);
            if self.failure == Some("hide") {
                return Err(QuickCaptureDismissError::HideFailed);
            }
            if self.failure != Some("still_visible") {
                self.visible.set(false);
            }
            Ok(())
        }
        fn is_visible(&self) -> Result<bool, QuickCaptureDismissError> {
            if self.failure == Some("readback") {
                return Err(QuickCaptureDismissError::HideFailed);
            }
            Ok(self.visible.get())
        }
    }
    fn window(label: &'static str, failure: Option<&'static str>) -> FakeWindow {
        FakeWindow {
            label,
            visible: Cell::new(true),
            calls: Cell::new(0),
            failure,
        }
    }
    #[test]
    fn successful_dismiss_hides_only_capture_and_next_open_reuses_it() {
        let mut single = SingleQuickCaptureWindow::default();
        assert_eq!(
            single.request_open(),
            QuickCaptureWindowAction::CreateAndFocus
        );
        let capture = window(QUICK_CAPTURE_WINDOW_LABEL, None);
        assert_eq!(dismiss_quick_capture_window(&capture), Ok(()));
        assert!(!capture.visible.get());
        assert_eq!(capture.calls.get(), 1);
        assert_eq!(
            single.request_open(),
            QuickCaptureWindowAction::FocusExisting
        );
    }
    #[test]
    fn dismissal_refuses_main_and_unknown_windows_without_hiding_them() {
        for label in ["main", "other"] {
            let capture = window(label, None);
            assert_eq!(
                dismiss_quick_capture_window(&capture),
                Err(QuickCaptureDismissError::UnexpectedWindow)
            );
            assert!(capture.visible.get());
            assert_eq!(capture.calls.get(), 0);
        }
    }
    #[test]
    fn hide_error_or_failed_visibility_readback_never_reports_success() {
        for failure in ["hide", "still_visible", "readback"] {
            let capture = window(QUICK_CAPTURE_WINDOW_LABEL, Some(failure));
            assert_eq!(
                dismiss_quick_capture_window(&capture),
                Err(QuickCaptureDismissError::HideFailed)
            );
        }
    }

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
    fn reopening_the_app_restores_the_main_window() {
        let visible = Cell::new(false);
        assert!(restore_main_window(|| { visible.set(true); Ok(()) }, || Ok(())).is_ok());
        assert!(visible.get());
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
pub const QUICK_CAPTURE_WINDOW_LABEL: &str = "quick-capture";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickCaptureDismissError {
    UnexpectedWindow,
    HideFailed,
}

pub trait QuickCaptureDismissWindow {
    fn label(&self) -> &str;
    fn hide(&self) -> Result<(), QuickCaptureDismissError>;
    fn is_visible(&self) -> Result<bool, QuickCaptureDismissError>;
}

pub fn dismiss_quick_capture_window(
    window: &impl QuickCaptureDismissWindow,
) -> Result<(), QuickCaptureDismissError> {
    if window.label() != QUICK_CAPTURE_WINDOW_LABEL {
        return Err(QuickCaptureDismissError::UnexpectedWindow);
    }
    window.hide()?;
    if window.is_visible()? {
        return Err(QuickCaptureDismissError::HideFailed);
    }
    Ok(())
}
