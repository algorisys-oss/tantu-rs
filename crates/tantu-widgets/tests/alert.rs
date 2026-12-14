//! Tests for `docs/specs/widgets/alert.md`, rules WIDGETS-ALERT-01..04 and
//! WIDGETS-BANNER-01..02.

use std::cell::Cell;
use std::rc::Rc;

use tantu_test::{Finder, WidgetTester, accesskit};
use tantu_theme::Theme;
use tantu_view::core::Color;
use tantu_view::layout::CrossAxisAlignment;
use tantu_view::scene::Command;
use tantu_view::{ElementId, Keyed, PointerButton, PointerEvent, PointerKind, View};
use tantu_widgets::{Alert, AlertSeverity, Banner, Column, Icons, Row};

fn window(width: f32, height: f32, view: impl View + 'static) -> WidgetTester {
    let view = Cell::new(Some(view));
    WidgetTester::with_size(width, height, move || view.take().expect("built once"))
}

fn size(t: &WidgetTester, key: &str) -> (f32, f32) {
    let rect = t.rect(t.find(&Finder::key(key)));
    (rect.width(), rect.height())
}

/// `over` at 12 % over `base`.
fn tint(base: Color, over: Color) -> Color {
    let mix = |b: f32, o: f32| b * 0.88 + o * 0.12;
    Color::new(
        mix(base.r, over.r),
        mix(base.g, over.g),
        mix(base.b, over.b),
        base.a,
    )
}

fn fills(t: &WidgetTester) -> Vec<Color> {
    t.frame()
        .scene
        .entries()
        .iter()
        .filter_map(|e| match e.command {
            Command::Fill { color, .. } => Some(color),
            _ => None,
        })
        .collect()
}

fn glyph_colors(t: &WidgetTester) -> Vec<Color> {
    t.frame()
        .scene
        .entries()
        .iter()
        .filter_map(|e| match &e.command {
            Command::GlyphRun(run) => Some(run.color),
            _ => None,
        })
        .collect()
}

fn close(a: Color, b: Color) -> bool {
    (a.r - b.r).abs() < 1e-4 && (a.g - b.g).abs() < 1e-4 && (a.b - b.b).abs() < 1e-4
}

/// The element of the accessibility node with `role` and `label`.
fn node(t: &mut WidgetTester, role: accesskit::Role, label: &str) -> (ElementId, accesskit::Node) {
    let tree = t.a11y_tree();
    let (id, node) = tree
        .nodes
        .into_iter()
        .find(|(_, n)| n.role() == role && n.label() == Some(label))
        .unwrap_or_else(|| panic!("no {role:?} {label}"));
    (ElementId::from_raw(id.0).expect("an element id"), node)
}

fn press(t: &mut WidgetTester, label: &str) {
    let (element, _) = node(t, accesskit::Role::Button, label);
    let position = t.rect(element).center();
    for kind in [
        PointerKind::Down(PointerButton::Primary),
        PointerKind::Up(PointerButton::Primary),
    ] {
        t.pointer(PointerEvent {
            kind,
            position,
            modifiers: Default::default(),
        });
    }
    t.pump();
}

fn all_severities() -> impl View {
    Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(8.0)
        .child(Alert::new("Sync is paused."))
        .child(
            Alert::new("Your changes were saved.")
                .severity(AlertSeverity::Success)
                .title("Saved"),
        )
        .child(
            Alert::new("The disk is almost full.")
                .severity(AlertSeverity::Warning)
                .action("Free space", || {}),
        )
        .child(
            Alert::new("The upload failed.")
                .severity(AlertSeverity::Error)
                .title("Error")
                .on_close(|| {}),
        )
}

#[test]
fn widgets_alert_01_layout() {
    let t = window(
        400.0,
        300.0,
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .child(Keyed::new("plain", Alert::new("Hello")))
            .child(Keyed::new("titled", Alert::new("Hello").title("Title")))
            .child(Keyed::new(
                "actions",
                Alert::new("Hello").action("Retry", || {}),
            )),
    );
    let (width, plain) = size(&t, "plain");
    assert_eq!(width, 400.0);
    assert!((52.0..80.0).contains(&plain), "{plain}");
    assert!(size(&t, "titled").1 > plain, "a title adds a line");
    assert!(size(&t, "actions").1 > plain + 8.0, "actions add a row");
    let t = window(
        800.0,
        200.0,
        Row::new().child(Keyed::new("a", Alert::new("Hello"))),
    );
    assert_eq!(size(&t, "a").0, 480.0);
}

