# Alert and Banner

- **Status:** Implemented (2026-12-14; decided by the agent while the user was away, review)
- **Crates:** `tantu-widgets` (the widgets), `tantu-theme` (two color tokens), `tantu-view`
  (a role), `tantu-a11y` (its mapping), `examples/gallery` (a kitchen-sink card)
- **Plan item:** Phase 5, "Widget set to zen-ui parity", part 1 (feedback): `Alert` and
  `Banner` (Flutter's `MaterialBanner`)
- **Related:** [toast](toast.md) (the text button, `inverse_primary`), [theme](../theme/theme.md),
  [semantics](../a11y/semantics.md), [kitchen sink](../examples/kitchen-sink.md)

## Purpose

Two ways to tell the user something in the page rather than in a popup:

- **`Alert`** (zen-ui's `Alert`, a "callout" elsewhere): a tinted box in the content with an
  icon, an optional title, a message, optional actions and an optional close button, in
  one of four severities (info, success, warning, error). Forms use it for a summary of
  errors, settings pages for a notice.
- **`Banner`** (Flutter's `MaterialBanner`): a full-width strip at the top of a page with a
  leading icon, a message and actions ("Update available — Later / Update"), separated
  from the page by a divider. Flutter shows banners through its `ScaffoldMessenger`; here
  the app places a banner where it wants and shows or hides it (for example with `Show`).

## Design

**Severity colors.** Material 3 has no success or warning roles, so the scheme gains
`success` and `warning` (tone 40 of a green and an amber palette in the light theme, tone 80
in the dark one, as Material's `primary` and `error` are): light `success 0xFF386A20`,
`warning 0xFF7D5700`; dark `success 0xFF9CD67D`, `warning 0xFFF9BC4B`. Info uses `primary`,
error uses `error`. An alert's background is its severity color at 12 % over `surface`, its
border the severity color at 50 %, its icon the severity color, its text `on_surface`.

**Icons.** Material Icons: `INFO`, `CHECK_CIRCLE`, `WARNING`, `ERROR`.

**Actions.** Flat text buttons (the crate-private text variant from the toast), in the
severity color for an alert and in `primary` for a banner.

**Semantics.** Warnings and errors are ARIA `alert`s (assertive live regions, AccessKit's
`Alert`); info and success are `status` (polite). A banner is a `Status`.

## Scope

In scope: `Alert` with four severities, title, message, actions and close; `Banner` with a
leading icon, message and actions; the two color tokens; a `Role::Alert`; a kitchen-sink
card.

Out of scope: showing banners through a messenger (the app places them); custom icons per
alert beyond the severity's (an `icon` builder can come later); a "filled" alert style.

## Public API

```rust
/// How serious an alert is: its color, icon and role.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertSeverity { #[default] Info, Success, Warning, Error }

/// A tinted notice in the content (zen-ui's `Alert`).
pub struct Alert { /* … */ }

impl Alert {
    /// An info alert with `message`.
    pub fn new(message: impl IntoProp<String>) -> Self;
    /// Its severity (default `Info`).
    pub fn severity(self, severity: AlertSeverity) -> Self;
    /// A title above the message.
    pub fn title(self, title: impl IntoProp<String>) -> Self;
    /// An action button under the message (repeatable).
    pub fn action(self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self;
    /// A close button calling `on_close` (the app hides the alert).
    pub fn on_close(self, on_close: impl Fn() + 'static) -> Self;
}

/// A full-width strip at the top of a page (Flutter's `MaterialBanner`).
pub struct Banner { /* … */ }

impl Banner {
    /// A banner with `message`.
    pub fn new(message: impl IntoProp<String>) -> Self;
    /// A leading icon (default none).
    pub fn leading(self, icon: IconData) -> Self;
    /// An action button at the end (repeatable).
    pub fn action(self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self;
}
```

`ColorScheme` gains `pub success: Color` and `pub warning: Color`; `Role` gains `Alert`.

## Behavior

- **WIDGETS-ALERT-01:** An `Alert` fills a bounded width (480 px in an unbounded one) and is
  as tall as its content: 16 px padding, a 20 px icon, 12 px to the text, the title (if
  any, in the theme's `label` style) above the message (`body`), the actions in a row
  8 px under the message, and the close button (if any) at the end of the first line.
- **WIDGETS-ALERT-02:** An alert paints a rounded rectangle (12 px corners) filled with its
  severity color at 12 % over `surface`, with a 1 px border in the severity color at 50 %,
  and its icon in the severity color: `primary` (info, `INFO`), `success` (`CHECK_CIRCLE`),
  `warning` (`WARNING`), `error` (`ERROR`). The painted pixels match a golden with all four
  severities, in the light and dark themes.
- **WIDGETS-ALERT-03:** Action buttons are flat buttons labelled in the severity color;
  pressing one calls its callback. The close button is an icon button named by the
  built-in string `tantu-alert-close` ("Close") that calls `on_close`.
- **WIDGETS-ALERT-04:** A warning or error alert has the role `Alert`, info and success
  `Status`; the node is named by the title if there is one (with the message as its
  description), else by the message.
- **WIDGETS-BANNER-01:** A `Banner` fills a bounded width (480 px in an unbounded one), is
  at least 52 px tall, with 16 px horizontal and 8 px vertical padding, the leading icon
  (24 px, `on_surface_variant`) 16 px before the message (`body`, `on_surface`), the actions
  at the end, and a 1 px `outline_variant` divider along its bottom, on `surface`. The
  painted pixels match a golden.
- **WIDGETS-BANNER-02:** Banner actions are flat buttons labelled in `primary`; pressing one
  calls its callback. The banner is a `Status` node named by its message.
- **THEME-05:** `ColorScheme::success` is `0xFF386A20` light and `0xFF9CD67D` dark;
  `ColorScheme::warning` is `0xFF7D5700` light and `0xFFF9BC4B` dark.
- **A11Y-TREE-16:** `Role::Alert` maps to AccessKit's `Alert`.
- **GALLERY-62:** A kitchen-sink card `alerts` (34 cards) shows a banner ("A new version is
  available", actions "Later" and "Update") and the four alert severities, the error one
  closable. "Later" hides the banner and closing the error alert hides it; the echo reads
  "Banner shown, 4 alerts", then "Banner hidden, 4 alerts", then "Banner hidden, 3 alerts".

## Performance and allocation

Static widgets: nothing runs after they are built.

## Open questions

Decided by the agent while the user was away (review):

1. **Severity tokens.** `success` and `warning` join the scheme (tone 40/80 of green and
   amber), rather than fixed colors in the widget, so themes can change them.
2. **Container color.** A 12 % tint over `surface` rather than separate `*_container`
   tokens: fewer tokens, and it follows any severity color.
3. **One spec, two widgets.** They share colors, actions and semantics; zen-ui lists them
   separately.
4. **Banner placement.** Inline, placed by the app (no messenger queue as for toasts):
   banners stay until acted on, so a queue adds little.
5. **Unbounded width.** 480 px, so an alert or banner in a `Row` doesn't fail.

Noted while implementing (review): action buttons keep the text button's 12 px label
padding, so their labels start 12 px right of the message (Material's text buttons do the
same; aligning them would need a negative margin).
