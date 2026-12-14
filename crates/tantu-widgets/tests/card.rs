//! Tests for `docs/specs/widgets/card.md`, rules WIDGETS-CARD-01..04.

use std::cell::Cell;
use std::rc::Rc;

use tantu_test::{Finder, WidgetTester, accesskit};
use tantu_theme::Theme;
use tantu_view::core::{Color, EdgeInsets, Point};
use tantu_view::layout::{CrossAxisAlignment, MainAxisSize};
use tantu_view::scene::Command;
use tantu_view::{
    ElementId, Keyed, LogicalKey, Modifiers, NamedKey, PointerButton, PointerEvent, PointerKind,
    View,
};
use tantu_widgets::{Card, Column, Padding, Row, SizedBox, Text};

fn window(width: f32, height: f32, view: impl View + 'static) -> WidgetTester {
    let view = Cell::new(Some(view));
    WidgetTester::with_size(width, height, move || view.take().expect("built once"))
}

fn top_left(view: impl View + 'static) -> impl View {
    Column::new()
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .child(Row::new().main_axis_size(MainAxisSize::Min).child(view))
}

fn boxed() -> SizedBox {
    SizedBox::new(100.0, 60.0)
}

fn shadows(t: &WidgetTester) -> usize {
    t.frame()
        .scene
        .entries()
        .iter()
        .filter(|e| matches!(e.command, Command::BoxShadow(_)))
        .count()
}

fn fill_colors(t: &WidgetTester) -> Vec<Color> {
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

fn strokes(t: &WidgetTester) -> Vec<(Color, f32)> {
    t.frame()
        .scene
        .entries()
        .iter()
        .filter_map(|e| match e.command {
            Command::Stroke { color, width, .. } => Some((color, width)),
            _ => None,
        })
        .collect()
}

fn at(t: &mut WidgetTester, kind: PointerKind, position: Point) {
    t.pointer(PointerEvent {
        kind,
        position,
        modifiers: Default::default(),
    });
    t.pump();
}

fn focused(t: &mut WidgetTester) -> Option<ElementId> {
    ElementId::from_raw(t.a11y_tree().focus.0)
}

#[test]
fn widgets_card_01_size_and_margin() {
    let t = window(
        400.0,
        300.0,
        top_left(Keyed::new("c", Card::new().child(boxed()))),
    );
    let rect = t.rect(t.find(&Finder::key("c")));
    assert_eq!((rect.width(), rect.height()), (108.0, 68.0));
    let t = window(
        400.0,
        300.0,
        top_left(Keyed::new(
            "c",
            Card::new().margin(EdgeInsets::all(10.0)).child(boxed()),
        )),
    );
    let rect = t.rect(t.find(&Finder::key("c")));
    assert_eq!((rect.width(), rect.height()), (120.0, 80.0));
    let t = window(400.0, 300.0, top_left(Keyed::new("c", Card::new())));
    let rect = t.rect(t.find(&Finder::key("c")));
    assert_eq!((rect.width(), rect.height()), (8.0, 8.0));
}

#[test]
fn widgets_card_02_variants_and_golden() {
    let light = Theme::light().colors;
    let t = window(400.0, 300.0, top_left(Card::new().child(boxed())));
    assert_eq!(shadows(&t), 2, "the elevated card's level-1 shadow");
    assert!(fill_colors(&t).contains(&light.surface));
    let t = window(400.0, 300.0, top_left(Card::filled().child(boxed())));
    assert_eq!(shadows(&t), 0);
    assert!(fill_colors(&t).contains(&light.surface_container_highest));
    let t = window(400.0, 300.0, top_left(Card::outlined().child(boxed())));
    assert_eq!(shadows(&t), 0);
    assert!(strokes(&t).contains(&(light.outline_variant, 1.0)));
    let content =
        |name: &str| Padding::new(EdgeInsets::all(16.0)).child(Text::new(name.to_owned()));
    let mut t = window(
        420.0,
        120.0,
        Padding::new(EdgeInsets::all(12.0)).child(
            Row::new()
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(8.0)
                .child(Card::new().child(content("Elevated")))
                .child(Card::filled().child(content("Filled")))
                .child(Card::outlined().child(content("Outlined"))),
        ),
    );
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/card-light.png"
    ));
    t.enter(|| t.theme().set(Theme::dark()));
    t.pump();
    let dark = Theme::dark().colors;
    assert!(fill_colors(&t).contains(&dark.surface_container_highest));
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/card-dark.png"
    ));
}

#[test]
fn widgets_card_03_static_card() {
    let tapped = Rc::new(Cell::new(0));
    let mut t = {
        let tapped = tapped.clone();
        window(
            400.0,
            300.0,
            top_left(Card::new().child(Keyed::new(
                "inner",
                tantu_widgets::Button::new("Inner").on_press(move || tapped.set(tapped.get() + 1)),
            ))),
        )
    };
    t.tap(&Finder::key("inner"));
    assert_eq!(tapped.get(), 1, "presses reach the content");
    t.press_key(LogicalKey::Named(NamedKey::Tab), Modifiers::default());
    t.pump();
    let tree = t.a11y_tree();
    let focus = tree.nodes.iter().find(|(id, _)| *id == tree.focus);
    assert_eq!(
        focus.map(|(_, n)| n.label()),
        Some(Some("Inner")),
        "Tab lands on the content, not the card"
    );
    assert!(
        !tree
            .nodes
            .iter()
            .any(|(_, n)| n.role() == accesskit::Role::Group)
    );
    let mut t = window(
        400.0,
        300.0,
        top_left(Card::new().semantics_label("Profile").child(boxed())),
    );
    let tree = t.a11y_tree();
    assert!(
        tree.nodes
            .iter()
            .any(|(_, n)| n.role() == accesskit::Role::Group && n.label() == Some("Profile"))
    );
}

#[test]
fn widgets_card_04_pressable_card() {
    let pressed = Rc::new(Cell::new(0));
    let mut t = {
        let pressed = pressed.clone();
        window(
            400.0,
            300.0,
            top_left(Keyed::new(
                "c",
                Card::outlined()
                    .semantics_label("Open report")
                    .on_press(move || pressed.set(pressed.get() + 1))
                    .child(boxed()),
            )),
        )
    };
    let tree = t.a11y_tree();
    let (button, _) = tree
        .nodes
        .iter()
        .find(|(_, n)| n.role() == accesskit::Role::Button && n.label() == Some("Open report"))
        .expect("a Button node");
    let button = ElementId::from_raw(button.0).expect("an element id");
    let center = t.rect(t.find(&Finder::key("c"))).center();
    let before = fill_colors(&t).len();
    at(&mut t, PointerKind::Move, center);
    assert!(fill_colors(&t).len() > before, "the hover state layer");
    at(&mut t, PointerKind::Down(PointerButton::Primary), center);
    at(&mut t, PointerKind::Up(PointerButton::Primary), center);
    assert_eq!(pressed.get(), 1);
    t.press_key(LogicalKey::Named(NamedKey::Tab), Modifiers::default());
    t.pump();
    assert_eq!(focused(&mut t), Some(button));
    let primary = Theme::light().colors.primary;
    assert!(
        strokes(&t).iter().any(|(c, _)| *c == primary),
        "the focus outline"
    );
    t.press_key(LogicalKey::Character(" ".into()), Modifiers::default());
    t.press_key(LogicalKey::Named(NamedKey::Enter), Modifiers::default());
    t.pump();
    assert_eq!(pressed.get(), 3);
}
