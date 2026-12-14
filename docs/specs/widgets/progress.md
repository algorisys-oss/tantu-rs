# Progress indicators

- **Status:** Implemented (2026-12-14; agreed when the user said "continue" on the five proposals)
- **Crates:** `tantu-widgets` (the widgets), `tantu-view` (a role), `tantu-a11y` (its
  mapping), `examples/gallery` (a kitchen-sink card)
- **Plan item:** Phase 5, "Widget set to zen-ui parity", part 1 (feedback): `Progress` and
  `Loading` (spinner)
- **Related:** [animation](../view/animation.md) (`AnimationController`, curves),
  [divider](divider.md) (`LimitedBox` sizing), [semantics](../a11y/semantics.md),
  [directionality](directionality-widgets.md), [kitchen sink](../examples/kitchen-sink.md)

## Purpose

zen-ui's first feedback components are a progress bar and a loading spinner. Flutter has
both as `LinearProgressIndicator` and `CircularProgressIndicator`: **determinate** when
given a value between 0 and 1, **indeterminate** (an endless animation) without one.
zen-ui's `Loading` is an indeterminate circular indicator, so it needs no widget of its own.

The feedback part of the zen-ui item is split, most useful first: progress indicators
(this spec), then `Skeleton`, `Toast` (Flutter's `SnackBar`), `Alert`/`Banner` (Flutter's
`MaterialBanner`) and `EmptyState`, each with its own spec.

## Design

**Drawing an arc.** The Scene has no path or arc command (decision 51). A ring is a
stroked circle (a rounded rect with full radii). An arc of the ring is that stroke inside
clips: an arc spanning at most 90° is the ring inside two nested half-plane clips, each a
large rectangle rotated about the center. A longer arc is up to four such pieces. The
ends are then square ("butt" caps, Flutter's default `strokeCap`). With the cheap-clip
work (decision 113), each clip builds a mask only inside its small device box.

**Animation.** An indeterminate indicator runs an `AnimationController` that repeats
while the indicator is built, and stops (with its scope) when it goes away. A determinate
indicator runs nothing. Switching between the two follows the `value` prop.

**Looks.** Flutter's Material 3 defaults from before the 2024 redesign (no gaps or stop
dot), with the theme's tokens: the indicator is `primary`; the linear track is
`surface_container_highest` (the scheme has no `secondary_container`); the circular
indicator has no track unless one is given.

## Scope

In scope: both indicators, determinate and indeterminate; colors, thickness and track
options; right-to-left for the linear one; semantics; goldens; a kitchen-sink card.

Out of scope: the 2024 Material look (gaps, stop indicator, wavy); a Scene arc or path
command (open question 1); a "reduced motion" setting (no platform setting exists yet);
buffer values (a second, lighter bar).

## Public API

```rust
/// A horizontal progress bar (Flutter's `LinearProgressIndicator`).
pub struct LinearProgressIndicator { /* … */ }

impl LinearProgressIndicator {
    /// An indeterminate bar.
    pub fn new() -> Self;
    /// Makes the bar determinate: the fraction done, 0 to 1 (clamped; NaN counts as 0).
    /// `None` (as a reactive value) makes it indeterminate again.
    pub fn value(self, value: impl IntoProp<Option<f64>>) -> Self;
    /// The bar's color (default: the theme's `primary`).
    pub fn color(self, color: impl IntoProp<Color>) -> Self;
    /// The track's color (default: the theme's `surface_container_highest`).
    pub fn background_color(self, color: impl IntoProp<Color>) -> Self;
    /// The bar's height (default 4).
    pub fn min_height(self, height: f32) -> Self;
    /// Corner radius of the track and the bar (default 0).
    pub fn border_radius(self, radius: f32) -> Self;
    /// What a screen reader calls it (default none).
    pub fn semantics_label(self, label: impl IntoProp<String>) -> Self;
}

/// A circular progress indicator, or a spinner (Flutter's `CircularProgressIndicator`).
pub struct CircularProgressIndicator { /* … */ }

impl CircularProgressIndicator {
    /// An indeterminate spinner.
    pub fn new() -> Self;
    /// As `LinearProgressIndicator::value`.
    pub fn value(self, value: impl IntoProp<Option<f64>>) -> Self;
    /// The arc's color (default: the theme's `primary`).
    pub fn color(self, color: impl IntoProp<Color>) -> Self;
    /// A full ring drawn under the arc (default: none).
    pub fn track_color(self, color: impl IntoProp<Color>) -> Self;
    /// The ring's thickness (default 4).
    pub fn stroke_width(self, width: f32) -> Self;
    /// As `LinearProgressIndicator::semantics_label`.
    pub fn semantics_label(self, label: impl IntoProp<String>) -> Self;
}
```

`Role::ProgressIndicator` is added to `tantu-view`'s roles.

So that `.value(0.5)` and `.value(None)` both work, `tantu-view` gains `IntoProp<Option<f64>>`
for `f64` (as `Some`) and for `Option<f64>` (added while writing the tests, review); closures
and signals returning `Option<f64>` work through the existing impls.

