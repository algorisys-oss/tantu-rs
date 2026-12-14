//! Tests for `docs/specs/render-wgpu/partial-repaint.md`, rules RENDER-WGPU-20..24 and 26 (25 is a
//! unit test in `src/renderer.rs`: it needs a window surface's capabilities). Each test is
//! skipped when there is no GPU adapter (see `common::gpu`).

mod common;

use std::cell::Cell;
use std::rc::Rc;

use common::*;
use tantu_core::{Affine, Color, Size};
use tantu_render_conformance::reference_scenes;
use tantu_render_wgpu::{CustomCanvas, CustomHandler};
use tantu_scene::{Command, CustomKind, ElementId, Renderer, Resources, Scene, SceneBuilder};

const RED: Color = Color::from_rgb8(255, 0, 0);
const GREEN: Color = Color::from_rgb8(0, 255, 0);
const WHITE: [u8; 4] = [255, 255, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];

/// Three 30 × 30 boxes (elements 1..=3) on a 100 × 100 frame, element `odd` in white.
fn boxes(odd: u64) -> Scene {
    let mut scene = Scene::new();
    let mut b = scene.begin(Size::new(100.0, 100.0));
    for n in 1..=3u64 {
        b.set_element(ElementId::from_raw(n));
        let color = if n == odd { Color::WHITE } else { Color::BLACK };
        b.fill_rect(r(5.0 + 32.0 * (n - 1) as f32, 5.0, 30.0, 30.0), color);
    }
    b.finish().expect("balanced");
    scene
}

#[test]
fn render_wgpu_20_partial_repaint_keeps_the_rest() {
    let res = Resources::new();
    let Some(mut renderer) = gpu(100, 100) else {
        return;
    };
    renderer.resize(100, 100, 1.0);
    // The first frame repaints everything, even with damage rects.
    let mut first = boxes(0);
    first.diff_damage(&boxes(1));
    let report = renderer.render(&first, &res).expect("render");
    assert_eq!(report.repainted_pixels, 100 * 100);
    // Boxes 2 and 3 both turn white, but only box 2 is damaged: box 3 keeps the last
    // frame's black, proving the target was kept rather than repainted.
    let mut second = Scene::new();
    {
        let mut b = second.begin(Size::new(100.0, 100.0));
        b.add_damage(r(37.0, 5.0, 30.0, 30.0));
        for n in 1..=3u64 {
            b.set_element(ElementId::from_raw(n));
            let color = if n == 1 { Color::BLACK } else { Color::WHITE };
            b.fill_rect(r(5.0 + 32.0 * (n - 1) as f32, 5.0, 30.0, 30.0), color);
        }
        b.finish().expect("balanced");
    }
    let report = renderer.render(&second, &res).expect("render");
    // The 30 × 30 box widened by 2 device pixels on every side.
    assert_eq!(report.repainted_pixels, 34 * 34);
    let image = renderer.snapshot().expect("offscreen");
    assert_px(&image, 50, 20, WHITE, 0);
    assert_px(&image, 80, 20, BLACK, 0);
    assert_px(&image, 20, 20, BLACK, 0);
    assert_px(&image, 50, 60, CLEAR, 0);
    // `Damage::Full` repaints everything: box 3 turns white.
    let report = renderer.render(&all_white_full(), &res).expect("render");
    assert_eq!(report.repainted_pixels, 100 * 100);
    assert_px(&renderer.snapshot().expect("offscreen"), 80, 20, WHITE, 0);
    // A new scale factor repaints everything, even with damage rects.
    renderer.resize(200, 200, 2.0);
    let mut fourth = boxes(3);
    fourth.diff_damage(&boxes(1));
    let report = renderer.render(&fourth, &res).expect("render");
    assert_eq!(report.repainted_pixels, 200 * 200);
    // Then damage is in device pixels: box 1 and box 3 changed, two 60 × 60 device boxes
    // widened to 64 × 64 (box 3 is clipped at the right edge, 136..200).
    let mut fifth = boxes(1);
    fifth.diff_damage(&fourth);
    let report = renderer.render(&fifth, &res).expect("render");
    assert_eq!(report.repainted_pixels, 2 * 64 * 64);
}

/// A full-damage frame with every box white.
fn all_white_full() -> Scene {
    let mut scene = Scene::new();
    let mut b = scene.begin(Size::new(100.0, 100.0));
    for n in 1..=3u64 {
        b.set_element(ElementId::from_raw(n));
        b.fill_rect(
            r(5.0 + 32.0 * (n - 1) as f32, 5.0, 30.0, 30.0),
            Color::WHITE,
        );
    }
    b.damage_all();
    b.finish().expect("balanced");
    scene
}

