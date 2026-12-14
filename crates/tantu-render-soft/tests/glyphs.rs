//! Tests for `docs/specs/render-soft/glyphs.md`, rules RENDER-SOFT-35 and -36: blending glyph
//! coverage straight into the surface draws the same pixels as a pixmap per glyph.

mod common;

use common::*;
use tantu_core::{Affine, Color, Point, Size, Vec2};
use tantu_render_conformance::reference_scenes;
use tantu_render_soft::SoftRenderer;
use tantu_scene::{
    BorderRadius, Clip, FontData, Glyph, Layer, Renderer, Resources, RoundedRect, Scene,
};

const FONT: &[u8] = include_bytes!("../../tantu-text/tests/fonts/LiberationSans-Regular.ttf");

/// Renders `scene` at `scale` with direct glyph blending on and off; panics if they differ.
fn assert_same(name: &str, scene: &Scene, resources: &Resources, scale: f32) {
    let side = (100.0 * scale) as u32;
    let mut images = Vec::new();
    for on in [false, true] {
        let mut renderer = SoftRenderer::new(side, side);
        renderer.resize(side, side, scale);
        renderer.set_glyph_fast_path(on);
        renderer.render(scene, resources).expect("render");
        images.push(renderer.snapshot());
    }
    assert!(
        images[0] == images[1],
        "{name} at scale {scale}: direct glyph blending changed pixels"
    );
}

#[test]
fn render_soft_35_reference_scenes_are_unchanged() {
    for scale in [1.0f32, 1.5, 2.0] {
        for reference in reference_scenes() {
            let (scene, resources) = reference.record();
            assert_same(reference.name(), &scene, &resources, scale);
        }
    }
}

/// A row of glyphs 9 px apart starting at `x`.
fn row(x: f32) -> Vec<Glyph> {
    (36..48)
        .enumerate()
        .map(|(i, id)| Glyph {
            id,
            x: x + 9.0 * i as f32,
            y: 0.0,
        })
        .collect()
}

#[test]
fn render_soft_36_stress_cases_are_unchanged() {
    let mut resources = Resources::new();
    let font = resources.add_font(FontData::new(FONT, 0).expect("not empty"));
    let mut scene = Scene::new();
    let mut b = scene.begin(Size::new(100.0, 100.0));
    b.fill_rect(r(0.0, 0.0, 100.0, 100.0), Color::from_rgb8(230, 240, 250));
    let half = Color::from_rgb8(200, 30, 60).with_alpha(0.45);
    // Partly outside on every side.
    b.glyph_run(font, 16.0, half, Point::new(-6.0, 8.0), &row(0.0));
    b.glyph_run(font, 16.0, Color::BLACK, Point::new(70.0, 104.0), &row(0.0));
    b.glyph_run(
        font,
        30.0,
        Color::BLACK.with_alpha(0.8),
        Point::new(-12.0, 60.0),
        &row(0.0),
    );
    // Non-finite channels.
    let odd = Color {
        r: f32::NAN,
        g: 0.3,
        b: f32::INFINITY,
        a: 0.7,
    };
    b.glyph_run(font, 12.0, odd, Point::new(2.0, 24.0), &row(0.3));
    // Overlapping: the same run twice, one pixel apart.
    b.glyph_run(font, 14.0, half, Point::new(4.0, 38.0), &row(0.0));
    b.glyph_run(font, 14.0, half, Point::new(5.0, 38.0), &row(0.0));
    // Inside a rounded clip.
    b.push_clip(Clip::RoundedRect(RoundedRect::new(
        r(10.0, 42.0, 50.0, 20.0),
        BorderRadius::circular(8.0),
    )));
    b.glyph_run(
        font,
        18.0,
        Color::from_rgb8(20, 90, 40),
        Point::new(6.0, 58.0),
        &row(0.25),
    );
    b.pop();
    // Inside a layer with an overlay color.
    b.push_layer(Layer {
        opacity: 0.6,
        overlay_color: Some(Color::from_rgb8(255, 200, 0).with_alpha(0.5)),
    });
    b.glyph_run(font, 15.0, Color::BLACK, Point::new(30.0, 76.0), &row(0.5));
    b.pop();
    // Under a rotation and a fractional scale.
    b.push_transform(
        Affine::translate(Vec2::new(40.0, 84.0)) * Affine::rotate(0.3) * Affine::scale(1.37),
    );
    b.glyph_run(
        font,
        9.0,
        Color::from_rgb8(10, 10, 140),
        Point::new(0.0, 0.0),
        &row(0.75),
    );
    b.pop();
    b.finish().expect("balanced");
    for scale in [1.0f32, 1.5, 2.0] {
        assert_same("stress", &scene, &resources, scale);
    }
}
