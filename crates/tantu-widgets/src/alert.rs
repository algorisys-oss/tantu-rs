//! [`Alert`] and [`Banner`] (zen-ui's `Alert`, Flutter's `MaterialBanner`). Spec:
//! `docs/specs/widgets/alert.md`.

use std::rc::Rc;

use tantu_i18n::Localization;
use tantu_theme::ColorScheme;
use tantu_view::core::{Color, EdgeInsets, Rect};
use tantu_view::layout::{
    BoxConstraints, CrossAxisAlignment, RenderConstrainedBox, RenderLimitedBox,
};
use tantu_view::scene::{BorderRadius, RoundedRect};
use tantu_view::{
    AnyView, BuildCx, ElementId, IntoProp, Paint, PaintCx, Prop, Role, Semantics, View,
};

use crate::localizations::string;
use crate::theme::{ThemeHandle, blend};
use crate::util::shared;
use crate::{
    Button, Column, Expanded, Icon, IconButton, IconData, Icons, Padding, Row, SizedBox, Text,
};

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

impl AlertSeverity {
    /// The severity's color in a scheme (WIDGETS-ALERT-02).
    fn color(self) -> fn(&ColorScheme) -> Color {
        match self {
            AlertSeverity::Info => |c| c.primary,
            AlertSeverity::Success => |c| c.success,
            AlertSeverity::Warning => |c| c.warning,
            AlertSeverity::Error => |c| c.error,
        }
    }

    /// The severity's icon.
    fn icon(self) -> IconData {
        match self {
            AlertSeverity::Info => Icons::INFO,
            AlertSeverity::Success => Icons::CHECK_CIRCLE,
            AlertSeverity::Warning => Icons::WARNING,
            AlertSeverity::Error => Icons::ERROR,
        }
    }

    /// Warnings and errors are assertive, the rest polite (WIDGETS-ALERT-04).
    fn role(self) -> Role {
        match self {
            AlertSeverity::Warning | AlertSeverity::Error => Role::Alert,
            AlertSeverity::Info | AlertSeverity::Success => Role::Status,
        }
    }
}

/// Where the width is unbounded, alerts and banners are this wide.
const UNBOUNDED_WIDTH: f32 = 480.0;
/// The alert's corner radius (the theme's `shape.medium`).
const ALERT_RADIUS: f32 = 12.0;
/// The banner's minimum height.
const BANNER_MIN_HEIGHT: f32 = 52.0;

/// Constraints that fill a bounded width and leave the height to the content.
fn fill_width(min_height: f32) -> BoxConstraints {
    BoxConstraints::new(f32::INFINITY, f32::INFINITY, min_height, f32::INFINITY)
}

/// Flat action buttons in `color`.
fn action_buttons(actions: Vec<Action>, color: fn(&ColorScheme) -> Color) -> Vec<AnyView> {
    actions
        .into_iter()
        .map(|(label, on_press)| {
            AnyView::new(
                Button::new(label)
                    .text_variant(color)
                    .on_press(move || on_press()),
            )
        })
        .collect()
}

impl View for Alert {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        cx.render(
            RenderLimitedBox::new(UNBOUNDED_WIDTH, f32::INFINITY),
            [AnyView::new(AlertBox(self))],
        )
    }
}

/// The alert's painted box and its content.
struct AlertBox(Alert);

impl View for AlertBox {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let alert = self.0;
        let severity = alert.severity;
        let color = severity.color();
        let theme = ThemeHandle::of(cx);
        let text_theme = theme.snapshot().text;
        let message = shared(alert.message);
        let title = alert.title.map(shared);
        let mut text = Column::new().cross_axis_alignment(CrossAxisAlignment::Start);
        if let Some(title) = &title {
            let title = Rc::clone(title);
            text = text.child(
                Text::new(move || title())
                    .style(text_theme.label.clone())
                    .color(theme.color_prop(|c| c.on_surface)),
            );
        }
        {
            let message = Rc::clone(&message);
            text = text.child(
                Text::new(move || message())
                    .style(text_theme.body.clone())
                    .color(theme.color_prop(|c| c.on_surface)),
            );
        }
        if !alert.actions.is_empty() {
            text = text.child(SizedBox::height(8.0)).child(
                action_buttons(alert.actions, color)
                    .into_iter()
                    .fold(Row::new().spacing(8.0), Row::child),
            );
        }
        let mut row = Row::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .child(
                Icon::new(severity.icon())
                    .size(20.0)
                    .color(theme.color_prop(color)),
            )
            .child(SizedBox::width(12.0))
            .child(Expanded::new(text));
        if let Some(on_close) = alert.on_close {
            let localization = Localization::of(cx);
            row = row.child(
                IconButton::new(Icons::CLOSE)
                    .semantics_label(move || {
                        string(localization, "tantu-alert-close", None, || "Close".into())
                    })
                    .on_press(move || on_close()),
            );
        }
        let content = Padding::new(EdgeInsets::all(16.0)).child(row);
        let id = cx.render(
            RenderConstrainedBox::new(fill_width(0.0)),
            [AnyView::new(content)],
        );
        cx.set_paint(
            id,
            AlertPaint {
                colors: theme.colors(),
                color,
            },
        );
        cx.bind(id, theme.colors_prop(), |e, colors| {
            e.update_paint::<AlertPaint>(|p| p.colors = colors);
        });
        // Named by the title (the message describing it), else by the message.
        cx.set_semantics(
            id,
            Semantics {
                role: severity.role(),
                ..Default::default()
            },
        );
        let names = move || match &title {
            Some(title) => (title(), Some(message())),
            None => (message(), None),
        };
        cx.bind(
            id,
            Prop::Dynamic(Box::new(names)),
            |e, (name, description)| {
                e.update_semantics(|s| {
                    s.name = Some(name);
                    s.description = description;
                });
            },
        );
        id
    }
}