## Behavior

- **WIDGETS-PROGRESS-01:** A `LinearProgressIndicator` fills a bounded width and is
  `min_height` tall; in an unbounded width it is 200 px wide (a `LimitedBox`, as the
  divider). A `CircularProgressIndicator` is at least 36 × 36 and fills tighter or larger
  constraints as given, drawing its ring in the largest centered square, inset by half the
  stroke width.
- **WIDGETS-PROGRESS-02:** A determinate linear indicator paints the track across its
  whole width and the bar over the first `value` of it, from the left, or from the right
  under a right-to-left `Directionality`. Value 0 paints only the track, 1 a full bar.
- **WIDGETS-PROGRESS-03:** A determinate circular indicator paints its track (if any) as a
  full ring, then an arc starting at the top (12 o'clock) and running clockwise through
  `value` × 360°. Value 0 paints no arc, 1 a full ring. The painted pixels match a golden
  for values 0.1, 0.3, 0.6 and 0.9.
- **WIDGETS-PROGRESS-04:** An indeterminate linear indicator repeats a 1 800 ms cycle of two
  bars, after Flutter's: with `t` the time in the cycle in milliseconds and each segment an
  interval curve of `t`, bar 1 runs from its tail (333–1 083 ms, `Cubic(0.4, 0, 1, 1)`) to
  its head (0–750 ms, `Cubic(0.2, 0, 0.8, 1)`), and bar 2 from its tail (1 267–1 800 ms,
  `Cubic(0.1, 0, 0.45, 1)`) to its head (1 000–1 567 ms, `Cubic(0, 0, 0.65, 1)`), as
  fractions of the width. At 0 and at 1 800 ms nothing is drawn but the track; at 500 ms bar
  1 covers the expected span; a frame request is pending while it shows.
- **WIDGETS-PROGRESS-05:** An indeterminate circular indicator repeats a 1 333 ms cycle and
  turns: with `p` the cycle's fraction, the head is `FastOutSlowIn` over the first half and
  the tail over the second half; the arc runs from `tail · 270°` to `head · 270°` plus 1°
  (so it never vanishes), and the whole arc is rotated by `p · 360° + 216°` per completed
  cycle (Flutter's drift, so the arc starts somewhere new each time).
- **WIDGETS-PROGRESS-06:** Switching the value from `Some` to `None` starts the animation;
  from `None` to `Some` stops it (no frames are requested while it is determinate and
  unchanged); removing an indeterminate indicator stops its ticker.
- **WIDGETS-PROGRESS-07:** Both have the role `ProgressIndicator` and the given label. A
  determinate one has a numeric value (`value`, min 0, max 1) and the text value
  "NN %" (rounded); an indeterminate one has neither. AccessKit gets
  `Role::ProgressIndicator` and the numeric value (A11Y-TREE-15).
- **A11Y-TREE-15:** `Role::ProgressIndicator` maps to AccessKit's `ProgressIndicator`, with
  the numeric value, minimum and maximum when the element has them.
- **GALLERY-59:** A kitchen-sink card `progress` (31 cards) shows a slider driving a
  determinate linear and a determinate circular indicator, an indeterminate pair, and an
  echo "Progress: NN %". Moving the slider changes both indicators and the echo.

## Performance and allocation

An indeterminate indicator requests a frame per tick and costs its few clips and strokes
per frame; no allocation per frame. A determinate one costs nothing until its value
changes.

## Open questions

All five were decided as proposed when the user said "continue":

1. **Arcs.** Proposal: clipped ring pieces now (no Scene change). A Scene path or arc
   command comes with charts, which need it anyway; the indicator then switches to it.
2. **Names.** Proposal: Flutter's `LinearProgressIndicator` and
   `CircularProgressIndicator` (AGENTS.md: Flutter names), with zen-ui's `Progress` and
   `Loading` named in the doc comments so a search finds them.
3. **Look.** Proposal: Material 3 before the 2024 redesign (what Flutter shows by
   default), with the track color the scheme has; the 2024 look later, if wanted.
4. **Unbounded width.** Proposal: 200 px for the linear indicator (Flutter would fail).
5. **Gallery.** Proposal: a kitchen-sink card and per-widget goldens, no new gallery
   section (the sidebar is long already).

Found while implementing (review):

- **Arc joints.** Each clipped piece of an arc anti-aliases its clip edges, so two pieces
  meeting at a joint left a faint lighter seam. Every piece but the last reaches 1.5 px
  (at the outer edge) into the next one. With an opaque color the overlap is invisible;
  a translucent color is slightly darker over that 1.5 px.
- **One ticker per indicator.** The animation is a raw `ticker` writing the elapsed time
  into a signal, rather than an `AnimationController`: the circular drift needs the
  number of completed cycles, which a repeating controller doesn't keep. An effect starts
  the ticker (from 0) when the value becomes `None` and stops it otherwise; the
  indicator's scope disposes it on removal.
