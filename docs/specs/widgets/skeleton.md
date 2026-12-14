# Skeleton

- **Status:** Implemented (2026-12-14; decided by the agent while the user was away, review)
- **Crates:** `tantu-widgets` (the widget), `examples/gallery` (a kitchen-sink card)
- **Plan item:** Phase 5, "Widget set to zen-ui parity", part 1 (feedback): `Skeleton`
- **Related:** [progress indicators](progress.md) (the same ticker pattern),
  [divider](divider.md) (`LimitedBox` sizing), [kitchen sink](../examples/kitchen-sink.md)

## Purpose

A skeleton is a grey placeholder shaped like content that is still loading: a line where
text will be, a circle where an avatar will be. zen-ui has a `Skeleton` component; Flutter
has no built-in one (apps use the `shimmer` or `skeletonizer` packages). Apps compose
skeletons with the layout widgets (a `Row` of a circle and a `Column` of lines) and swap
them for the real content when it arrives, for example with `Show` or `AnimatedSwitcher`.

## Design

**Pulse, not shimmer.** A shimmer is a moving gradient, and the Scene has no gradients
yet. A pulse fades the placeholder between full and half strength, as shadcn/ui's
`animate-pulse` (which zen-ui's look follows): a 2 000 ms cycle, eased with
`Cubic(0.4, 0, 0.6, 1)`. The fade scales the fill color's alpha, so a skeleton is one
fill with no layer.

**Color.** The theme's `surface_container_highest`, the same token as the progress track,
so skeletons follow light and dark themes.

**Animation.** One ticker per skeleton, running only while `animate` is true, disposed
with the skeleton (as the progress indicators). Skeletons built in the same frame pulse in
step.

## Scope

In scope: rectangles with a corner radius and circles; color; turning the pulse off;
an optional accessibility label; a kitchen-sink card.

Out of scope: a shimmer gradient (waits for Scene gradients); "skeletonizing" an existing
widget tree automatically (as `skeletonizer` does); a platform "reduced motion" setting
(none exists yet; apps pass `animate(false)`).

## Public API

```rust
/// A placeholder for content that is still loading (zen-ui's `Skeleton`).
pub struct Skeleton { /* … */ }

impl Skeleton {
    /// A rectangle: fills a bounded width (200 px in an unbounded one), 16 px tall, with
    /// 4 px corners.
    pub fn new() -> Self;
    /// A circle `diameter` across.
    pub fn circle(diameter: f32) -> Self;
    /// A fixed width instead of filling the available one.
    pub fn width(self, width: f32) -> Self;
    /// The height (default 16; for a circle, the diameter).
    pub fn height(self, height: f32) -> Self;
    /// The corner radius (default 4), at most half the shorter side.
    pub fn border_radius(self, radius: f32) -> Self;
    /// The color (default: the theme's `surface_container_highest`).
    pub fn color(self, color: impl IntoProp<Color>) -> Self;
    /// Whether it pulses (default true).
    pub fn animate(self, animate: impl IntoProp<bool>) -> Self;
    /// What a screen reader calls it; without one the skeleton has no accessibility node.
    pub fn semantics_label(self, label: impl IntoProp<String>) -> Self;
}
```

## Behavior

- **WIDGETS-SKELETON-01:** `Skeleton::new()` fills a bounded width and is 16 px tall; in
  an unbounded width it is 200 px wide. `width(w)` and `height(h)` fix those sides
  (within the constraints). `Skeleton::circle(d)` is `d` × `d`.
- **WIDGETS-SKELETON-02:** A skeleton paints one filled rounded rectangle over its whole
  size, in its color, with the corner radius limited to half the shorter side; a circle's
  radius is half its diameter. The painted pixels match a golden in the light and dark
  themes.
- **WIDGETS-SKELETON-03:** While animating, the fill's alpha is the color's alpha times
  `1 − 0.5 · f`, where, with `p` the fraction of the 2 000 ms cycle, `f` is
  `Cubic(0.4, 0, 0.6, 1)` of `2p` in the first half and of `2 − 2p` in the second. At 0 and
  2 000 ms the fill is at full strength, at 1 000 ms at half; a frame request is pending.
- **WIDGETS-SKELETON-04:** With `animate(false)` the fill is at full strength and no frames
  are requested. Switching `animate` starts and stops the pulse (from full strength);
  removing a pulsing skeleton stops its ticker.
- **WIDGETS-SKELETON-05:** A skeleton without a label has no accessibility node. With
  `semantics_label` it has the role `ProgressIndicator` and that label, and no value (it is
  busy, like an indeterminate progress indicator).
- **GALLERY-60:** A kitchen-sink card `skeleton` (32 cards) shows two list rows (a 40 px
  circle and two lines) with a "Loaded" switch; switched on, the rows show their content
  ("Ada Lovelace", "Alan Turing") instead. The echo says "Loading…" or "Loaded".

## Performance and allocation

A pulsing skeleton requests a frame per tick and repaints one fill; with partial repaint
only its box is redrawn. A list of many pulsing skeletons runs one ticker each (cheap
timers in the runtime). No allocation per frame.

## Open questions

Decided by the agent while the user was away (review):

1. **Pulse or shimmer.** Pulse now (no gradients in the Scene); a shimmer can be an
   option once the Scene has linear gradients.
2. **Sizing.** As the linear progress indicator: fill a bounded width, 200 px in an
   unbounded one, 16 px tall (a body text line).
3. **Accessibility.** Silent by default, since a screen of skeletons would otherwise read
   "loading" many times; one labeled skeleton (or the app's own text) announces the state.
4. **Reduced motion.** No platform setting yet; `animate(false)` is the app's switch. A
   platform "prefers reduced motion" signal is a later platform item.
