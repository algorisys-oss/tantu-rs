//! Tests for `docs/specs/examples/gallery.md`, rules GALLERY-01..11, and
//! `docs/specs/examples/kitchen-sink.md`, GALLERY-12..14.

use gallery::{SECTIONS, SINK_CARDS, gallery};
use tantu::core::{Point, Rect, Vec2};
use tantu::scene::Command;
use tantu::theme::Theme;
use tantu::view::{PointerButton, PointerEvent, PointerKind};
use tantu_test::{Finder, WidgetTester};

fn rect(tester: &WidgetTester, key: &str) -> Rect {
    tester.rect(tester.find(&Finder::key(key)))
}

fn text_of(tester: &WidgetTester, key: &str) -> String {
    let element = tester.find(&Finder::key(key));
    tester.text(element).expect("a text")
}

fn nav(section: &str) -> String {
    format!("nav-{}", section.to_lowercase().replace(' ', "-"))
}

/// Opens a section from the (scrolling) sidebar: reveals its button, then taps it.
fn go(tester: &mut WidgetTester, section: &str) {
    tester.ensure_visible(&Finder::key(nav(section)));
    tester.tap(&Finder::key(nav(section)));
}

#[test]
fn gallery_17_grid_editors() {
    use tantu::view::{LogicalKey, Modifiers, NamedKey};
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Data grid");
    t.pump();
    assert_eq!(text_of(&t, "grid-edit-error"), "Edit error: none");
    t.tap(&Finder::text("Person 2"));
    t.press_key(LogicalKey::Named(NamedKey::F(2)), Modifiers::default());
    t.pump();
    assert!(
        t.a11y_tree()
            .nodes
            .iter()
            .any(|(_, n)| n.role() == tantu_test::accesskit::Role::TextInput)
    );
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-grid-editor.png"
    ));
    for c in "Edited".chars() {
        t.press_key(
            LogicalKey::Character(c.to_string().into()),
            Modifiers::default(),
        );
    }
    t.press_key(LogicalKey::Named(NamedKey::Enter), Modifiers::default());
    t.pump();
    t.find(&Finder::text("Edited"));
    t.tap(&Finder::text("Person 3"));
    t.tap(&Finder::text("Person 3"));
    t.pump();
    t.press_key(LogicalKey::Named(NamedKey::Escape), Modifiers::default());
    t.pump();
    t.find(&Finder::text("Person 3"));
    t.press_key(LogicalKey::Named(NamedKey::End), Modifiers::default());
    t.pump();
    t.press_key(LogicalKey::Named(NamedKey::F(2)), Modifiers::default());
    t.pump();
    for c in "101".chars() {
        t.press_key(
            LogicalKey::Character(c.to_string().into()),
            Modifiers::default(),
        );
    }
    t.press_key(LogicalKey::Named(NamedKey::Enter), Modifiers::default());
    t.pump();
    assert_eq!(
        text_of(&t, "grid-edit-error"),
        "Edit error: Score must be between 0 and 100"
    );
    assert!(
        t.a11y_tree()
            .nodes
            .iter()
            .any(|(_, n)| n.role() == tantu_test::accesskit::Role::TextInput)
    );
}

#[test]
fn gallery_16_grid_selection() {
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut tester, "Data grid");
    tester.pump();
    assert_eq!(text_of(&tester, "grid-selection"), "Selection: none");
    tester.tap(&Finder::text("Person 2"));
    assert_eq!(text_of(&tester, "grid-selection"), "Selection: rows 2..2");
    tester.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-grid-row-selection.png"
    ));
    tester.tap(&Finder::key("grid-mode-range"));
    tester.pump();
    tester.tap(&Finder::text("Person 2"));
    tester.press_key(
        tantu::view::LogicalKey::Named(tantu::view::NamedKey::ArrowDown),
        tantu::view::Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    tester.press_key(
        tantu::view::LogicalKey::Named(tantu::view::NamedKey::ArrowRight),
        tantu::view::Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    assert_eq!(
        text_of(&tester, "grid-selection"),
        "Selection: (2, 1)..(3, 2)"
    );
    tester.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-grid-range-selection.png"
    ));
}

#[test]
fn gallery_01_structure_and_sections() {
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    assert_eq!(rect(&tester, "header").width(), 960.0);
    assert_eq!(rect(&tester, "sidebar").width(), 200.0);
    let content = rect(&tester, "content");
    assert_eq!((content.left, content.width()), (200.0, 760.0));
    assert_eq!(text_of(&tester, "heading"), "Buttons");
    assert_eq!(text_of(&tester, "current"), "Buttons");
    tester.find(&Finder::key("press"));
    for section in SECTIONS {
        go(&mut tester, section);
        assert_eq!(text_of(&tester, "heading"), section);
        assert_eq!(text_of(&tester, "current"), section);
        if section != "Buttons" {
            assert!(
                tester.find_all(&Finder::key("press")).is_empty(),
                "{section}"
            );
        }
    }
}

#[test]
fn gallery_02_samples_react() {
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    assert_eq!(text_of(&tester, "press-count"), "Pressed 0 times");
    tester.tap(&Finder::key("press"));
    tester.tap(&Finder::key("press"));
    assert_eq!(text_of(&tester, "press-count"), "Pressed 2 times");
    go(&mut tester, "Selection");
    assert_eq!(text_of(&tester, "checkbox-state"), "Checkbox: off");
    tester.tap(&Finder::key("checkbox"));
    assert_eq!(text_of(&tester, "checkbox-state"), "Checkbox: on");
    tester.tap(&Finder::key("switch"));
    assert_eq!(text_of(&tester, "switch-state"), "Switch: on");
    assert_eq!(text_of(&tester, "radio-state"), "Radio: a");
    tester.tap(&Finder::key("radio-c"));
    assert_eq!(text_of(&tester, "radio-state"), "Radio: c");
    assert_eq!(text_of(&tester, "slider-state"), "Slider: 50");
    tester.drag(&Finder::key("slider"), Vec2::new(1000.0, 0.0));
    assert_eq!(text_of(&tester, "slider-state"), "Slider: 100");
}

#[test]
fn gallery_03_text_field_and_list() {
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut tester, "Text field");
    assert_eq!(text_of(&tester, "echo"), "You typed: ");
    tester.enter_text(&Finder::key("field"), "hi");
    assert_eq!(text_of(&tester, "echo"), "You typed: hi");
    go(&mut tester, "Lists");
    tester.pump();
    tester.find(&Finder::text("Row 0"));
    tester.scroll(&Finder::key("list"), Vec2::new(0.0, 3200.0));
    // Wheel steps animate (WIDGETS-SCROLL-07): wait the step out.
    tester.advance(std::time::Duration::from_millis(150));
    tester.pump();
    assert!(tester.find_all(&Finder::text("Row 0")).is_empty());
    tester.find(&Finder::text("Row 100"));
}

#[test]
fn gallery_04_goldens() {
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    tester.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-buttons.png"
    ));
    go(&mut tester, "Selection");
    tester.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-selection.png"
    ));
}

#[test]
fn gallery_05_dark_mode() {
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    let fill_of = |tester: &WidgetTester, key: &str| {
        let element = tester.find(&Finder::key(key));
        tester
            .frame()
            .entries_for(element)
            .find_map(|e| match e.command {
                Command::Fill { color, .. } => Some(color),
                _ => None,
            })
            .expect("a fill")
    };
    assert_eq!(fill_of(&tester, "press"), Theme::light().colors.primary);
    tester.tap(&Finder::key("dark"));
    assert_eq!(fill_of(&tester, "press"), Theme::dark().colors.primary);
    tester.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-dark.png"
    ));
    tester.tap(&Finder::key("dark"));
    assert_eq!(fill_of(&tester, "press"), Theme::light().colors.primary);
}

#[test]
fn gallery_06_animation_section() {
    use std::time::Duration;
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut tester, "Animation");
    assert_eq!(rect(&tester, "box").width(), 100.0);
    let dot_before = rect(&tester, "dot");
    tester.tap(&Finder::key("grow"));
    tester.advance(Duration::from_millis(150));
    assert_eq!(rect(&tester, "box").width(), 150.0);
    assert_ne!(rect(&tester, "dot"), dot_before, "the dot keeps moving");
    tester.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-animation.png"
    ));
    tester.advance(Duration::from_millis(150));
    assert_eq!(rect(&tester, "box").width(), 200.0);
    tester.tap(&Finder::key("grow"));
    tester.advance(Duration::from_millis(300));
    assert_eq!(rect(&tester, "box").width(), 100.0);
}

#[test]
fn gallery_07_switcher() {
    use std::time::Duration;
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut tester, "Animation");
    tester.find(&Finder::key("switcher"));
    assert!(!tester.find_all(&Finder::text("One")).is_empty());
    assert!(tester.find_all(&Finder::text("Two")).is_empty());
    tester.tap(&Finder::key("next"));
    tester.advance(Duration::from_millis(150));
    assert!(!tester.find_all(&Finder::text("One")).is_empty());
    assert!(!tester.find_all(&Finder::text("Two")).is_empty());
    let half = tester
        .frame()
        .scene
        .entries()
        .iter()
        .filter(|e| matches!(e.command, tantu::scene::Command::PushLayer(l) if (l.opacity - 0.5).abs() < 1e-3))
        .count();
    assert_eq!(half, 2);
    tester.advance(Duration::from_millis(150));
    assert!(tester.find_all(&Finder::text("One")).is_empty());
    assert!(!tester.find_all(&Finder::text("Two")).is_empty());
}

