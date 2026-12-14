//! Tests for `docs/specs/scene/clips.md`, rules RENDER-SOFT-31 and -32: the clip fast paths
//! draw the same pixels as the old path, and a clip's mask work stays inside its box.

use tantu_core::{Affine, Rect};
use tantu_render_conformance::{reference_scene, reference_scenes};
use tantu_render_soft::SoftRenderer;
use tantu_scene::{Clip, Command, Renderer, Scene};

/// Each clip's device box (bounds transformed, rounded outward to whole pixels, intersected
/// with the parent's box and the target), and whether the clip is pixel-aligned.
fn clip_boxes(scene: &Scene, scale: f32, size: (u32, u32)) -> Vec<(u64, bool)> {
    let target = Rect::from_ltrb(0.0, 0.0, size.0 as f32, size.1 as f32);
    let mut transform = Affine::IDENTITY;
    let mut transforms = Vec::new();
    let mut boxes: Vec<Rect> = vec![target];
    let mut scopes = Vec::new();
    let mut out = Vec::new();
    for entry in scene.entries() {
        match &entry.command {
            Command::PushTransform(t) => {
                transforms.push(transform);
                transform = transform * *t;
                scopes.push(0);
            }
            Command::PushClip(clip) => {
                let (rect, square) = match clip {
                    Clip::Rect(rect) => (*rect, true),
                    Clip::RoundedRect(shape) => (shape.rect, shape.radii == Default::default()),
                };
                let device = Affine::scale(scale) * transform;
                let [_, b, c, _, _, _] = device.coeffs();
                let bounds = device.transform_rect_bbox(rect);
                let whole = |v: f32| (v - v.round()).abs() <= 1e-3;
                let aligned = square
                    && b.abs() <= 1e-6
                    && c.abs() <= 1e-6
                    && [bounds.left, bounds.top, bounds.right, bounds.bottom]
                        .into_iter()
                        .all(whole);
                let rounded = Rect::from_ltrb(
                    bounds.left.floor(),
                    bounds.top.floor(),
                    bounds.right.ceil(),
                    bounds.bottom.ceil(),
                );
                let parent = *boxes.last().expect("the target is the bottom box");
                let own = parent.intersect(rounded).unwrap_or(Rect::ZERO);
                out.push(((own.width() * own.height()) as u64, aligned));
                boxes.push(own);
                scopes.push(1);
            }
            Command::PushLayer(_) => scopes.push(2),
            Command::PopTransform | Command::PopClip | Command::PopLayer => match scopes.pop() {
                Some(0) => transform = transforms.pop().unwrap_or(Affine::IDENTITY),
                Some(1) => {
                    boxes.pop();
                }
                _ => {}
            },
            _ => {}
        }
    }
    out
}

#[test]
fn render_soft_31_fast_paths_draw_the_same_pixels() {
    for reference in reference_scenes() {
        let (scene, resources) = reference.record();
        for scale in [1.0f32, 1.5, 2.0] {
            let side = (100.0 * scale) as u32;
            let mut images = Vec::new();
            for fast in [false, true] {
                let mut renderer = SoftRenderer::new(side, side);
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

#[test]
fn render_soft_32_mask_work_stays_in_the_box() {
    let reference = reference_scene("clips").expect("the clips reference Scene");
    let (scene, resources) = reference.record();
    let (side, scale) = (800, 8.0);
    let boxes = clip_boxes(&scene, scale, (side, side));
    let bound: u64 = boxes.iter().map(|(area, _)| 2 * area).sum();
    let paths = boxes.iter().filter(|(_, aligned)| !aligned).count() as u32;
    assert_eq!(
        paths, 5,
        "the clips Scene's fractional, rounded and rotated clips"
    );

    let mut renderer = SoftRenderer::new(side, side);
    renderer.resize(side, side, scale);
    // Twice, so the second frame zeroes the first one's boxes.
    for _ in 0..2 {
        renderer.render(&scene, &resources).expect("render");
        let stats = renderer.last_frame_stats();
        assert!(
            stats.mask_pixels <= bound,
            "{} mask pixels, at most {bound}",
            stats.mask_pixels
        );
        assert_eq!(stats.paths_rasterized, paths);
        assert_eq!(stats.passes, 0);
    }
    // The old path writes whole masks.
    renderer.set_clip_fast_paths(false);
    renderer.render(&scene, &resources).expect("render");
    assert!(renderer.last_frame_stats().mask_pixels > bound);
}