#[test]
fn widgets_alert_02_colors_and_golden() {
    let light = Theme::light().colors;
    for (severity, base) in [
        (AlertSeverity::Info, light.primary),
        (AlertSeverity::Success, light.success),
        (AlertSeverity::Warning, light.warning),
        (AlertSeverity::Error, light.error),
    ] {
        let t = window(
            400.0,
            200.0,
            Column::new().child(Alert::new("Hello").severity(severity)),
        );
        let background = tint(light.surface, base);
        assert!(
            fills(&t).iter().any(|c| close(*c, background)),
            "{severity:?}: the tinted background"
        );
        let border = t.frame().scene.entries().iter().any(|e| {
            matches!(e.command, Command::Stroke { color, width, .. }
                if width == 1.0 && close(color, base) && (color.a - 0.5).abs() < 1e-3)
        });
        assert!(border, "{severity:?}: the border");
        assert!(
            glyph_colors(&t).iter().any(|c| close(*c, base)),
            "{severity:?}: the icon"
        );
    }
    let mut t = window(420.0, 400.0, all_severities());
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/alert-light.png"
    ));
    t.enter(|| t.theme().set(Theme::dark()));
    t.pump();
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/alert-dark.png"
    ));
}

#[test]
fn widgets_alert_03_actions_and_close() {
    let (retried, closed) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let mut t = {
        let (retried, closed) = (retried.clone(), closed.clone());
        window(
            400.0,
            200.0,
            Column::new().child(
                Alert::new("Failed")
                    .severity(AlertSeverity::Error)
                    .action("Retry", move || retried.set(retried.get() + 1))
                    .on_close(move || closed.set(closed.get() + 1)),
            ),
        )
    };
    let error = Theme::light().colors.error;
    let labels = glyph_colors(&t)
        .iter()
        .filter(|c| close(**c, error))
        .count();
    assert!(
        labels >= 2,
        "the icon and the action label are in the error color"
    );
    press(&mut t, "Retry");
    assert_eq!(retried.get(), 1);
    press(&mut t, "Close");
    assert_eq!(closed.get(), 1);
}

#[test]
fn widgets_alert_04_semantics() {
    let mut t = window(420.0, 400.0, all_severities());
    node(&mut t, accesskit::Role::Status, "Sync is paused.");
    let (_, saved) = node(&mut t, accesskit::Role::Status, "Saved");
    assert_eq!(saved.description(), Some("Your changes were saved."));
    node(&mut t, accesskit::Role::Alert, "The disk is almost full.");
    let (_, error) = node(&mut t, accesskit::Role::Alert, "Error");
    assert_eq!(error.description(), Some("The upload failed."));
}

#[test]
fn widgets_banner_01_layout_and_golden() {
    let banner = || {
        Banner::new("A new version is available.")
            .leading(Icons::SYSTEM_UPDATE)
            .action("Later", || {})
            .action("Update", || {})
    };
    let t = window(
        600.0,
        200.0,
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .child(Keyed::new("b", banner())),
    );
    let (width, height) = size(&t, "b");
    assert_eq!(width, 600.0);
    assert!(height >= 52.0);
    let light = Theme::light().colors;
    let divider = t.frame().scene.entries().iter().any(|e| {
        matches!(e.command, Command::Fill { shape, color }
            if color == light.outline_variant && shape.rect.height() == 1.0 && shape.rect.width() == 600.0)
    });
    assert!(divider, "a divider along the bottom");
    let t2 = window(800.0, 200.0, Row::new().child(Keyed::new("b", banner())));
    assert_eq!(size(&t2, "b").0, 480.0);
    let mut t = window(
        600.0,
        120.0,
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .child(banner()),
    );
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/banner.png"
    ));
}

#[test]
fn widgets_banner_02_actions_and_semantics() {
    let pressed = Rc::new(Cell::new(""));
    let mut t = {
        let (a, b) = (pressed.clone(), pressed.clone());
        window(
            600.0,
            200.0,
            Column::new()
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .child(
                    Banner::new("Offline")
                        .action("Later", move || a.set("later"))
                        .action("Retry", move || b.set("retry")),
                ),
        )
    };
    let primary = Theme::light().colors.primary;
    assert_eq!(
        glyph_colors(&t)
            .iter()
            .filter(|c| close(**c, primary))
            .count(),
        2,
        "both action labels are in primary"
    );
    press(&mut t, "Retry");
    assert_eq!(pressed.get(), "retry");
    press(&mut t, "Later");
    assert_eq!(pressed.get(), "later");
    node(&mut t, accesskit::Role::Status, "Offline");
}