#[test]
fn gallery_08_contacts_list() {
    use tantu::view::{LogicalKey, Modifiers, NamedKey};
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut tester, "Lists");
    tester.pump();
    tester.find(&Finder::key("contacts"));
    assert_eq!(text_of(&tester, "selected"), "Selected: none");
    tester.find(&Finder::text("Group 0"));
    tester.tap(&Finder::text("Contact 1"));
    assert_eq!(text_of(&tester, "selected"), "Selected: 1");
    tester.press_key(LogicalKey::Named(NamedKey::ArrowDown), Modifiers::default());
    assert_eq!(text_of(&tester, "selected"), "Selected: 2");
    tester.press_key(LogicalKey::Named(NamedKey::End), Modifiers::default());
    assert_eq!(text_of(&tester, "selected"), "Selected: 199");
    tester.find(&Finder::text("Contact 199"));
    assert!(
        tester.find_all(&Finder::text("Contact 1")).is_empty(),
        "scrolled away"
    );
}

#[test]
fn gallery_09_every_sample_has_a_node() {
    use tantu::view::SemanticsAction;
    use tantu_test::accesskit::Role;
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    let role_of = |tester: &mut WidgetTester, key: &str| {
        let id = tester.find(&Finder::key(key));
        let update = tester.a11y_tree();
        update
            .nodes
            .iter()
            .find(|(n, _)| *n == tantu_test::accesskit::NodeId(id.to_raw()))
            .map(|(_, n)| (n.role(), n.label().map(str::to_owned)))
            .unwrap_or_else(|| panic!("no node for {key}"))
    };
    assert_eq!(
        role_of(&mut tester, "press"),
        (Role::Button, Some("Press me".to_owned()))
    );
    assert_eq!(role_of(&mut tester, "icon-button").0, Role::Button);
    go(&mut tester, "Selection");
    assert_eq!(role_of(&mut tester, "checkbox").0, Role::CheckBox);
    assert_eq!(role_of(&mut tester, "switch").0, Role::Switch);
    assert_eq!(role_of(&mut tester, "radio-a").0, Role::RadioButton);
    assert_eq!(role_of(&mut tester, "slider").0, Role::Slider);
    go(&mut tester, "Text field");
    assert_eq!(role_of(&mut tester, "field").0, Role::TextInput);
    assert_eq!(role_of(&mut tester, "notes").0, Role::MultilineTextInput);
    go(&mut tester, "Lists");
    assert_eq!(role_of(&mut tester, "list").0, Role::List);
    let update = tester.a11y_tree();
    assert!(update.nodes.iter().any(|(_, n)| n.role() == Role::ListItem));
    go(&mut tester, "Media");
    assert_eq!(role_of(&mut tester, "image").0, Role::Image);
    go(&mut tester, "Buttons");
    assert!(tester.perform_action(&Finder::key("press"), SemanticsAction::Click));
    assert_eq!(text_of(&tester, "press-count"), "Pressed 1 times");
}

#[test]
fn gallery_10_data_grid() {
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut tester, "Data grid");
    // The cells appear one frame after the grid's first paint.
    tester.pump();
    tester.find(&Finder::key("grid"));
    assert_eq!(text_of(&tester, "first-row"), "First row: 0");
    tester.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-grid.png"
    ));
    tester.scroll(&Finder::key("grid"), Vec2::new(0.0, 320.0));
    // The wheel step animates (WIDGETS-SCROLL-07); let it finish.
    tester.advance(std::time::Duration::from_millis(200));
    assert_eq!(text_of(&tester, "first-row"), "First row: 10");
    // The Id column is frozen: a horizontal scroll moves "Name" but not "Id".
    let id = tester.rect(tester.find(&Finder::text("Id")));
    let name = tester.rect(tester.find(&Finder::text("Name")));
    tester.scroll(&Finder::key("grid"), Vec2::new(200.0, 0.0));
    tester.advance(std::time::Duration::from_millis(200));
    assert_eq!(tester.rect(tester.find(&Finder::text("Id"))), id);
    let moved = tester.rect(tester.find(&Finder::text("Name")));
    assert!(moved.left < name.left, "{moved:?} vs {name:?}");
}

#[test]
fn gallery_11_sortable_headers() {
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut tester, "Data grid");
    tester.pump();
    assert_eq!(text_of(&tester, "sort"), "Sort: none");
    tester.tap(&Finder::text("City"));
    assert_eq!(text_of(&tester, "sort"), "Sort: City ascending");
    tester.tap(&Finder::text("City"));
    assert_eq!(text_of(&tester, "sort"), "Sort: City descending");
    tester.tap(&Finder::text("City"));
    assert_eq!(text_of(&tester, "sort"), "Sort: none");
}

#[test]
fn gallery_15_resize_and_reorder() {
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut tester, "Data grid");
    tester.pump();
    assert_eq!(text_of(&tester, "name-width"), "Name width: 200");
    assert_eq!(
        text_of(&tester, "order"),
        "Order: Id, Name, City, Amount, Active, Score"
    );
    let grid = rect(&tester, "grid");
    let header_y = grid.top + 18.0;
    let drag = |tester: &mut WidgetTester, from: f32, to: f32| {
        for (kind, x) in [
            (PointerKind::Down(PointerButton::Primary), from),
            (PointerKind::Move, to),
            (PointerKind::Up(PointerButton::Primary), to),
        ] {
            tester.pointer(PointerEvent {
                kind,
                position: Point::new(grid.left + x, header_y),
                modifiers: Default::default(),
            });
            tester.pump();
        }
    };
    // City (180 px from 280) dragged 200 px left, past the middle of Name: its nearest
    // boundary is the one before Name.
    let city = rect(&tester, "grid").left;
    drag(&mut tester, 280.0 + 90.0, 280.0 + 90.0 - 200.0);
    assert_eq!(
        text_of(&tester, "order"),
        "Order: Id, City, Name, Amount, Active, Score"
    );
    let city_header = tester.rect(tester.find(&Finder::text("City")));
    assert!(
        city_header.left >= city + 80.0 && city_header.left < city + 260.0,
        "City where Name was: {city_header:?}"
    );
    // Name now spans 260..460: its right edge dragged 40 px.
    drag(&mut tester, 457.0, 497.0);
    assert_eq!(text_of(&tester, "name-width"), "Name width: 240");
    assert_eq!(text_of(&tester, "sort"), "Sort: none");
}

/// Opens the Kitchen sink section and lets its first frames settle.
fn open_sink() -> WidgetTester {
    let mut tester = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut tester, "Kitchen sink");
    tester.pump();
    tester.pump();
    tester
}

fn sink_rect(tester: &WidgetTester, key: &str) -> Rect {
    rect(tester, &format!("sink-{key}"))
}

#[test]
fn gallery_12_kitchen_sink_cards() {
    assert_eq!(SECTIONS.last(), Some(&"Kitchen sink"));
    let mut tester = open_sink();
    tester.find(&Finder::key("kitchen-sink"));
    let page = rect(&tester, "sink");
    let first = sink_rect(&tester, SINK_CARDS[0].0);
    assert!(
        (first.top - page.top).abs() < 1.0,
        "first card at the top: {first:?} in {page:?}"
    );
    // Every card and every widget it lists, scrolled into view in turn.
    for (card, widgets) in SINK_CARDS {
        tester.ensure_visible(&Finder::key(format!("sink-{card}")));
        tester.pump();
        for widget in widgets.iter() {
            assert!(
                !tester
                    .find_all(&Finder::key(format!("sink-{widget}")))
                    .is_empty(),
                "card {card} lacks {widget}"
            );
        }
    }
    // Taller than the window: a wheel step moves the page.
    tester.scroll(&Finder::key("sink"), Vec2::new(-1e6, -1e6));
    tester.advance(std::time::Duration::from_millis(200));
    let before = sink_rect(&tester, "buttons").top;
    tester.scroll(&Finder::key("sink"), Vec2::new(0.0, 300.0));
    tester.advance(std::time::Duration::from_millis(200));
    assert_eq!(sink_rect(&tester, "buttons").top, before - 300.0);
}

