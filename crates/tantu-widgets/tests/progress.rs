//! Tests for `docs/specs/widgets/progress.md`, rules WIDGETS-PROGRESS-01..07.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use tantu_test::{Finder, WidgetTester, accesskit};
use tantu_view::core::{Color, Rect};
use tantu_view::layout::TextDirection;
use tantu_view::reactive::{Signal, signal};
use tantu_view::scene::Command;
use tantu_view::{Curve, Keyed, Show, View};
use tantu_widgets::{
    Center, CircularProgressIndicator, Column, Directionality, LinearProgressIndicator, Row,
    SizedBox,
};

const PRIMARY: Color = Color::from_argb32(0xFF67_50A4);
const TRACK: Color = Color::from_argb32(0xFFE6_E0E9);

/// A `width` × `height` window showing `view`.
fn window(width: f32, height: f32, view: impl View + 'static) -> WidgetTester {
    let view = std::cell::Cell::new(Some(view));
    WidgetTester::with_size(width, height, move || view.take().expect("built once"))
}

/// Every filled rectangle in `color` in the last frame, in the painter's coordinates.
fn fills(t: &WidgetTester, color: Color) -> Vec<Rect> {
    t.frame()
        .scene
        .entries()
        .iter()
        .filter_map(|e| match e.command {
            Command::Fill { shape, color: c } if c == color => Some(shape.rect),
            _ => None,
        })
        .collect()
}

/// How many strokes in `color` the last frame has.
fn strokes(t: &WidgetTester, color: Color) -> usize {
    t.frame()
        .scene
        .entries()
        .iter()
        .filter(|e| matches!(e.command, Command::Stroke { color: c, .. } if c == color))
        .count()
}

fn clips(t: &WidgetTester) -> usize {
    t.frame()
        .scene
        .entries()
        .iter()
        .filter(|e| matches!(e.command, Command::PushClip(_)))
        .count()
}

fn close(a: Rect, b: Rect) -> bool {
    (a.left - b.left).abs() < 0.01
        && (a.top - b.top).abs() < 0.01
        && (a.right - b.right).abs() < 0.01
        && (a.bottom - b.bottom).abs() < 0.01
}

fn golden(t: &mut WidgetTester, name: &str) {
    t.matches_golden(format!(
        "{}/tests/goldens/{name}.png",
        env!("CARGO_MANIFEST_DIR")
    ));
}

#[test]
fn widgets_progress_01_sizes() {
    let t = window(
        300.0,
        200.0,
        Column::new().child(Keyed::new("p", LinearProgressIndicator::new().value(0.5))),
    );
    assert_eq!(
        t.rect(t.find(&Finder::key("p"))),
        Rect::from_ltrb(0.0, 0.0, 300.0, 4.0)
    );
    let t = window(
        300.0,
        200.0,
        Column::new().child(Keyed::new(
            "p",
            LinearProgressIndicator::new().value(0.5).min_height(8.0),
        )),
    );
    assert_eq!(t.rect(t.find(&Finder::key("p"))).height(), 8.0);
    // In an unbounded width (a row) it is 200 wide.
    let t = window(
        300.0,
        200.0,
        Row::new().child(Keyed::new("p", LinearProgressIndicator::new().value(0.5))),
    );
    assert_eq!(t.rect(t.find(&Finder::key("p"))).width(), 200.0);
    // The circular one is at least 36 × 36, and fills larger constraints.
    let t = window(
        300.0,
        200.0,
        Center::new().child(Keyed::new("c", CircularProgressIndicator::new().value(0.5))),
    );
    let rect = t.rect(t.find(&Finder::key("c")));
    assert_eq!((rect.width(), rect.height()), (36.0, 36.0));
    let t = window(
        300.0,
        200.0,
        Center::new().child(
            SizedBox::new(60.0, 60.0)
                .child(Keyed::new("c", CircularProgressIndicator::new().value(0.5))),
        ),
    );
    let rect = t.rect(t.find(&Finder::key("c")));
    assert_eq!((rect.width(), rect.height()), (60.0, 60.0));
}

