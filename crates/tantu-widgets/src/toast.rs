//! [`Toaster`], [`ToastController`] and [`Toast`] (Flutter's `ScaffoldMessenger` and
//! `SnackBar`). Spec: `docs/specs/widgets/toast.md`.

use std::rc::Rc;
use std::time::Duration;

use tantu_view::{AnyView, BuildCx, ElementId, View};

/// Shows the toasts of a controller over `child`, at its bottom centre (Flutter's
/// `ScaffoldMessenger`), and provides the controller to `child`'s descendants.
pub struct Toaster {
    controller: ToastController,
    child: AnyView,
}

impl Toaster {
    /// A toaster for `controller` around `child`.
    pub fn new(controller: ToastController, child: impl View) -> Self {
        Toaster {
            controller,
            child: AnyView::new(child),
        }
    }
}

impl View for Toaster {
    fn build(self, _cx: &mut BuildCx<'_>) -> ElementId {
        let _ = (self.controller, self.child);
        todo!("WIDGETS-TOAST-01")
    }
}

/// Queues and dismisses toasts; `Copy`, usable from any handler.
#[derive(Clone, Copy)]
pub struct ToastController {
    _private: (),
}

impl Default for ToastController {
    fn default() -> Self {
        Self::new()
    }
}

impl ToastController {
    /// A controller with nothing shown.
    pub fn new() -> Self {
        ToastController { _private: () }
    }

    /// The controller of the nearest [`Toaster`] above `cx`, if any.
    pub fn of(_cx: &BuildCx<'_>) -> Option<Self> {
        todo!("WIDGETS-TOAST-01")
    }

    /// Shows `toast` now if none is shown, else after the ones queued before it.
    pub fn show(&self, _toast: Toast) {
        todo!("WIDGETS-TOAST-02")
    }

    /// Dismisses the shown toast; the next queued one, if any, shows.
    pub fn dismiss(&self) {
        todo!("WIDGETS-TOAST-03")
    }

    /// Dismisses the shown toast and drops the queue.
    pub fn clear(&self) {
        todo!("WIDGETS-TOAST-03")
    }

    /// The shown toast's message (a tracked read).
    pub fn message(&self) -> Option<String> {
        todo!("WIDGETS-TOAST-03")
    }

    /// How many toasts wait behind the shown one (a tracked read).
    pub fn queued(&self) -> usize {
        todo!("WIDGETS-TOAST-03")
    }
}

/// One toast (Flutter's `SnackBar`; zen-ui's `Toast`).
#[derive(Clone)]
#[allow(dead_code)] // stub
pub struct Toast {
    message: String,
    action: Option<(String, Rc<dyn Fn()>)>,
    close_icon: bool,
    duration: Option<Duration>,
}

impl Toast {
    /// A toast with `message`, shown for 4 s.
    pub fn new(message: impl Into<String>) -> Self {
        Toast {
            message: message.into(),
            action: None,
            close_icon: false,
            duration: Some(Duration::from_secs(4)),
        }
    }

    /// An action button: `on_press` runs and the toast is dismissed.
    pub fn action(mut self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(on_press)));
        self
    }

    /// A close button (default off).
    pub fn close_icon(mut self, show: bool) -> Self {
        self.close_icon = show;
        self
    }

    /// How long it shows (default 4 s).
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Shown until dismissed.
    pub fn persistent(mut self) -> Self {
        self.duration = None;
        self
    }
}