/// Paints an alert's tinted background and border (WIDGETS-ALERT-02).
struct AlertPaint {
    colors: ColorScheme,
    color: fn(&ColorScheme) -> Color,
}

impl Paint for AlertPaint {
    fn paint(&self, cx: &mut PaintCx<'_, '_>) {
        let size = cx.size();
        let shape = RoundedRect::new(
            Rect::from_ltrb(0.0, 0.0, size.width, size.height),
            BorderRadius::circular(ALERT_RADIUS),
        );
        let base = (self.color)(&self.colors);
        let scene = cx.scene();
        scene.fill(shape, blend(self.colors.surface, base, 0.12));
        scene.stroke(shape, 1.0, base.with_alpha(base.a * 0.5));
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
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        cx.render(
            RenderLimitedBox::new(UNBOUNDED_WIDTH, f32::INFINITY),
            [AnyView::new(BannerBox(self))],
        )
    }
}

/// The banner's painted strip and its content.
struct BannerBox(Banner);

impl View for BannerBox {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let banner = self.0;
        let theme = ThemeHandle::of(cx);
        let message = shared(banner.message);
        let mut row = Row::new().cross_axis_alignment(CrossAxisAlignment::Center);
        if let Some(icon) = banner.leading {
            row = row
                .child(
                    Icon::new(icon)
                        .size(24.0)
                        .color(theme.color_prop(|c| c.on_surface_variant)),
                )
                .child(SizedBox::width(16.0));
        }
        {
            let message = Rc::clone(&message);
            row = row.child(Expanded::new(
                Text::new(move || message())
                    .style(theme.snapshot().text.body)
                    .color(theme.color_prop(|c| c.on_surface)),
            ));
        }
        for button in action_buttons(banner.actions, |c| c.primary) {
            row = row.child(SizedBox::width(8.0)).child(button);
        }
        let content = Padding::new(EdgeInsets::symmetric(16.0, 8.0)).child(row);
        let id = cx.render(
            RenderConstrainedBox::new(fill_width(BANNER_MIN_HEIGHT)),
            [AnyView::new(content)],
        );
        cx.set_paint(
            id,
            BannerPaint {
                colors: theme.colors(),
            },
        );
        cx.bind(id, theme.colors_prop(), |e, colors| {
            e.update_paint::<BannerPaint>(|p| p.colors = colors);
        });
        cx.set_semantics(
            id,
            Semantics {
                role: Role::Status,
                ..Default::default()
            },
        );
        cx.bind(
            id,
            Prop::Dynamic(Box::new(move || message())),
            |e, name: String| {
                e.update_semantics(|s| s.name = Some(name));
            },
        );
        id
    }
}

/// Paints a banner's surface and its bottom divider (WIDGETS-BANNER-01).
struct BannerPaint {
    colors: ColorScheme,
}

impl Paint for BannerPaint {
    fn paint(&self, cx: &mut PaintCx<'_, '_>) {
        let size = cx.size();
        let scene = cx.scene();
        scene.fill_rect(
            Rect::from_ltrb(0.0, 0.0, size.width, size.height),
            self.colors.surface,
        );
        scene.fill(
            RoundedRect::new(
                Rect::from_ltrb(0.0, size.height - 1.0, size.width, size.height),
                BorderRadius::ZERO,
            ),
            self.colors.outline_variant,
        );
    }
}
