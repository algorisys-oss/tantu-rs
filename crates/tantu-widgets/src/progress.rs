//! [`LinearProgressIndicator`] and [`CircularProgressIndicator`], zen-ui's `Progress` and
//! `Loading`. Spec: `docs/specs/widgets/progress.md`.

use std::f32::consts::PI;
use std::rc::Rc;
use std::time::Duration;

use tantu_view::core::{Affine, Color, Point, Rect, Vec2};
use tantu_view::layout::{BoxConstraints, RenderConstrainedBox, RenderLimitedBox, TextDirection};
use tantu_view::reactive::{Signal, effect, memo, signal, ticker};
use tantu_view::scene::{BorderRadius, Clip, RoundedRect};
use tantu_view::{
    AnyView, BuildCx, Curve, ElementId, IntoProp, NumericValue, Paint, PaintCx, Prop, Role,
    Semantics, View,
};

use crate::theme::ThemeHandle;
use crate::toggles::circle;
use crate::util::dynamic;

/// A horizontal progress bar (Flutter's `LinearProgressIndicator`; zen-ui's `Progress`):
/// determinate with a value from 0 to 1, an endless animation without one.
pub struct LinearProgressIndicator {
    value: Prop<Option<f64>>,
    color: Option<Prop<Color>>,
    background_color: Option<Prop<Color>>,
    min_height: f32,
    border_radius: f32,
    label: Option<Prop<String>>,
}

impl Default for LinearProgressIndicator {
    fn default() -> Self {
        Self::new()
    }
}

impl LinearProgressIndicator {
    /// An indeterminate bar.
    pub fn new() -> Self {
        LinearProgressIndicator {
            value: Prop::Value(None),
            color: None,
            background_color: None,
            min_height: 4.0,
            border_radius: 0.0,
            label: None,
        }
    }

    /// Makes the bar determinate: the fraction done, 0 to 1 (clamped; NaN counts as 0).
    /// `None` (as a reactive value) makes it indeterminate again.
    pub fn value(mut self, value: impl IntoProp<Option<f64>>) -> Self {
        self.value = value.into_prop();
        self
    }

    /// The bar's color (default: the theme's `primary`).
    pub fn color(mut self, color: impl IntoProp<Color>) -> Self {
        self.color = Some(color.into_prop());
        self
    }

    /// The track's color (default: the theme's `surface_container_highest`).
    pub fn background_color(mut self, color: impl IntoProp<Color>) -> Self {
        self.background_color = Some(color.into_prop());
        self
    }

    /// The bar's height (default 4).
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = height;
        self
    }

    /// Corner radius of the track and the bar (default 0).
    pub fn border_radius(mut self, radius: f32) -> Self {
        self.border_radius = radius;
        self
    }

    /// What a screen reader calls it (default none).
    pub fn semantics_label(mut self, label: impl IntoProp<String>) -> Self {
        self.label = Some(label.into_prop());
        self
    }
}

impl View for LinearProgressIndicator {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        // 200 px in an unbounded width (WIDGETS-PROGRESS-01).
        let inner = LinearElement(self);
        cx.render(
            RenderLimitedBox::new(UNBOUNDED_WIDTH, f32::INFINITY),
            [AnyView::new(inner)],
        )
    }
}

/// A linear indicator's width where the width is unbounded.
const UNBOUNDED_WIDTH: f32 = 200.0;

/// The element that takes the bar's height and paints it.
struct LinearElement(LinearProgressIndicator);

