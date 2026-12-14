//! Tests for `docs/specs/widgets/toast.md`, rules WIDGETS-TOAST-01..07.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use tantu_test::{Finder, WidgetTester, accesskit};
use tantu_view::core::{Color, Point, Rect};
use tantu_view::scene::Command;
use tantu_view::{Builder, ElementId, Keyed, PointerButton, PointerEvent, PointerKind};
use tantu_widgets::{SizedBox, Toast, ToastController, Toaster};

const INVERSE_SURFACE: Color = Color::from_argb32(0xFF31_3033);
const INVERSE_ON_SURFACE: Color = Color::from_argb32(0xFFF4_EFF4);
const INVERSE_PRIMARY: Color = Color::from_argb32(0xFFD0_BCFF);

/// A `width` × `height` window whose content is a toaster around an expanding box; the
/// controller, and whether `ToastController::of` found it below the toaster.
fn toaster(width: f32, height: f32) -> (WidgetTester, ToastController, Rc<Cell<bool>>) {
    let out: Rc<Cell<Option<ToastController>>> = Rc::default();
    let found = Rc::new(Cell::new(false));
    let t = {
        let (out, found) = (out.clone(), found.clone());
        WidgetTester::with_size(width, height, move || {
            let controller = ToastController::new();
            out.set(Some(controller));
            let found = found.clone();
            Toaster::new(
                controller,
                Keyed::new(
                    "content",
                    Builder::new(move |cx| {
                        found.set(ToastController::of(cx).is_some());
                        SizedBox::expand()
                    }),
                ),
            )
        })
    };
    let controller = out.get().expect("built");
    (t, controller, found)
}

fn show(t: &mut WidgetTester, c: ToastController, toast: Toast) {
    t.enter(|| c.show(toast));
    t.pump();
    t.pump();
}

fn message(t: &WidgetTester, c: ToastController) -> Option<String> {
    t.enter(|| c.message())
}

/// The element of the accessibility node with `role` and `label`.
fn node(t: &mut WidgetTester, role: accesskit::Role, label: &str) -> ElementId {
    let tree = t.a11y_tree();
    let (id, _) = tree
        .nodes
        .iter()
        .find(|(_, n)| n.role() == role && n.label() == Some(label))
        .unwrap_or_else(|| panic!("no {role:?} {label}"));
    ElementId::from_raw(id.0).expect("an element id")
}

/// The toast's box: the Status node named `text`.
fn toast_rect(t: &mut WidgetTester, text: &str) -> Rect {
    let element = node(t, accesskit::Role::Status, text);
    t.rect(element)
}

/// A primary click at the centre of the button named `label`.
fn press(t: &mut WidgetTester, label: &str) {
    let element = node(t, accesskit::Role::Button, label);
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

fn status_nodes(t: &mut WidgetTester) -> Vec<String> {
    t.a11y_tree()
        .nodes
        .into_iter()
        .filter(|(_, n)| n.role() == accesskit::Role::Status)
        .filter_map(|(_, n)| n.label().map(str::to_owned))
        .collect()
}

fn move_to(t: &mut WidgetTester, position: Point) {
    t.pointer(PointerEvent {
        kind: PointerKind::Move,
        position,
        modifiers: Default::default(),
    });
    t.pump();
}

#[test]
fn widgets_toast_01_toaster_and_of() {
    let (t, _, found) = toaster(400.0, 300.0);
    assert!(
        found.get(),
        "ToastController::of finds the toaster's controller"
    );
    assert_eq!(
        t.rect(t.find(&Finder::key("content"))),
        Rect::from_ltrb(0.0, 0.0, 400.0, 300.0)
    );
    let missing = Rc::new(Cell::new(true));
    let _t = {
        let missing = missing.clone();
        WidgetTester::with_size(100.0, 100.0, move || {
            Builder::new(move |cx| {
                missing.set(ToastController::of(cx).is_none());
                SizedBox::expand()
            })
        })
    };
    assert!(missing.get(), "no toaster above: None");
}

#[test]
fn widgets_toast_02_placement_and_look() {
    let (mut t, c, _) = toaster(800.0, 600.0);
    show(&mut t, c, Toast::new("Saved"));
    t.advance(Duration::from_millis(200));
    let rect = toast_rect(&mut t, "Saved");
    assert_eq!(rect.bottom, 584.0);
    assert!((rect.center().x - 400.0).abs() < 0.01, "{rect:?}");
    assert!(rect.height() >= 48.0);
    assert_eq!(rect.width(), 288.0);
    let fill = t
        .frame()
        .scene
        .entries()
        .iter()
        .find_map(|e| match e.command {
            Command::Fill { shape, color } if color == INVERSE_SURFACE => Some(shape),
            _ => None,
        });
    let fill = fill.expect("an inverse_surface fill");
    assert_eq!(fill.rect.width(), rect.width());
    assert_eq!(fill.radii.top_left, 4.0);
    let text_color =
        t.frame().scene.entries().iter().any(
            |e| matches!(&e.command, Command::GlyphRun(run) if run.color == INVERSE_ON_SURFACE),
        );
    assert!(text_color, "the message is in inverse_on_surface");
    t.enter(|| c.dismiss());
    show(&mut t, c, Toast::new("x".repeat(200)));
    assert_eq!(toast_rect(&mut t, &"x".repeat(200)).width(), 560.0);
    let (mut t, c, _) = toaster(300.0, 200.0);
    show(&mut t, c, Toast::new("Saved"));
    let rect = toast_rect(&mut t, "Saved");
    assert_eq!((rect.left, rect.right), (16.0, 284.0));
    let (mut t, c, _) = toaster(480.0, 160.0);
    show(
        &mut t,
        c,
        Toast::new("Message archived")
            .action("Undo", || {})
            .close_icon(true),
    );
    t.advance(Duration::from_millis(200));
    t.matches_golden(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/goldens/toast.png"
    ));
}

