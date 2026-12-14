//! Tests for `docs/specs/widgets/skeleton.md`, rules WIDGETS-SKELETON-01..05.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use tantu_test::{Finder, WidgetTester};
use tantu_theme::Theme;
use tantu_view::core::{Color, Rect};
use tantu_view::layout::{CrossAxisAlignment, MainAxisSize};
use tantu_view::reactive::{Signal, signal};
use tantu_view::scene::{Command, RoundedRect};
use tantu_view::{Curve, Keyed, Show, View};
use tantu_widgets::{Center, Column, Row, Skeleton, Text};

const GREY: Color = Color::from_argb32(0xFFE6_E0E9);

fn window(width: f32, height: f32, view: impl View + 'static) -> WidgetTester {
    let view = Cell::new(Some(view));
    WidgetTester::with_size(width, height, move || view.take().expect("built once"))
}

/// Every fill whose color is `color` at any alpha, with that alpha.
fn fills(t: &WidgetTester, color: Color) -> Vec<(RoundedRect, f32)> {
    t.frame()
        .scene
        .entries()
        .iter()
        .filter_map(|e| match e.command {
            Command::Fill { shape, color: c } if c.with_alpha(1.0) == color => Some((shape, c.a)),
            _ => None,
        })
        .collect()
}

fn golden(t: &mut WidgetTester, name: &str) {
    t.matches_golden(format!(
        "{}/tests/goldens/{name}.png",
        env!("CARGO_MANIFEST_DIR")
    ));
}

#[test]
fn widgets_skeleton_01_sizes() {
    let size = |view: Skeleton, row: bool| {
        let keyed = Keyed::new("s", view);
        let t = if row {
            window(300.0, 200.0, Row::new().child(keyed))
        } else {
            window(300.0, 200.0, Column::new().child(keyed))
        };
        let rect = t.rect(t.find(&Finder::key("s")));
        (rect.width(), rect.height())
    };
    assert_eq!(size(Skeleton::new(), false), (300.0, 16.0));
    assert_eq!(size(Skeleton::new(), true), (200.0, 16.0));
    assert_eq!(
        size(Skeleton::new().width(80.0).height(12.0), false),
        (80.0, 12.0)
    );
    assert_eq!(size(Skeleton::circle(40.0), false), (40.0, 40.0));
    assert_eq!(
        size(Skeleton::circle(40.0).height(24.0), true),
        (24.0, 24.0)
    );
}

#[test]
fn widgets_skeleton_02_paint() {
    let t = window(
        300.0,
        200.0,
        Column::new().child(Skeleton::new().animate(false)),
    );
    let all = fills(&t, GREY);
    assert_eq!(all.len(), 1);
    let (shape, alpha) = all[0];
    assert_eq!(shape.rect, Rect::from_ltrb(0.0, 0.0, 300.0, 16.0));
    assert_eq!(shape.radii.top_left, 4.0);
    assert_eq!(alpha, 1.0);
    // The radius is limited to half the shorter side; a circle is fully round.
    let t = window(
        300.0,
        200.0,
        Column::new()
            .child(
                Skeleton::new()
                    .height(10.0)
                    .border_radius(20.0)
                    .animate(false),
            )
            .child(Skeleton::circle(30.0).animate(false)),
    );
    let all = fills(&t, GREY);
    assert_eq!(all[0].0.radii.top_left, 5.0);
    assert_eq!(all[1].0.radii.top_left, 15.0);
    let scene = || {
        Center::new().child(
            Row::new()
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0)
                .child(Skeleton::circle(40.0).animate(false))
                .child(
                    Column::new()
                        .main_axis_size(MainAxisSize::Min)
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .spacing(8.0)
                        .child(Skeleton::new().width(140.0).animate(false))
                        .child(Skeleton::new().width(90.0).height(12.0).animate(false)),
                ),
        )
    };
    let mut t = window(240.0, 80.0, scene());
    golden(&mut t, "skeleton-light");
    t.enter(|| t.theme().set(Theme::dark()));
    t.pump();
    golden(&mut t, "skeleton-dark");
}

#[test]
fn widgets_skeleton_03_pulse() {
    let mut t = window(300.0, 200.0, Column::new().child(Skeleton::new()));
    let alpha = |t: &WidgetTester| fills(t, GREY)[0].1;
    assert_eq!(alpha(&t), 1.0);
    let mut now = 0u64;
    for ms in [250u64, 500, 1000, 1500, 2000, 2250] {
        t.advance(Duration::from_millis(ms - now));
        now = ms;
        let p = (ms % 2000) as f64 / 2000.0;
        let x = if p < 0.5 { 2.0 * p } else { 2.0 - 2.0 * p };
        let expected = (1.0 - 0.5 * Curve::Cubic(0.4, 0.0, 0.6, 1.0).transform(x)) as f32;
        assert!(
            (alpha(&t) - expected).abs() < 1e-3,
            "at {ms} ms: {} vs {expected}",
            alpha(&t)
        );
    }
    assert!(t.pump(), "a frame is pending while it pulses");
}

#[test]
fn widgets_skeleton_04_animate_switch_and_removal() {
    type Signals = (Signal<bool>, Signal<bool>);
    let out: Rc<Cell<Option<Signals>>> = Rc::default();
    let mut t = {
        let out = out.clone();
        WidgetTester::with_size(300.0, 200.0, move || {
            let (animate, visible) = (signal(false), signal(true));
            out.set(Some((animate, visible)));
            Column::new().child(Show::new(
                move || visible.get(),
                move || Skeleton::new().animate(move || animate.get()),
            ))
        })
    };
    let (animate, visible) = out.get().expect("built");
    t.pump();
    assert!(!t.pump(), "a still skeleton requests no frames");
    assert_eq!(fills(&t, GREY)[0].1, 1.0);
    t.enter(|| animate.set(true));
    t.advance(Duration::from_millis(1000));
    assert!(fills(&t, GREY)[0].1 < 0.6, "pulsing");
    t.enter(|| animate.set(false));
    t.pump();
    t.pump();
    assert_eq!(fills(&t, GREY)[0].1, 1.0, "still again, at full strength");
    assert!(!t.pump());
    t.enter(|| animate.set(true));
    t.advance(Duration::from_millis(100));
    t.enter(|| visible.set(false));
    t.pump();
    t.pump();
    assert!(!t.pump(), "removed: its ticker stopped");
}

#[test]
fn widgets_skeleton_05_semantics() {
    let mut t = window(
        300.0,
        200.0,
        Column::new()
            .child(Skeleton::new())
            .child(Skeleton::new().semantics_label("Loading contacts"))
            .child(Text::new("x")),
    );
    let tree = t.a11y_tree();
    let skeletons: Vec<_> = tree
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == tantu_test::accesskit::Role::ProgressIndicator)
        .collect();
    assert_eq!(skeletons.len(), 1, "only the labeled one has a node");
    let node = &skeletons[0].1;
    assert_eq!(node.label(), Some("Loading contacts"));
    assert_eq!(node.numeric_value(), None);
    assert_eq!(node.value(), None);
}
