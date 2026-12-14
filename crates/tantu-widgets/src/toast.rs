//! [`Toaster`], [`ToastController`] and [`Toast`] (Flutter's `ScaffoldMessenger` and
//! `SnackBar`). Spec: `docs/specs/widgets/toast.md`.

use std::cell::Cell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tantu_i18n::Localization;
use tantu_theme::ColorScheme;
use tantu_view::core::{Color, EdgeInsets, Rect, Size, Vec2};
use tantu_view::layout::{
    Alignment, BoxConstraints, CrossAxisAlignment, IntrinsicChildren, LayoutChildren, RenderBox,
};
use tantu_view::reactive::{Signal, Timer, signal, timer};
use tantu_view::scene::{BorderRadius, BoxShadow, RoundedRect};
use tantu_view::{
    Anchor, AnyView, BuildCx, ElementId, Handled, OverlayPortal, Paint, PaintCx, Phase,
    PointerKind, Prop, Provide, Role, Semantics, View,
};

use crate::localizations::string;
use crate::theme::ThemeHandle;
use crate::{AnimatedSwitcher, Button, Expanded, IconButton, Icons, Padding, Row, SizedBox, Text};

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
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let controller = self.controller;
        // The toast sits at the child's bottom centre; its padding keeps the margins
        // (WIDGETS-TOAST-02).
        let portal = OverlayPortal::new(self.child)
            .visible(true)
            .anchor(
                Anchor::new(Alignment::BOTTOM_CENTER, Alignment::BOTTOM_CENTER)
                    .flip(false)
                    .clamp(false),
            )
            .overlay(move || {
                AnimatedSwitcher::new(
                    move || controller.current.with(|c| c.as_ref().map(|s| s.id)),
                    move |id| match controller.current.with_untracked(|c| c.clone()) {
                        Some(shown) if Some(shown.id) == id => {
                            AnyView::new(ToastView { controller, shown })
                        }
                        _ => AnyView::new(SizedBox::shrink()),
                    },
                )
                .duration(FADE)
            });
        Provide::new(controller, portal).build(cx)
    }
}

/// How long a toast takes to fade in or out (WIDGETS-TOAST-06).
const FADE: Duration = Duration::from_millis(150);

/// Queues and dismisses toasts; `Copy`, usable from any handler.
#[derive(Clone, Copy)]
pub struct ToastController {
    current: Signal<Option<Shown>>,
    queue: Signal<VecDeque<Shown>>,
}

/// A toast with the id that keys it while it shows.
#[derive(Clone)]
struct Shown {
    id: u64,
    toast: Rc<Toast>,
}

/// Toast ids, unique in the process.
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

impl Default for ToastController {
    fn default() -> Self {
        Self::new()
    }
}

impl ToastController {
    /// A controller with nothing shown.
    pub fn new() -> Self {
        ToastController {
            current: signal(None),
            queue: signal(VecDeque::new()),
        }
    }

    /// The controller of the nearest [`Toaster`] above `cx`, if any.
    pub fn of(cx: &BuildCx<'_>) -> Option<Self> {
        cx.inherit::<ToastController>()
    }

    /// Shows `toast` now if none is shown, else after the ones queued before it.
    pub fn show(&self, toast: Toast) {
        let shown = Shown {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            toast: Rc::new(toast),
        };
        if self.current.with_untracked(Option::is_none) {
            self.current.set(Some(shown));
        } else {
            self.queue.update(|q| q.push_back(shown));
        }
    }

    /// Dismisses the shown toast; the next queued one, if any, shows.
    pub fn dismiss(&self) {
        if self.current.with_untracked(Option::is_none) {
            return;
        }
        let next = if self.queue.with_untracked(VecDeque::is_empty) {
            None
        } else {
            let mut next = None;
            self.queue.update(|q| next = q.pop_front());
            next
        };
        self.current.set(next);
    }

    /// Dismisses the shown toast and drops the queue.
    pub fn clear(&self) {
        if !self.queue.with_untracked(VecDeque::is_empty) {
            self.queue.set(VecDeque::new());
        }
        if self.current.with_untracked(Option::is_some) {
            self.current.set(None);
        }
    }