#[test]
fn gallery_13_kitchen_sink_echoes() {
    use tantu::view::{LogicalKey, Modifiers, NamedKey};
    let mut tester = open_sink();
    let state = |t: &WidgetTester, card: &str| text_of(t, &format!("sink-{card}-state"));
    // Buttons.
    assert_eq!(state(&tester, "buttons"), "Pressed 0");
    tester.tap(&Finder::key("sink-button"));
    assert_eq!(state(&tester, "buttons"), "Pressed 1");
    // Toggles.
    tester.ensure_visible(&Finder::key("sink-toggles"));
    tester.pump();
    assert_eq!(
        state(&tester, "toggles"),
        "Checkbox on, Radio b, Switch off"
    );
    tester.tap(&Finder::key("sink-checkbox"));
    tester.tap(&Finder::key("sink-radio-c"));
    tester.tap(&Finder::key("sink-switch"));
    assert_eq!(
        state(&tester, "toggles"),
        "Checkbox off, Radio c, Switch on"
    );
    // Fields.
    tester.ensure_visible(&Finder::key("sink-fields"));
    tester.pump();
    assert_eq!(state(&tester, "fields"), "Typed: ");
    tester.enter_text(&Finder::key("sink-text_field"), "hi");
    assert_eq!(state(&tester, "fields"), "Typed: hi");
    // Grid: the filter switch and a header sort.
    tester.ensure_visible(&Finder::key("sink-grid"));
    tester.pump();
    assert_eq!(state(&tester, "grid"), "Sort: none, rows 1000");
    tester.tap(&Finder::key("sink-grid-filter"));
    assert_eq!(state(&tester, "grid"), "Sort: none, rows 500");
    tester.tap(&Finder::text("Id"));
    assert_eq!(state(&tester, "grid"), "Sort: Id ascending, rows 500");
    tester.tap(&Finder::text("Id"));
    assert_eq!(state(&tester, "grid"), "Sort: Id descending, rows 500");
    tester.find(&Finder::text("998"));
    // Focus: a tap focuses a button in the scope, Tab wraps inside it.
    tester.ensure_visible(&Finder::key("sink-focus"));
    tester.pump();
    tester.focus(&Finder::key("sink-focus-two"));
    assert_eq!(state(&tester, "focus"), "Focus: Two");
    tester.press_key(LogicalKey::Named(NamedKey::Tab), Modifiers::default());
    assert_eq!(state(&tester, "focus"), "Focus: Three");
    tester.press_key(LogicalKey::Named(NamedKey::Tab), Modifiers::default());
    assert_eq!(state(&tester, "focus"), "Focus: One");
}

#[test]
fn gallery_14_kitchen_sink_goldens() {
    use tantu::view::{LogicalKey, Modifiers, NamedKey};
    let mut tester = open_sink();
    tester.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-sink-top.png"
    ));
    // A tap on a card title near the top focuses the page's scroll view (a card further
    // down may sit below the window); End goes to the bottom.
    tester.tap(&Finder::text("Toggles"));
    tester.press_key(LogicalKey::Named(NamedKey::End), Modifiers::default());
    tester.pump();
    let last = sink_rect(&tester, "focus");
    assert!(
        last.bottom <= 640.0 && last.top > 0.0,
        "at the end: {last:?}"
    );
    tester.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-sink-end.png"
    ));
}

#[test]
fn gallery_18_kitchen_sink_grid_editing_and_selection() {
    use tantu::view::{LogicalKey, Modifiers, NamedKey};
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-grid"));
    t.pump();
    assert_eq!(text_of(&t, "sink-grid-edit-error"), "Edit error: none");
    t.find(&Finder::text("cargo run --release -p data-grid-stress"));
    t.tap(&Finder::text("Item 0"));
    assert_eq!(
        text_of(&t, "sink-grid-selection"),
        "Selection: (0, 1)..(0, 1)"
    );
    t.press_key(
        LogicalKey::Named(NamedKey::ArrowDown),
        Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    assert_eq!(
        text_of(&t, "sink-grid-selection"),
        "Selection: (0, 1)..(1, 1)"
    );
    t.press_key(LogicalKey::Named(NamedKey::F(2)), Modifiers::default());
    t.pump();
    for c in "Updated".chars() {
        t.press_key(
            LogicalKey::Character(c.to_string().into()),
            Modifiers::default(),
        );
    }
    t.press_key(LogicalKey::Named(NamedKey::Enter), Modifiers::default());
    t.pump();
    t.find(&Finder::text("Updated"));
    // A client-sort grid clears selection when a successful edit recomputes its row map.
    t.tap(&Finder::text("Updated"));
    t.press_key(
        LogicalKey::Named(NamedKey::ArrowRight),
        Modifiers::default(),
    );
    t.press_key(LogicalKey::Named(NamedKey::F(2)), Modifiers::default());
    t.pump();
    for c in "101".chars() {
        t.press_key(
            LogicalKey::Character(c.to_string().into()),
            Modifiers::default(),
        );
    }
    t.press_key(LogicalKey::Named(NamedKey::Enter), Modifiers::default());
    t.pump();
    assert_eq!(
        text_of(&t, "sink-grid-edit-error"),
        "Edit error: Score must be between 0 and 100"
    );
    assert!(
        t.a11y_tree()
            .nodes
            .iter()
            .any(|(_, n)| n.role() == tantu_test::accesskit::Role::TextInput)
    );
    t.press_key(LogicalKey::Named(NamedKey::Escape), Modifiers::default());
    t.pump();
    // A double click enters Name again; Escape preserves its committed value.
    t.tap(&Finder::text("Updated"));
    t.tap(&Finder::text("Updated"));
    t.pump();
    assert!(
        t.a11y_tree()
            .nodes
            .iter()
            .any(|(_, n)| n.role() == tantu_test::accesskit::Role::TextInput)
    );
    t.press_key(LogicalKey::Named(NamedKey::Escape), Modifiers::default());
    t.pump();
    t.find(&Finder::text("Updated"));
}

#[test]
fn gallery_18_kitchen_sink_grid_header_controls_and_golden() {
    use tantu::view::{LogicalKey, Modifiers, NamedKey};
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-grid"));
    t.pump();
    assert_eq!(text_of(&t, "sink-grid-name-width"), "Name width: 200");
    assert_eq!(text_of(&t, "sink-grid-order"), "Order: Id, Name, Score");
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-sink-grid.png"
    ));
    t.tap(&Finder::text("Item 0"));
    t.press_key(LogicalKey::Named(NamedKey::F(6)), Modifiers::default());
    let primary = Modifiers {
        control: !cfg!(target_os = "macos"),
        super_key: cfg!(target_os = "macos"),
        ..Default::default()
    };
    t.press_key(
        LogicalKey::Named(NamedKey::ArrowRight),
        Modifiers {
            alt: true,
            ..Default::default()
        },
    );
    assert_eq!(text_of(&t, "sink-grid-name-width"), "Name width: 210");
    t.press_key(
        LogicalKey::Named(NamedKey::ArrowRight),
        Modifiers {
            shift: true,
            ..primary
        },
    );
    assert_eq!(text_of(&t, "sink-grid-order"), "Order: Id, Score, Name");
}

#[test]
fn gallery_19_kitchen_sink_popup_inherits_local_theme() {
    let mut t = open_sink();
    assert_eq!(
        text_of(&t, "sink-popup-state"),
        "Popup: hidden, theme: dark"
    );
    t.tap(&Finder::key("sink-overlay_portal"));
    t.pump();
    let popup = t.find(&Finder::key("sink-popup-close"));
    let target = rect(&t, "sink-popup-target");
    let bounds = t.rect(popup);
    assert!(
        (bounds.left - target.right - 12.0).abs() < 0.01,
        "popup beside target: {target:?} {bounds:?}"
    );
    assert!((bounds.center().y - target.center().y).abs() < 0.01);
    let fills = |t: &WidgetTester, color| {
        t.frame()
            .entries_for(popup)
            .any(|e| matches!(e.command, Command::Fill { color: c, .. } if c == color))
    };
    assert!(fills(&t, Theme::dark().colors.primary));
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-sink-popup.png"
    ));
    t.tap(&Finder::key("sink-popup-dark"));
    t.pump();
    assert_eq!(t.find(&Finder::key("sink-popup-close")), popup);
    assert!(fills(&t, Theme::light().colors.primary));
    assert_eq!(
        text_of(&t, "sink-popup-state"),
        "Popup: visible, theme: light"
    );
    // The global gallery switch is outside the target and closes the popup on press.
    t.tap(&Finder::key("dark"));
    assert!(t.find_all(&Finder::key("sink-popup-close")).is_empty());
    t.tap(&Finder::key("sink-overlay_portal"));
    t.pump();
    let close = t.find(&Finder::key("sink-popup-close"));
    assert!(t.frame().entries_for(close).any(|e| matches!(e.command, Command::Fill { color, .. } if color == Theme::light().colors.primary)), "local light theme overrides global dark");
    t.tap(&Finder::key("sink-popup-close"));
    assert!(t.find_all(&Finder::key("sink-popup-close")).is_empty());
}

#[test]
fn gallery_20_tree_section_navigation_activation_and_golden() {
    use tantu::view::{LogicalKey, Modifiers, NamedKey};
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    assert!(SECTIONS.contains(&"Tree view"));
    t.tap(&Finder::key("nav-tree-view"));
    t.pump();
    t.tap(&Finder::text("src"));
    t.press_key(
        LogicalKey::Named(NamedKey::ArrowRight),
        Modifiers::default(),
    );
    t.pump();
    t.press_key(
        LogicalKey::Named(NamedKey::ArrowRight),
        Modifiers::default(),
    );
    t.pump();
    assert_eq!(text_of(&t, "tree-selection"), "Selected: 2");
    t.press_key(LogicalKey::Named(NamedKey::Enter), Modifiers::default());
    assert_eq!(text_of(&t, "tree-activated"), "Activated: 2");
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-tree.png"
    ));
    t.tap(&Finder::text("Generated"));
    t.press_key(
        LogicalKey::Named(NamedKey::ArrowRight),
        Modifiers::default(),
    );
    t.press_key(LogicalKey::Named(NamedKey::End), Modifiers::default());
    t.pump();
    t.find(&Finder::text("Generated 4999"));
    assert!(
        t.a11y_tree()
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == tantu_test::accesskit::Role::TreeItem)
            .count()
            < 25
    );
}