#[test]
fn render_wgpu_21_empty_damage_draws_nothing() {
    let res = Resources::new();
    let Some(mut renderer) = gpu(100, 100) else {
        return;
    };
    renderer.resize(100, 100, 1.0);
    let first = boxes(2);
    renderer.render(&first, &res).expect("render");
    let before = renderer.snapshot().expect("offscreen");
    // The damage is empty (diffed against an identical Scene) while the content differs from
    // the target: nothing is drawn, so the target keeps the last frame.
    let mut empty = boxes(1);
    empty.diff_damage(&boxes(1));
    assert!(matches!(empty.damage(), tantu_scene::Damage::Rects([])));
    let report = renderer.render(&empty, &res).expect("render");
    assert_eq!(report.repainted_pixels, 0);
    assert_eq!(renderer.snapshot().expect("offscreen"), before);
}

/// Records `scene` again with every draw command as its own element (ids from 1, in order),
/// recoloring draw number `changed` (none when it is 0). As in the software renderer's
/// RENDER-SOFT-30 test.
fn replay(scene: &Scene, changed: u64) -> Scene {
    let mut out = Scene::new();
    let mut b: SceneBuilder<'_> = out.begin(scene.size());
    let mut draw = 0u64;
    for entry in scene.entries() {
        let is_draw = !matches!(
            entry.command,
            Command::PushClip(_)
                | Command::PushTransform(_)
                | Command::PushLayer(_)
                | Command::PopClip
                | Command::PopTransform
                | Command::PopLayer
        );
        if is_draw {
            draw += 1;
            b.set_element(ElementId::from_raw(draw));
        } else {
            b.set_element(entry.element);
        }
        b.set_z_index(entry.z_index);
        let this = is_draw && draw == changed;
        let recolor = |color: Color| {
            if this {
                Color::new(1.0 - color.r, 1.0 - color.g, 0.5, 1.0)
            } else {
                color
            }
        };
        match &entry.command {
            Command::PushClip(clip) => b.push_clip(*clip),
            Command::PushTransform(t) => b.push_transform(*t),
            Command::PushLayer(layer) => b.push_layer(*layer),
            Command::PopClip | Command::PopTransform | Command::PopLayer => b.pop(),
            Command::Fill { shape, color } => b.fill(*shape, recolor(*color)),
            Command::Stroke {
                shape,
                width,
                color,
            } => b.stroke(*shape, *width, recolor(*color)),
            Command::BoxShadow(shadow) => {
                let mut shadow = *shadow;
                shadow.color = recolor(shadow.color);
                b.box_shadow(shadow);
            }
            Command::Image(image) => {
                let mut image = *image;
                if this {
                    image.opacity *= 0.5;
                }
                b.image(image);
            }
            Command::GlyphRun(run) => b.glyph_run(
                run.font,
                run.font_size,
                recolor(run.color),
                run.origin,
                scene.glyphs(run),
            ),
            Command::Custom(custom) => {
                b.custom(custom.kind, custom.bounds, scene.custom_data(custom));
            }
        }
    }
    b.finish().expect("balanced");
    out
}

#[test]
fn render_wgpu_22_partial_equals_full() {
    let mut checked = 0;
    for reference in reference_scenes() {
        let (recorded, res) = reference.record();
        let (w, h) = reference.target_size();
        let scale = reference.scale_factor();
        let base = replay(&recorded, 0);
        let draws = base
            .entries()
            .iter()
            .filter_map(|e| e.element)
            .map(|id| id.to_raw())
            .max()
            .unwrap_or(0);
        let (Some(mut partial), Some(mut full)) = (gpu(w, h), gpu(w, h)) else {
            return;
        };
        partial.resize(w, h, scale);
        full.resize(w, h, scale);
        for changed in 1..=draws {
            partial.render(&base, &res).expect("render");
            let mut next = replay(&recorded, changed);
            next.diff_damage(&base);
            let report = partial.render(&next, &res).expect("render");
            full.render(&replay(&recorded, changed), &res)
                .expect("render");
            assert_eq!(
                partial.snapshot(),
                full.snapshot(),
                "{} with draw {changed} changed (repainted {} px)",
                reference.name(),
                report.repainted_pixels
            );
            checked += 1;
        }
    }
    assert!(checked >= 10, "only {checked} cases");
}

/// Counts its calls and draws nothing.
struct Counter(Rc<Cell<u32>>);

impl CustomHandler for Counter {
    fn draw(&mut self, _canvas: CustomCanvas<'_>) {
        self.0.set(self.0.get() + 1);
    }
}

/// A custom command at (60, 60) and two boxes; element 1's box is `color`.
fn with_custom(color: Color) -> Scene {
    let mut scene = Scene::new();
    let mut b = scene.begin(Size::new(100.0, 100.0));
    b.set_element(ElementId::from_raw(1));
    b.fill_rect(r(5.0, 5.0, 20.0, 20.0), color);
    b.set_element(ElementId::from_raw(2));
    b.custom(CustomKind(7), r(60.0, 60.0, 20.0, 20.0), &[]);
    b.set_element(ElementId::from_raw(3));
    b.fill_rect(r(55.0, 55.0, 30.0, 30.0), color);
    b.finish().expect("balanced");
    scene
}