    /// The shown toast's message (a tracked read).
    pub fn message(&self) -> Option<String> {
        self.current
            .with(|c| c.as_ref().map(|s| s.toast.message.clone()))
    }

    /// How many toasts wait behind the shown one (a tracked read).
    pub fn queued(&self) -> usize {
        self.queue.with(VecDeque::len)
    }

    /// Whether the toast `id` is the one shown (untracked, for handlers).
    fn is_current(&self, id: u64) -> bool {
        self.current
            .with_untracked(|c| c.as_ref().is_some_and(|s| s.id == id))
    }

    /// Dismisses the toast `id` if it is still the one shown.
    fn dismiss_id(&self, id: u64) {
        if self.is_current(id) {
            self.dismiss();
        }
    }
}

/// One toast (Flutter's `SnackBar`; zen-ui's `Toast`).
#[derive(Clone)]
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

/// The toast's minimum and maximum widths and minimum height (WIDGETS-TOAST-02).
const MIN_WIDTH: f32 = 288.0;
const MAX_WIDTH: f32 = 560.0;
const MIN_HEIGHT: f32 = 48.0;
/// The margin around the toast, inside the toaster.
const MARGIN: f32 = 16.0;

/// One shown toast: its box, message, action and close button.
struct ToastView {
    controller: ToastController,
    shown: Shown,
}

impl View for ToastView {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let (controller, id, toast) = (self.controller, self.shown.id, self.shown.toast);
        let theme = ThemeHandle::of(cx);
        let message = Text::new(toast.message.clone())
            .style(theme.snapshot().text.body)
            .color(theme.color_prop(|c| c.inverse_on_surface));
        let trailing = toast.action.is_some() || toast.close_icon;
        let mut row = Row::new()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .spacing(4.0)
            .child(Expanded::new(
                Padding::new(EdgeInsets::symmetric(0.0, 14.0)).child(message),
            ));
        if let Some((label, on_press)) = toast.action.clone() {
            row = row.child(
                Button::new(label)
                    .text_variant(|c: &ColorScheme| c.inverse_primary)
                    .on_press(move || {
                        if controller.is_current(id) {
                            controller.dismiss();
                            on_press();
                        }
                    }),
            );
        }
        if toast.close_icon {
            let localization = Localization::of(cx);
            let label = move || string(localization, "tantu-toast-close", None, || "Close".into());
            row = row.child(
                IconButton::new(Icons::CLOSE)
                    .foreground(|c: &ColorScheme| c.inverse_on_surface)
                    .semantics_label(label)
                    .on_press(move || controller.dismiss_id(id)),
            );
        }
        let content = Padding::new(EdgeInsets::from_ltrb(
            16.0,
            0.0,
            if trailing { 8.0 } else { 16.0 },
            0.0,
        ))
        .child(row);
        let surface = SurfaceView {
            controller,
            id,
            toast: Rc::clone(&toast),
            content: AnyView::new(content),
        };
        Padding::new(EdgeInsets::from_ltrb(MARGIN, 0.0, MARGIN, MARGIN))
            .child(surface)
            .build(cx)
    }
}

/// The toast's surface: painted, a `Status` node, and the hover pause.
struct SurfaceView {
    controller: ToastController,
    id: u64,
    toast: Rc<Toast>,
    content: AnyView,
}

