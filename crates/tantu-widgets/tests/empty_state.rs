//! Tests for `docs/specs/widgets/empty-state.md`, rules WIDGETS-EMPTY-01..03.

use std::cell::Cell;
use std::rc::Rc;

use tantu_test::{Finder, WidgetTester, accesskit};
use tantu_theme::Theme;
use tantu_view::core::{Color, Rect};
use tantu_view::scene::Command;
use tantu_view::{Keyed, View};
use tantu_widgets::{Button, Center, EmptyState, Icons};

fn window(width: f32, height: f32, view: impl View + 'static) -> WidgetTester {
    let view = Cell::new(Some(view));
    WidgetTester::with_size(width, height, move || view.take().expect("built once"))
}

fn inbox(pressed: Rc<Cell<u32>>) -> EmptyState {
    EmptyState::new("No messages")
        .icon(Icons::INBOX)
        .description("Messages you receive will show up here.")
        .action(Keyed::new(
            "compose",
            Button::new("Compose").on_press(move || pressed.set(pressed.get() + 1)),
        ))
}

/// Every filled rectangle in `color`, in the painter's coordinates.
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

fn glyphs_in(t: &WidgetTester, color: Color) -> usize {
    t.frame()
        .scene
        .entries()
        .iter()
        .filter(|e| matches!(&e.command, Command::GlyphRun(run) if run.color == color))
        .count()
}

/// The text nodes' labels, in tree order.
fn texts(t: &mut WidgetTester) -> Vec<String> {
    let tree = t.a11y_tree();
    let mut order: Vec<(u64, String)> = tree
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == accesskit::Role::Label)
        .filter_map(|(id, n)| n.label().map(|l| (id.0, l.to_owned())))
        .collect();
    order.sort();
    order.into_iter().map(|(_, l)| l).collect()
}

#[test]
fn widgets_empty_01_layout() {
    let t = window(
        800.0,
        600.0,
        Center::new().child(Keyed::new("e", inbox(Rc::default()))),
    );
    let outer = t.rect(t.find(&Finder::key("e")));
    assert!(outer.width() <= 360.0 + 48.0, "{outer:?}");
    assert!((outer.center().x - 400.0).abs() < 0.5);
    let title = t.rect(t.find(&Finder::text("No messages")));
    let description = t.rect(t.find(&Finder::text("Messages you receive will show up here.")));
    let action = t.rect(t.find(&Finder::key("compose")));
    for rect in [title, description, action] {
        assert!(
            (rect.center().x - outer.center().x).abs() < 0.5,
            "{rect:?} centred in {outer:?}"
        );
    }
    assert_eq!(outer.top + 24.0 + 80.0 + 16.0, title.top);
    assert_eq!(title.bottom + 8.0, description.top);
    assert_eq!(description.bottom + 24.0, action.top);
    assert_eq!(action.bottom + 24.0, outer.bottom);
}

#[test]
fn widgets_empty_02_look_and_golden() {
    let mut t = window(480.0, 360.0, Center::new().child(inbox(Rc::default())));
    let light = Theme::light().colors;
    let circle = fills(&t, light.surface_container_highest);
    assert_eq!(circle.len(), 1);
    assert_eq!((circle[0].width(), circle[0].height()), (80.0, 80.0));
    assert!(
        glyphs_in(&t, light.on_surface_variant) >= 2,
        "the icon and the description"
    );
    assert!(glyphs_in(&t, light.on_surface) >= 1, "the title");
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/empty-light.png"
    ));
    t.enter(|| t.theme().set(Theme::dark()));
    t.pump();
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/empty-dark.png"
    ));
}

#[test]
fn widgets_empty_03_actions_and_text() {
    let pressed = Rc::new(Cell::new(0));
    let mut t = window(800.0, 600.0, Center::new().child(inbox(pressed.clone())));
    t.tap(&Finder::key("compose"));
    t.pump();
    assert_eq!(pressed.get(), 1);
    let texts = texts(&mut t);
    let title = texts.iter().position(|l| l == "No messages");
    let description = texts
        .iter()
        .position(|l| l == "Messages you receive will show up here.");
    assert!(title.is_some() && description.is_some(), "{texts:?}");
    assert!(title < description, "the title first: {texts:?}");
}
