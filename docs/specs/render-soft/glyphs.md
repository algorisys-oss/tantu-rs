# Glyph compositing in the software renderer

- **Status:** Implemented (agreed 2026-12-14, when the user said "continue" on the three proposals)
- **Crate:** `tantu-render-soft`
- **Plan item:** Phase 5, "Damage tracking and partial repaint; layer caching; GPU texture
  atlas tuning", the "glyph-atlas and texture-atlas tuning" part
- **Related:** [render-soft](renderer.md) (RENDER-SOFT-27, -28: glyph runs),
  [glyph rasterizer](../text/raster.md), [clips](../scene/clips.md),
  [layers](../scene/layers.md), [damage](../scene/damage.md)

## Purpose

`PLAN.md` asks for glyph-atlas and texture-atlas tuning. I measured before choosing what to
tune (2026-12-14, release, 1280 × 720, Intel Core i5-1235U; gallery frames rendered
again, warm, with and without their glyph runs):

| Frame | Glyphs | Software, warm | Of which text | wgpu CPU, warm | Of which text |
|---|---|---|---|---|---|
| Buttons | 262 | 4.8 ms | 1.6 ms | 1.3 ms | 0.5 ms |
| Data grid | 748 | 8.7 ms | 3.5 ms | 1.8 ms | 1.3 ms |
| Kitchen sink | 335 | 6.3 ms | 1.7 ms | 2.4 ms | 1.0 ms |

Timed inside the renderers on the Data grid frame, the software renderer spends 4.3 ms in
glyph runs, of which **0.18 ms** is finding masks. The rest is per glyph: a new `Pixmap`
the size of the mask, colored pixel by pixel, then drawn with `draw_pixmap`, which sets up
a tiny-skia pipeline per glyph. The wgpu renderer spends 0.34 ms planning glyph runs (0.20
ms of it lookups); the rest of its text cost is drawing the instances, not the atlas.

**The glyph atlas is not a problem in normal use.** Scrolling the Data grid for 400 steps
kept the atlas at about 190 masks, never full. Only text whose **size changes every
frame** (a zoom) stresses it: each frame rasterizes about 190 new masks (wgpu 16.6 ms and
software 19.8 ms median), and the 1 024² atlas fills and is cleared about every 30
frames (spikes to 72 ms). The cost there is rasterizing, which an atlas change wouldn't
fix: it needs snapping sizes while they animate, or scaling cached masks, which changes
how text looks. Nothing in Tantu zooms text yet.

**There is no texture atlas to tune yet.** The measured frames draw no images (icons are
glyphs from an icon font). An image atlas would batch many small images into one texture
and one draw; it waits for an image-heavy screen to measure.

**A cold wgpu frame takes 34–49 ms, with or without text** (text adds 7–11 ms the first
time: rasterizing, creating the atlas, uploading masks). That is first use of pipelines and
buffers, which belongs to the cold-start budget (300 ms in `PLAN.md`) and its native-window
measurement, not to this part.

So this part does one thing: **draw glyphs in the software renderer by blending each
mask's coverage straight into the surface**, through the clip mask, with the arithmetic
tiny-skia uses, so the pixels stay exactly the same.

## Design

For each glyph, as today: find the mask, compute its device position, skip it if it is
outside the surface. Then, for each covered pixel of the mask that lies inside the
surface (the target or the open layer):

1. The source is the run's color at the mask's coverage, premultiplied and rounded to 8
   bits exactly as the per-glyph pixmap is built today.
2. The clip (the open clip's mask, or the frame's base mask) scales it:
   `s = div255(s · m)`, with `div255(v) = (v + 255) >> 8` as in tiny-skia's 8-bit pipeline.
3. Source-over: `d = s + div255(d · (255 − s_alpha))` per channel.

Pixels with zero coverage, or zero mask, are skipped (they leave `d` unchanged in both
paths). The loop allocates nothing. If a draw can't be matched to the same arithmetic
(none is known), it keeps the old path.

**Found while implementing:** tiny-skia's `draw_pixmap` doesn't run its 8-bit pipeline:
its `Gather` stage exists only in the float pipeline. So the blend follows the float steps
instead: the source read as `u8 · (1/255)`, the mask as `m / 255`, source-over as
`d · (1/255) · (1 − s_alpha) + s`, and the store clamped, times 255, rounded half to even
(as tiny-skia rounds with SSE, NEON and its scalar fallback alike). Rounding uses
`(v + 2^23) − 2^23`, exact for 0..=255 and free of a library call on targets without
SSE 4.1. The source color at each of the 256 coverage values is a table built when the run
color changes and kept between runs and frames (most runs share a color).

## Scope

In scope: the direct blend, a hidden switch to compare it with the old path, tests and the
measurement.

Out of scope, each a new line in `PLAN.md` that waits for a use case:

- Text whose size changes every frame (size snapping or scaled masks while animating).
- An image texture atlas (waits for image-heavy screens).
- Changes to the wgpu glyph atlas: its steady state is already cheap.
- The cold first wgpu frame (the cold-start budget item).

## Public API

No public API change. A hidden switch, as in [clips](../scene/clips.md):

```rust
impl SoftRenderer {
    /// Turns direct glyph blending on (the default) or off, so tests can compare with the
    /// old path (`docs/specs/render-soft/glyphs.md`).
    #[doc(hidden)]
    pub fn set_glyph_fast_path(&mut self, on: bool);
}
```

## Behavior

- **RENDER-SOFT-35:** With direct glyph blending on, the software renderer draws every
  reference Scene, at scale factors 1, 1.5 and 2, pixel-identically to the same renderer
  with it off; partial repaints (RENDER-SOFT-30) still equal full ones.
- **RENDER-SOFT-36:** The same holds for glyph runs that stress the blend: colors with
  alpha below 1 and non-finite channels, glyphs partly outside the target on every side,
  runs inside a rounded clip, inside a layer with an overlay color, under a rotation and a
  fractional scale, and overlapping glyphs (a run drawn twice, one pixel apart).

## Performance and allocation

Target, measured with the same script on the Data grid frame: glyph runs under 1 ms of a
software frame (from 3.5–4.3 ms), and no allocation per glyph. The result goes into this
spec and `PLAN.md`'s budgets table.

**Measured** (2026-12-14, release, 1280 × 720): each frame's glyph runs alone, with their
clips and transforms, on a white frame, minus the same frame without them; three rounds,
direct blending off and on in one process:

| Frame | Glyphs | Before | After |
|---|---|---|---|
| Buttons | 262 | 0.83–0.85 ms | 0.24–0.25 ms |
| Data grid | 748 | 2.10–2.15 ms | 0.44–0.61 ms |
| Kitchen sink | 335 | 1.12–1.20 ms | 0.27–0.36 ms |

(The 3.5–4.3 ms in Purpose came from a busier machine; the in-process comparison is the
fair one.) Text now costs about a quarter of what it did, and the renderer allocates once
(the color table), not per glyph.

## Open questions

All three were decided as proposed when the user said "continue":

1. **Scope.** Proposal: only the software glyph blend now. Split the `PLAN.md` line into
   "software glyph compositing" (this spec), "text whose size changes every frame" and
   "image texture atlas" (both waiting for a use case), and note the cold wgpu frame
   under the native-window budgets.
2. **If exact identity proves impossible** for some case. Proposal: keep the old path for
   that case rather than accept differences, and say which case in the spec.
3. **Where this spec lives.** Proposal: `docs/specs/render-soft/glyphs.md`, since only the
   software renderer changes.