#[test]
fn gallery_21_kitchen_sink_tree_selection_collapse_and_golden() {
    use tantu::view::{LogicalKey, Modifiers, NamedKey};
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "tree" && widgets.contains(&"tree_view"))
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-tree"));
    t.pump();
    t.tap(&Finder::text("src"));
    t.press_key(
        LogicalKey::Named(NamedKey::ArrowRight),
        Modifiers::default(),
    );
    t.press_key(
        LogicalKey::Named(NamedKey::ArrowRight),
        Modifiers::default(),
    );
    t.pump();
    assert_eq!(text_of(&t, "sink-tree-state"), "Selected: 2, expanded: 2");
    t.press_key(LogicalKey::Named(NamedKey::Enter), Modifiers::default());
    assert_eq!(text_of(&t, "sink-tree-activated"), "Activated: 2");
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-sink-tree.png"
    ));
    // Collapse Workspace through its disclosure control.
    let tree = rect(&t, "sink-tree_view");
    t.pointer(PointerEvent {
        kind: PointerKind::Down(PointerButton::Primary),
        position: Point::new(tree.left + 10.0, tree.top + 16.0),
        modifiers: Default::default(),
    });
    t.pump();
    assert_eq!(text_of(&t, "sink-tree-state"), "Selected: 0, expanded: 1");
}

#[test]
fn gallery_22_tabs_section_keeps_pages_and_skips_archived() {
    use tantu::view::{LogicalKey, Modifiers, NamedKey};
    assert_eq!(SECTIONS.len(), 13);
    assert_eq!(
        SECTIONS.iter().position(|s| *s == "Tabs"),
        SECTIONS
            .iter()
            .position(|s| *s == "Kitchen sink")
            .map(|i| i - 1)
    );
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Tabs");
    t.pump();
    t.pump();
    assert_eq!(text_of(&t, "tab-echo"), "Tab: General");
    t.find(&Finder::key("tabs-scrollable"));
    t.enter_text(&Finder::key("tabs-field"), "hello");
    t.pump();
    let control = Modifiers {
        control: true,
        ..Default::default()
    };
    t.press_key(LogicalKey::Named(NamedKey::Tab), control);
    t.pump();
    t.pump();
    assert_eq!(text_of(&t, "tab-echo"), "Tab: Advanced");
    t.tap(&Finder::text("General"));
    t.pump();
    t.pump();
    t.find(&Finder::text("hello"));
    // Arrows skip the disabled Archived tab.
    t.tap(&Finder::text("Data"));
    t.pump();
    t.press_key(
        LogicalKey::Named(NamedKey::ArrowRight),
        Modifiers::default(),
    );
    t.pump();
    assert_eq!(text_of(&t, "tab-echo"), "Tab: General");
    t.press_key(
        LogicalKey::Named(NamedKey::ArrowRight),
        Modifiers::default(),
    );
    t.pump();
    t.advance(std::time::Duration::from_millis(400));
    assert_eq!(text_of(&t, "tab-echo"), "Tab: Advanced");
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-tabs.png"
    ));
}

#[test]
fn gallery_23_kitchen_sink_tabs_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("tabs"), index("tree").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "tabs" && widgets == &["tab_bar", "tab_view"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-tabs"));
    t.pump();
    assert_eq!(sink_rect(&t, "tab_view").height(), 200.0);
    assert_eq!(text_of(&t, "sink-tabs-state"), "Tab: Note, range: Day");
    t.tap(&Finder::text("Option"));
    t.pump();
    t.tap(&Finder::text("Week"));
    t.pump();
    t.pump();
    t.advance(std::time::Duration::from_millis(400));
    assert_eq!(text_of(&t, "sink-tabs-state"), "Tab: Option, range: Week");
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-sink-tabs.png"
    ));
}

#[test]
fn gallery_24_split_view_section() {
    use tantu::view::{LogicalKey, Modifiers, NamedKey};
    assert_eq!(SECTIONS.len(), 13);
    let position = |name: &str| SECTIONS.iter().position(|s| *s == name);
    assert_eq!(position("Split view"), position("Tabs").map(|i| i - 1));
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Split view");
    t.pump();
    t.pump();
    for key in [
        "split",
        "split-folders",
        "split-messages",
        "split-preview",
        "split-output",
    ] {
        t.find(&Finder::key(key));
    }
    let initial = "Sizes: 25 % · 35 % · 40 %";
    assert_eq!(text_of(&t, "split-echo"), initial);
    // Dragging the first divider changes the sizes.
    t.drag(
        &Finder::semantics_label("Resize Folders"),
        Vec2::new(60.0, 0.0),
    );
    t.pump();
    let dragged = text_of(&t, "split-echo");
    assert_ne!(dragged, initial);
    // Enter collapses Folders and restores it.
    t.focus(&Finder::semantics_label("Resize Folders"));
    t.press_key(LogicalKey::Named(NamedKey::Enter), Modifiers::default());
    t.pump();
    t.pump();
    assert!(text_of(&t, "split-echo").starts_with("Sizes: 0 % · "));
    t.press_key(LogicalKey::Named(NamedKey::Enter), Modifiers::default());
    t.pump();
    t.pump();
    assert_eq!(text_of(&t, "split-echo"), dragged);
    // Reset restores the initial sizes.
    t.tap(&Finder::text("Reset"));
    t.pump();
    t.pump();
    assert_eq!(text_of(&t, "split-echo"), initial);
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-split.png"
    ));
}

#[test]
fn gallery_25_kitchen_sink_split_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("split"), index("tabs").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "split" && widgets == &["split_view"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-split"));
    t.pump();
    assert_eq!(sink_rect(&t, "split_view").height(), 160.0);
    assert_eq!(text_of(&t, "sink-split-state"), "Sizes: 50 % · 50 %");
    t.drag(
        &Finder::semantics_label("Resize Left"),
        Vec2::new(40.0, 0.0),
    );
    t.pump();
    assert_ne!(text_of(&t, "sink-split-state"), "Sizes: 50 % · 50 %");
}

/// Taps the dock tab titled `title` (its panel and label carry the same name).
fn tap_tab(t: &mut WidgetTester, title: &str) {
    let id = t
        .a11y_tree()
        .nodes
        .iter()
        .find(|(_, n)| n.role() == tantu_test::accesskit::Role::Tab && n.label() == Some(title))
        .map(|(id, _)| tantu::view::ElementId::from_raw(id.0).expect("element id"))
        .unwrap_or_else(|| panic!("no tab {title}"));
    let at = t.rect(id).center();
    for kind in [
        PointerKind::Down(PointerButton::Primary),
        PointerKind::Up(PointerButton::Primary),
    ] {
        t.pointer(PointerEvent {
            kind,
            position: at,
            modifiers: Default::default(),
        });
    }
    t.pump();
}

/// Whether a dock tab titled `title` exists.
fn has_tab(t: &mut WidgetTester, title: &str) -> bool {
    t.a11y_tree()
        .nodes
        .iter()
        .any(|(_, n)| n.role() == tantu_test::accesskit::Role::Tab && n.label() == Some(title))
}

#[test]
fn gallery_26_docking_section() {
    assert_eq!(SECTIONS.len(), 13);
    let position = |name: &str| SECTIONS.iter().position(|s| *s == name);
    assert_eq!(position("Docking"), position("Split view").map(|i| i - 1));
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Docking");
    t.pump();
    t.pump();
    t.find(&Finder::key("dock"));
    assert_eq!(text_of(&t, "dock-echo"), "Active: Explorer · Panels: 6");
    tap_tab(&mut t, "Search");
    t.pump();
    assert_eq!(text_of(&t, "dock-echo"), "Active: Search · Panels: 6");
    // Text typed in the editor survives switching to Readme and back.
    t.enter_text(&Finder::key("dock-editor"), "hello");
    tap_tab(&mut t, "Readme");
    t.pump();
    tap_tab(&mut t, "Editor");
    t.pump();
    t.find(&Finder::text("hello"));
    // Closing updates the echo; Save, close, Restore brings a panel back.
    t.tap(&Finder::semantics_label("Close Problems"));
    t.pump();
    assert!(text_of(&t, "dock-echo").ends_with("Panels: 5"));
    t.tap(&Finder::text("Save"));
    t.pump();
    t.tap(&Finder::semantics_label("Close Terminal"));
    t.pump();
    assert!(!has_tab(&mut t, "Terminal"));
    t.tap(&Finder::text("Restore"));
    t.pump();
    t.pump();
    assert!(has_tab(&mut t, "Terminal"));
    assert!(text_of(&t, "dock-echo").ends_with("Panels: 5"));
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-docking.png"
    ));
}

#[test]
fn gallery_27_kitchen_sink_dock_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("dock"), index("split").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "dock" && widgets == &["dock_area"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-dock"));
    t.pump();
    let rect = sink_rect(&t, "dock_area");
    assert_eq!((rect.width(), rect.height()), (600.0, 220.0));
    assert_eq!(text_of(&t, "sink-dock-state"), "Active: Notes · Panels: 3");
    tap_tab(&mut t, "Log");
    t.pump();
    t.pump();
    assert_eq!(text_of(&t, "sink-dock-state"), "Active: Log · Panels: 3");
}