impl View for SurfaceView {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let (controller, id) = (self.controller, self.id);
        let theme = ThemeHandle::of(cx);
        let element = cx.render(RenderToastBox, [self.content]);
        cx.set_paint(
            element,
            ToastPaint {
                colors: theme.colors(),
            },
        );
        cx.bind(element, theme.colors_prop(), |e, colors| {
            e.update_paint::<ToastPaint>(|p| p.colors = colors);
        });
        // A polite live region named by the message, until dismissed (WIDGETS-TOAST-06, -07).
        cx.set_semantics(
            element,
            Semantics {
                role: Role::Status,
                ..Default::default()
            },
        );
        let message = self.toast.message.clone();
        cx.bind(
            element,
            Prop::Dynamic(Box::new(move || {
                controller
                    .current
                    .with(|c| c.as_ref().is_some_and(|s| s.id == id))
            })),
            move |e, current| {
                let message = message.clone();
                e.update_semantics(|s| {
                    if current {
                        s.role = Role::Status;
                        s.name = Some(message);
                    } else {
                        s.role = Role::Group;
                        s.name = None;
                    }
                });
            },
        );
        // Auto-dismissal, paused while the pointer is over the toast (WIDGETS-TOAST-04).
        if let Some(duration) = self.toast.duration {
            let pending: Rc<Cell<Option<Timer>>> = Rc::default();
            let start = {
                let pending = Rc::clone(&pending);
                move || {
                    if let Some(old) = pending.take() {
                        old.cancel();
                    }
                    pending.set(Some(timer(duration, move || controller.dismiss_id(id))));
                }
            };
            start();
            cx.on_pointer(element, Phase::Bubble, move |p| {
                match p.event.kind {
                    PointerKind::Enter => {
                        if let Some(old) = pending.take() {
                            old.cancel();
                        }
                    }
                    PointerKind::Leave => {
                        if controller.is_current(id) {
                            start();
                        }
                    }
                    _ => {}
                }
                Handled::Continue
            });
        }
        element
    }
}

/// Paints the toast's surface and shadow (WIDGETS-TOAST-02).
struct ToastPaint {
    colors: ColorScheme,
}

impl Paint for ToastPaint {
    fn paint(&self, cx: &mut PaintCx<'_, '_>) {
        let size = cx.size();
        let shape = RoundedRect::new(
            Rect::from_ltrb(0.0, 0.0, size.width, size.height),
            BorderRadius::circular(RADIUS),
        );
        let scene = cx.scene();
        // Material's level-3 elevation: a key shadow and a wider ambient one.
        for (offset, blur, spread, alpha) in [(1.0, 3.0, 0.0, 0.3), (4.0, 8.0, 3.0, 0.15)] {
            scene.box_shadow(BoxShadow {
                shape,
                color: Color::BLACK.with_alpha(alpha),
                offset: Vec2::new(0.0, offset),
                blur_radius: blur,
                spread_radius: spread,
            });
        }
        scene.fill(shape, self.colors.inverse_surface);
    }

    fn overflow(&self) -> f32 {
        16.0
    }
}

/// The toast's corner radius (the theme's `shape.extra_small`).
const RADIUS: f32 = 4.0;

/// The toast's box: as wide as its content wants, between `MIN_WIDTH` and `MAX_WIDTH` and
/// no wider than allowed, then the content laid out at exactly that width (so the message
/// can expand and the buttons sit at the end), at least `MIN_HEIGHT` tall.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RenderToastBox;

impl RenderBox for RenderToastBox {
    fn perform_layout(
        &mut self,
        constraints: BoxConstraints,
        children: &mut LayoutChildren<'_>,
    ) -> Size {
        let max = MAX_WIDTH.min(constraints.max_width);
        let min = MIN_WIDTH.min(max).max(constraints.min_width);
        if children.is_empty() {
            return Size::new(min, MIN_HEIGHT);
        }
        let natural = children.max_intrinsic_width(0, f32::INFINITY);
        let width = if natural.is_finite() {
            natural.clamp(min, max.max(min))
        } else {
            max
        };
        let min_height = MIN_HEIGHT.min(constraints.max_height);
        let child = BoxConstraints::new(width, width, min_height, constraints.max_height);
        let size = children.layout(0, child);
        children.set_offset(0, Vec2::ZERO);
        Size::new(width, size.height.max(min_height))
    }

    fn min_intrinsic_width(&self, height: f32, children: &mut IntrinsicChildren<'_>) -> f32 {
        children.min_intrinsic_width(0, height).max(MIN_WIDTH)
    }

    fn max_intrinsic_width(&self, height: f32, children: &mut IntrinsicChildren<'_>) -> f32 {
        children
            .max_intrinsic_width(0, height)
            .clamp(MIN_WIDTH, MAX_WIDTH)
    }

    fn min_intrinsic_height(&self, width: f32, children: &mut IntrinsicChildren<'_>) -> f32 {
        children.min_intrinsic_height(0, width).max(MIN_HEIGHT)
    }

    fn max_intrinsic_height(&self, width: f32, children: &mut IntrinsicChildren<'_>) -> f32 {
        children.max_intrinsic_height(0, width).max(MIN_HEIGHT)
    }
}
