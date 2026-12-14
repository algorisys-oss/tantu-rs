# EmptyState

- **Status:** Implemented (2026-12-14; decided by the agent while the user was away, review)
- **Crates:** `tantu-widgets` (the widget), `examples/gallery` (a kitchen-sink card)
- **Plan item:** Phase 5, "Widget set to zen-ui parity", part 1 (feedback): `EmptyState`
- **Related:** [alert](alert.md), [kitchen sink](../examples/kitchen-sink.md)

## Purpose

An empty state fills a list, table or page that has nothing to show yet: an icon, a short
title ("No messages"), an explanation and usually one action ("Compose"). zen-ui has an
`EmptyState` component; Flutter has none (apps compose a column). A widget keeps the
spacing and colors the same across an app.

## Design

A column centred on its own axis: the icon in an 80 px circle of
`surface_container_highest` (48 px glyph in `on_surface_variant`), 16 px, the title
(`title` style, `on_surface`), 8 px, the description (`body`, `on_surface_variant`), 24 px,
the actions in a row 8 px apart. The content is at most 360 px wide, inside 24 px of
padding. The widget takes only the size of its content: the parent centres it (an empty
list typically puts it in a `Center`).

Paragraphs have no alignment yet, so a description that wraps keeps its lines at the
start of its (centred) box; a short description is one centred line. Paragraph alignment
is a follow-up (open question 1).

## Scope

In scope: icon, title, description, actions (any views); a kitchen-sink card.

Out of scope: illustrations (an `Image` can be passed as an action-free child later);
centred multi-line paragraphs (needs paragraph alignment).

## Public API

```rust
/// A placeholder for a list or page with nothing to show (zen-ui's `EmptyState`).
pub struct EmptyState { /* … */ }

impl EmptyState {
    /// An empty state titled `title`.
    pub fn new(title: impl IntoProp<String>) -> Self;
    /// An icon above the title, in a tinted circle.
    pub fn icon(self, icon: IconData) -> Self;
    /// A line of explanation under the title.
    pub fn description(self, description: impl IntoProp<String>) -> Self;
    /// An action under the description (repeatable): usually a `Button`.
    pub fn action(self, action: impl View) -> Self;
}
```

## Behavior

- **WIDGETS-EMPTY-01:** An `EmptyState` is as small as its content plus 24 px of padding on
  each side, with the content at most 360 px wide. The icon circle, the title, the
  description and the actions row are centred on the same vertical line, in that order
  from the top, 16, 8 and 24 px apart.
- **WIDGETS-EMPTY-02:** The icon circle is 80 × 80, filled with `surface_container_highest`,
  with the 48 px icon in `on_surface_variant`; the title is in `on_surface`, the
  description in `on_surface_variant`. The painted pixels match a golden in the light and
  dark themes.
- **WIDGETS-EMPTY-03:** Actions are built as given and stay interactive; the title and the
  description are text nodes, the title first.
- **GALLERY-63:** A kitchen-sink card `empty` (35 cards) shows an empty state ("No
  messages", "Messages you receive will show up here.", an inbox icon and a "Compose"
  button); pressing Compose changes the echo from "Composed 0" to "Composed 1".

## Performance and allocation

Static: nothing runs after it is built.

## Open questions

Decided by the agent while the user was away (review):

1. **Paragraph alignment.** Needed for centred multi-line descriptions (and for RTL text
   fields); a separate item touching the text system, the measure cache and `Text`.
2. **Actions as views.** Any view rather than label-and-callback pairs, since empty
   states usually show one filled `Button` (unlike alerts, whose actions are text buttons).
3. **Size.** The widget shrinks to its content; centring is the parent's job, as in
   Flutter.