impl View for LinearElement {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let this = self.0;
        let theme = ThemeHandle::of(cx);
        let height = non_negative(this.min_height);
        let id = cx.render(
            RenderConstrainedBox::new(BoxConstraints::expand(None, Some(height))),
            [],
        );
        cx.set_paint(
            id,
            LinearPaint {
                state: Progress::Determinate(0.0),
                color: Color::TRANSPARENT,
                track: Color::TRANSPARENT,
                radius: non_negative(this.border_radius),
                rtl: false,
            },
        );
        let color = this
            .color
            .unwrap_or_else(|| theme.color_prop(|c| c.primary));
        let track = this
            .background_color
            .unwrap_or_else(|| theme.color_prop(|c| c.surface_container_highest));
        cx.bind(id, color, |e, v| {
            e.update_paint::<LinearPaint>(|p| p.color = v);
        });
        cx.bind(id, track, |e, v| {
            e.update_paint::<LinearPaint>(|p| p.track = v);
        });
        let direction = dynamic(crate::directionality::direction_prop(cx));
        cx.bind(
            id,
            Prop::Dynamic(Box::new(move || direction() == TextDirection::Rtl)),
            |e, rtl| {
                e.update_paint::<LinearPaint>(|p| p.rtl = rtl);
            },
        );
        let progress = animate(cx, id, this.value, this.label);
        cx.bind(id, progress, |e, state| {
            e.update_paint::<LinearPaint>(|p| p.state = state);
        });
        id
    }
}

/// What an indicator shows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Progress {
    /// A fraction done, already cleaned to 0..=1.
    Determinate(f64),
    /// The endless animation, this long after it started.
    Indeterminate(Duration),
}

/// A length, or 0 for a negative or NaN one.
fn non_negative(value: f32) -> f32 {
    if value.is_nan() || value < 0.0 {
        0.0
    } else {
        value
    }
}

