# Partial repaint in the wgpu renderer (damage part 2)

- **Status:** Implemented (2026-12-14; agreed when the user said "continue" on the six proposals;
  amendments found while implementing are marked review)
- **Crates:** `tantu-render-wgpu` (retained target, damage-limited drawing, copy to the
  surface); no change to `tantu-scene`, the view layer or the runner
- **Plan item:** Phase 5, "Damage tracking and partial repaint; layer caching; GPU texture
  atlas tuning", part 2 (partial repaint in the wgpu renderer, and compositor damage)
- **Related:** [damage, part 1](../scene/damage.md) (`Scene::diff_damage`,
  `repainted_pixels`, RENDER-SOFT-29/30, FACADE-APP-22), [wgpu renderer](renderer.md),
  [renderer contract](../scene/renderer.md), [ADR 0003](../../adr/0003-scene-as-the-renderer-contract.md)

## Purpose

Part 1 made the runner diff each window's Scene against the last one, so every Scene now
reaches the renderer with real damage (`Damage::Rects`, or `Full` on a first frame, a
resize, a scale change or a lost target). The software renderer uses it. The wgpu renderer
ignores it: every frame clears the whole target and draws every command, so a blinking
caret costs as much GPU work as a full redraw, and so do the instance uploads.

This part makes the wgpu renderer repaint only the damage, with the same correctness rule
as the software renderer: **a partial repaint is pixel-identical to a full repaint of the
same Scene.**

## Design

Swapchain images are not preserved between frames: the texture `get_current_texture`
returns holds unknown content. So the renderer keeps its own **retained target**, a
texture in the surface's format that holds the last frame. A frame:

1. **Decides full or partial.** Partial when the Scene's damage is `Rects`, the size and
   scale factor match the last frame's, the last frame rendered without error, and no
   custom command touches the damage (open question 3). Otherwise full.
2. **Opens the base mask on the damage.** The renderer already draws every shape, image
   and glyph through a clip mask, with a target-sized all-white "full mask" as the base
   when no clip is open. A partial frame clears the base mask to 0 and writes 1 into the
   damaged device rects (rounded outward); clip masks multiply the base as they do today.
   A full frame keeps the base all white, as now, so both paths blend through the same
   shaders and the identity rule holds.
3. **Clears only the damage** in the retained target (transparent, replace blend, scissored
   to each rect) instead of clearing the whole target.
4. **Skips draws that miss the damage.** Commands whose bounds (SCENE-DAMAGE-03, one
   device pixel of slack) miss every damaged rect produce no instances, so a small change
   uploads and draws little. Scopes (clips, transforms, layers) are still walked.
5. **Presents** by copying the whole retained target into the surface texture
   (`copy_texture_to_texture`), then presenting. One full-size texture copy per frame is
   the floor of a partial frame's cost.

Offscreen renderers already keep their target between frames, so they need steps 1–4
only. `snapshot()` reads the retained target.

**Compositor damage** (telling the OS which part of the window changed, as
`eglSwapBuffersWithDamage`, `wl_surface.damage_buffer` or `IDXGISwapChain1::Present1` do)
is **out of scope**: wgpu 30 has no API to pass damage at present (no `damage` anywhere in
`wgpu`, `wgpu-core`, `wgpu-hal` 30.0.1). It is recorded as an open question to revisit when
wgpu gains one; the runner already has the rects.

## Scope

In scope: the retained target for window renderers; the damage base mask; scissored
clears; culling draws outside the damage; the copy to the surface; falling back to full
repaints; `repainted_pixels` for this renderer; the identity test over the conformance
Scenes; a measurement with the 10 000-element Scene from part 1.

Out of scope: compositor damage (above); layer caching (part 3); glyph- and texture-atlas
tuning (part 4); sharing a device between windows; MSAA.

## Public API

No new public items. `WgpuRenderer`'s documentation states that frames with `Rects`
damage repaint only the damage (RENDER-WGPU-20), and `CustomCanvas::target` is documented
as the retained target (for a window renderer) rather than the surface texture.

## Behavior

- **RENDER-WGPU-03 (amended):** A **full** repaint starts from a fully transparent target.
  A partial repaint (RENDER-WGPU-20) starts from the last frame, with only the damage
  cleared to transparent.
- **RENDER-WGPU-20:** The renderer keeps the last frame in its target. A Scene whose damage
  is `Rects`, on a target of the same size and scale factor as the last rendered frame,
  after a frame that rendered without error, is repainted only within its damaged rects
  (in device pixels, rounded outward to whole pixels, widened by 2 device pixels on every
  side for this renderer's anti-aliasing, and clipped to the target; amendment found while
  implementing, review). Pixels
  outside them keep the last frame's values exactly. `Damage::Full`, a new size or scale
  factor, the first frame, and the frame after an error (including `TargetLost` and an
  occluded or timed-out surface) repaint everything.
- **RENDER-WGPU-21:** Empty damage (`Rects` with no rects) draws nothing and leaves the
  target unchanged; a window renderer still presents (so the window shows the frame).
- **RENDER-WGPU-22:** A partial repaint is pixel-identical to a full repaint of the same
  Scene, checked as RENDER-SOFT-30: for every conformance reference Scene, each draw
  command recolored in turn, damage from `diff_damage` against the unchanged Scene.
