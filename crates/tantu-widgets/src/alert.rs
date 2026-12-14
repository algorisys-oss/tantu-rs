//! [`Alert`] and [`Banner`] (zen-ui's `Alert`, Flutter's `MaterialBanner`). Spec:
//! `docs/specs/widgets/alert.md`.

use std::rc::Rc;

use tantu_view::{BuildCx, ElementId, IntoProp, Prop, View};

use crate::IconData;

/// How serious an alert is: its color, icon and role.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertSeverity {
    /// Information (the theme's `primary`).
    #[default]
    Info,
    /// Something worked (`success`).
    Success,
    /// Something needs attention (`warning`).
    Warning,
    /// Something failed (`error`).
    Error,
}

/// An action: a label and what pressing it does.
type Action = (String, Rc<dyn Fn()>);

/// A tinted notice in the content (zen-ui's `Alert`): an icon, an optional title, a
/// message, optional actions and an optional close button.
pub struct Alert {
    message: Prop<String>,
    severity: AlertSeverity,
    title: Option<Prop<String>>,
    actions: Vec<Action>,
    on_close: Option<Rc<dyn Fn()>>,
}

impl Alert {
    /// An info alert with `message`.
    pub fn new(message: impl IntoProp<String>) -> Self {
        Alert {
            message: message.into_prop(),
            severity: AlertSeverity::Info,
            title: None,
            actions: Vec::new(),
            on_close: None,
        }
    }

    /// Its severity (default `Info`).
    pub fn severity(mut self, severity: AlertSeverity) -> Self {
        self.severity = severity;
        self
    }

    /// A title above the message.
    pub fn title(mut self, title: impl IntoProp<String>) -> Self {
        self.title = Some(title.into_prop());
        self
    }

    /// An action button under the message (repeatable).
    pub fn action(mut self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        self.actions.push((label.into(), Rc::new(on_press)));
        self
    }

    /// A close button calling `on_close` (the app hides the alert).
    pub fn on_close(mut self, on_close: impl Fn() + 'static) -> Self {
        self.on_close = Some(Rc::new(on_close));
        self
    }
}

impl View for Alert {
    fn build(self, _cx: &mut BuildCx<'_>) -> ElementId {
        let _ = (
            self.message,
            self.severity,
            self.title,
            self.actions,
            self.on_close,
        );
        todo!("WIDGETS-ALERT-01")
    }
}

/// A full-width strip at the top of a page (Flutter's `MaterialBanner`): a leading icon,
/// a message and actions, over a divider.
pub struct Banner {
    message: Prop<String>,
    leading: Option<IconData>,
    actions: Vec<Action>,
}

impl Banner {
    /// A banner with `message`.
    pub fn new(message: impl IntoProp<String>) -> Self {
        Banner {
            message: message.into_prop(),
            leading: None,
            actions: Vec::new(),
        }
    }

    /// A leading icon (default none).
    pub fn leading(mut self, icon: IconData) -> Self {
        self.leading = Some(icon);
        self
    }

    /// An action button at the end (repeatable).
    pub fn action(mut self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        self.actions.push((label.into(), Rc::new(on_press)));
        self
    }
}

impl View for Banner {
    fn build(self, _cx: &mut BuildCx<'_>) -> ElementId {
        let _ = (self.message, self.leading, self.actions);
        todo!("WIDGETS-BANNER-01")
    }
}