/// A dock tab's rect and its strip's rect, by the tab's title.
fn tab_and_strip(t: &mut WidgetTester, title: &str) -> (Rect, Rect) {
    use tantu_test::accesskit::Role;
    let tree = t.a11y_tree();
    let rect_of = |t: &WidgetTester, id: tantu_test::accesskit::NodeId| {
        t.rect(tantu::view::ElementId::from_raw(id.0).expect("element id"))
    };
    let tab = tree
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Tab && n.label() == Some(title))
        .map(|(id, _)| rect_of(t, *id))
        .unwrap_or_else(|| panic!("no tab {title}"));
    let strip = tree
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::TabList)
        .map(|(id, _)| rect_of(t, *id))
        .find(|r| {
            r.left <= tab.center().x
                && tab.center().x <= r.right
                && r.top <= tab.center().y
                && tab.center().y <= r.bottom
        })
        .expect("a strip around the tab");
    (tab, strip)
}

fn pointer(t: &mut WidgetTester, kind: PointerKind, at: Point) {
    t.pointer(PointerEvent {
        kind,
        position: at,
        modifiers: Default::default(),
    });
    t.pump();
}

#[test]
fn gallery_28_docking_drag() {
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Docking");
    t.pump();
    t.pump();
    // Terminal onto the editor strip, after Readme.
    let (terminal, _) = tab_and_strip(&mut t, "Terminal");
    let (readme, strip) = tab_and_strip(&mut t, "Readme");
    let to = Point::new(readme.right + 20.0, strip.center().y);
    pointer(
        &mut t,
        PointerKind::Down(PointerButton::Primary),
        terminal.center(),
    );
    pointer(
        &mut t,
        PointerKind::Move,
        terminal.center() + Vec2::new(10.0, 0.0),
    );
    pointer(&mut t, PointerKind::Move, to);
    pointer(&mut t, PointerKind::Up(PointerButton::Primary), to);
    t.pump();
    assert_eq!(text_of(&t, "dock-echo"), "Active: Terminal · Panels: 6");
    let (_, terminal_strip) = tab_and_strip(&mut t, "Terminal");
    let (_, editor_strip) = tab_and_strip(&mut t, "Editor");
    assert_eq!(
        terminal_strip, editor_strip,
        "Terminal joined the editor group"
    );
    // Problems to the right edge of the editor content: a new group beside it.
    let (problems, _) = tab_and_strip(&mut t, "Problems");
    let (_, strip) = tab_and_strip(&mut t, "Editor");
    let to = Point::new(strip.right - 40.0, strip.bottom + 60.0);
    pointer(
        &mut t,
        PointerKind::Down(PointerButton::Primary),
        problems.center(),
    );
    pointer(
        &mut t,
        PointerKind::Move,
        problems.center() + Vec2::new(10.0, 0.0),
    );
    pointer(&mut t, PointerKind::Move, to);
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-docking-drag.png"
    ));
    pointer(&mut t, PointerKind::Up(PointerButton::Primary), to);
    t.pump();
    assert_eq!(text_of(&t, "dock-echo"), "Active: Problems · Panels: 6");
    t.tap(&Finder::text("Save"));
    t.pump();
    t.tap(&Finder::text("Reset layout"));
    t.pump();
    t.tap(&Finder::text("Restore"));
    t.pump();
    t.pump();
    let (problems, _) = tab_and_strip(&mut t, "Problems");
    let (editor, _) = tab_and_strip(&mut t, "Editor");
    assert!(
        problems.left > editor.right,
        "restored beside the editor group"
    );
}

/// An open menu item's rect, by its label.
fn menu_item(t: &mut WidgetTester, name: &str) -> Rect {
    use tantu_test::accesskit::Role;
    let id = t
        .a11y_tree()
        .nodes
        .iter()
        .find(|(_, n)| {
            matches!(n.role(), Role::MenuItem | Role::MenuItemCheckBox) && n.label() == Some(name)
        })
        .map(|(id, _)| tantu::view::ElementId::from_raw(id.0).expect("element id"))
        .unwrap_or_else(|| panic!("no menu item {name}"));
    t.rect(id)
}

fn click(t: &mut WidgetTester, at: Point, button: PointerButton) {
    pointer(t, PointerKind::Down(button), at);
    pointer(t, PointerKind::Up(button), at);
    t.pump();
}

fn key(t: &mut WidgetTester, key: tantu::view::NamedKey) {
    t.press_key(
        tantu::view::LogicalKey::Named(key),
        tantu::view::Modifiers::default(),
    );
    t.pump();
    t.pump();
}

#[test]
fn gallery_29_menus_in_the_buttons_section() {
    use tantu::view::NamedKey;
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Buttons");
    t.pump();
    assert_eq!(text_of(&t, "menu-echo"), "Menu: none");
    // Choosing Copy through the anchor.
    t.tap(&Finder::text("More"));
    t.pump();
    let copy = menu_item(&mut t, "Copy");
    click(&mut t, copy.center(), PointerButton::Primary);
    assert_eq!(text_of(&t, "menu-echo"), "Menu: Copy");
    // Toggling Word wrap.
    t.tap(&Finder::text("More"));
    t.pump();
    let wrap = menu_item(&mut t, "Word wrap");
    click(&mut t, wrap.center(), PointerButton::Primary);
    assert_eq!(text_of(&t, "menu-echo"), "Menu: Word wrap off");
    // A submenu item through the keyboard; the golden shows both menus open.
    t.tap(&Finder::text("More"));
    t.pump();
    key(&mut t, NamedKey::End);
    key(&mut t, NamedKey::ArrowRight);
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-menu.png"
    ));
    key(&mut t, NamedKey::Enter);
    assert_eq!(text_of(&t, "menu-echo"), "Menu: notes.md");
    // A context-menu item.
    let region = rect(&t, "context-region");
    click(&mut t, region.center(), PointerButton::Secondary);
    let rename = menu_item(&mut t, "Rename");
    click(&mut t, rename.center(), PointerButton::Primary);
    assert_eq!(text_of(&t, "menu-echo"), "Menu: Rename");
}

#[test]
fn gallery_30_kitchen_sink_menus_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("menus"), index("dock").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "menus" && widgets == &["menu_anchor", "context_menu"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-menus"));
    t.pump();
    assert_eq!(text_of(&t, "sink-menus-state"), "Menu: none");
    t.tap(&Finder::text("Actions"));
    t.pump();
    let duplicate = menu_item(&mut t, "Duplicate");
    click(&mut t, duplicate.center(), PointerButton::Primary);
    assert_eq!(text_of(&t, "sink-menus-state"), "Menu: Duplicate");
}

/// Opens a top-level menu of the gallery's menu bar and chooses `item` in it.
fn choose(t: &mut WidgetTester, menu: &str, item: &str) {
    use tantu_test::accesskit::Role;
    let find = |t: &mut WidgetTester, name: &str| {
        let id = t
            .a11y_tree()
            .nodes
            .iter()
            .find(|(_, n)| {
                matches!(n.role(), Role::MenuItem | Role::MenuItemCheckBox)
                    && n.label() == Some(name)
            })
            .map(|(id, _)| tantu::view::ElementId::from_raw(id.0).expect("element id"))
            .unwrap_or_else(|| panic!("no menu item {name}"));
        t.rect(id).center()
    };
    let at = find(t, menu);
    click(t, at, PointerButton::Primary);
    let at = find(t, item);
    click(t, at, PointerButton::Primary);
    t.pump();
}

#[test]
fn gallery_31_menu_bar_and_status_bar() {
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    t.find(&Finder::key("menubar"));
    assert_eq!(rect(&t, "statusbar").bottom, 640.0);
    assert_eq!(text_of(&t, "status-section"), "Section: Buttons");
    assert_eq!(text_of(&t, "status-theme"), "Light");
    // Go navigates.
    choose(&mut t, "Go", "Tabs");
    assert_eq!(text_of(&t, "heading"), "Tabs");
    assert_eq!(text_of(&t, "status-section"), "Section: Tabs");
    // View → Dark theme toggles the theme, like the switch.
    choose(&mut t, "View", "Dark theme");
    assert_eq!(text_of(&t, "status-theme"), "Dark");
    let dark = t.enter(|| t.theme().get().colors.surface);
    assert_eq!(dark, tantu::theme::Theme::dark().colors.surface);
    choose(&mut t, "View", "Dark theme");
    assert_eq!(text_of(&t, "status-theme"), "Light");
    // Help → About Tantu shows in the status bar until the next navigation.
    choose(&mut t, "Help", "About Tantu");
    assert!(text_of(&t, "status-section").starts_with("Tantu"));
    go(&mut t, "Kitchen sink");
    assert_eq!(text_of(&t, "status-section"), "Section: Kitchen sink");
}

