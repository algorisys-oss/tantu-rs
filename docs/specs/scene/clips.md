# Cheap clips in the renderers (part 3a)

- **Status:** Implemented (2026-12-14; agreed when the user said "continue" on the five
  proposals; amendments found while writing the tests and implementing are marked review)
- **Crates:** `tantu-render-wgpu`, `tantu-render-soft`, `tantu-render-conformance` (a new
  reference Scene)
- **Plan item:** Phase 5, "Damage tracking and partial repaint; layer caching; GPU texture
  atlas tuning", part 3a (cheap clips)
- **Related:** [render-wgpu](../render-wgpu/renderer.md),
  [wgpu partial repaint](../render-wgpu/partial-repaint.md),
  [render-soft](../render-soft/renderer.md), [damage](damage.md),
  [conformance](../render-conformance/conformance.md)

## Purpose

Clips are the most expensive thing both renderers draw. Measured on 2026-12-14 (release
build, 1280 × 720, one gallery frame per section, CPU time of `render`):

| Section | Entries | Clips | Software | wgpu (CPU) |
|---|---|---|---|---|
| Buttons | 332 | 2 | 3.3 ms | 3.1 ms |
| Kitchen sink | 1 106 | 10 | 10.1 ms | 5.3 ms |
| Data grid | 1 371 | 82 | 43.4 ms | 21.4 ms |

The cost grows with the clip count: about 0.5 ms per clip in software and 0.25 ms of CPU
per clip in wgpu. The view side of the same frames (apply, layout, paint, diff) takes under
0.4 ms. The data grid clips every cell, so one grid frame misses the 60 fps budget before
the GPU does any work, and scrolling the grid changes most of the viewport, so partial
repaint doesn't help.

The causes:

- **Software:** every clip copies the parent's window-sized mask (0.9 MB at 1280 × 720)
  and then intersects the clip path over the whole mask.
- **wgpu:** every clip copies the parent's window-sized mask texture and draws the clip in
  its own render pass. Every op also begins its own render pass, and a clip splits the
  shape and glyph batches, so a clipped cell costs three or four passes.

This part makes a clip cost what its area costs, and makes the most common clip, a
rectangle on whole device pixels, nearly free. The output doesn't change: every frame is
pixel-identical to the mask path it replaces.

## Design

