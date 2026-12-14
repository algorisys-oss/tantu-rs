//! Tests for `docs/specs/scene/layers.md`, rules RENDER-WGPU-30 and -31: bounded layers draw
//! the same pixels as the old path, and a layer's work stays inside its dirty box. Each test
//! is skipped when there is no GPU adapter.

mod common;

use common::*;
use tantu_core::{Color, Size};
use tantu_render_conformance::reference_scenes;
use tantu_render_wgpu::{CustomCanvas, CustomHandler};
use tantu_scene::{CustomKind, Layer, Renderer, Resources, Scene};

#[test]
fn render_wgpu_30_bounded_layers_draw_the_same_pixels() {
    if gpu(1, 1).is_none() {
        return;
    }
    for scale in [1.0f32, 1.5, 2.0] {
        let side = (100.0 * scale) as u32;
        // One renderer draws every Scene in turn, so layers left dirty would show.
        let mut reused = gpu(side, side).expect("an adapter was found above");
        reused.resize(side, side, scale);
        for reference in reference_scenes() {
            let (scene, resources) = reference.record();
            let mut old = gpu(side, side).expect("an adapter was found above");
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

struct Noop;

impl CustomHandler for Noop {
    fn draw(&mut self, _canvas: CustomCanvas<'_>) {}
}

/// A 1280 × 720 frame with one layer holding a 100 × 100 fill, and a custom command in it
/// when `custom`.
fn one_layer(custom: bool) -> Scene {
    let mut scene = Scene::new();
    let mut b = scene.begin(Size::new(1280.0, 720.0));
    b.fill_rect(r(0.0, 0.0, 1280.0, 720.0), Color::WHITE);
    b.push_layer(Layer {
        opacity: 0.5,
        overlay_color: None,
    });
    b.fill_rect(r(600.0, 300.0, 100.0, 100.0), Color::BLACK);
    if custom {
        b.custom(CustomKind(7), r(10.0, 10.0, 5.0, 5.0), &[]);
    }
    b.pop();
    b.finish().expect("balanced");
    scene
}

#[test]
fn render_wgpu_31_layer_work_stays_in_the_box() {
    let resources = Resources::new();
    let Some(mut renderer) = gpu(1280, 720) else {
        return;
    };
    renderer.register_custom(CustomKind(7), Noop);
    let scene = one_layer(false);
    for _ in 0..2 {
        renderer.render(&scene, &resources).expect("render");
        let stats = renderer.last_frame_stats();
        assert_eq!(stats.layers, 1);
        assert!(
            stats.layer_pixels <= 2 * 104 * 104,
            "{} layer pixels",
            stats.layer_pixels
        );
    }
    // A custom command in the layer dirties the whole target.
    renderer
        .render(&one_layer(true), &resources)
        .expect("render");
    assert!(renderer.last_frame_stats().layer_pixels >= 1280 * 720);
    renderer.set_layer_fast_paths(false);
    renderer.render(&scene, &resources).expect("render");
    assert!(renderer.last_frame_stats().layer_pixels >= 1280 * 720);
}
