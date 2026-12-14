//! Tests for `docs/specs/scene/layers.md`, rules RENDER-SOFT-33 and -34: bounded layers draw
//! the same pixels as the old path, and a layer's work stays inside its dirty box.

use tantu_core::{Color, Rect, Size};
use tantu_render_conformance::reference_scenes;
use tantu_render_soft::SoftRenderer;
use tantu_scene::{Layer, Renderer, Resources, Scene};

#[test]
fn render_soft_33_bounded_layers_draw_the_same_pixels() {
    for scale in [1.0f32, 1.5, 2.0] {
        let side = (100.0 * scale) as u32;
        // One renderer draws every Scene in turn, so layers left dirty would show.
        let mut reused = SoftRenderer::new(side, side);
        reused.resize(side, side, scale);
        for reference in reference_scenes() {
            let (scene, resources) = reference.record();
            let mut old = SoftRenderer::new(side, side);
            old.resize(side, side, scale);
            old.set_layer_fast_paths(false);
            old.render(&scene, &resources).expect("render");
            reused.render(&scene, &resources).expect("render");
            assert!(
                old.snapshot() == reused.snapshot(),
                "{} at scale {scale}: bounded layers changed pixels",
                reference.name()
            );
        }
    }
}

/// A 1280 × 720 frame with one layer holding a 100 × 100 fill.
fn one_layer() -> Scene {
    let mut scene = Scene::new();
    let mut b = scene.begin(Size::new(1280.0, 720.0));
    b.fill_rect(Rect::from_ltwh(0.0, 0.0, 1280.0, 720.0), Color::WHITE);
    b.push_layer(Layer {
        opacity: 0.5,
        overlay_color: None,
    });
    b.fill_rect(Rect::from_ltwh(600.0, 300.0, 100.0, 100.0), Color::BLACK);
    b.pop();
    b.finish().expect("balanced");
    scene
}

#[test]
fn render_soft_34_layer_work_stays_in_the_box() {
    let (scene, resources) = (one_layer(), Resources::new());
    let mut renderer = SoftRenderer::new(1280, 720);
    for _ in 0..2 {
        renderer.render(&scene, &resources).expect("render");
        let stats = renderer.last_frame_stats();
        assert_eq!(stats.layers, 1);
        assert!(
            stats.layer_pixels <= 2 * 102 * 102,
            "{} layer pixels",
            stats.layer_pixels
        );
    }
    renderer.set_layer_fast_paths(false);
    renderer.render(&scene, &resources).expect("render");
    assert!(renderer.last_frame_stats().layer_pixels >= 1280 * 720);
}