**Pixel-aligned rectangle clips.** A `Clip::Rect` (or a `Clip::RoundedRect` whose radii
are all 0) is *pixel-aligned* when the device transform has no rotation or skew (its `b`
and `c` coefficients are within 1e-6 of 0) and the clip's four device edges are within
1/1000 of a device pixel of whole numbers. Inside such a clip, the mask path gives every
pixel a coverage of exactly 0 or 1 (the shaders' coverage ramp is centred on the pixel
centre, and tiny-skia's anti-aliasing gives whole coverage on pixel edges), so a scissor
rectangle gives the same pixels:

- **wgpu:** no mask is built. The clip's device rect intersected with the open scissor
  becomes the scissor of every draw inside it, and the draws keep the parent's mask.
- **Software:** the clip's mask is the parent's mask (or all open) inside the device rect
  and 0 outside it, written only over the rect (see below), with no path rasterization.

**Bounded masks for every other clip.** A clip's mask only matters inside its device
bounding box (the clip's bounds, transformed, rounded outward to whole pixels, intersected
with the parent clip's box and the target).

- **wgpu:** the copy from the parent mask and the clip's draw cover only that box (a
  partial `copy_texture_to_texture` and a scissor on the clip pass). Every draw inside the
  clip is scissored to the box, so the mask texture's stale content outside it is never
  read, and mask textures are never cleared.
- **Software:** each mask depth remembers the box it last wrote. Building a clip zeroes the
  old box, copies the parent over the new box (or fills it with 255 when there is no
  parent), then rasterizes the clip path into a mask the size of the box and multiplies it
  in. A draw inside the clip whose device bounds miss the box is left out, as damage
  culling already does.

**Fewer render passes (wgpu).** Consecutive draw ops on the same target (shapes, glyphs,
images) share one render pass, setting pipeline, bind groups and scissor per op. A pass
ends at a target change, a mask build, a layer composite or overlay, a layer clear or a
custom command. Shapes and glyphs under the same mask and scissor keep batching as today.

Clips inside layers, nested clips (rect in rounded, rounded in rect, rect in rect),
partial repaint (whose base mask stays the full mask) and custom commands (which already
receive the scissor-sized clip box) work as before.

## Scope

In scope: the two clip paths above in both renderers, pass merging in the wgpu renderer,
a reference Scene that exercises clips, hidden test switches, and the measurement.

Out of scope:

- Caching `Layer` scopes' offscreen textures between frames (part 3b, layer caching).
- Skipping whole Scene subtrees during planning (a spatial index); the plan still walks
  every entry.
- Stencil-buffer clips, or analytic clips evaluated in the shaders without a mask texture
  (worth trying if rounded clips turn out to be common; the gallery's are rectangles).
- The headless renderer (it draws nothing).

## Public API

No public API change. Hidden items on both renderers, for the tests only (they are
`#[doc(hidden)]` and not part of the documented API; see open question 2). `FrameStats`
lives in `tantu-scene`, next to `RenderReport`, so both renderers share it (amendment made
while writing the tests, review):

```rust
impl WgpuRenderer /* and SoftRenderer */ {
    /// Turns the clip fast paths (pixel-aligned scissors, bounded masks) and, for wgpu,
    /// pass merging, on (the default) or off, so tests can compare against the old path.
    #[doc(hidden)]
    pub fn set_clip_fast_paths(&mut self, on: bool);

    /// Work done by the last `render`, for tests and measurements.
    #[doc(hidden)]
    pub fn last_frame_stats(&self) -> FrameStats;
}

/// Work done by one frame.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameStats {
    /// Clip masks built (pixel-aligned rectangle clips build none in wgpu).
    pub masks_built: u32,
    /// Mask pixels written while building clips (copies, fills and clip draws).
    pub mask_pixels: u64,
    /// Clip paths rasterized into a mask (the software renderer; pixel-aligned rectangle
    /// clips rasterize none). wgpu counts its clip draws here.
    pub paths_rasterized: u32,
    /// Render passes begun (wgpu; 0 for the software renderer).
    pub passes: u32,
}
```

## Behavior

- **RENDER-CONF-15:** A reference Scene `clips` (100 × 100, like the others) draws text
  and fills inside:
  - a row of cells, each in a pixel-aligned rectangle clip, some clipping their content;
  - a rectangle clip with fractional edges;
  - a rounded clip, and a rotated rectangle clip;
  - nested clips: a rectangle inside a rounded clip, a rounded clip inside a rectangle, a
    rectangle inside a rectangle;
  - a clip whose intersection with its parent is empty, and one partly outside the target;
  - a clip inside a layer.

  Its golden is produced by the software renderer *before* this part changes it (the
  `test:` commit), so the new paths are checked against the old output.
- **RENDER-SOFT-31:** With the fast paths on, the software renderer draws every reference
  Scene, at scale factors 1, 1.5 and 2, pixel-identically to the same renderer with them
  off; partial repaints (RENDER-SOFT-30) still equal full ones.
- **RENDER-SOFT-32:** A clip's mask work covers only its device bounding box: on the
  `clips` Scene at scale factor 8 (800 × 800), `mask_pixels` is at most the sum of
  twice each clip's box area. A pixel-aligned rectangle clip rasterizes no path
  (`paths_rasterized` counts only the other clips).
- **RENDER-WGPU-27:** With the fast paths on, the wgpu renderer draws every reference
  Scene, at scale factors 1, 1.5 and 2, pixel-identically to the same renderer with them
  off; partial repaints (RENDER-WGPU-22) still equal full ones.
- **RENDER-WGPU-28:** A pixel-aligned rectangle clip builds no mask; a clip that isn't
  pixel-aligned builds one whose `mask_pixels` is at most twice its box area, where the
  box is widened by 2 device pixels on every side for the shaders' anti-aliasing (as
  partial repaint's damage is, RENDER-WGPU-20), or is the whole target for a transform
  stretched more than 4:1 (RENDER-WGPU-26); a rotated clip is not pixel-aligned
  (amendment found while implementing, review).
- **RENDER-WGPU-29:** Consecutive draws on one target share a render pass: a Scene of 50
  cells, each a pixel-aligned rectangle clip holding a fill and a glyph run, renders in at
  most 3 passes (the clears and one draw pass), and with the fast paths off in more than 100.

## Performance and allocation

Targets, measured on the reference laptop at 1280 × 720 with the gallery's Data grid
frame (the measurement script used above, recorded with the numbers in this spec):

- wgpu CPU time under 4 ms (from 21.4 ms); the Buttons and Kitchen sink frames no slower.
- Software time under 12 ms (from 43.4 ms); the other frames no slower.
- GPU time with readback lower than today's (no full-window mask copies).

The new rows go into `PLAN.md`'s budgets table. No allocation per frame after warm-up
(masks, box records and scratch masks are reused).

Measured (2026-12-14, release, Intel Iris Xe; "old" is the same build with
`set_clip_fast_paths(false)`; wgpu "with readback" adds `snapshot()`):

| Gallery frame | Software, old → new | wgpu CPU, old → new | Passes | wgpu with readback |
|---|---|---|---|---|
| Buttons | 6.95 → 2.59 ms | 4.53 → 0.63 ms | 51 → 5 | 12.1 → 8.2 ms |
| Data grid (82 clips) | 44.2 → 5.54 ms | 16.7 → 1.76 ms | 289 → 5 | 66.0 → 9.6 ms |
| Kitchen sink | 7.92 → 3.51 ms | 4.09 → 0.91 ms | 72 → 5 | 17.4 → 7.6 ms |
| Animation | 2.75 → 2.25 ms | 3.43 → 0.69 ms | 47 → 5 | 9.5 → 6.9 ms |

Every target is met. Pass merging helps every frame, clipped or not: the wgpu CPU time of
the Buttons frame (2 clips) fell by a factor of 7.

Notes from implementing:

- The software renderer rasterizes non-aligned clip paths into a reused target-sized
  scratch mask (the same `Mask::fill_path` call `intersect_path` makes, so the coverage is
  identical) and multiplies it in over the box only, with tiny-skia's rounding.
- A pixel-aligned box uses edges rounded to the nearest pixel (not outward), so an edge
  1/1000 of a pixel past a whole number doesn't add a column the mask path would cover at 0.
- In wgpu a pixel-aligned clip keeps its parent's mask and narrows the scissor; mask depth
  counts only the clips that build a mask. Draws whose bounds miss the open clip's scissor
  are left out while planning, in both renderers.

## Open questions

All five were decided as proposed when the user said "continue":

1. **The pixel-aligned tolerance.** Proposal: transform `b`, `c` within 1e-6 of 0, and
   edges within 1/1000 device pixel of a whole number. At that distance the wgpu coverage
   is at most 0.002, which rounds to 0 in 8 bits; RENDER-WGPU-27 checks it.
2. **Hidden test switches** (`set_clip_fast_paths`, `last_frame_stats`, `FrameStats`).
   Proposal: hidden public items, as above, rather than a cargo feature, so integration
   tests and the measurement can use them without feature plumbing. They may change
   without notice.
3. **Pass merging in this part.** It isn't strictly about clips, but it is where most of
   wgpu's per-clip CPU goes and the clip work touches the same code. Proposal: in scope.
4. **Where this spec lives.** It covers two renderer crates and the conformance crate, as
   the damage spec does. Proposal: `docs/specs/scene/clips.md`, next to `damage.md`.
5. **PLAN.md.** Proposal: split part 3 into 3a (cheap clips, this spec) and 3b (layer
   caching, retained `Layer` offscreens, for opacity fades and similar), 3a first, since
   the measurement shows clips dominate and the gallery uses few layers.