/// A value cleaned to 0..=1, NaN counting as 0 (WIDGETS-PROGRESS-02).
fn clean(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// Sets the indicator's semantics, and runs a ticker while the value is `None`
/// (WIDGETS-PROGRESS-06, -07). Returns a prop of what to show.
fn animate(
    cx: &mut BuildCx<'_>,
    id: ElementId,
    value: Prop<Option<f64>>,
    label: Option<Prop<String>>,
) -> Prop<Progress> {
    let value: Rc<dyn Fn() -> Option<f64>> = match value {
        Prop::Value(v) => Rc::new(move || v),
        Prop::Dynamic(f) => Rc::from(f),
    };
    cx.set_semantics(
        id,
        Semantics {
            role: Role::ProgressIndicator,
            ..Default::default()
        },
    );
    if let Some(label) = label {
        cx.bind(id, label, |e, name| {
            e.update_semantics(|s| s.name = Some(name));
        });
    }
    {
        let value = Rc::clone(&value);
        cx.bind(
            id,
            Prop::Dynamic(Box::new(move || value().map(clean))),
            |e, value| {
                e.update_semantics(|s| {
                    s.numeric = value.map(|value| NumericValue {
                        value,
                        min: 0.0,
                        max: 1.0,
                        step: 0.0,
                    });
                    s.value = value.map(|v| format!("{} %", (v * 100.0).round()));
                });
            },
        );
    }
    // The ticker runs only while indeterminate; it restarts from 0 each time.
    let elapsed: Signal<Duration> = signal(Duration::ZERO);
    let clock = ticker(move |e| elapsed.set(e));
    let indeterminate = {
        let value = Rc::clone(&value);
        memo(move || value().is_none())
    };
    effect(move || {
        if indeterminate.get() {
            elapsed.set(Duration::ZERO);
            clock.start();
        } else {
            clock.stop();
        }
    });
    Prop::Dynamic(Box::new(move || match value() {
        Some(v) => Progress::Determinate(clean(v)),
        None => Progress::Indeterminate(elapsed.get()),
    }))
}

/// `curve` over the part of `t` (milliseconds) between `start` and `end`.
fn interval(t: f64, start: f64, end: f64, curve: Curve) -> f64 {
    curve.transform(((t - start) / (end - start)).clamp(0.0, 1.0))
}

/// The linear indicator's cycle, in milliseconds (WIDGETS-PROGRESS-04).
const LINEAR_CYCLE: f64 = 1800.0;

/// The bars of an indeterminate linear indicator at `t` ms into its cycle, as fractions
/// `(from, to)` of the width (WIDGETS-PROGRESS-04, after Flutter's).
fn linear_bars(t: f64) -> [(f64, f64); 2] {
    let bar1 = (
        interval(t, 333.0, 1083.0, Curve::Cubic(0.4, 0.0, 1.0, 1.0)),
        interval(t, 0.0, 750.0, Curve::Cubic(0.2, 0.0, 0.8, 1.0)),
    );
    let bar2 = (
        interval(t, 1267.0, 1800.0, Curve::Cubic(0.1, 0.0, 0.45, 1.0)),
        interval(t, 1000.0, 1567.0, Curve::Cubic(0.0, 0.0, 0.65, 1.0)),
    );
    [bar1, bar2]
}

/// Paints a linear indicator (WIDGETS-PROGRESS-02, -04).
struct LinearPaint {
    state: Progress,
    color: Color,
    track: Color,
    radius: f32,
    rtl: bool,
}

impl Paint for LinearPaint {
    fn paint(&self, cx: &mut PaintCx<'_, '_>) {
        let size = cx.size();
        let (width, height) = (size.width, size.height);
        let radius = BorderRadius::circular(self.radius.min(height / 2.0));
        let shape = |from: f64, to: f64| {
            let (from, to) = ((width as f64 * from) as f32, (width as f64 * to) as f32);
            let (left, right) = if self.rtl {
                (width - to, width - from)
            } else {
                (from, to)
            };
            RoundedRect::new(Rect::from_ltrb(left, 0.0, right, height), radius)
        };
        let scene = cx.scene();
        scene.fill(shape(0.0, 1.0), self.track);
        match self.state {
            Progress::Determinate(value) => {
                if value > 0.0 {
                    scene.fill(shape(0.0, value), self.color);
                }
            }
            Progress::Indeterminate(elapsed) => {
                let t = (elapsed.as_secs_f64() * 1000.0) % LINEAR_CYCLE;
                for (from, to) in linear_bars(t) {
                    if to > from {
                        scene.fill(shape(from, to), self.color);
                    }
                }
            }
        }
    }
}

/// A circular progress indicator, or a spinner (Flutter's `CircularProgressIndicator`;
/// zen-ui's `Loading`): determinate with a value from 0 to 1, spinning without one.
pub struct CircularProgressIndicator {
    value: Prop<Option<f64>>,
    color: Option<Prop<Color>>,
    track_color: Option<Prop<Color>>,
    stroke_width: f32,
    label: Option<Prop<String>>,
}

impl Default for CircularProgressIndicator {
    fn default() -> Self {
        Self::new()
    }
}

impl CircularProgressIndicator {
    /// An indeterminate spinner.
    pub fn new() -> Self {
        CircularProgressIndicator {
            value: Prop::Value(None),
            color: None,
            track_color: None,
            stroke_width: 4.0,
            label: None,
        }
    }

    /// As [`LinearProgressIndicator::value`].
    pub fn value(mut self, value: impl IntoProp<Option<f64>>) -> Self {
        self.value = value.into_prop();
        self
    }

    /// The arc's color (default: the theme's `primary`).
    pub fn color(mut self, color: impl IntoProp<Color>) -> Self {
        self.color = Some(color.into_prop());
        self
    }

    /// A full ring drawn under the arc (default: none).
    pub fn track_color(mut self, color: impl IntoProp<Color>) -> Self {
        self.track_color = Some(color.into_prop());
        self
    }

    /// The ring's thickness (default 4).
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = width;
        self
    }

    /// As [`LinearProgressIndicator::semantics_label`].
    pub fn semantics_label(mut self, label: impl IntoProp<String>) -> Self {
        self.label = Some(label.into_prop());
        self
    }
}

impl View for CircularProgressIndicator {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let theme = ThemeHandle::of(cx);
        // At least 36 × 36 (WIDGETS-PROGRESS-01).
        let id = cx.render(
            RenderConstrainedBox::new(BoxConstraints::new(
                CIRCULAR_SIZE,
                f32::INFINITY,
                CIRCULAR_SIZE,
                f32::INFINITY,
            )),
            [],
        );
        cx.set_paint(
            id,
            CircularPaint {
                state: Progress::Determinate(0.0),
                color: Color::TRANSPARENT,
                track: None,
                stroke_width: non_negative(self.stroke_width),
            },
        );
        let color = self
            .color
            .unwrap_or_else(|| theme.color_prop(|c| c.primary));
        cx.bind(id, color, |e, v| {
            e.update_paint::<CircularPaint>(|p| p.color = v);
        });
        if let Some(track) = self.track_color {
            cx.bind(id, track, |e, v| {
                e.update_paint::<CircularPaint>(|p| p.track = Some(v));
            });
        }
        let progress = animate(cx, id, self.value, self.label);
        cx.bind(id, progress, |e, state| {
            e.update_paint::<CircularPaint>(|p| p.state = state);
        });
        id
    }
}

