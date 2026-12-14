//! Tests for `docs/specs/scene/clips.md`, rules RENDER-WGPU-27..29: the clip fast paths draw
//! the same pixels, pixel-aligned rectangle clips build no mask, other masks stay in their
//! box, and draws share render passes. Each test is skipped when there is no GPU adapter.

mod common;

use common::*;
use tantu_core::{Affine, Color, Point, Vec2};
use tantu_render_conformance::{reference_scene, reference_scenes};
use tantu_scene::{Clip, Command, Glyph, Renderer, Resources, Scene};

#[test]
fn render_wgpu_27_fast_paths_draw_the_same_pixels() {
    if gpu(1, 1).is_none() {
        return;
    }
    for reference in reference_scenes() {
        let (scene, resources) = reference.record();
        for scale in [1.0f32, 1.5, 2.0] {
            let side = (100.0 * scale) as u32;
            let mut images = Vec::new();
            for fast in [false, true] {
                let mut renderer = gpu(side, side).expect("an adapter was found above");
                renderer.resize(side, side, scale);
                renderer.set_clip_fast_paths(fast);
                renderer.render(&scene, &resources).expect("render");
                images.push(renderer.snapshot().expect("a target"));
            }
            assert!(
                images[0] == images[1],
                "{} at scale {scale}: the fast paths changed pixels",
                reference.name()
            );
        }
    }
}

/// The stats of rendering one clip holding a fill, in a 100 × 100 frame at scale 1.
fn one_clip(transform: Affine, clip: Clip) -> Option<tantu_scene::FrameStats> {
    let s = scene(100.0, 100.0, |b| {
        b.push_transform(transform);
        b.push_clip(clip);
        b.fill_rect(r(-50.0, -50.0, 200.0, 200.0), Color::BLACK);
        b.pop();
        b.pop();
    });
    let mut renderer = gpu(100, 100)?;
    renderer.render(&s, &Resources::new()).expect("render");
    Some(renderer.last_frame_stats())
}

#[test]
fn render_wgpu_28_masks_only_where_needed() {
    // Whole device pixels: a scissor, no mask.
    let Some(aligned) = one_clip(Affine::IDENTITY, Clip::Rect(r(10.0, 10.0, 30.0, 20.0))) else {
        return;
    };
    assert_eq!(aligned.masks_built, 0);
    assert_eq!(aligned.mask_pixels, 0);
    // Also after a translation by whole pixels.
    let moved = one_clip(
        Affine::translate(Vec2::new(5.0, 7.0)),
        Clip::Rect(r(10.0, 10.0, 30.0, 20.0)),
    )
    .expect("an adapter");
    assert_eq!(moved.masks_built, 0);

    // Fractional edges: one mask, written only in its box (10..41 × 10..31, widened by 2
    // device pixels: 8..43 × 8..33).
    let fractional =
        one_clip(Affine::IDENTITY, Clip::Rect(r(10.5, 10.25, 30.0, 20.5))).expect("an adapter");
    assert_eq!(fractional.masks_built, 1);
    assert!(fractional.mask_pixels > 0);
    assert!(
        fractional.mask_pixels <= 2 * 35 * 25,
        "{}",
        fractional.mask_pixels
    );

    // Rotated: never pixel-aligned.
    let rotated = one_clip(
        Affine::translate(Vec2::new(50.0, 50.0)) * Affine::rotate(0.3),
        Clip::Rect(r(-10.0, -10.0, 20.0, 20.0)),
    )
    .expect("an adapter");
    assert_eq!(rotated.masks_built, 1);
    assert!(rotated.mask_pixels <= 2 * 100 * 100);
    assert!(rotated.mask_pixels < 2 * 40 * 40, "{}", rotated.mask_pixels);
}

#[test]
fn render_wgpu_29_draws_share_render_passes() {
    // A font, from the text reference Scene.
    let reference = reference_scene("text").expect("the text reference Scene");
    let (text, resources) = reference.record();
    let font = text
        .entries()
        .iter()
        .find_map(|e| match &e.command {
            Command::GlyphRun(run) => Some(run.font),
            _ => None,
        })
        .expect("a glyph run");
    let glyphs = [Glyph {
        id: 36,
        x: 0.0,
        y: 9.0,
    }];
    let cells = |s: &mut Scene| {
        let mut b = s.begin(tantu_core::Size::new(100.0, 100.0));
        for i in 0..50 {
            let (x, y) = ((i % 10) as f32 * 10.0, (i / 10) as f32 * 20.0);
            b.push_clip(Clip::Rect(r(x, y, 10.0, 20.0)));
            b.fill_rect(r(x - 2.0, y, 14.0, 10.0), Color::from_rgb8(40, 80, 220));
            b.glyph_run(
                font,
                10.0,
                Color::BLACK,
                Point::new(x + 1.0, y + 2.0),
                &glyphs,
            );
            b.pop();
        }
        b.finish().expect("balanced");
    };
    let mut s = Scene::new();
    cells(&mut s);
    let Some(mut renderer) = gpu(100, 100) else {
        return;
    };
    renderer.render(&s, &resources).expect("render");
    let fast = renderer.last_frame_stats();
    assert!(fast.passes <= 3, "{} passes", fast.passes);
    renderer.set_clip_fast_paths(false);
    renderer.render(&s, &resources).expect("render");
    let slow = renderer.last_frame_stats();
    assert!(slow.passes > 100, "{} passes", slow.passes);
}
