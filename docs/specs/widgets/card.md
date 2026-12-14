# Card

- **Status:** Implemented (2026-12-14; decided by the agent while the user was away, review)
- **Crates:** `tantu-widgets` (the widget), `examples/gallery` (a kitchen-sink card)
- **Plan item:** Phase 5, "Widget set to zen-ui parity", part 2 (surfaces and display): `Card`
- **Related:** [alert](alert.md), [kitchen sink](../examples/kitchen-sink.md)

## Purpose

A card groups related content on a surface of its own: a settings group, a product, a
dashboard tile. Flutter has `Card` (with Material 3's `Card.filled` and `Card.outlined`);
zen-ui has `Card`. Today apps paint their own boxes (the gallery's kitchen-sink cards, the
dashboard's tiles).

## Design

Material 3's three card styles, all with 12 px corners (`shape.medium`):

| Variant | Fill | Edge |
|---|---|---|
| `Elevated` (default) | `surface` | level-1 shadow: black 30 % offset 1 blur 2, black 15 % offset 1 blur 3 spread 1 |
| `Filled` | `surface_container_highest` | none |
| `Outlined` | `surface` | 1 px `outline_variant` inside the edge |

Like Flutter, the card has a 4 px margin and no padding (the child decides), takes its
child's size, and doesn't clip its child. A card with `on_press` is a button: it takes the
focus with Tab, shows Material's state layer (`on_surface` at 8 % hovered, 10 % pressed),
a focus outline, and activates on a click, Space or Enter.

## Scope

In scope: the three variants, margin, `on_press`, semantics, a kitchen-sink card.

Out of scope: clipping the child to the rounded shape (no clip-path children yet beyond
rectangles; apps keep content inside the padding), custom colors and elevations, the
dragged/disabled states.

## Public API

```rust
/// Material 3's card styles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardVariant { #[default] Elevated, Filled, Outlined }

/// A surface grouping related content (Flutter's `Card`).
pub struct Card { /* … */ }

impl Card {
    /// An elevated card.
    pub fn new() -> Self;
    /// A filled card (Flutter's `Card.filled`).
    pub fn filled() -> Self;
    /// An outlined card (Flutter's `Card.outlined`).
    pub fn outlined() -> Self;
    /// Its content.
    pub fn child(self, child: impl View) -> Self;
    /// The space around the card (default 4 px on every side).
    pub fn margin(self, margin: EdgeInsets) -> Self;
    /// Makes the card a button calling `on_press`.
    pub fn on_press(self, on_press: impl Fn() + 'static) -> Self;
    /// The name screen readers give a pressable card (default: none, its text is read).
    pub fn semantics_label(self, label: impl IntoProp<String>) -> Self;
}
```

## Behavior

- **WIDGETS-CARD-01:** A card is its child's size plus its margin (4 px each side by
  default); with no child it is the margin alone.
- **WIDGETS-CARD-02:** The variants paint as in the design table, inside the margin, with
  12 px corners, following the theme; the three match a golden in the light and dark
  themes.
- **WIDGETS-CARD-03:** A card without `on_press` takes no focus and handles no pointer
  events (presses reach the content); its node is a `Group` only when it has a label.
- **WIDGETS-CARD-04:** A card with `on_press` is a `Button` node (named by its label),
  takes the focus with Tab, calls `on_press` on a primary click inside it and on Space or
  Enter while focused, and paints the hover state layer while hovered and a focus outline
  while focused.
- **GALLERY-64:** A kitchen-sink card `cards` (36 cards) shows the three variants side by
  side, the outlined one pressable; pressing it changes the echo from "Opened 0" to
  "Opened 1".

## Performance and allocation

Static paint; a pressable card registers the same handlers as a button.

## Open questions

Decided by the agent while the user was away (review):

1. **Elevated fill.** Material uses `surface_container_low`, which the scheme lacks;
   `surface` with the shadow reads the same in the light theme. Add the token if a second
   user needs it.
2. **Pressable cards.** Built in (`on_press`) rather than wrapping in an `InkWell`, which
   Tantu doesn't have.
3. **No clipping**, as Flutter's default `Clip.none`.

Noted while implementing (review): in the dark theme an elevated card on `surface` shows
little more than its shadow, since Material lifts it with `surface_container_low`
(`0xFF1D1B20` dark). Adding that token is the likely fix (open question 1).