/// The circular indicator's smallest side.
const CIRCULAR_SIZE: f32 = 36.0;

/// The circular indicator's cycle, in milliseconds (WIDGETS-PROGRESS-05).
const CIRCULAR_CYCLE: f64 = 1333.0;

/// The arc of an indeterminate circular indicator `elapsed` after it started, as clockwise
/// degrees from the top `(start, end)` (WIDGETS-PROGRESS-05).
fn spinner_arc(elapsed: Duration) -> (f32, f32) {
    let ms = elapsed.as_secs_f64() * 1000.0;
    let cycles = (ms / CIRCULAR_CYCLE).floor();
    let p = ms / CIRCULAR_CYCLE - cycles;
    let head = Curve::FastOutSlowIn.transform((p / 0.5).clamp(0.0, 1.0));
    let tail = Curve::FastOutSlowIn.transform(((p - 0.5) / 0.5).clamp(0.0, 1.0));
    let rotation = (p * 360.0 + 216.0 * cycles) % 360.0;
    let start = tail * 270.0 + rotation;
    let end = head * 270.0 + 1.0 + rotation;
    (start as f32, end as f32)
}

/// Paints a circular indicator (WIDGETS-PROGRESS-03, -05).
struct CircularPaint {
    state: Progress,
    color: Color,
    track: Option<Color>,
    stroke_width: f32,
}

impl Paint for CircularPaint {
    fn paint(&self, cx: &mut PaintCx<'_, '_>) {
        let size = cx.size();
        let side = size.width.min(size.height);
        if side <= 0.0 || self.stroke_width <= 0.0 {
            return;
        }
        let center = Point::new(size.width / 2.0, size.height / 2.0);
        // The stroke's outer edge; strokes are measured inward.
        let radius = side / 2.0;
        let width = self.stroke_width.min(radius);
        let scene = cx.scene();
        if let Some(track) = self.track {
            scene.stroke(circle(center, radius), width, track);
        }
        let (start, end) = match self.state {
            Progress::Determinate(value) => (0.0, (value * 360.0) as f32),
            Progress::Indeterminate(elapsed) => spinner_arc(elapsed),
        };
        let sweep = end - start;
        if sweep <= 0.0 {
            return;
        }
        if sweep >= 360.0 {
            scene.stroke(circle(center, radius), width, self.color);
            return;
        }
        // Pieces of at most 90°, each the ring inside two half-plane clips (the Scene has no
        // arc command).
        let reach = radius + 1.0;
        let ring = circle(Point::new(0.0, 0.0), radius);
        // Each piece but the last reaches 1.5 px (at the outer edge) into the next, so the
        // anti-aliased clip edges at a joint don't leave a seam.
        let overlap = (1.5 / radius).to_degrees();
        let mut from = start;
        while from < end {
            let to = (from + 90.0).min(end);
            let reach_to = if to < end {
                (to + overlap).min(end)
            } else {
                to
            };
            // Rotated by `from`, the ray at `from` points up: clockwise of it is x ≥ 0.
            scene.push_transform(
                Affine::translate(Vec2::new(center.x, center.y))
                    * Affine::rotate(from * PI / 180.0),
            );
            scene.push_clip(Clip::Rect(Rect::from_ltrb(0.0, -reach, reach, reach)));
            // Rotated on by the piece's sweep: counterclockwise of the ray at `to` is x ≤ 0.
            scene.push_transform(Affine::rotate((reach_to - from) * PI / 180.0));
            scene.push_clip(Clip::Rect(Rect::from_ltrb(-reach, -reach, 0.0, reach)));
            scene.stroke(ring, width, self.color);
            scene.pop();
            scene.pop();
            scene.pop();
            scene.pop();
            from = to;
        }
    }
}
