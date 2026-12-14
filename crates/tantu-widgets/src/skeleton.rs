//! [`Skeleton`], a placeholder for content that is still loading (zen-ui's `Skeleton`).
//! Spec: `docs/specs/widgets/skeleton.md`.

use std::time::Duration;

use tantu_view::core::{Color, Rect};
use tantu_view::layout::{BoxConstraints, RenderConstrainedBox, RenderLimitedBox};
use tantu_view::reactive::{Signal, effect, signal, ticker};
use tantu_view::scene::{BorderRadius, RoundedRect};
use tantu_view::{
    AnyView, BuildCx, Curve, ElementId, IntoProp, Paint, PaintCx, Prop, Role, Semantics, View,
};

use crate::theme::ThemeHandle;
use crate::util::dynamic;

/// A placeholder for content that is still loading (zen-ui's `Skeleton`): a grey shape
/// that pulses. Compose skeletons with the layout widgets and swap them for the content.
pub struct Skeleton {
    width: Option<f32>,
    height: f32,
    radius: f32,
    circle: bool,
    color: Option<Prop<Color>>,
    animate: Prop<bool>,
    label: Option<Prop<String>>,
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl Skeleton {
    /// A rectangle: fills a bounded width (200 px in an unbounded one), 16 px tall, with
    /// 4 px corners.
    pub fn new() -> Self {
        Skeleton {
            width: None,
            height: 16.0,
            radius: 4.0,
            circle: false,
            color: None,
            animate: Prop::Value(true),
            label: None,
        }
    }

    /// A circle `diameter` across.
    pub fn circle(diameter: f32) -> Self {
        Skeleton {
            width: Some(diameter),
            height: diameter,
            circle: true,
            ..Self::new()
        }
    }

    /// A fixed width instead of filling the available one.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The height (default 16; for a circle, the diameter).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        if self.circle {
            self.width = Some(height);
        }
        self
    }

    /// The corner radius (default 4), at most half the shorter side.
    pub fn border_radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The color (default: the theme's `surface_container_highest`).
    pub fn color(mut self, color: impl IntoProp<Color>) -> Self {
        self.color = Some(color.into_prop());
        self
    }

    /// Whether it pulses (default true).
    pub fn animate(mut self, animate: impl IntoProp<bool>) -> Self {
        self.animate = animate.into_prop();
        self
    }

    /// What a screen reader calls it; without one the skeleton has no accessibility node.
    pub fn semantics_label(mut self, label: impl IntoProp<String>) -> Self {
        self.label = Some(label.into_prop());
        self
    }
}

impl View for Skeleton {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        match self.width {
            // 200 px in an unbounded width (WIDGETS-SKELETON-01).
            None => cx.render(
                RenderLimitedBox::new(UNBOUNDED_WIDTH, f32::INFINITY),
                [AnyView::new(SkeletonBox(self))],
            ),
            Some(_) => SkeletonBox(self).build(cx),
        }
    }
}

/// A skeleton's width where the width is unbounded.
const UNBOUNDED_WIDTH: f32 = 200.0;

/// The pulse's cycle (WIDGETS-SKELETON-03).
const CYCLE: Duration = Duration::from_millis(2000);

/// The element that takes the skeleton's size and paints it.
struct SkeletonBox(Skeleton);

impl View for SkeletonBox {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let this = self.0;
        let height = non_negative(this.height);
        let constraints = match this.width {
            Some(width) => BoxConstraints::tight_for(Some(non_negative(width)), Some(height)),
            None => BoxConstraints::expand(None, Some(height)),
        };
        let id = cx.render(RenderConstrainedBox::new(constraints), []);
        cx.set_paint(
            id,
            SkeletonPaint {
                color: Color::TRANSPARENT,
                strength: 1.0,
                radius: if this.circle {
                    f32::INFINITY
                } else {
                    non_negative(this.radius)
                },
            },
        );
        let theme = ThemeHandle::of(cx);
        let color = this
            .color
            .unwrap_or_else(|| theme.color_prop(|c| c.surface_container_highest));
        cx.bind(id, color, |e, color| {
            e.update_paint::<SkeletonPaint>(|p| p.color = color);
        });
        if let Some(label) = this.label {
            cx.set_semantics(
                id,
                Semantics {
                    role: Role::ProgressIndicator,
                    ..Default::default()
                },
            );
            cx.bind(id, label, |e, name| {
                e.update_semantics(|s| s.name = Some(name));
            });
        }
        // The pulse: a ticker runs only while `animate` is true, from full strength.
        let animate = dynamic(this.animate);
        let elapsed: Signal<Option<Duration>> = signal(None);
        let clock = ticker(move |e| elapsed.set(Some(e)));
        {
            let animate = animate.clone();
            effect(move || {
                if animate() {
                    elapsed.set(Some(Duration::ZERO));
                    clock.start();
                } else {
                    clock.stop();
                    elapsed.set(None);
                }
            });
        }
        cx.bind(
            id,
            Prop::Dynamic(Box::new(move || elapsed.get().map_or(1.0, strength))),
            |e, strength| {
                e.update_paint::<SkeletonPaint>(|p| p.strength = strength);
            },
        );
        id
    }
}

/// A length, or 0 for a negative or NaN one.
fn non_negative(value: f32) -> f32 {
    if value.is_nan() || value < 0.0 {
        0.0
    } else {
        value
    }
}

/// The fill's strength (its alpha factor) `elapsed` into the pulse (WIDGETS-SKELETON-03).
fn strength(elapsed: Duration) -> f32 {
    let cycle = CYCLE.as_secs_f64();
    let p = (elapsed.as_secs_f64() % cycle) / cycle;
    let x = if p < 0.5 { 2.0 * p } else { 2.0 - 2.0 * p };
    (1.0 - 0.5 * Curve::Cubic(0.4, 0.0, 0.6, 1.0).transform(x)) as f32
}

/// Paints a skeleton (WIDGETS-SKELETON-02).
struct SkeletonPaint {
    color: Color,
    strength: f32,
    radius: f32,
}

impl Paint for SkeletonPaint {
    fn paint(&self, cx: &mut PaintCx<'_, '_>) {
        let size = cx.size();
        let radius = self.radius.min(size.width.min(size.height) / 2.0);
        let color = self.color.with_alpha(self.color.a * self.strength);
        cx.scene().fill(
            RoundedRect::new(
                Rect::from_ltrb(0.0, 0.0, size.width, size.height),
                BorderRadius::circular(radius),
            ),
            color,
        );
    }
}