#[test]
fn gallery_32_kitchen_sink_bars_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("bars"), index("menus").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "bars" && widgets == &["tool_bar", "status_bar"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-bars"));
    t.pump();
    assert_eq!(text_of(&t, "sink-bars-state"), "Format: plain");
    t.tap(&Finder::key("sink-bold"));
    t.pump();
    assert_eq!(text_of(&t, "sink-bars-state"), "Format: bold");
    t.focus(&Finder::key("sink-bold"));
    t.press_key(
        tantu::view::LogicalKey::Named(tantu::view::NamedKey::ArrowRight),
        tantu::view::Modifiers::default(),
    );
    t.pump();
    let italic = t.find(&Finder::key("sink-italic"));
    let focus = tantu::view::ElementId::from_raw(t.a11y_tree().focus.0);
    assert_eq!(focus, Some(italic));
}

#[test]
fn gallery_33_dialog_in_the_buttons_section() {
    use tantu::view::NamedKey;
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    assert_eq!(text_of(&t, "dialog-echo"), "Dialog: none");
    // Delete.
    t.tap(&Finder::text("Delete…"));
    t.pump();
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-dialog.png"
    ));
    t.tap(&Finder::text("Delete"));
    t.pump();
    assert_eq!(text_of(&t, "dialog-echo"), "Dialog: deleted");
    // Cancel.
    t.tap(&Finder::text("Delete…"));
    t.pump();
    t.tap(&Finder::text("Cancel"));
    t.pump();
    assert_eq!(text_of(&t, "dialog-echo"), "Dialog: cancelled");
    // The content behind can't be pressed: the press lands on the barrier and dismisses.
    t.tap(&Finder::text("Delete…"));
    t.pump();
    let press = rect(&t, "press").center();
    click(&mut t, press, PointerButton::Primary);
    assert_eq!(text_of(&t, "press-count"), "Pressed 0 times");
    assert_eq!(text_of(&t, "dialog-echo"), "Dialog: dismissed");
    // Escape dismisses and the focus returns to the button.
    t.focus(&Finder::key("delete-dialog"));
    let button = tantu::view::ElementId::from_raw(t.a11y_tree().focus.0);
    key(&mut t, NamedKey::Enter);
    t.find(&Finder::text("Delete file?"));
    key(&mut t, NamedKey::Escape);
    assert!(t.find_all(&Finder::text("Delete file?")).is_empty());
    assert_eq!(
        tantu::view::ElementId::from_raw(t.a11y_tree().focus.0),
        button
    );
}

#[test]
fn gallery_34_kitchen_sink_dialogs_card() {
    use tantu::view::NamedKey;
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("dialogs"), index("bars").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "dialogs" && widgets == &["dialog"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-dialogs"));
    t.pump();
    assert_eq!(text_of(&t, "sink-dialogs-state"), "Name: untitled");
    t.tap(&Finder::text("Rename…"));
    t.pump();
    // Not dismissible: Escape keeps it open.
    key(&mut t, NamedKey::Escape);
    t.find(&Finder::key("sink-rename-field"));
    t.enter_text(&Finder::key("sink-rename-field"), "draft");
    t.tap(&Finder::text("OK"));
    t.pump();
    assert_eq!(text_of(&t, "sink-dialogs-state"), "Name: draft");
    assert!(t.find_all(&Finder::key("sink-rename-field")).is_empty());
}

#[test]
fn gallery_35_copy_and_paste_in_a_text_field() {
    use tantu::view::{LogicalKey, Modifiers, NamedKey};
    let primary = if cfg!(target_os = "macos") {
        Modifiers {
            super_key: true,
            ..Default::default()
        }
    } else {
        Modifiers {
            control: true,
            ..Default::default()
        }
    };
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Text field");
    t.enter_text(&Finder::key("field"), "copy me");
    t.pump();
    t.focus(&Finder::key("field"));
    for (key, modifiers) in [
        (LogicalKey::Character("a".into()), primary),
        (LogicalKey::Character("c".into()), primary),
        (LogicalKey::Named(NamedKey::End), Modifiers::default()),
        (LogicalKey::Character("v".into()), primary),
    ] {
        t.press_key(key, modifiers);
        t.pump();
    }
    assert_eq!(t.clipboard_text().as_deref(), Some("copy me"));
    assert_eq!(text_of(&t, "echo"), "You typed: copy mecopy me");
}

/// Clicks the text input (or combo box) named `label` and types `text` into it.
fn type_into(t: &mut WidgetTester, label: &str, text: &str) {
    use tantu_test::accesskit::Role;
    let id = t
        .a11y_tree()
        .nodes
        .iter()
        .find(|(_, n)| {
            matches!(n.role(), Role::TextInput | Role::ComboBox) && n.label() == Some(label)
        })
        .map(|(id, _)| tantu::view::ElementId::from_raw(id.0).expect("element id"))
        .unwrap_or_else(|| panic!("no input {label}"));
    let at = t.rect(id).center();
    click(t, at, PointerButton::Primary);
    for ch in text.chars() {
        t.press_key(
            tantu::view::LogicalKey::Character(ch.to_string().into()),
            tantu::view::Modifiers::default(),
        );
    }
    t.pump();
}

/// Types `text` into the focused element.
fn type_keys(t: &mut WidgetTester, text: &str) {
    for ch in text.chars() {
        t.press_key(
            tantu::view::LogicalKey::Character(ch.to_string().into()),
            tantu::view::Modifiers::default(),
        );
    }
    t.pump();
}

fn input_focused(t: &mut WidgetTester, label: &str) -> bool {
    let tree = t.a11y_tree();
    tree.nodes
        .iter()
        .any(|(id, n)| *id == tree.focus && n.label() == Some(label))
}

#[test]
fn gallery_36_form_in_the_text_field_section() {
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Text field");
    t.find(&Finder::key("form"));
    // Submitting empty shows both errors and focuses Name.
    t.tap(&Finder::text("Submit"));
    t.pump();
    assert_eq!(text_of(&t, "form-echo"), "Form: fix 2 fields");
    t.find(&Finder::text("Enter your name"));
    t.find(&Finder::text("Enter an email"));
    assert!(input_focused(&mut t, "Name"));
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-form.png"
    ));
    // Reset clears the errors.
    t.tap(&Finder::text("Reset"));
    t.pump();
    assert!(t.find_all(&Finder::text("Enter your name")).is_empty());
    // Fixing the fields submits.
    type_into(&mut t, "Name", "Ada");
    type_into(&mut t, "Email", "ada@example.com");
    t.tap(&Finder::text("Submit"));
    t.pump();
    assert_eq!(
        text_of(&t, "form-echo"),
        "Form: submitted Ada <ada@example.com>"
    );
}

#[test]
fn gallery_37_kitchen_sink_form_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("form"), index("dialogs").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "form" && widgets == &["text_form_field"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-form"));
    t.pump();
    assert_eq!(text_of(&t, "sink-form-state"), "Invalid");
    type_into(&mut t, "Code", "abc");
    assert_eq!(text_of(&t, "sink-form-state"), "Valid");
}

/// The names of the listed combo box options.
fn combo_options(t: &mut WidgetTester) -> Vec<String> {
    t.a11y_tree()
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == tantu_test::accesskit::Role::ListBoxOption)
        .map(|(_, n)| n.label().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn gallery_38_combo_box_in_the_selection_section() {
    use tantu::view::NamedKey;
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Selection");
    assert_eq!(text_of(&t, "combo-echo"), "Fruit: none");
    type_into(&mut t, "Fruit", "an");
    assert_eq!(combo_options(&mut t), ["Banana", "Mango", "Orange"]);
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-combo.png"
    ));
    key(&mut t, NamedKey::ArrowDown);
    key(&mut t, NamedKey::Enter);
    assert_eq!(text_of(&t, "combo-echo"), "Fruit: Mango");
    // Escape after typing restores the field.
    type_into(&mut t, "Fruit", "zz");
    key(&mut t, NamedKey::Escape);
    let value = t
        .a11y_tree()
        .nodes
        .iter()
        .find(|(_, n)| {
            n.role() == tantu_test::accesskit::Role::ComboBox && n.label() == Some("Fruit")
        })
        .and_then(|(_, n)| n.value().map(str::to_owned));
    assert_eq!(value.as_deref(), Some("Mango"));
}

