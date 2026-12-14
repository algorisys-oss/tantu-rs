# Bounded layers in the renderers (part 3b)

- **Status:** Implemented (agreed 2026-12-14, when the user said "continue" on the four proposals)
- **Crates:** `tantu-render-soft`, `tantu-render-wgpu`, `tantu-render-conformance` (a new
  reference Scene), `tantu-scene` (two `FrameStats` fields)
- **Plan item:** Phase 5, "Damage tracking and partial repaint; layer caching; GPU texture
  atlas tuning", part 3b
- **Related:** [clips](clips.md) (part 3a, the same approach for clip masks),
  [damage](damage.md), [wgpu partial repaint](../render-wgpu/partial-repaint.md),
  [render-soft](../render-soft/renderer.md), [render-wgpu](../render-wgpu/renderer.md),
  [transitions](../widgets/transitions.md) (`Opacity`, `AnimatedSwitcher`)

## Purpose

A Scene layer (`push_layer`: group opacity and an optional overlay color) is what
`Opacity` draws through, so every fade (`AnimatedSwitcher`, the dock's dragged tab, the
gallery's opacity demo) is a layer. Both renderers give each open layer a target-sized
offscreen and clear and composite **all of it**, whatever the layer holds. Measured on
2026-12-14 (release, 1280 × 720, full frames, gallery Scenes with a layer added):

| Frame | Software | wgpu on lavapipe (CPU, which includes its GPU work) |
|---|---|---|
| Buttons, no layer | 3.1 ms | 11.7 ms |
| Buttons + one 100 × 100 layer | 9.6 ms (+6.4) | 16.3 ms (+4.7) |
| Data grid, no layer | 6.2 ms | 19.3 ms |
| Data grid + one 100 × 100 layer | 13.4 ms (+7.3) | 25.6 ms (+6.3) |

A fade of that 100 × 100 swatch, with partial repaint, costs 8–9 ms a frame in software
although only the swatch changes. On the Intel GPU the wgpu CPU time barely moves (two
extra full-window passes are cheap there), but weak and software GPUs pay for them.

The term "layer caching" in `PLAN.md` covers two different things:

1. **Bounded layers** (this spec): a layer costs what its content's area costs.
2. **Retained layer textures**: keep a layer's rendered content between frames and only
   composite it again when just its opacity changes. Measured on the whole-page fade of
   the Data grid frame, this would save the content redraw: about 6 ms in software and
   1.4 ms of wgpu CPU of a 15.6 ms / 1.9 ms frame. It needs a content hash per layer,
   texture memory per cached layer, eviction, and care with partial repaint. Switcher
   fades last 150–300 ms. Proposed for later (open question 1).

## Design

**Layers are kept clean.** A layer offscreen is fully transparent whenever no layer at its
depth is open. A new or resized offscreen starts transparent (tiny-skia and wgpu both zero
new storage). While a layer is open, the renderer records its **dirty box**: the union of
the device bounds of everything drawn into it, rounded outward to whole pixels and clipped
to the open clip's box and the target. The bounds are the conservative ones damage culling
already uses (`misses`), widened as there (1 px in software; 2 px in wgpu, for the
shaders' anti-aliasing). A custom command drawn in a layer, or a draw whose bounds aren't
finite, dirties the whole target.

When the layer is popped, its overlay color and its composite cover the dirty box only,
and then the dirty box is cleared, so the offscreen is clean again for the next layer at
that depth. A nested layer's composite counts as a draw into its parent layer, with its
dirty box as bounds. Pixels outside the dirty box are transparent, so leaving them out of
the overlay (source-atop) and the composite (source-over) changes nothing.

- **Software:** the composite is `fill_rect` of the dirty box with the layer as a pattern
  (exactly what tiny-skia's `draw_pixmap` does with the whole pixmap's rect), and the
  clear fills the box's rows with 0.
- **wgpu:** the plan records each layer's dirty box from the instances it adds. The
  `ClearLayer` op at the push goes away; the overlay and composite passes are scissored to
  the box, and a scissored pass with a new non-blending pipeline writes transparent
  pixels over the box afterwards. If a frame fails between a layer's push and its clear
  (an error from `render`), the next frame clears every layer offscreen fully first.

Partial repaint, clips inside and around layers, and the clip fast paths work as before.

## Scope

In scope: bounded layers in both renderers, a hidden switch to compare with the old path,
two `FrameStats` fields, a reference Scene that reuses layers, and the measurement.

Out of scope:

- Retained layer textures (see Purpose and open question 1).
- Layer offscreens smaller than the target (an atlas of layer textures, or textures sized
  to the dirty box); the bounded work is what matters, the memory stays as today.
- The headless renderer (it draws nothing).

## Public API

No public API change. Hidden items for tests and measurements, as in [clips](clips.md):

```rust
impl SoftRenderer /* and WgpuRenderer */ {
    /// Turns bounded layers on (the default) or off, so tests can compare with the old path.
    #[doc(hidden)]
    pub fn set_layer_fast_paths(&mut self, on: bool);
}

pub struct FrameStats {
    // ... the fields of the clips spec, and:
    /// Layers drawn (pushed with something left to draw).
    pub layers: u32,
    /// Layer pixels composited, plus layer pixels cleared.
    pub layer_pixels: u64,
}
```

## Behavior

- **RENDER-CONF-16:** A reference Scene `layer_reuse` (100 × 100) draws, on a white
  background:
  - two sibling layers at the same depth with different content, the second smaller than
    the first, so a stale first layer would show;
  - a layer with an overlay color holding a nested layer;
  - a layer holding a blurred shadow (its bounds reach past its shape), glyphs and a
    rotated fill;
  - a layer partly outside the frame, a layer inside a clip and a clip inside a layer;
  - an empty layer, and a layer at opacity 0.

  Its golden is produced by the software renderer before this part changes it (the
  `test:` commit).
- **RENDER-SOFT-33:** With bounded layers on, the software renderer draws every reference
  Scene, at scale factors 1, 1.5 and 2, pixel-identically to the same renderer with them
  off, also when one renderer draws them one after another (layers left clean); partial
  repaints (RENDER-SOFT-30) still equal full ones.
- **RENDER-SOFT-34:** A layer's work covers only its dirty box: a frame of 1280 × 720 with
  one layer holding a 100 × 100 fill reports `layers == 1` and `layer_pixels` at most
  2 × 102 × 102 (composited and cleared, with the 1 px slack); with bounded layers off it
  reports at least 1280 × 720.
- **RENDER-WGPU-30:** With bounded layers on, the wgpu renderer draws every reference
  Scene, at scale factors 1, 1.5 and 2, pixel-identically to the same renderer with them
  off, also one after another in one renderer; partial repaints (RENDER-WGPU-22) still
  equal full ones.
- **RENDER-WGPU-31:** The same frame as RENDER-SOFT-34 reports `layers == 1` and
  `layer_pixels` at most 2 × 104 × 104 (2 px of slack); with bounded layers off at least
  1280 × 720; a custom command inside the layer makes it the whole target.

## Performance and allocation

Targets, measured with the measurement script used above (the gallery's Buttons and Data
grid frames at 1280 × 720 with a 100 × 100 layer):

- Software: the layer adds under 0.5 ms (from 6.4–7.3 ms); a frame of the swatch's fade,
  with partial repaint, under 1 ms (from 8–9 ms).
- wgpu on lavapipe: the layer adds under 1 ms (from 4.7–6.3 ms); on the Intel GPU no
  frame gets slower.
- Frames with a whole-page layer no slower than today.

No allocation per frame after warm-up. The results go into the spec and `PLAN.md`'s
budgets table.

**Measured** (2026-12-14, release, 1280 × 720, Intel Core i5-1235U). The machine was
noisy, so bounded layers were also compared on and off in one process, three rounds each:

| Frame | Before | After |
|---|---|---|
| Buttons + 100 × 100 layer, software | 9.6 ms (no layer: 3.1 ms) | 2.0 ms (no layer: 3.1 ms, within noise) |
| Data grid + 100 × 100 layer, software | 13.4 ms (no layer: 6.2 ms) | 3.9 ms (no layer: 4.9 ms) |
| Swatch fade frame, partial repaint, software | 8.0–9.3 ms | 0.8–1.1 ms |
| Buttons + 100 × 100 layer, lavapipe CPU | 16.3 ms (no layer: 11.7 ms) | 8.5 ms (no layer: 9.1 ms) |
| Data grid + 100 × 100 layer, lavapipe CPU | 25.6 ms (no layer: 19.3 ms) | 22.3 ms (no layer: 21.3 ms) |
| Small layer, on/off A/B, software | 8.3–14.8 ms off | 2.1–7.1 ms on |

A small layer now costs about what its content costs. On the Intel GPU and with a
whole-page layer, the on/off rounds overlap: no change beyond the noise, as expected,
since a whole-page layer still covers the target. The software fade frame is at the 1 ms
target (1.1 ms in the noisiest run).

## Open questions

All four were decided as proposed when the user said "continue":

1. **Retained layer textures.** Proposal: not now. `PLAN.md` part 3b becomes "bounded
   layers" (this spec), and a new part 3c, "retained layer textures", waits for a use case
   that needs it (a large layer whose content stays still while its opacity or position
   animates for long, which also needs transform layers the Scene doesn't have yet).
2. **One switch or two.** Proposal: a separate hidden `set_layer_fast_paths`, so the clip
   and layer paths can be compared independently.
3. **Clearing in wgpu.** Proposal: a scissored pass with a non-blending pipeline that
   writes transparent pixels, rather than `queue.write_texture` of zeros (which copies
   4 bytes per pixel from the CPU) or a clear on the next push (which can't be scissored).
4. **Where this spec lives.** Proposal: `docs/specs/scene/layers.md`, next to `clips.md`.