- **RENDER-WGPU-23:** A frame whose damage intersects the bounds of a visible custom
  command repaints fully (custom handlers draw without the clip mask, so they can't be
  limited to the damage). Custom commands outside the damage aren't called.
- **RENDER-WGPU-26:** A partial frame repaints fully when a command it would draw (one
  whose bounds reach the damage) has a transform that stretches one axis more than 4 times
  the other (the ratio of the device transform's singular values). The shaders' coverage
  ramp reaches √ratio device pixels past a shape's edge, so up to 4 it stays inside the
  2-pixel widening of RENDER-WGPU-20 (amendment found while implementing, review).
- **RENDER-WGPU-24:** `RenderReport::repainted_pixels` is the number of device pixels
  inside the widened damaged rects for a partial repaint, the whole target for a full one, and 0
  when nothing was drawn (empty damage, zero-size target, occluded surface).
- **RENDER-WGPU-25:** A window renderer presents the whole retained target each frame. If
  the surface doesn't allow copying into it (its capabilities lack `COPY_DST`), the
  renderer draws straight into the surface texture and repaints fully every frame, as
  today (logged once with `tracing::info!`).

## Performance and allocation

The base mask and the retained target are allocated once per size, like the existing full
mask. Damage rects are kept in a reused buffer. Measure with part 1's scene (10 000 fills,
1280 × 720, one element changing per frame, offscreen, release build, the reference
laptop): the CPU time of a partial `render` call (plan, upload, encode, submit) and the
GPU time if timestamp queries are available. Target: the partial frame's CPU time under
75 % of a full frame's, and its GPU work shrinking with the damage (amended from 25 % while
implementing, review: see below).

Measured (2026-12-14, release, 10 000 fills of 9 × 8 px on a 1280 × 720 offscreen target,
one element changing per frame, median of 60 frames; "with readback" adds `snapshot()`,
which waits for the GPU and reads 3.7 MB back, about 13 ms of each figure):

| | Intel Iris Xe (Vulkan) | llvmpipe (lavapipe) |
|---|---|---|
| Full frame, CPU | 0.813 ms | 0.922 ms |
| Partial frame, CPU (336 px repainted) | 0.565 ms (69 %) | 0.498 ms (54 %) |
| Full frame, with readback | 21.0 ms | 73.2 ms |
| Partial frame, with readback | 13.6 ms | 13.5 ms |

Of the partial frame's CPU time, `RenderReport::for_scene` takes 0.08 ms and the fixed
per-frame cost (encoder, buffers, submit) 0.10 ms; the rest is the plan walking all 10 000
entries, which it must do to follow clip, transform and layer scopes. A lower CPU floor
needs skipping whole subtrees (a spatial index or layer caching, part 3).

## Testing

Offscreen renderers on lavapipe in CI (as the existing wgpu tests), skipped without an
adapter except where `TANTU_REQUIRE_GPU=1`. RENDER-WGPU-25's surface path and the copy to
the surface are checked by the opt-in window test (`TANTU_WINDOW_TESTS=1`), and by
running `examples/counter` and `examples/gallery` by hand: a blinking caret must not leave
trails, and resizing must repaint cleanly.

## Open questions

Proposals from the agent, agreed when the user said "continue" (2026-12-14):

1. **A retained target plus a full copy to the surface**, rather than relying on preserved
   swapchain content (not available in wgpu) or redrawing the damage into every swapchain
   image (which needs per-image damage history and gives no saving with three images).
2. **Reuse the existing full mask as the damage base mask**, so full and partial repaints
   go through the same shaders and the identity rule needs no tolerance (as RENDER-SOFT-30
   needed with tiny-skia's two pipelines).
3. **Custom commands touching the damage force a full repaint** (RENDER-WGPU-23), rather
   than calling handlers once per damage rect with a scissor (that would change
   RENDER-WGPU-15's "called once per entry") or giving handlers the mask texture (an API
   change). Custom commands are rare (charts, 3D views); revisit if one is shown to cost a
   lot.
4. **No compositor damage yet**, because wgpu 30 can't pass it. Options for later: wait
   for wgpu, or present the software renderer through a platform path that takes damage
   (softbuffer's `present_with_damage`, which cpui uses on Linux and Windows).
5. **The retained target uses the surface's format**, so the copy is a plain
   `copy_texture_to_texture` and the pipelines for that format already exist; a surface
   without `COPY_DST` falls back to today's behavior rather than adding a blit pipeline.
6. **The CPU-time target of 25 % of a full frame**; the copy to the surface is GPU work
   and doesn't count against it. *Amended while implementing (review):* 75 %, because the
   plan must still walk every entry (measured 69 % on Intel, 54 % on llvmpipe); the GPU
   saving is the point of this part.

Found while implementing (review):

7. **Anti-aliasing reaches past the damage.** The shaders' coverage ramp (an average of the
   local position's derivatives) extends about √(σmax/σmin) device pixels past a shape's
   geometric edge, where the damage of SCENE-DAMAGE-03 ends. RENDER-WGPU-22 caught it on
   the conformance Scene's ellipse under a 2 × 0.5 scale (8 pixels, 1 px outside the
   damage). The renderer widens damage by 2 device pixels and falls back to a full repaint
   beyond a 4:1 stretch (RENDER-WGPU-26), rather than changing SCENE-DAMAGE-03 (the
   software renderer's coverage stays inside the shape) or the shaders (the goldens and
   the cross-backend tolerance depend on them).