#[test]
fn gallery_39_kitchen_sink_combo_card() {
    use tantu::view::NamedKey;
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("combo"), index("form").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "combo" && widgets == &["combo_box"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-combo"));
    t.pump();
    assert_eq!(text_of(&t, "sink-combo-state"), "Currency: EUR");
    type_into(&mut t, "Currency", "yen");
    key(&mut t, NamedKey::Enter);
    assert_eq!(text_of(&t, "sink-combo-state"), "Currency: JPY");
}

#[test]
fn gallery_40_masked_phone_in_the_form() {
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Text field");
    assert_eq!(text_of(&t, "mask-echo"), "Phone: none");
    type_into(&mut t, "Phone", "555");
    assert_eq!(text_of(&t, "mask-echo"), "Phone: incomplete");
    // More keys into the focused field (a second click would be a double-click).
    type_keys(&mut t, "x1234567");
    let value = t
        .a11y_tree()
        .nodes
        .iter()
        .find(|(_, n)| {
            n.role() == tantu_test::accesskit::Role::TextInput && n.label() == Some("Phone")
        })
        .and_then(|(_, n)| n.value().map(str::to_owned));
    assert_eq!(value.as_deref(), Some("(555) 123-4567"));
    assert_eq!(text_of(&t, "mask-echo"), "Phone: 5551234567");
}

#[test]
fn gallery_41_kitchen_sink_mask_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("mask"), index("combo").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "mask" && widgets == &["masked_field"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-mask"));
    t.pump();
    assert_eq!(text_of(&t, "sink-mask-state"), "Date: none");
    type_into(&mut t, "Date", "1231");
    assert_eq!(text_of(&t, "sink-mask-state"), "Date: incomplete");
    type_keys(&mut t, "2026");
    assert_eq!(text_of(&t, "sink-mask-state"), "Date: 12/31/2026");
}

#[test]
fn gallery_42_date_field_in_the_selection_section() {
    use tantu::view::NamedKey;
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Selection");
    assert_eq!(text_of(&t, "date-echo"), "Due: none");
    type_into(&mut t, "Due date", "20261020");
    assert_eq!(text_of(&t, "date-echo"), "Due: 2026-10-20");
    t.press_key(
        tantu::view::LogicalKey::Named(NamedKey::ArrowDown),
        tantu::view::Modifiers {
            alt: true,
            ..Default::default()
        },
    );
    t.pump();
    t.pump();
    let month = t
        .a11y_tree()
        .nodes
        .iter()
        .find(|(_, n)| n.role() == tantu_test::accesskit::Role::Grid)
        .and_then(|(_, n)| n.label().map(str::to_owned));
    assert_eq!(month.as_deref(), Some("October 2026"));
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-date.png"
    ));
    key(&mut t, NamedKey::ArrowRight);
    key(&mut t, NamedKey::Enter);
    assert_eq!(text_of(&t, "date-echo"), "Due: 2026-10-21");
}

#[test]
fn gallery_43_kitchen_sink_date_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("date"), index("mask").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "date" && widgets == &["calendar_date_picker"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-date"));
    t.pump();
    assert_eq!(text_of(&t, "sink-date-state"), "Picked: 2026-10-16");
    let cell = t
        .a11y_tree()
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some("Tuesday, October 20, 2026"))
        .map(|(id, _)| tantu::view::ElementId::from_raw(id.0).expect("element id"))
        .expect("the 20th");
    let at = t.rect(cell).center();
    click(&mut t, at, PointerButton::Primary);
    t.pump();
    assert_eq!(text_of(&t, "sink-date-state"), "Picked: 2026-10-20");
}

#[test]
fn gallery_44_time_field_in_the_selection_section() {
    use tantu::view::NamedKey;
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    go(&mut t, "Selection");
    assert_eq!(text_of(&t, "time-echo"), "Start: none");
    let id = t
        .a11y_tree()
        .nodes
        .iter()
        .find(|(_, n)| {
            n.role() == tantu_test::accesskit::Role::SpinButton && n.label() == Some("Start")
        })
        .map(|(id, _)| tantu::view::ElementId::from_raw(id.0).expect("element id"))
        .expect("the Start field");
    let at = t.rect(id).center();
    click(&mut t, at, PointerButton::Primary);
    type_keys(&mut t, "0930");
    assert_eq!(text_of(&t, "time-echo"), "Start: 09:30");
    key(&mut t, NamedKey::ArrowUp);
    assert_eq!(text_of(&t, "time-echo"), "Start: 09:45");
}

#[test]
fn gallery_45_kitchen_sink_time_card() {
    use tantu::view::NamedKey;
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("time"), index("date").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "time" && widgets == &["time_picker_field"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-time"));
    t.pump();
    assert_eq!(text_of(&t, "sink-time-state"), "Time: 12:00");
    t.find(&Finder::key("sink-time_picker_field"));
    t.focus(&Finder::semantics_label("Reminder"));
    key(&mut t, NamedKey::ArrowDown);
    assert_eq!(text_of(&t, "sink-time-state"), "Time: 11:59");
}

#[test]
fn gallery_46_right_to_left_switch() {
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    t.pump();
    let title = t.rect(t.find(&Finder::text("Tantu gallery")));
    let buttons = t.rect(t.find(&Finder::key("sidebar")));
    assert!(buttons.right < 480.0, "the sidebar starts on the left");
    t.tap(&Finder::key("rtl"));
    t.pump();
    t.pump();
    let moved_title = t.rect(t.find(&Finder::text("Tantu gallery")));
    let moved = t.rect(t.find(&Finder::key("sidebar")));
    assert!(
        moved.left > 480.0,
        "the sidebar moved to the right: {moved:?}"
    );
    assert!(
        moved_title.left > title.left,
        "the title moved to the right"
    );
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-rtl.png"
    ));
}

#[test]
fn gallery_47_kitchen_sink_dashboard_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("dashboard"), index("time").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "dashboard" && widgets == &["layout_grid"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-dashboard"));
    t.pump();
    assert_eq!(text_of(&t, "sink-dashboard-state"), "Tiles: 6");
    let rect = |t: &WidgetTester, key: &str| t.rect(t.find(&Finder::key(key)));
    let grid = rect(&t, "sink-layout_grid");
    let header = rect(&t, "dashboard-header");
    assert_eq!((header.left, header.width()), (grid.left, grid.width()));
    let (a, b) = (rect(&t, "dashboard-tile-1"), rect(&t, "dashboard-tile-3"));
    assert_eq!((a.left, a.width()), (b.left, b.width()), "tiles line up");
}

#[test]
fn gallery_48_right_to_left_inside_widgets() {
    use tantu::scene::Command;
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    t.pump();
    t.tap(&Finder::key("rtl"));
    t.pump();
    t.pump();
    // The RTL switch is on, so under RTL its thumb sits at the left.
    let switch = t.find(&Finder::key("rtl"));
    let thumb = t.frame().entries_for(switch).find_map(|e| match e.command {
        Command::Fill { shape, .. } if shape.rect.width() == 24.0 => Some(shape.rect.center().x),
        _ => None,
    });
    assert_eq!(thumb, Some(20.0));
}

#[test]
fn gallery_49_kitchen_sink_drag_and_drop_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("dnd"), index("dashboard").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "dnd" && widgets == &["draggable", "drag_target"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-dnd"));
    t.pump();
    assert_eq!(text_of(&t, "sink-dnd-state"), "Warm: none, Any: none");
    let drag_to = |t: &mut WidgetTester, chip: &str, bin: &str| {
        let from = t.rect(t.find(&Finder::key(chip))).center();
        let to = t.rect(t.find(&Finder::key(bin))).center();
        pointer(t, PointerKind::Down(PointerButton::Primary), from);
        pointer(t, PointerKind::Move, to);
        t.pump();
        pointer(t, PointerKind::Up(PointerButton::Primary), to);
        t.pump();
        t.pump();
    };
    drag_to(&mut t, "dnd-chip-blue", "dnd-bin-warm");
    assert_eq!(text_of(&t, "sink-dnd-state"), "Warm: none, Any: none");
    drag_to(&mut t, "dnd-chip-red", "dnd-bin-warm");
    assert_eq!(text_of(&t, "sink-dnd-state"), "Warm: Red, Any: none");
    drag_to(&mut t, "dnd-chip-blue", "dnd-bin-any");
    assert_eq!(text_of(&t, "sink-dnd-state"), "Warm: Red, Any: Blue");
}

/// Chooses `language` in the header's Language combo box.
fn choose_language(t: &mut WidgetTester, language: &str) {
    use tantu::view::NamedKey;
    type_into(t, "Language", language);
    key(t, NamedKey::Enter);
    t.pump();
}

#[test]
fn gallery_50_language_switch() {
    let mut t = WidgetTester::with_size(960.0, 640.0, gallery);
    t.pump();
    t.find(&Finder::text("Tantu gallery"));
    choose_language(&mut t, "Deutsch");
    // The sidebar button and the header's current-section label.
    assert!(!t.find_all(&Finder::text("Schaltflächen")).is_empty());
    assert!(
        t.find_all(&Finder::text("Tantu gallery")).is_empty(),
        "the title is translated"
    );
    let sidebar = t.rect(t.find(&Finder::key("sidebar")));
    assert!(sidebar.right < 480.0);
    choose_language(&mut t, "עברית");
    let sidebar = t.rect(t.find(&Finder::key("sidebar")));
    assert!(sidebar.left > 480.0, "Hebrew is right to left: {sidebar:?}");
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/gallery-hebrew.png"
    ));
}

#[test]
fn gallery_51_kitchen_sink_i18n_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("i18n"), index("dnd").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "i18n" && widgets == &["localizations"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-i18n"));
    t.pump();
    assert_eq!(text_of(&t, "sink-i18n-state"), "You have 1 new message");
    t.tap(&Finder::key("sink-i18n-more"));
    t.pump();
    assert_eq!(text_of(&t, "sink-i18n-state"), "You have 2 new messages");
}

#[test]
fn gallery_52_kitchen_sink_formats() {
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-i18n"));
    t.pump();
    assert_eq!(
        text_of(&t, "sink-i18n-format"),
        "1,234,567.89 · October 16, 2026 · 9:05\u{202f}PM"
    );
    choose_language(&mut t, "Deutsch");
    t.ensure_visible(&Finder::key("sink-i18n"));
    t.pump();
    assert_eq!(
        text_of(&t, "sink-i18n-format"),
        "1.234.567,89 · 16. Oktober 2026 · 21:05"
    );
}

