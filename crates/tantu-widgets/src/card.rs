//! [`Card`], a surface grouping related content (Flutter's `Card`, zen-ui's `Card`). Spec:
//! `docs/specs/widgets/card.md`.

use std::rc::Rc;

use tantu_view::core::EdgeInsets;
use tantu_view::{AnyView, BuildCx, ElementId, IntoProp, Prop, View};

/// Material 3's card styles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardVariant {
    /// On `surface` with a level-1 shadow.
    #[default]
    Elevated,
    /// On `surface_container_highest`, flat.
    Filled,
    /// On `surface` with an `outline_variant` edge.
    Outlined,
}

/// A surface grouping related content (Flutter's `Card`): 12 px corners, a 4 px margin, no
/// padding. With [`on_press`](Card::on_press) it is a button.
pub struct Card {
    variant: CardVariant,
    child: Option<AnyView>,
    margin: EdgeInsets,
    on_press: Option<Rc<dyn Fn()>>,
    label: Option<Prop<String>>,
}

impl Default for Card {
    fn default() -> Self {
        Card::new()
    }
}

impl Card {
    /// An elevated card.
    pub fn new() -> Self {
        Card {
            variant: CardVariant::Elevated,
            child: None,
            margin: EdgeInsets::all(4.0),
            on_press: None,
            label: None,
        }
    }

    /// A filled card (Flutter's `Card.filled`).
    pub fn filled() -> Self {
        Card {
            variant: CardVariant::Filled,
            ..Card::new()
        }
    }

    /// An outlined card (Flutter's `Card.outlined`).
    pub fn outlined() -> Self {
        Card {
            variant: CardVariant::Outlined,
            ..Card::new()
        }
    }

    /// Its content.
    pub fn child(mut self, child: impl View) -> Self {
        self.child = Some(AnyView::new(child));
        self
    }

    /// The space around the card (default 4 px on every side).
    pub fn margin(mut self, margin: EdgeInsets) -> Self {
        self.margin = margin;
        self
    }

    /// Makes the card a button calling `on_press`.
    pub fn on_press(mut self, on_press: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(on_press));
        self
    }

    /// The name screen readers give the card (default: none, its text is read).
    pub fn semantics_label(mut self, label: impl IntoProp<String>) -> Self {
        self.label = Some(label.into_prop());
        self
    }
}

impl View for Card {
    fn build(self, _cx: &mut BuildCx<'_>) -> ElementId {
        let _ = (
            self.variant,
            self.child,
            self.margin,
            self.on_press,
            self.label,
        );
        todo!("WIDGETS-CARD-01")
    }
}
