//! [`Card`], a surface grouping related content (Flutter's `Card`, zen-ui's `Card`). Spec:
//! `docs/specs/widgets/card.md`.

use std::rc::Rc;

use tantu_theme::ColorScheme;
use tantu_view::core::{Color, EdgeInsets, Rect, Vec2};
use tantu_view::layout::{BoxConstraints, RenderConstrainedBox};
use tantu_view::reactive::signal;
use tantu_view::scene::{BorderRadius, BoxShadow, RoundedRect};
use tantu_view::{
    AnyView, BuildCx, CursorIcon, ElementId, FocusOptions, Handled, IntoProp, LogicalKey, NamedKey,
    Paint, PaintCx, Phase, PointerButton, PointerKind, Prop, Role, Semantics, SemanticsActions,
    View,
};

use crate::Padding;
use crate::theme::ThemeHandle;

/// The corner radius (the theme's `shape.medium`).
const RADIUS: f32 = 12.0;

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
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let margin = self.margin;
        Padding::new(margin).child(CardBox(self)).build(cx)
    }
}

/// The card's painted surface, holding the child and, for a pressable card, the handlers.
struct CardBox(Card);

impl View for CardBox {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let card = self.0;
        let theme = ThemeHandle::of(cx);
        let id = cx.render(
            RenderConstrainedBox::new(BoxConstraints::new(0.0, f32::INFINITY, 0.0, f32::INFINITY)),
            card.child,
        );
        cx.set_paint(
            id,
            CardPaint {
                variant: card.variant,
                colors: theme.colors(),
                hovered: false,
                pressed: false,
                focused: false,
            },
        );
        cx.bind(id, theme.colors_prop(), |e, colors| {
            e.update_paint::<CardPaint>(|p| p.colors = colors);
        });
        let pressable = card.on_press.is_some();
        // A static card is a group only when labelled (WIDGETS-CARD-03); a pressable one is
        // a button (WIDGETS-CARD-04).
        if pressable || card.label.is_some() {
            cx.set_semantics(
                id,
                Semantics {
                    role: if pressable { Role::Button } else { Role::Group },
                    focusable: pressable,
                    actions: SemanticsActions {
                        click: pressable,
                        focus: pressable,
                        ..Default::default()
                    },
                    ..Default::default()
                },
            );
            if let Some(label) = card.label {
                cx.bind(id, label, |e, name: String| {
                    e.update_semantics(|s| s.name = Some(name));
                });
            }
        }
        let Some(on_press) = card.on_press else {
            return id;
        };
        let (hovered, pressed, focused) = (signal(false), signal(false), signal(false));
        cx.focusable(id, FocusOptions::default());
        cx.on_focus_change(id, move |on| focused.set(on));
        cx.bind(
            id,
            Prop::Dynamic(Box::new(move || {
                (hovered.get(), pressed.get(), focused.get())
            })),
            |e, (h, p, f)| {
                e.update_paint::<CardPaint>(|paint| {
                    paint.hovered = h;
                    paint.pressed = p;
                    paint.focused = f;
                });
            },
        );
        {
            let on_press = Rc::clone(&on_press);
            cx.on_key(id, Phase::Bubble, move |k| {
                let activates = matches!(&k.event.key, LogicalKey::Named(NamedKey::Enter))
                    || k.event.key == LogicalKey::Character(" ".into());
                if !(k.event.pressed && !k.event.repeat && activates) {
                    return Handled::Continue;
                }
                on_press();
                Handled::Stop
            });
        }
        cx.on_pointer(id, Phase::Bubble, move |p| match p.event.kind {
            PointerKind::Enter => {
                hovered.set(true);
                Handled::Continue
            }
            PointerKind::Leave => {
                hovered.set(false);
                Handled::Continue
            }
            PointerKind::Down(PointerButton::Primary) => {
                pressed.set(true);
                Handled::Stop
            }
            PointerKind::Up(PointerButton::Primary) if pressed.get_untracked() => {
                pressed.set(false);
                let inside = p.local.x >= 0.0
                    && p.local.y >= 0.0
                    && p.local.x < p.size.width
                    && p.local.y < p.size.height;
                if inside {
                    on_press();
                }
                Handled::Stop
            }
            _ => Handled::Continue,
        });
        cx.set_cursor(id, CursorIcon::Pointer);
        id
    }
}

/// Paints a card's surface, its state layer and its focus outline (WIDGETS-CARD-02, -04).
struct CardPaint {
    variant: CardVariant,
    colors: ColorScheme,
    hovered: bool,
    pressed: bool,
    focused: bool,
}

impl Paint for CardPaint {
    fn paint(&self, cx: &mut PaintCx<'_, '_>) {
        let size = cx.size();
        let rect = Rect::from_ltrb(0.0, 0.0, size.width, size.height);
        let shape = RoundedRect::new(rect, BorderRadius::circular(RADIUS));
        let colors = &self.colors;
        let scene = cx.scene();
        match self.variant {
            CardVariant::Elevated => {
                // Material's level-1 elevation.
                for (blur, spread, alpha) in [(2.0, 0.0, 0.3), (3.0, 1.0, 0.15)] {
                    scene.box_shadow(BoxShadow {
                        shape,
                        color: Color::BLACK.with_alpha(alpha),
                        offset: Vec2::new(0.0, 1.0),
                        blur_radius: blur,
                        spread_radius: spread,
                    });
                }
                scene.fill(shape, colors.surface);
            }
            CardVariant::Filled => scene.fill(shape, colors.surface_container_highest),
            CardVariant::Outlined => {
                scene.fill(shape, colors.surface);
                // A stroke lies inside its shape.
                scene.stroke(shape, 1.0, colors.outline_variant);
            }
        }
        let layer = if self.pressed {
            0.10
        } else if self.hovered {
            0.08
        } else {
            0.0
        };
        if layer > 0.0 {
            scene.fill(shape, colors.on_surface.with_alpha(layer));
        }
        if self.focused {
            // A 3 px outline 2 to 5 px outside the bounds, as a button's.
            scene.stroke(
                RoundedRect::new(rect.inflate(5.0), BorderRadius::circular(RADIUS + 5.0)),
                3.0,
                colors.primary,
            );
        }
    }

    fn overflow(&self) -> f32 {
        6.0
    }
}