#[test]
fn gallery_54_kitchen_sink_files_card() {
    use std::path::PathBuf;
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("files"), index("i18n").map(|i| i + 1));
    assert!(
        SINK_CARDS
            .iter()
            .any(|(key, widgets)| *key == "files" && widgets == &["file_drop_target"])
    );
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-files"));
    t.pump();
    assert_eq!(text_of(&t, "sink-files-state"), "Dropped: none");
    let area = t
        .rect(t.find(&Finder::key("sink-file_drop_target")))
        .center();
    t.drop_files(
        &[PathBuf::from("/tmp/a.txt"), PathBuf::from("/tmp/b.png")],
        Some(area),
    );
    assert_eq!(text_of(&t, "sink-files-state"), "Dropped: a.txt, b.png");
}

#[test]
fn gallery_55_kitchen_sink_clipboard_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("clipboard"), index("files").map(|i| i + 1));
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-clipboard"));
    t.pump();
    let tap = |t: &mut WidgetTester, key: &str| {
        t.ensure_visible(&Finder::key(key));
        t.pump();
        t.tap(&Finder::key(key));
        t.pump();
    };
    tap(&mut t, "sink-paste_image");
    assert_eq!(
        text_of(&t, "sink-clipboard-state"),
        "No image on the clipboard"
    );
    tap(&mut t, "sink-copy_image");
    assert_eq!(text_of(&t, "sink-clipboard-state"), "Copied image 64 × 64");
    let image = t.clipboard_image().expect("an image on the clipboard");
    assert_eq!((image.width(), image.height()), (64, 64));
    tap(&mut t, "sink-paste_image");
    assert_eq!(text_of(&t, "sink-clipboard-state"), "Pasted image 64 × 64");
    assert!(!t.find_all(&Finder::key("sink-clipboard-image")).is_empty());
    tap(&mut t, "sink-copy_html");
    assert_eq!(text_of(&t, "sink-clipboard-state"), "Copied HTML");
    assert_eq!(t.clipboard_text().as_deref(), Some("Tantu"));
}

#[test]
fn gallery_56_kitchen_sink_desktop_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("desktop"), index("clipboard").map(|i| i + 1));
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-desktop"));
    t.pump();
    // The tester opens no runner window, so there is no `Desktop`.
    for key in ["sink-open_file", "sink-ask", "sink-notify"] {
        t.ensure_visible(&Finder::key(key));
        t.pump();
        t.tap(&Finder::key(key));
        t.pump();
        assert_eq!(
            text_of(&t, "sink-desktop-state"),
            "Not supported in this build",
            "{key}"
        );
    }
}

#[test]
fn gallery_59_kitchen_sink_progress_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("progress"), index("desktop").map(|i| i + 1));
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-progress"));
    t.pump();
    assert_eq!(text_of(&t, "sink-progress-state"), "Progress: 30 %");
    for key in [
        "sink-linear_progress_indicator",
        "sink-circular_progress_indicator",
        "sink-spinner",
    ] {
        assert!(!t.find_all(&Finder::key(key)).is_empty(), "{key}");
    }
    assert!(t.perform_action(
        &Finder::key("sink-progress_value"),
        tantu::view::SemanticsAction::Increment
    ));
    t.pump();
    assert_eq!(text_of(&t, "sink-progress-state"), "Progress: 35 %");
    let value = |t: &mut WidgetTester, name: &str| {
        t.a11y_tree()
            .nodes
            .into_iter()
            .find(|(_, n)| n.label() == Some(name))
            .and_then(|(_, n)| n.numeric_value())
    };
    let linear = value(&mut t, "Linear progress").expect("a numeric value");
    let circular = value(&mut t, "Circular progress").expect("a numeric value");
    assert!((linear - 0.35).abs() < 1e-9 && (circular - 0.35).abs() < 1e-9);
}

#[test]
fn gallery_60_kitchen_sink_skeleton_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("skeleton"), index("progress").map(|i| i + 1));
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-skeleton"));
    t.pump();
    assert_eq!(text_of(&t, "sink-skeleton-state"), "Loading…");
    assert!(!t.find_all(&Finder::key("sink-skeleton_circle")).is_empty());
    assert!(!t.find_all(&Finder::key("sink-skeleton_line")).is_empty());
    assert!(t.find_all(&Finder::text("Ada Lovelace")).is_empty());
    t.ensure_visible(&Finder::key("sink-loaded"));
    t.pump();
    t.tap(&Finder::key("sink-loaded"));
    t.pump();
    t.pump();
    assert_eq!(text_of(&t, "sink-skeleton-state"), "Loaded");
    assert!(t.find_all(&Finder::key("sink-skeleton_circle")).is_empty());
    assert!(!t.find_all(&Finder::text("Ada Lovelace")).is_empty());
    assert!(!t.find_all(&Finder::text("Alan Turing")).is_empty());
}

#[test]
fn gallery_61_kitchen_sink_toast_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("toast"), index("skeleton").map(|i| i + 1));
    let mut t = open_sink();
    let tap = |t: &mut WidgetTester, key: &str| {
        t.ensure_visible(&Finder::key(key));
        t.pump();
        t.tap(&Finder::key(key));
        t.pump();
        t.pump();
    };
    t.ensure_visible(&Finder::key("sink-toast"));
    t.pump();
    assert_eq!(text_of(&t, "sink-toast-state"), "Toasts: none, 0 queued");
    tap(&mut t, "sink-queue_toasts");
    assert_eq!(text_of(&t, "sink-toast-state"), "Toasts: First, 1 queued");
    t.advance(std::time::Duration::from_secs(5));
    t.pump();
    assert_eq!(text_of(&t, "sink-toast-state"), "Toasts: Second, 0 queued");
    t.advance(std::time::Duration::from_secs(5));
    t.pump();
    tap(&mut t, "sink-show_toast");
    assert_eq!(text_of(&t, "sink-toast-state"), "Toasts: Saved, 0 queued");
    t.advance(std::time::Duration::from_millis(200));
    // The Undo button (its label is a second element named "Undo").
    let undo = t
        .a11y_tree()
        .nodes
        .into_iter()
        .find(|(_, n)| n.role() == tantu_test::accesskit::Role::Button && n.label() == Some("Undo"))
        .map(|(id, _)| tantu::view::ElementId::from_raw(id.0).expect("an element id"))
        .expect("the Undo button");
    let position = t.rect(undo).center();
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
    t.pump();
    assert_eq!(text_of(&t, "sink-toast-state"), "Undone");
}

/// Presses the button node named `label` (its label text shares the name).
fn press_button(t: &mut WidgetTester, label: &str) {
    let button = t
        .a11y_tree()
        .nodes
        .into_iter()
        .find(|(_, n)| n.role() == tantu_test::accesskit::Role::Button && n.label() == Some(label))
        .map(|(id, _)| tantu::view::ElementId::from_raw(id.0).expect("an element id"))
        .unwrap_or_else(|| panic!("no button {label}"));
    let position = t.rect(button).center();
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
    t.pump();
}

#[test]
fn gallery_62_kitchen_sink_alerts_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("alerts"), index("toast").map(|i| i + 1));
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-alerts"));
    t.pump();
    for key in [
        "sink-banner",
        "sink-alert_info",
        "sink-alert_success",
        "sink-alert_warning",
        "sink-alert_error",
    ] {
        assert!(!t.find_all(&Finder::key(key)).is_empty(), "{key}");
    }
    assert_eq!(text_of(&t, "sink-alerts-state"), "Banner shown, 4 alerts");
    press_button(&mut t, "Later");
    assert_eq!(text_of(&t, "sink-alerts-state"), "Banner hidden, 4 alerts");
    assert!(t.find_all(&Finder::key("sink-banner")).is_empty());
    t.ensure_visible(&Finder::key("sink-alert_error"));
    t.pump();
    press_button(&mut t, "Close");
    assert_eq!(text_of(&t, "sink-alerts-state"), "Banner hidden, 3 alerts");
    assert!(t.find_all(&Finder::key("sink-alert_error")).is_empty());
}

#[test]
fn gallery_63_kitchen_sink_empty_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("empty"), index("alerts").map(|i| i + 1));
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-empty"));
    t.pump();
    assert!(!t.find_all(&Finder::key("sink-empty_state")).is_empty());
    assert_eq!(text_of(&t, "sink-empty-state"), "Composed 0");
    t.ensure_visible(&Finder::key("sink-compose"));
    t.pump();
    t.tap(&Finder::key("sink-compose"));
    t.pump();
    assert_eq!(text_of(&t, "sink-empty-state"), "Composed 1");
}

#[test]
fn gallery_64_kitchen_sink_cards_card() {
    let index = |key: &str| SINK_CARDS.iter().position(|(k, _)| *k == key);
    assert_eq!(SINK_CARDS.len(), 36);
    assert_eq!(index("cards"), index("empty").map(|i| i + 1));
    let mut t = open_sink();
    t.ensure_visible(&Finder::key("sink-cards"));
    t.pump();
    for key in [
        "sink-card_elevated",
        "sink-card_filled",
        "sink-card_outlined",
    ] {
        assert!(!t.find_all(&Finder::key(key)).is_empty(), "{key}");
    }
    assert_eq!(text_of(&t, "sink-cards-state"), "Opened 0");
    t.tap(&Finder::key("sink-card_outlined"));
    t.pump();
    assert_eq!(text_of(&t, "sink-cards-state"), "Opened 1");
}