#[test]
fn widgets_progress_02_determinate_linear() {
    let bar = |value: f64| {
        let t = window(
            300.0,
            200.0,
            Column::new().child(LinearProgressIndicator::new().value(value)),
        );
        (fills(&t, TRACK), fills(&t, PRIMARY))
    };
    let track = vec![Rect::from_ltrb(0.0, 0.0, 300.0, 4.0)];
    assert_eq!(
        bar(0.25),
        (track.clone(), vec![Rect::from_ltrb(0.0, 0.0, 75.0, 4.0)])
    );
    assert_eq!(bar(0.0), (track.clone(), vec![]));
    assert_eq!(bar(f64::NAN), (track.clone(), vec![]));
    assert_eq!(
        bar(1.0),
        (track.clone(), vec![Rect::from_ltrb(0.0, 0.0, 300.0, 4.0)])
    );
    assert_eq!(
        bar(1.5),
        (track.clone(), vec![Rect::from_ltrb(0.0, 0.0, 300.0, 4.0)])
    );
    // Right to left: the bar grows from the right.
    let t = window(
        300.0,
        200.0,
        Directionality::new(
            TextDirection::Rtl,
            Column::new().child(LinearProgressIndicator::new().value(0.25)),
        ),
    );
    assert_eq!(
        fills(&t, PRIMARY),
        vec![Rect::from_ltrb(225.0, 0.0, 300.0, 4.0)]
    );
    // Colors, height and radius, against a golden.
    let mut t = window(
        240.0,
        60.0,
        Column::new()
            .spacing(8.0)
            .child(LinearProgressIndicator::new().value(0.25))
            .child(
                LinearProgressIndicator::new()
                    .value(0.6)
                    .min_height(10.0)
                    .border_radius(5.0)
                    .color(Color::from_rgb8(0, 120, 80))
                    .background_color(Color::from_rgb8(210, 235, 220)),
            )
            .child(Directionality::new(
                TextDirection::Rtl,
                LinearProgressIndicator::new().value(0.4),
            )),
    );
    golden(&mut t, "progress-linear");
}

#[test]
fn widgets_progress_03_determinate_circular() {
    let at = |value: f64| {
        window(
            100.0,
            100.0,
            Center::new().child(CircularProgressIndicator::new().value(value)),
        )
    };
    let t = at(0.0);
    assert_eq!(strokes(&t, PRIMARY), 0);
    let t = at(1.0);
    assert_eq!(strokes(&t, PRIMARY), 1);
    assert_eq!(clips(&t), 0, "a full ring needs no clip");
    let t = at(0.3);
    assert!(strokes(&t, PRIMARY) >= 1);
    let mut t = window(
        200.0,
        60.0,
        Row::new()
            .spacing(8.0)
            .child(CircularProgressIndicator::new().value(0.1))
            .child(CircularProgressIndicator::new().value(0.3))
            .child(
                CircularProgressIndicator::new()
                    .value(0.6)
                    .track_color(TRACK),
            )
            .child(
                CircularProgressIndicator::new()
                    .value(0.9)
                    .stroke_width(6.0)
                    .color(Color::from_rgb8(0, 120, 80)),
            ),
    );
    golden(&mut t, "progress-circular");
}

/// `curve` over the part of `t` (ms) between `start` and `end`.
fn interval(t: f64, start: f64, end: f64, curve: Curve) -> f64 {
    curve.transform(((t - start) / (end - start)).clamp(0.0, 1.0))
}

