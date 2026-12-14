# Toast

- **Status:** Implemented (2026-12-14; decided by the agent while the user was away, review)
- **Crates:** `tantu-widgets` (the widgets), `tantu-theme` (one color token),
  `examples/gallery` (a kitchen-sink card and the gallery's toaster)
- **Plan item:** Phase 5, "Widget set to zen-ui parity", part 1 (feedback): `Toast`
  (Flutter's `SnackBar`)
- **Related:** [overlay](../view/overlay.md) (anchored overlays), [transitions](transitions.md)
  (`AnimatedSwitcher`), [timers](../reactive/timers.md), [theme](../theme/theme.md),
  [localization](../i18n/localization.md) (built-in strings), [kitchen sink](../examples/kitchen-sink.md)

## Purpose

A toast is a short message at the bottom of the window ("Saved", "3 files moved") that
goes away on its own, sometimes with one action ("Undo"). zen-ui calls it `Toast`; Flutter
calls it a `SnackBar`, shown through a `ScaffoldMessenger` that queues them. Apps show
toasts from event handlers, so the entry point is a `Copy` controller, as the dialog's.

## Design

**Host and controller.** Flutter's `ScaffoldMessenger` becomes `Toaster`: it wraps an
area of the app (usually everything under the menu bar) and shows the toasts of one
`ToastController`, which it also provides to its descendants (`ToastController::of`). The
controller is a pair of signals (the queue and the current toast), so a handler anywhere
can call `show`.

**Placement.** The toast is an overlay anchored to the toaster's bottom centre (its own
child's box), 16 px above the bottom and at least 16 px from the sides: Flutter's
floating snack bar. It takes pointer events only inside its box.

**Look.** Material 3's snack bar: `inverse_surface`, 4 px corners (`shape.extra_small`),
a level-3 shadow, the message in `inverse_on_surface` body text, the action as a flat text
button in `inverse_primary`, and an optional close icon. The theme gains
`inverse_primary` (Material's baseline: light `0xFFD0BCFF`, dark `0xFF6750A4`). The action
needs a flat button, which the widget set doesn't have yet: `Button` gains a crate-private
text variant (no fill, the state layers in the label's color); a public `TextButton`
comes with the button variants of the surfaces part.

**Timing.** One toast at a time, the rest queued in order. A shown toast dismisses itself
after its duration (4 s, Flutter's default), counted again from the start whenever the
pointer leaves it, and never while the pointer is over it (desktop users read with the
mouse there; WCAG 2.2.1). Toasts fade in and out over 150 ms (an `AnimatedSwitcher` keyed
by the toast).

## Scope

In scope: `Toaster`, `ToastController`, `Toast` (message, one action, close icon, duration
or persistent); queueing, auto-dismissal and hover pause; the `inverse_primary` token;
semantics; a kitchen-sink card.

Out of scope: stacking several toasts at once (Sonner-style); positions other than the
bottom centre; swipe to dismiss (no touch gestures yet); toast types with icons and colors
("success", "error") — those are `Alert`'s colors, which come with the next spec.

## Public API

```rust
/// Shows the toasts of a controller over `child`, at its bottom centre (Flutter's
/// `ScaffoldMessenger`), and provides the controller to `child`'s descendants.
pub struct Toaster { /* … */ }

impl Toaster {
    pub fn new(controller: ToastController, child: impl View) -> Self;
}

/// Queues and dismisses toasts; `Copy`, usable from any handler.
#[derive(Clone, Copy)]
pub struct ToastController { /* … */ }

impl ToastController {
    /// A controller with nothing shown.
    pub fn new() -> Self;
    /// The controller of the nearest `Toaster` above `cx`, if any.
    pub fn of(cx: &BuildCx<'_>) -> Option<Self>;
    /// Shows `toast` now if none is shown, else after the ones queued before it.
    pub fn show(&self, toast: Toast);
    /// Dismisses the shown toast; the next queued one, if any, shows.
    pub fn dismiss(&self);
    /// Dismisses the shown toast and drops the queue.
    pub fn clear(&self);
    /// The shown toast's message (a tracked read).
    pub fn message(&self) -> Option<String>;
    /// How many toasts wait behind the shown one (a tracked read).
    pub fn queued(&self) -> usize;
}

/// One toast (Flutter's `SnackBar`).
#[derive(Clone)]
pub struct Toast { /* … */ }

impl Toast {
    /// A toast with `message`, shown for 4 s.
    pub fn new(message: impl Into<String>) -> Self;
    /// An action button: `on_press` runs and the toast is dismissed.
    pub fn action(self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self;
    /// A close button (default off).
    pub fn close_icon(self, show: bool) -> Self;
    /// How long it shows (default 4 s).
    pub fn duration(self, duration: Duration) -> Self;
    /// Shown until dismissed.
    pub fn persistent(self) -> Self;
}
```

`ColorScheme` gains `pub inverse_primary: Color` (the action on `inverse_surface`).

## Behavior

- **WIDGETS-TOAST-01:** A `Toaster` lays out its child exactly as without it, and
  `ToastController::of` below it returns its controller (`None` with no toaster above).
- **WIDGETS-TOAST-02:** After `show`, the next frame has the toast: a box with its bottom
  16 px above the toaster's bottom, centred on it, at least 48 px tall, between 288 and
  560 px wide (narrower if the toaster is narrower than 320 px, keeping 16 px each side),
  filled with `inverse_surface` at 4 px corners, with the message in `inverse_on_surface`.
  The painted pixels match a golden (a message with an action and a close icon).
- **WIDGETS-TOAST-03:** Toasts shown while one is shown wait in order; dismissing the shown
  one shows the next. `message()` is the shown toast's message and `queued()` the number
  waiting; `clear()` empties both.
- **WIDGETS-TOAST-04:** A shown toast dismisses itself `duration` after it was shown; a
  persistent one doesn't. While the pointer is over the toast it stays; when the pointer
  leaves, the full duration starts again.
- **WIDGETS-TOAST-05:** An action shows as a flat button labelled in `inverse_primary`;
  pressing it runs its callback once and dismisses the toast. A close icon is an icon
  button named by the built-in string `tantu-toast-close` ("Close") that dismisses the
  toast.
- **WIDGETS-TOAST-06:** A toast fades in over 150 ms when shown and out over 150 ms when
  dismissed, while the next one fades in. A dismissed toast stays in the tree while it
  fades out (in an `AnimatedSwitcher`), so at once it stops being a `Status` node (it
  becomes an unnamed group), and its action and close button do nothing (amended while
  implementing, review: the draft said it takes no pointer events).
- **WIDGETS-TOAST-07:** The toast is a `Status` node (a polite live region) named by its
  message, so screen readers announce it; its action and close button are buttons in it.
- **THEME-04:** `ColorScheme::inverse_primary` is `0xFFD0BCFF` in `Theme::light()` and
  `0xFF6750A4` in `Theme::dark()`.
- **GALLERY-61:** The gallery's content area is a `Toaster`. A kitchen-sink card `toast`
  (33 cards) has "Show toast" (a "Saved" toast with an "Undo" action) and "Queue two"
  buttons; the echo reads "Toasts: <shown message or none>, <n> queued", and pressing Undo
  sets it to "Undone".

## Performance and allocation

Nothing runs while no toast is shown; a shown toast holds one timer. Showing one builds
its overlay content once.

## Open questions

Decided by the agent while the user was away (review):

1. **Name.** zen-ui's `Toast` (with `Toaster`, a common name for the host in web
   toolkits) rather than Flutter's `SnackBar`/`ScaffoldMessenger`: "snack bar" is
   Material-specific, and the doc comments name Flutter's types.
2. **Hover pause.** Added beyond Flutter, for desktop reading and WCAG timing.
3. **Text button.** Crate-private for now; public button variants come with the surfaces
   part (zen-ui's ghost/outline buttons).
4. **One at a time.** Flutter's and Material's model; stacking can be a later option.

Found while implementing (review):

5. **Shrink-wrapped width.** A plain row in a box with a 288 px minimum left the action in
   the middle of a short toast. The toast's box is a private layout object: it takes its
   content's maximum intrinsic width, clamps it to 288..560 (and the space available), and
   lays the content out at exactly that width, so the message expands and the action and
   close button sit at the end (Flutter's `IntrinsicWidth` around the row).
6. **A fading-out toast** stays in the tree for its fade, so it drops its `Status` role and
   name at once and its buttons check that it is still the one shown (WIDGETS-TOAST-06
   amended).