#[test]
fn render_wgpu_23_custom_commands_in_the_damage_repaint_fully() {
    let res = Resources::new();
    let calls = Rc::new(Cell::new(0));
    let Some(mut renderer) = gpu(100, 100) else {
        return;
    };
    renderer.resize(100, 100, 1.0);
    renderer.register_custom(CustomKind(7), Counter(calls.clone()));
    let first = with_custom(RED);
    renderer.render(&first, &res).expect("render");
    assert_eq!(calls.get(), 1);
    // Only element 1 changes: the damage misses the custom command, which isn't called.
    let mut second = Scene::new();
    {
        let mut b = second.begin(Size::new(100.0, 100.0));
        b.set_element(ElementId::from_raw(1));
        b.fill_rect(r(5.0, 5.0, 20.0, 20.0), GREEN);
        b.set_element(ElementId::from_raw(2));
        b.custom(CustomKind(7), r(60.0, 60.0, 20.0, 20.0), &[]);
        b.set_element(ElementId::from_raw(3));
        b.fill_rect(r(55.0, 55.0, 30.0, 30.0), RED);
        b.finish().expect("balanced");
    }
    second.diff_damage(&first);
    let report = renderer.render(&second, &res).expect("render");
    assert_eq!(calls.get(), 1);
    assert!(report.repainted_pixels < 100 * 100, "{report:?}");
    // Element 3, under the custom command, changes: the frame repaints fully.
    let mut third = with_custom(GREEN);
    third.diff_damage(&second);
    let report = renderer.render(&third, &res).expect("render");
    assert_eq!(calls.get(), 2);
    assert_eq!(report.repainted_pixels, 100 * 100);
}

#[test]
fn render_wgpu_24_repainted_pixels() {
    let res = Resources::new();
    let Some(mut renderer) = gpu(100, 100) else {
        return;
    };
    renderer.resize(100, 100, 1.0);
    let first = boxes(0);
    assert_eq!(
        renderer
            .render(&first, &res)
            .expect("render")
            .repainted_pixels,
        100 * 100
    );
    // Overlapping damage rects count their union once; fractional edges round outward, then
    // every side widens by 2 device pixels.
    let mut second = Scene::new();
    {
        let mut b = second.begin(Size::new(100.0, 100.0));
        b.add_damage(r(10.5, 10.5, 20.0, 20.0)); // 10..31, widened 8..33: 25 × 25
        b.add_damage(r(20.0, 20.0, 20.0, 20.0)); // 18..42: 24 × 24, overlapping 15 × 15
        b.finish().expect("balanced");
    }
    let report = renderer.render(&second, &res).expect("render");
    assert_eq!(report.repainted_pixels, 25 * 25 + 24 * 24 - 15 * 15);
    // A zero-size target draws nothing.
    renderer.resize(0, 0, 1.0);
    assert_eq!(
        renderer
            .render(&first, &res)
            .expect("render")
            .repainted_pixels,
        0
    );
}

/// Element 1 under a 5:1 stretch, element 2 a plain box, element 3 under a 4:1 stretch;
/// `colors` gives each one's color.
fn stretched(colors: [Color; 3]) -> Scene {
    let mut scene = Scene::new();
    let mut b = scene.begin(Size::new(100.0, 100.0));
    b.set_element(ElementId::from_raw(1));
    b.push_transform(Affine::scale_non_uniform(5.0, 1.0));
    b.fill_rect(r(1.0, 5.0, 10.0, 10.0), colors[0]); // device x 5..55, y 5..15
    b.pop();
    b.set_element(ElementId::from_raw(2));
    b.fill_rect(r(70.0, 70.0, 20.0, 20.0), colors[1]);
    b.set_element(ElementId::from_raw(3));
    b.push_transform(Affine::scale_non_uniform(4.0, 1.0));
    b.fill_rect(r(1.0, 40.0, 10.0, 10.0), colors[2]); // device x 4..44, y 40..50
    b.pop();
    b.finish().expect("balanced");
    scene
}

#[test]
fn render_wgpu_26_strongly_stretched_draws_repaint_fully() {
    let res = Resources::new();
    let Some(mut renderer) = gpu(100, 100) else {
        return;
    };
    renderer.resize(100, 100, 1.0);
    let first = stretched([RED, RED, RED]);
    renderer.render(&first, &res).expect("render");
    // The 5:1 stretched element changes: the whole frame repaints.
    let mut second = stretched([GREEN, RED, RED]);
    second.diff_damage(&first);
    let report = renderer.render(&second, &res).expect("render");
    assert_eq!(report.repainted_pixels, 100 * 100);
    // A plain box away from it changes: a partial repaint (24 × 24).
    let mut third = stretched([GREEN, GREEN, RED]);
    third.diff_damage(&second);
    let report = renderer.render(&third, &res).expect("render");
    assert_eq!(report.repainted_pixels, 24 * 24);
    // The 4:1 stretched element changes: still partial (device 4..44 × 40..50, widened).
    let mut fourth = stretched([GREEN, GREEN, GREEN]);
    fourth.diff_damage(&third);
    let report = renderer.render(&fourth, &res).expect("render");
    assert_eq!(report.repainted_pixels, 44 * 14);
}