#[test]
fn widgets_progress_04_indeterminate_linear() {
    let mut t = window(
        300.0,
        200.0,
        Column::new().child(LinearProgressIndicator::new()),
    );
    assert_eq!(
        fills(&t, TRACK),
        vec![Rect::from_ltrb(0.0, 0.0, 300.0, 4.0)]
    );
    assert_eq!(fills(&t, PRIMARY), vec![], "nothing but the track at 0 ms");
    t.advance(Duration::from_millis(500));
    let head = interval(500.0, 0.0, 750.0, Curve::Cubic(0.2, 0.0, 0.8, 1.0));
    let tail = interval(500.0, 333.0, 1083.0, Curve::Cubic(0.4, 0.0, 1.0, 1.0));
    let expected = Rect::from_ltrb((300.0 * tail) as f32, 0.0, (300.0 * head) as f32, 4.0);
    let bars = fills(&t, PRIMARY);
    assert!(
        bars.len() == 1 && close(bars[0], expected),
        "{bars:?}, expected {expected:?}"
    );
    assert!(t.pump(), "a frame is pending while it shows");
    t.advance(Duration::from_millis(1300));
    assert_eq!(
        fills(&t, PRIMARY),
        vec![],
        "nothing but the track at 1 800 ms"
    );
}

#[test]
fn widgets_progress_05_indeterminate_circular() {
    let mut t = window(
        100.0,
        100.0,
        Center::new().child(CircularProgressIndicator::new()),
    );
    assert!(strokes(&t, PRIMARY) >= 1, "the arc never vanishes");
    let first = t.frame().scene.clone();
    t.advance(Duration::from_millis(300));
    assert!(strokes(&t, PRIMARY) >= 1);
    assert!(t.frame().scene != first, "it moves");
    golden(&mut t, "progress-spinner");
    let at_300 = t.frame().scene.clone();
    t.advance(Duration::from_millis(1333));
    assert!(
        t.frame().scene != at_300,
        "a cycle later the arc starts somewhere else"
    );
}

#[test]
fn widgets_progress_06_animation_follows_the_value() {
    type Signals = (Signal<Option<f64>>, Signal<bool>);
    let out: Rc<Cell<Option<Signals>>> = Rc::default();
    let mut t = {
        let out = out.clone();
        WidgetTester::with_size(300.0, 200.0, move || {
            let (value, visible) = (signal(Some(0.5)), signal(true));
            out.set(Some((value, visible)));
            Column::new().child(Show::new(
                move || visible.get(),
                move || LinearProgressIndicator::new().value(move || value.get()),
            ))
        })
    };
    let (value, visible) = out.get().expect("built");
    t.pump();
    assert!(!t.pump(), "a determinate bar requests no frames");
    t.enter(|| value.set(None));
    t.advance(Duration::from_millis(300));
    let a = fills(&t, PRIMARY);
    t.advance(Duration::from_millis(300));
    assert_ne!(fills(&t, PRIMARY), a, "indeterminate: it animates");
    t.enter(|| value.set(Some(0.5)));
    t.pump();
    t.pump();
    assert!(!t.pump(), "determinate again: no frames");
    t.enter(|| value.set(None));
    t.advance(Duration::from_millis(100));
    t.enter(|| visible.set(false));
    t.pump();
    t.pump();
    assert!(!t.pump(), "removed: its ticker stopped");
}

#[test]
fn widgets_progress_07_semantics() {
    let mut t = window(
        300.0,
        200.0,
        Column::new()
            .child(
                LinearProgressIndicator::new()
                    .value(0.25)
                    .semantics_label("Upload"),
            )
            .child(CircularProgressIndicator::new().semantics_label("Loading")),
    );
    let tree = t.a11y_tree();
    let node = |name: &str| {
        tree.nodes
            .iter()
            .find(|(_, n)| n.label() == Some(name))
            .map(|(_, n)| n.clone())
            .unwrap_or_else(|| panic!("no node {name}"))
    };
    let upload = node("Upload");
    assert_eq!(upload.role(), accesskit::Role::ProgressIndicator);
    assert_eq!(upload.numeric_value(), Some(0.25));
    assert_eq!(upload.max_numeric_value(), Some(1.0));
    assert_eq!(upload.value(), Some("25 %"));
    let loading = node("Loading");
    assert_eq!(loading.role(), accesskit::Role::ProgressIndicator);
    assert_eq!(loading.numeric_value(), None);
    assert_eq!(loading.value(), None);
}