#[test]
fn widgets_toast_03_queue() {
    let (mut t, c, _) = toaster(800.0, 600.0);
    assert_eq!(message(&t, c), None);
    for m in ["A", "B", "C"] {
        t.enter(|| c.show(Toast::new(m)));
    }
    t.pump();
    assert_eq!(message(&t, c).as_deref(), Some("A"));
    assert_eq!(t.enter(|| c.queued()), 2);
    t.enter(|| c.dismiss());
    t.pump();
    assert_eq!(message(&t, c).as_deref(), Some("B"));
    assert_eq!(t.enter(|| c.queued()), 1);
    t.enter(|| c.clear());
    t.pump();
    assert_eq!(message(&t, c), None);
    assert_eq!(t.enter(|| c.queued()), 0);
}

#[test]
fn widgets_toast_04_timing_and_hover() {
    let (mut t, c, _) = toaster(800.0, 600.0);
    show(
        &mut t,
        c,
        Toast::new("Saved").duration(Duration::from_secs(1)),
    );
    t.advance(Duration::from_millis(900));
    assert_eq!(message(&t, c).as_deref(), Some("Saved"));
    t.advance(Duration::from_millis(200));
    assert_eq!(message(&t, c), None, "dismissed after its duration");
    // The pointer over the toast keeps it; leaving restarts the full duration.
    show(
        &mut t,
        c,
        Toast::new("Moved").duration(Duration::from_secs(1)),
    );
    t.advance(Duration::from_millis(500));
    let center = toast_rect(&mut t, "Moved").center();
    move_to(&mut t, center);
    t.advance(Duration::from_secs(3));
    assert_eq!(
        message(&t, c).as_deref(),
        Some("Moved"),
        "hovered: it stays"
    );
    move_to(&mut t, Point::new(5.0, 5.0));
    t.advance(Duration::from_millis(900));
    assert_eq!(
        message(&t, c).as_deref(),
        Some("Moved"),
        "the full duration again"
    );
    t.advance(Duration::from_millis(200));
    assert_eq!(message(&t, c), None);
    // A persistent toast stays.
    show(&mut t, c, Toast::new("Kept").persistent());
    t.advance(Duration::from_secs(60));
    assert_eq!(message(&t, c).as_deref(), Some("Kept"));
}

#[test]
fn widgets_toast_05_action_and_close() {
    let (mut t, c, _) = toaster(800.0, 600.0);
    let pressed = Rc::new(Cell::new(0));
    {
        let pressed = pressed.clone();
        show(
            &mut t,
            c,
            Toast::new("Deleted").action("Undo", move || pressed.set(pressed.get() + 1)),
        );
    }
    t.advance(Duration::from_millis(200));
    let action = t
        .frame()
        .scene
        .entries()
        .iter()
        .any(|e| matches!(&e.command, Command::GlyphRun(run) if run.color == INVERSE_PRIMARY));
    assert!(action, "the action label is in inverse_primary");
    press(&mut t, "Undo");
    assert_eq!(pressed.get(), 1);
    assert_eq!(message(&t, c), None, "the action dismisses");
    show(&mut t, c, Toast::new("Closable").close_icon(true));
    t.advance(Duration::from_millis(200));
    press(&mut t, "Close");
    assert_eq!(message(&t, c), None, "the close icon dismisses");
}

#[test]
fn widgets_toast_06_fades() {
    let (mut t, c, _) = toaster(800.0, 600.0);
    let layers = |t: &WidgetTester| {
        t.frame()
            .scene
            .entries()
            .iter()
            .filter(|e| matches!(e.command, Command::PushLayer(_)))
            .count()
    };
    show(&mut t, c, Toast::new("Fading"));
    t.advance(Duration::from_millis(50));
    assert!(layers(&t) > 0, "fading in");
    t.advance(Duration::from_millis(200));
    assert_eq!(layers(&t), 0, "faded in");
    t.enter(|| c.dismiss());
    t.pump();
    t.advance(Duration::from_millis(50));
    assert!(layers(&t) > 0, "fading out");
    assert!(status_nodes(&mut t).is_empty(), "no node once dismissed");
    t.advance(Duration::from_millis(150));
    t.pump();
    assert_eq!(layers(&t), 0, "gone");
    assert!(t.find_all(&Finder::text("Fading")).is_empty());
}

#[test]
fn widgets_toast_07_semantics() {
    let (mut t, c, _) = toaster(800.0, 600.0);
    show(&mut t, c, Toast::new("Saved").action("Undo", || {}));
    assert_eq!(status_nodes(&mut t), vec!["Saved".to_owned()]);
    node(&mut t, accesskit::Role::Button, "Undo");
}
