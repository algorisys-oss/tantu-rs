//! [`SoftRenderer`] and the custom-command handler API.

use std::collections::HashMap;
use std::fmt;

use tantu_core::{Affine, Color, Rect};
use tantu_scene::{
    BorderRadius, BoxShadow, Clip, Command, CustomKind, FontData, FrameStats, Glyph, GlyphRun,
    ImageData, ImageDraw, ImageId, ImageSampling, Layer, RenderError, RenderReport, Renderer,
    Resources, RoundedRect, Scene,
};
use tantu_text::GlyphRasterizer;
use tiny_skia::{
    BlendMode, FillRule, FilterQuality, IntSize, Mask, Paint, Path, PathBuilder, PathSegment,
    Pattern, Pixmap, PixmapPaint, PremultipliedColorU8, Shader, SpreadMode, Transform,
};

use crate::blur;

/// Draws one kind of custom command.
pub trait CustomHandler {
    /// Draw `canvas.data` into `canvas.pixmap`, inside `canvas.bounds`.
    fn draw(&mut self, canvas: CustomCanvas<'_>);
}

/// What a custom handler draws into.
pub struct CustomCanvas<'a> {
    /// The target (or the open layer's offscreen target), premultiplied RGBA8.
    pub pixmap: tiny_skia::PixmapMut<'a>,
    /// Maps the command's local coordinates to target pixels (current transform × scale factor).
    pub transform: tiny_skia::Transform,
    /// The current clip as a mask over the pixmap, if any clip is open.
    pub clip: Option<&'a tiny_skia::Mask>,
    /// The command's bounds, in local coordinates.
    pub bounds: Rect,
    /// The command's bytes (`Scene::custom_data`).
    pub data: &'a [u8],
}

/// A renderer that draws Scenes into an in-memory RGBA8 target on the CPU.
pub struct SoftRenderer {
    width: u32,
    height: u32,
    scale_factor: f32,
    /// `None` when the target has no pixels (0 width or height) or couldn't be allocated.
    target: Option<Pixmap>,
    handlers: HashMap<CustomKind, Box<dyn CustomHandler>>,
    /// Uploaded (premultiplied) images. Handles are never reused, so an entry stays valid while
    /// its handle is in the resources.
    images: HashMap<ImageId, Pixmap>,
    /// The `Resources::revision` the image cache was last pruned at.
    images_revision: Option<u64>,
    /// Offscreen targets for open layers, by nesting depth; reused between frames.
    layers: Vec<Pixmap>,
    /// Clip masks, by nesting depth (each already intersected with the outer ones).
    clips: Vec<Mask>,
    /// Per clip mask, the device box outside which it is all 0 (`None`: all 0).
    clip_written: Vec<Option<DeviceBox>>,
    /// A target-sized mask clip paths are rasterized into, and the box it may be non-zero in.
    path_mask: Option<(Mask, Option<DeviceBox>)>,
    /// Whether the clip fast paths are on (`docs/specs/scene/clips.md`).
    fast_clips: bool,
    /// Whether bounded layers are on (`docs/specs/scene/layers.md`).
    fast_layers: bool,
    /// Whether glyphs are blended straight into the surface (`docs/specs/render-soft/glyphs.md`).
    fast_glyphs: bool,
    /// The last glyph color's bits and its [`glyph_sources`], kept between runs and frames.
    glyph_sources: Box<([u32; 4], [[f32; 4]; 256])>,
    /// Per layer offscreen, the device box outside which it is transparent (`None`: all of it).
    layer_dirty: Vec<Option<DeviceBox>>,
    /// Work done by the last frame.
    stats: FrameStats,
    /// Scratch space for blurred shadows.
    blur: blur::Scratch,
    /// Glyph coverage masks (shared code with the wgpu renderer).
    glyphs: GlyphRasterizer,
    /// Size and scale factor (bits) of the last frame drawn completely, when the target still
    /// holds it, so the next frame may repaint only its damage (RENDER-SOFT-29).
    last_frame: Option<(u32, u32, u32)>,
    /// The damaged area of a partial repaint, as a mask under every clip.
    damage_mask: Option<Mask>,
    /// The damaged device rects of a partial repaint.
    damage_rects: Vec<tiny_skia::IntRect>,
}

/// Something pushed and not yet popped while drawing a frame.
#[derive(Clone, Copy)]
enum Scope {
    Transform,
    Clip,
    Layer(Layer),
}

impl SoftRenderer {
    /// A `width × height` physical-pixel target, scale factor 1, fully transparent.
    pub fn new(width: u32, height: u32) -> SoftRenderer {
        SoftRenderer {
            width,
            height,
            scale_factor: 1.0,
            target: Pixmap::new(width, height),
            handlers: HashMap::new(),
            images: HashMap::new(),
            images_revision: None,
            layers: Vec::new(),
            clips: Vec::new(),
            clip_written: Vec::new(),
            path_mask: None,
            fast_clips: true,
            fast_layers: true,
            fast_glyphs: true,
            glyph_sources: Box::new(([u32::MAX; 4], [[0.0; 4]; 256])),
            layer_dirty: Vec::new(),
            stats: FrameStats::default(),
            blur: blur::Scratch::default(),
            glyphs: GlyphRasterizer::new(),
            last_frame: None,
            damage_mask: None,
            damage_rects: Vec::new(),
        }
    }

    /// Current target width and height in physical pixels.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Current scale factor.
    pub fn scale_factor(&self) -> f32 {
        self.scale_factor
    }

    /// Draw custom commands of `kind` with `handler`, replacing any earlier handler for it.
    pub fn register_custom(&mut self, kind: CustomKind, handler: impl CustomHandler + 'static) {
        self.handlers.insert(kind, Box::new(handler));
    }
    /// Turns the clip fast paths (pixel-aligned scissors, bounded masks) on (the
    /// default) or off, so tests can compare against the old path (`docs/specs/scene/clips.md`).
    #[doc(hidden)]
    pub fn set_clip_fast_paths(&mut self, on: bool) {
        self.fast_clips = on;
    }

    /// Turns bounded layers on (the default) or off, so tests can compare with the old path
    /// (`docs/specs/scene/layers.md`).
    #[doc(hidden)]
    pub fn set_layer_fast_paths(&mut self, on: bool) {
        self.fast_layers = on;
    }

    /// Turns direct glyph blending on (the default) or off, so tests can compare with the old
    /// path (`docs/specs/render-soft/glyphs.md`).
    #[doc(hidden)]
    pub fn set_glyph_fast_path(&mut self, on: bool) {
        self.fast_glyphs = on;
    }

    /// Work done by the last `render`, for tests and measurements.
    #[doc(hidden)]
    pub fn last_frame_stats(&self) -> FrameStats {
        self.stats
    }

    /// The target's pixels as straight-alpha RGBA8. `None` for a 0-width or 0-height target.
    pub fn snapshot(&self) -> Option<ImageData> {
        let target = self.target.as_ref()?;
        let pixels: Vec<u8> = target
            .pixels()
            .iter()
            .flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            })
            .collect();
        ImageData::rgba8(target.width(), target.height(), pixels).ok()
    }

    /// Drops cached images whose handle is no longer in `resources` (contract item 6).
    fn prune_images(&mut self, resources: &Resources) {
        if self.images_revision != Some(resources.revision()) {
            self.images.retain(|id, _| resources.image(*id).is_some());
            self.images_revision = Some(resources.revision());
        }
    }
}

impl Renderer for SoftRenderer {
    fn resize(&mut self, width: u32, height: u32, scale_factor: f32) {
        // The next frame repaints everything (RENDER-SOFT-29).
        self.last_frame = None;
        self.scale_factor = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };
        if (width, height) != (self.width, self.height) || self.target.is_none() {
            self.width = width;
            self.height = height;
            self.target = Pixmap::new(width, height);
        } else if let Some(target) = &mut self.target {
            target.fill(tiny_skia::Color::TRANSPARENT);
        }
    }

    fn render(
        &mut self,
        scene: &Scene,
        resources: &Resources,
    ) -> Result<RenderReport, RenderError> {
        self.stats = FrameStats::default();
        if self.width == 0 || self.height == 0 {
            return Ok(RenderReport::default());
        }
        let handlers = &self.handlers;
        let mut report =
            RenderReport::for_scene(scene, resources, &|kind| handlers.contains_key(&kind));
        self.prune_images(resources);
        let Some(target) = self.target.as_mut() else {
            self.last_frame = None;
            return Err(RenderError::OutOfMemory);
        };
        // Repaint only the damage when the target holds the last frame at this size and
        // scale (RENDER-SOFT-29, -30); otherwise everything.
        let key = (self.width, self.height, self.scale_factor.to_bits());
        let partial = match scene.damage() {
            tantu_scene::Damage::Rects(rects) if self.last_frame == Some(key) => Some(rects),
            _ => None,
        };
        let mut base = None;
        match partial {
            Some(rects) => {
                device_rects(
                    rects,
                    self.scale_factor,
                    self.width,
                    self.height,
                    &mut self.damage_rects,
                );
                if self.damage_rects.is_empty() {
                    report.repainted_pixels = 0;
                    return Ok(report);
                }
                let mask = match self.damage_mask.take() {
                    Some(mask) if (mask.width(), mask.height()) == (self.width, self.height) => {
                        Some(mask)
                    }
                    _ => Mask::new(self.width, self.height),
                };
                let Some(mut mask) = mask else {
                    self.last_frame = None;
                    return Err(RenderError::OutOfMemory);
                };
                let data = mask.data_mut();
                data.fill(0);
                let mut clear = tiny_skia::Paint::default();
                clear.set_color(tiny_skia::Color::TRANSPARENT);
                clear.blend_mode = BlendMode::Source;
                clear.anti_alias = false;
                for rect in &self.damage_rects {
                    for y in rect.top()..rect.bottom() {
                        let row = (y as usize) * (self.width as usize);
                        data[row + rect.left() as usize..row + rect.right() as usize].fill(255);
                    }
                    target.fill_rect(rect.to_rect(), &clear, Transform::identity(), None);
                }
                report.repainted_pixels = data.iter().filter(|&&v| v == 255).count() as u64;
                self.damage_mask = Some(mask);
                base = self.damage_mask.as_ref();
            }
            None => {
                target.fill(tiny_skia::Color::TRANSPARENT);
                report.repainted_pixels = u64::from(self.width) * u64::from(self.height);
                // A full repaint draws through a fully open mask too: tiny-skia blends
                // masked draws in another pipeline, and partial repaints must match full ones
                // pixel for pixel (RENDER-SOFT-30).
                let mask = match self.damage_mask.take() {
                    Some(mask) if (mask.width(), mask.height()) == (self.width, self.height) => {
                        Some(mask)
                    }
                    _ => Mask::new(self.width, self.height),
                };
                if let Some(mut mask) = mask {
                    mask.data_mut().fill(255);
                    self.damage_mask = Some(mask);
                    base = self.damage_mask.as_ref();
                }
            }
        }

        let mut frame = FrameState {
            target,
            layers: &mut self.layers,
            clips: &mut self.clips,
            clip_written: &mut self.clip_written,
            path_mask: &mut self.path_mask,
            fast_clips: self.fast_clips,
            clip_boxes: Vec::new(),
            fast_layers: self.fast_layers,
            fast_glyphs: self.fast_glyphs,
            glyph_sources: &mut self.glyph_sources,
            layer_dirty: &mut self.layer_dirty,
            layer_boxes: Vec::new(),
            stats: &mut self.stats,
            images: &mut self.images,
            handlers: &mut self.handlers,
            blur: &mut self.blur,
            glyphs: &mut self.glyphs,
            scale: self.scale_factor,
            transform: Affine::IDENTITY,
            transforms: Vec::new(),
            scopes: Vec::new(),
            clip_depth: 0,
            layer_depth: 0,
            base,
            partial: partial.is_some(),
        };
        // During a partial repaint, draws whose bounds miss every damaged rect are skipped:
        // the base mask would discard all of their pixels anyway.
        let damage: &[tiny_skia::IntRect] = if partial.is_some() {
            &self.damage_rects
        } else {
            &[]
        };
        // Depth inside a scope hidden by a non-finite transform or clip (SCENE-RENDER-04).
        let mut hidden = 0usize;
        for entry in scene.entries() {
            let command = &entry.command;
            if hidden > 0 {
                match command {
                    Command::PushClip(_) | Command::PushTransform(_) | Command::PushLayer(_) => {
                        hidden += 1;
                    }
                    Command::PopClip | Command::PopTransform | Command::PopLayer => hidden -= 1,
                    _ => {}
                }
                continue;
            }
            match command {
                Command::PushTransform(t) if !t.is_finite() => hidden = 1,
                Command::PushClip(clip) if !clip_is_finite(clip) => hidden = 1,
                Command::PushTransform(t) => frame.push_transform(*t),
                Command::PushClip(clip) => frame.push_clip(clip),
                Command::PushLayer(layer) => frame.push_layer(*layer),
                Command::PopClip | Command::PopTransform | Command::PopLayer => frame.pop(),
                draw if !is_drawable(draw, scene) => {}
                draw if !damage.is_empty()
                    && misses(damage, frame.transform, frame.scale, scene, draw) => {}
                // A draw whose bounds miss the open clip's box would be masked away entirely.
                draw if frame.fast_clips
                    && frame.clip_depth > 0
                    && frame.misses_clip(scene, draw) => {}
                draw if frame.fast_layers && frame.layer_depth > 0 && {
                    frame.dirty_layer(scene, draw);
                    false
                } => {}
                Command::Fill { shape, color } => frame.fill(shape, *color),
                Command::Stroke {
                    shape,
                    width,
                    color,
                } => frame.stroke(shape, *width, *color),
                Command::BoxShadow(shadow) => frame.box_shadow(shadow),
                Command::Image(image) => frame.image(image, resources),
                Command::GlyphRun(run) => {
                    // A missing font was counted by `for_scene`; an unreadable one is ours
                    // (RENDER-SOFT-04).
                    if let Some(font) = resources.font(run.font) {
                        if frame.glyphs.readable(run.font, font) {
                            frame.glyph_run(run, scene.glyphs(run), font);
                        } else {
                            report.missing_fonts = report.missing_fonts.saturating_add(1);
                        }
                    }
                }
                Command::Custom(custom) => {
                    frame.custom(custom.kind, custom.bounds, scene.custom_data(custom));
                }
            }
        }
        // Close anything left open (a Scene is always balanced, but stay safe).
        while !frame.scopes.is_empty() {
            frame.pop();
        }
        self.last_frame = Some(key);
        Ok(report)
    }
}

/// Whether `draw`'s bounds (the ones damage is computed from, SCENE-DAMAGE-03) miss every
/// damaged device rect. Conservative: unknown bounds never miss.
fn misses(
    damage: &[tiny_skia::IntRect],
    transform: Affine,
    scale: f32,
    scene: &Scene,
    draw: &Command,
) -> bool {
    let Some([l, t, r, b]) = draw_bounds(transform, scale, scene, draw) else {
        return false;
    };
    damage.iter().all(|d| {
        r <= d.left() as f32
            || l >= d.right() as f32
            || b <= d.top() as f32
            || t >= d.bottom() as f32
    })
}

/// `draw`'s device bounds `[left, top, right, bottom]` (the ones damage is computed from,
/// SCENE-DAMAGE-03, with one pixel of slack for anti-aliasing); `None` when unknown (custom
/// commands, empty glyph runs, non-finite values).
fn draw_bounds(transform: Affine, scale: f32, scene: &Scene, draw: &Command) -> Option<[f32; 4]> {
    let local = match draw {
        Command::Fill { shape, .. } => shape.rect,
        Command::Stroke { shape, width, .. } => shape.rect.inflate(width.abs() / 2.0),
        Command::BoxShadow(shadow) => {
            let sigma = shadow.blur_radius.max(0.0) * 0.577_35 + 0.5;
            shadow
                .shape
                .rect
                .translate(shadow.offset)
                .inflate(shadow.spread_radius + 3.0 * sigma)
        }
        Command::Image(image) => image.dest,
        Command::GlyphRun(run) => {
            let glyphs = scene.glyphs(run);
            let first = glyphs.first()?;
            let (mut left, mut top, mut right, mut bottom) = (first.x, first.y, first.x, first.y);
            for glyph in glyphs {
                left = left.min(glyph.x);
                top = top.min(glyph.y);
                right = right.max(glyph.x);
                bottom = bottom.max(glyph.y);
            }
            Rect::from_ltrb(left, top, right, bottom)
                .translate(tantu_core::Vec2::new(run.origin.x, run.origin.y))
                .inflate(run.font_size.abs())
        }
        _ => return None,
    };
    let bounds = transform.transform_rect_bbox(local);
    // One device pixel of slack for anti-aliasing.
    let device = [
        bounds.left * scale - 1.0,
        bounds.top * scale - 1.0,
        bounds.right * scale + 1.0,
        bounds.bottom * scale + 1.0,
    ];
    device.iter().all(|v| v.is_finite()).then_some(device)
}

impl fmt::Debug for SoftRenderer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SoftRenderer")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("scale_factor", &self.scale_factor)
            .field("custom_kinds", &self.handlers.keys().collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

/// Drawing state for one frame, borrowing the renderer's buffers.
struct FrameState<'a> {
    target: &'a mut Pixmap,
    layers: &'a mut Vec<Pixmap>,
    clips: &'a mut Vec<Mask>,
    clip_written: &'a mut Vec<Option<DeviceBox>>,
    path_mask: &'a mut Option<(Mask, Option<DeviceBox>)>,
    fast_clips: bool,
    /// The device box of each open clip, outermost first.
    clip_boxes: Vec<DeviceBox>,
    fast_layers: bool,
    fast_glyphs: bool,
    glyph_sources: &'a mut ([u32; 4], [[f32; 4]; 256]),
    layer_dirty: &'a mut Vec<Option<DeviceBox>>,
    /// The dirty box of each open layer, outermost first (bounded layers only).
    layer_boxes: Vec<DeviceBox>,
    stats: &'a mut FrameStats,
    images: &'a mut HashMap<ImageId, Pixmap>,
    handlers: &'a mut HashMap<CustomKind, Box<dyn CustomHandler>>,
    blur: &'a mut blur::Scratch,
    glyphs: &'a mut GlyphRasterizer,
    scale: f32,
    /// Local-to-scene transform of the current scope.
    transform: Affine,
    /// Outer transforms saved by `push_transform`.
    transforms: Vec<Affine>,
    scopes: Vec<Scope>,
    clip_depth: usize,
    layer_depth: usize,
    /// The damaged area under every clip during a partial repaint, or a fully open mask
    /// during a full one (RENDER-SOFT-29, -30).
    base: Option<&'a Mask>,
    /// Whether this is a partial repaint (custom handlers see the base mask as a clip only
    /// then).
    partial: bool,
}

impl FrameState<'_> {
    /// Draws a glyph run (RENDER-SOFT-27, -28): each glyph's mask at device size, placed at its
    /// device position, composited in the run's color through the current clip and layer.
    fn glyph_run(&mut self, run: &GlyphRun, glyphs: &[Glyph], font: &FontData) {
        let ts = self.device_transform();
        let scale = (ts.sx * ts.sy - ts.kx * ts.ky).abs().sqrt();
        let size = run.font_size * scale;
        if !(size.is_finite() && size > 0.0) {
            return;
        }
        let [r, g, b, a] = [run.color.r, run.color.g, run.color.b, run.color.a].map(|c| {
            if c.is_finite() {
                c.clamp(0.0, 1.0)
            } else {
                0.0
            }
        });
        let (width, height) = (self.target.width() as i64, self.target.height() as i64);
        // The run's source color at each coverage value, rebuilt when the color changes
        // (RENDER-SOFT-35). `[u32::MAX; 4]` (NaN bits) never matches a clamped color.
        let bits = [r, g, b, a].map(f32::to_bits);
        if self.fast_glyphs && self.glyph_sources.0 != bits {
            *self.glyph_sources = (bits, glyph_sources([r, g, b, a]));
        }
        for glyph in glyphs {
            let mut p = tiny_skia::Point::from_xy(run.origin.x + glyph.x, run.origin.y + glyph.y);
            ts.map_point(&mut p);
            if !(p.x.abs() < MAX_DEVICE_COORD && p.y.abs() < MAX_DEVICE_COORD) {
                continue;
            }
            let Some(mask) = self.glyphs.mask(run.font, font, glyph.id, size, p.x) else {
                continue;
            };
            let x = p.x.floor() as i64 + i64::from(mask.left);
            let y = p.y.round() as i64 + i64::from(mask.top);
            let (w, h) = (i64::from(mask.width), i64::from(mask.height));
            if x >= width || y >= height || x + w <= 0 || y + h <= 0 {
                continue;
            }
            if self.fast_glyphs {
                let target = match self.layer_depth.checked_sub(1) {
                    Some(i) => &mut self.layers[i],
                    None => &mut *self.target,
                };
                let clip = self
                    .clip_depth
                    .checked_sub(1)
                    .map(|i| &self.clips[i])
                    .or(self.base);
                blend_glyph(target, clip, &mask, x, y, &self.glyph_sources.1);
                continue;
            }
            let Some(mut pixmap) = Pixmap::new(mask.width, mask.height) else {
                continue;
            };
            for (pixel, &coverage) in pixmap.pixels_mut().iter_mut().zip(mask.coverage.iter()) {
                let alpha = a * f32::from(coverage) / 255.0;
                let channel = |c: f32| (c * alpha * 255.0).round() as u8;
                let alpha8 = (alpha * 255.0).round() as u8;
                if let Some(color) =
                    PremultipliedColorU8::from_rgba(channel(r), channel(g), channel(b), alpha8)
                {
                    *pixel = color;
                }
            }
            let (Ok(x), Ok(y)) = (i32::try_from(x), i32::try_from(y)) else {
                continue;
            };
            let (target, clip) = self.surface();
            target.draw_pixmap(
                x,
                y,
                pixmap.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                clip,
            );
        }
    }

    /// Local coordinates to target pixels.
    fn device_transform(&self) -> Transform {
        let [a, b, c, d, e, f] = self.transform.coeffs();
        let s = self.scale;
        Transform::from_row(a * s, b * s, c * s, d * s, e * s, f * s)
    }

    /// The pixmap commands currently draw into and the current clip mask.
    fn surface(&mut self) -> (&mut Pixmap, Option<&Mask>) {
        let clip = self
            .clip_depth
            .checked_sub(1)
            .map(|i| &self.clips[i])
            .or(self.base);
        let target = match self.layer_depth.checked_sub(1) {
            Some(i) => &mut self.layers[i],
            None => &mut *self.target,
        };
        (target, clip)
    }

    fn push_transform(&mut self, transform: Affine) {
        self.transforms.push(self.transform);
        self.transform = self.transform * transform;
        self.scopes.push(Scope::Transform);
    }

    fn push_clip(&mut self, clip: &Clip) {
        let (w, h) = (self.target.width(), self.target.height());
        let depth = self.clip_depth;
        if self.clips.len() <= depth {
            match Mask::new(w, h) {
                Some(mask) => self.clips.push(mask),
                None => return,
            }
        }
        if (self.clips[depth].width(), self.clips[depth].height()) != (w, h) {
            match Mask::new(w, h) {
                Some(mask) => self.clips[depth] = mask,
                None => return,
            }
            if let Some(written) = self.clip_written.get_mut(depth) {
                *written = None;
            }
        }
        self.clip_written
            .resize(self.clips.len().max(depth + 1), None);
        self.stats.masks_built += 1;
        let shape = match *clip {
            Clip::Rect(rect) => RoundedRect::from_rect(rect),
            Clip::RoundedRect(shape) => shape,
        };
        if self.fast_clips {
            self.push_clip_bounded(depth, &shape);
        } else {
            self.push_clip_whole(depth, &shape);
        }
        self.clip_depth += 1;
        self.scopes.push(Scope::Clip);
    }

    /// The old path: the whole mask is the parent's, intersected with the clip's path.
    fn push_clip_whole(&mut self, depth: usize, shape: &RoundedRect) {
        let (w, h) = (self.target.width(), self.target.height());
        let ts = self.device_transform();
        let (outer, rest) = self.clips.split_at_mut(depth);
        let mask = &mut rest[0];
        match outer.last().or(self.base) {
            Some(parent) => mask.data_mut().copy_from_slice(parent.data()),
            None => mask.data_mut().fill(255),
        }
        self.stats.mask_pixels += u64::from(w) * u64::from(h);
        match rounded_rect_path(shape).and_then(|path| device_path(&path, ts)) {
            Some(path) => {
                self.stats.paths_rasterized += 1;
                mask.intersect_path(&path, FillRule::Winding, true, Transform::identity())
            }
            None => mask.clear(),
        }
        self.clip_written[depth] = Some(DeviceBox::full(w, h));
        let full = DeviceBox::full(w, h);
        let parent = self.clip_boxes.last().copied().unwrap_or(full);
        let own = device_box(&self.transform, self.scale, shape.rect, false);
        self.clip_boxes.push(parent.intersect(own));
    }

    /// The fast path (`docs/specs/scene/clips.md`): the mask is written only inside the clip's
    /// device box, and a pixel-aligned rectangle rasterizes no path.
    fn push_clip_bounded(&mut self, depth: usize, shape: &RoundedRect) {
        let (w, h) = (self.target.width(), self.target.height());
        let full = DeviceBox::full(w, h);
        let parent_box = self.clip_boxes.last().copied().unwrap_or(full);
        let ts = self.device_transform();
        let square = shape.radii == BorderRadius::default();
        let aligned = square && pixel_aligned(&self.transform, self.scale, shape.rect);
        let own = device_box(&self.transform, self.scale, shape.rect, aligned);
        let path = if aligned {
            None
        } else {
            rounded_rect_path(shape).and_then(|path| device_path(&path, ts))
        };
        // A degenerate transform or path clips everything away.
        let bounds = if aligned || path.is_some() {
            parent_box.intersect(own)
        } else {
            DeviceBox::EMPTY
        };
        let (outer, rest) = self.clips.split_at_mut(depth);
        let mask = &mut rest[0];
        let width = w as usize;
        // Zero the box the mask was last written in; the rest of it is already 0.
        if let Some(old) = self.clip_written[depth].take() {
            old.fill(mask.data_mut(), width, 0);
            self.stats.mask_pixels += old.area();
        }
        self.clip_boxes.push(bounds);
        if bounds.is_empty() {
            return;
        }
        match outer.last().or(self.base) {
            Some(parent) => bounds.copy(parent.data(), mask.data_mut(), width),
            None => bounds.fill(mask.data_mut(), width, 255),
        }
        self.stats.mask_pixels += bounds.area();
        self.clip_written[depth] = Some(bounds);
        let Some(path) = path else {
            return; // pixel-aligned: the parent inside the box is the result
        };
        self.stats.paths_rasterized += 1;
        // Rasterize into a reused target-sized mask (the same coverage as intersect_path),
        // then multiply it in over the box only.
        if self
            .path_mask
            .as_ref()
            .is_none_or(|(m, _)| (m.width(), m.height()) != (w, h))
        {
            match Mask::new(w, h) {
                Some(m) => *self.path_mask = Some((m, None)),
                None => {
                    bounds.fill(mask.data_mut(), width, 0);
                    return;
                }
            }
        }
        let Some((scratch, scratch_written)) = self.path_mask.as_mut() else {
            return;
        };
        if let Some(old) = scratch_written.take() {
            old.fill(scratch.data_mut(), width, 0);
        }
        scratch.fill_path(&path, FillRule::Winding, true, Transform::identity());
        // The path's coverage lies inside its own rounded-out bounds.
        *scratch_written =
            Some(device_box(&self.transform, self.scale, shape.rect, false).intersect(full));
        bounds.multiply(scratch.data(), mask.data_mut(), width);
    }

    /// Whether `draw`'s device bounds miss the open clip's box.
    fn misses_clip(&self, scene: &Scene, draw: &Command) -> bool {
        let Some(b) = self.clip_boxes.last() else {
            return false;
        };
        if b.is_empty() {
            return true;
        }
        let rect = [tiny_skia::IntRect::from_ltrb(
            b.l as i32, b.t as i32, b.r as i32, b.b as i32,
        )];
        match rect {
            [Some(rect)] => misses(&[rect], self.transform, self.scale, scene, draw),
            _ => false,
        }
    }

    fn push_layer(&mut self, layer: Layer) {
        let (w, h) = (self.target.width(), self.target.height());
        let depth = self.layer_depth;
        if self.layers.len() <= depth {
            match Pixmap::new(w, h) {
                Some(pixmap) => self.layers.push(pixmap),
                None => return,
            }
        }
        if (self.layers[depth].width(), self.layers[depth].height()) != (w, h) {
            match Pixmap::new(w, h) {
                Some(pixmap) => self.layers[depth] = pixmap,
                None => return,
            }
        }
        self.layer_dirty
            .resize(self.layers.len().max(depth + 1), None);
        if self.fast_layers {
            // Bounded layers keep their offscreens transparent between uses: clear only what
            // the old path (or a failed frame) may have left.
            if let Some(old) = self.layer_dirty[depth].take() {
                clear_box(&mut self.layers[depth], old);
                self.stats.layer_pixels += old.area();
            }
            self.layer_boxes.push(DeviceBox::EMPTY);
        } else {
            self.layers[depth].fill(tiny_skia::Color::TRANSPARENT);
            self.stats.layer_pixels += u64::from(w) * u64::from(h);
            self.layer_dirty[depth] = Some(DeviceBox::full(w, h));
        }
        self.layer_depth += 1;
        self.scopes.push(Scope::Layer(layer));
    }

    /// Adds `draw`'s device bounds, clipped to the open clip and the target, to the open
    /// layer's dirty box; unknown bounds dirty the whole target.
    fn dirty_layer(&mut self, scene: &Scene, draw: &Command) {
        let (w, h) = (self.target.width(), self.target.height());
        let full = DeviceBox::full(w, h);
        let limit = self.clip_boxes.last().copied().unwrap_or(full);
        let bounds = match draw_bounds(self.transform, self.scale, scene, draw) {
            Some([l, t, r, b]) => {
                let px = |v: f32| v.clamp(0.0, u32::MAX as f32) as u32;
                DeviceBox {
                    l: px(l.floor()),
                    t: px(t.floor()),
                    r: px(r.ceil()),
                    b: px(b.ceil()),
                }
                .intersect(limit)
            }
            None => full,
        };
        self.extend_layer_box(bounds);
    }

    fn extend_layer_box(&mut self, bounds: DeviceBox) {
        if let Some(top) = self.layer_boxes.last_mut() {
            *top = top.union(bounds);
        }
    }

    fn pop(&mut self) {
        match self.scopes.pop() {
            Some(Scope::Transform) => {
                self.transform = self.transforms.pop().unwrap_or(Affine::IDENTITY);
            }
            Some(Scope::Clip) => {
                self.clip_depth = self.clip_depth.saturating_sub(1);
                self.clip_boxes.truncate(self.clip_depth);
            }
            Some(Scope::Layer(layer)) => self.composite_layer(layer),
            None => {}
        }
    }

    /// Applies the overlay color to the top layer and draws it onto the surface below
    /// (RENDER-SOFT-20, -21).
    fn composite_layer(&mut self, layer: Layer) {
        let Some(top) = self.layer_depth.checked_sub(1) else {
            return;
        };
        self.layer_depth = top;
        // The area the layer may hold content in: its dirty box, or all of it.
        let area = if self.fast_layers {
            self.layer_boxes.pop().unwrap_or(DeviceBox::EMPTY)
        } else {
            let pixmap = &self.layers[top];
            DeviceBox::full(pixmap.width(), pixmap.height())
        };
        if !area.is_empty() {
            self.stats.layers += 1;
        }
        let (below, rest) = self.layers.split_at_mut(top);
        let pixmap = &mut rest[0];
        let composited = composite_area(
            pixmap,
            below.last_mut().unwrap_or(&mut *self.target),
            layer,
            area,
        );
        if composited {
            self.stats.layer_pixels += area.area();
        }
        if self.fast_layers {
            clear_box(pixmap, area);
            self.stats.layer_pixels += area.area();
            if composited {
                // The composite is a draw into the layer below, if any.
                self.extend_layer_box(area);
            }
        }
    }

    fn fill(&mut self, shape: &RoundedRect, color: Color) {
        let Some(path) = rounded_rect_path(shape) else {
            return;
        };
        if color.clamp().is_transparent() {
            return;
        }
        let Some(path) = device_path(&path, self.device_transform()) else {
            return;
        };
        let paint = solid_paint(color);
        let (target, clip) = self.surface();
        target.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            clip,
        );
    }

    fn stroke(&mut self, shape: &RoundedRect, width: f32, color: Color) {
        if width <= 0.0 || color.clamp().is_transparent() {
            return;
        }
        let rect = shape.rect;
        let shorter = (rect.right - rect.left).min(rect.bottom - rect.top);
        if width >= shorter / 2.0 {
            self.fill(shape, color);
            return;
        }
        let outer = clamp_radii(shape);
        let inner = RoundedRect::new(
            Rect::from_ltrb(
                rect.left + width,
                rect.top + width,
                rect.right - width,
                rect.bottom - width,
            ),
            tantu_scene::BorderRadius {
                top_left: (outer.radii.top_left - width).max(0.0),
                top_right: (outer.radii.top_right - width).max(0.0),
                bottom_right: (outer.radii.bottom_right - width).max(0.0),
                bottom_left: (outer.radii.bottom_left - width).max(0.0),
            },
        );
        let mut pb = PathBuilder::new();
        push_rounded_rect(&mut pb, &outer);
        push_rounded_rect(&mut pb, &inner);
        let Some(path) = pb.finish() else {
            return;
        };
        let Some(path) = device_path(&path, self.device_transform()) else {
            return;
        };
        let paint = solid_paint(color);
        let (target, clip) = self.surface();
        target.fill_path(
            &path,
            &paint,
            FillRule::EvenOdd,
            Transform::identity(),
            clip,
        );
    }

    fn box_shadow(&mut self, shadow: &BoxShadow) {
        if shadow.color.clamp().is_transparent() {
            return;
        }
        let spread = shadow.spread_radius;
        let r = shadow.shape.rect;
        let radii = clamp_radii(&shadow.shape).radii;
        let grow = |radius: f32| {
            if radius > 0.0 {
                (radius + spread).max(0.0)
            } else {
                0.0
            }
        };
        let shape = RoundedRect::new(
            Rect::from_ltrb(
                r.left - spread + shadow.offset.x,
                r.top - spread + shadow.offset.y,
                r.right + spread + shadow.offset.x,
                r.bottom + spread + shadow.offset.y,
            ),
            tantu_scene::BorderRadius {
                top_left: grow(radii.top_left),
                top_right: grow(radii.top_right),
                bottom_right: grow(radii.bottom_right),
                bottom_left: grow(radii.bottom_left),
            },
        );
        let Some(path) = rounded_rect_path(&shape) else {
            return;
        };
        if shadow.blur_radius <= 0.0 {
            self.fill(&shape, shadow.color);
            return;
        }
        // Flutter's conversion, then into device pixels by the transform's average scale.
        let local_sigma = shadow.blur_radius * 0.57735 + 0.5;
        let ts = self.device_transform();
        let sigma = local_sigma * (ts.sx * ts.sy - ts.kx * ts.ky).abs().sqrt();
        let Some(path) = device_path(&path, ts) else {
            return;
        };
        let paint = solid_paint(shadow.color);
        let scratch = &mut *self.blur;
        let clip = self
            .clip_depth
            .checked_sub(1)
            .map(|i| &self.clips[i])
            .or(self.base);
        let target = match self.layer_depth.checked_sub(1) {
            Some(i) => &mut self.layers[i],
            None => &mut *self.target,
        };
        blur::fill_blurred(target, clip, &path, sigma, &paint, scratch);
    }

    fn image(&mut self, draw: &ImageDraw, resources: &Resources) {
        let Some(data) = resources.image(draw.image) else {
            return;
        };
        let opacity = draw.opacity.clamp(0.0, 1.0);
        if opacity <= 0.0 {
            return;
        }
        if let std::collections::hash_map::Entry::Vacant(slot) = self.images.entry(draw.image) {
            match upload(data) {
                Some(pixmap) => {
                    slot.insert(pixmap);
                }
                None => return,
            }
        }
        let src = draw.src.unwrap_or(Rect::from_ltwh(
            0.0,
            0.0,
            data.width() as f32,
            data.height() as f32,
        ));
        let dest = draw.dest;
        let (src_w, src_h) = (src.right - src.left, src.bottom - src.top);
        let (dest_w, dest_h) = (dest.right - dest.left, dest.bottom - dest.top);
        if !(src_w > 0.0 && src_h > 0.0) {
            return;
        }
        let Some(rect) = tiny_skia::Rect::from_ltrb(dest.left, dest.top, dest.right, dest.bottom)
        else {
            return;
        };
        let ts = self.device_transform();
        let Some(path) = device_path(&PathBuilder::from_rect(rect), ts) else {
            return;
        };
        // Image pixels to local coordinates: src's corner onto dest's, scaled to fill it.
        let pattern_ts = Transform::from_translate(dest.left, dest.top)
            .pre_scale(dest_w / src_w, dest_h / src_h)
            .pre_translate(-src.left, -src.top);
        let quality = match draw.sampling {
            ImageSampling::Nearest => FilterQuality::Nearest,
            ImageSampling::Linear => FilterQuality::Bilinear,
        };
        let FrameState {
            images,
            target,
            layers,
            clips,
            clip_depth,
            layer_depth,
            base,
            ..
        } = self;
        let Some(pixmap) = images.get(&draw.image) else {
            return;
        };
        let paint = Paint {
            shader: Pattern::new(
                pixmap.as_ref(),
                SpreadMode::Pad,
                quality,
                opacity,
                pattern_ts.post_concat(ts),
            ),
            ..Paint::default()
        };
        let clip = clip_depth.checked_sub(1).map(|i| &clips[i]).or(*base);
        let target = match layer_depth.checked_sub(1) {
            Some(i) => &mut layers[i],
            None => &mut **target,
        };
        target.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            clip,
        );
    }

    fn custom(&mut self, kind: CustomKind, bounds: Rect, data: &[u8]) {
        let transform = self.device_transform();
        let FrameState {
            handlers,
            target,
            layers,
            clips,
            clip_depth,
            layer_depth,
            base,
            partial,
            ..
        } = self;
        let Some(handler) = handlers.get_mut(&kind) else {
            return;
        };
        // The open mask of a full repaint isn't a clip to a handler (RENDER-SOFT-22).
        let base = if *partial { *base } else { None };
        let clip = clip_depth.checked_sub(1).map(|i| &clips[i]).or(base);
        let pixmap = match layer_depth.checked_sub(1) {
            Some(i) => &mut layers[i],
            None => &mut **target,
        };
        handler.draw(CustomCanvas {
            pixmap: pixmap.as_mut(),
            transform,
            clip,
            bounds,
            data,
        });
    }
}

/// The damage rects in device pixels, rounded outward and clamped to the target
/// (RENDER-SOFT-29).
fn device_rects(
    rects: &[tantu_core::Rect],
    scale: f32,
    width: u32,
    height: u32,
    out: &mut Vec<tiny_skia::IntRect>,
) {
    out.clear();
    let (w, h) = (width as f32, height as f32);
    for r in rects {
        let left = (r.left * scale).floor().clamp(0.0, w);
        let top = (r.top * scale).floor().clamp(0.0, h);
        let right = (r.right * scale).ceil().clamp(0.0, w);
        let bottom = (r.bottom * scale).ceil().clamp(0.0, h);
        if let Some(rect) =
            tiny_skia::IntRect::from_ltrb(left as i32, top as i32, right as i32, bottom as i32)
        {
            out.push(rect);
        }
    }
}

/// Device coordinates are clamped to ±2^24 pixels before rasterizing: tiny-skia's fixed-point
/// scan converter fails on paths spanning far larger ranges (RENDER-SOFT-24). Everything within
/// the target is unchanged; only geometry far outside it is bent.
const MAX_DEVICE_COORD: f32 = 16_777_216.0;

/// `path` in device pixels: transformed by `ts`, with points clamped to `MAX_DEVICE_COORD`.
/// `None` if the transform fails or nothing is left.
fn device_path(path: &Path, ts: Transform) -> Option<Path> {
    let path = path.clone().transform(ts)?;
    let b = path.bounds();
    let limit = MAX_DEVICE_COORD;
    if b.left() >= -limit && b.top() >= -limit && b.right() <= limit && b.bottom() <= limit {
        return Some(path);
    }
    let c = |p: tiny_skia::Point| (p.x.clamp(-limit, limit), p.y.clamp(-limit, limit));
    let mut pb = PathBuilder::new();
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(p) => {
                let (x, y) = c(p);
                pb.move_to(x, y);
            }
            PathSegment::LineTo(p) => {
                let (x, y) = c(p);
                pb.line_to(x, y);
            }
            PathSegment::QuadTo(p1, p) => {
                let ((x1, y1), (x, y)) = (c(p1), c(p));
                pb.quad_to(x1, y1, x, y);
            }
            PathSegment::CubicTo(p1, p2, p) => {
                let ((x1, y1), (x2, y2), (x, y)) = (c(p1), c(p2), c(p));
                pb.cubic_to(x1, y1, x2, y2, x, y);
            }
            PathSegment::Close => pb.close(),
        }
    }
    pb.finish()
}

/// Premultiplies straight-alpha RGBA8 into a pixmap.
fn upload(image: &ImageData) -> Option<Pixmap> {
    let size = IntSize::from_wh(image.width(), image.height())?;
    let data: Vec<u8> = image
        .pixels()
        .chunks_exact(4)
        .flat_map(|p| {
            let c: PremultipliedColorU8 =
                tiny_skia::ColorU8::from_rgba(p[0], p[1], p[2], p[3]).premultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    Pixmap::from_vec(data, size)
}

fn solid_paint(color: Color) -> Paint<'static> {
    let c = color.clamp();
    let color = tiny_skia::Color::from_rgba(c.r, c.g, c.b, c.a).unwrap_or(tiny_skia::Color::BLACK);
    Paint {
        shader: Shader::SolidColor(color),
        ..Paint::default()
    }
}

fn color_is_finite(color: Color) -> bool {
    color.r.is_finite() && color.g.is_finite() && color.b.is_finite() && color.a.is_finite()
}

fn clip_is_finite(clip: &Clip) -> bool {
    match clip {
        Clip::Rect(rect) => rect.is_finite(),
        Clip::RoundedRect(shape) => rounded_rect_is_finite(shape),
    }
}

fn rounded_rect_is_finite(shape: &RoundedRect) -> bool {
    let r = shape.radii;
    shape.rect.is_finite()
        && r.top_left.is_finite()
        && r.top_right.is_finite()
        && r.bottom_right.is_finite()
        && r.bottom_left.is_finite()
}

/// The same check as `RenderReport::for_scene` (SCENE-RENDER-05): any non-finite value makes a
/// draw command invalid.
fn is_drawable(command: &Command, scene: &Scene) -> bool {
    match command {
        Command::Fill { shape, color } => rounded_rect_is_finite(shape) && color_is_finite(*color),
        Command::Stroke {
            shape,
            width,
            color,
        } => rounded_rect_is_finite(shape) && width.is_finite() && color_is_finite(*color),
        Command::BoxShadow(s) => {
            rounded_rect_is_finite(&s.shape)
                && color_is_finite(s.color)
                && s.offset.is_finite()
                && s.blur_radius.is_finite()
                && s.spread_radius.is_finite()
        }
        Command::Image(i) => {
            i.dest.is_finite() && i.src.is_none_or(Rect::is_finite) && i.opacity.is_finite()
        }
        Command::GlyphRun(run) => {
            run.font_size.is_finite()
                && color_is_finite(run.color)
                && run.origin.is_finite()
                && scene
                    .glyphs(run)
                    .iter()
                    .all(|g| g.x.is_finite() && g.y.is_finite())
        }
        Command::Custom(c) => c.bounds.is_finite(),
        _ => true,
    }
}

/// Negative radii become 0, then all radii are scaled down by one factor until adjacent radii
/// fit their side (the CSS rule; RENDER-SOFT-10).
fn clamp_radii(shape: &RoundedRect) -> RoundedRect {
    let rect = shape.rect;
    let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
    let r = shape.radii;
    let [tl, tr, br, bl] =
        [r.top_left, r.top_right, r.bottom_right, r.bottom_left].map(|v| v.max(0.0));
    let mut factor = 1.0f32;
    for (side, sum) in [(w, tl + tr), (w, bl + br), (h, tl + bl), (h, tr + br)] {
        if sum > side && sum > 0.0 {
            factor = factor.min(side / sum);
        }
    }
    RoundedRect::new(
        rect,
        tantu_scene::BorderRadius {
            top_left: tl * factor,
            top_right: tr * factor,
            bottom_right: br * factor,
            bottom_left: bl * factor,
        },
    )
}

/// The path of a (rounded) rect, or `None` if it is empty or reversed.
fn rounded_rect_path(shape: &RoundedRect) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    push_rounded_rect(&mut pb, &clamp_radii(shape));
    pb.finish()
}

/// Appends a closed (rounded) rect to `pb`; nothing for an empty or reversed rect. Radii must
/// already be clamped.
fn push_rounded_rect(pb: &mut PathBuilder, shape: &RoundedRect) {
    // Control-point distance for a quarter circle drawn with one cubic.
    const K: f32 = 0.552_284_8;
    let Rect {
        left: l,
        top: t,
        right: r,
        bottom: b,
    } = shape.rect;
    if !(r > l && b > t) {
        return;
    }
    let rad = shape.radii;
    let (tl, tr, br, bl) = (
        rad.top_left,
        rad.top_right,
        rad.bottom_right,
        rad.bottom_left,
    );
    pb.move_to(l + tl, t);
    pb.line_to(r - tr, t);
    if tr > 0.0 {
        pb.cubic_to(r - tr + tr * K, t, r, t + tr - tr * K, r, t + tr);
    }
    pb.line_to(r, b - br);
    if br > 0.0 {
        pb.cubic_to(r, b - br + br * K, r - br + br * K, b, r - br, b);
    }
    pb.line_to(l + bl, b);
    if bl > 0.0 {
        pb.cubic_to(l + bl - bl * K, b, l, b - bl + bl * K, l, b - bl);
    }
    pb.line_to(l, t + tl);
    if tl > 0.0 {
        pb.cubic_to(l, t + tl - tl * K, l + tl - tl * K, t, l + tl, t);
    }
    pb.close();
}

/// Applies `layer`'s overlay color to `pixmap` and composites it onto `dest`, both over
/// `area` only (outside it the layer is transparent, so the result is the same, RENDER-SOFT-33);
/// returns whether anything was composited.
fn composite_area(pixmap: &mut Pixmap, dest: &mut Pixmap, layer: Layer, area: DeviceBox) -> bool {
    let full = DeviceBox::full(pixmap.width(), pixmap.height());
    let Some(rect) =
        tiny_skia::Rect::from_ltrb(area.l as f32, area.t as f32, area.r as f32, area.b as f32)
    else {
        return false;
    };
    if let Some(overlay) = layer.overlay_color.filter(|c| color_is_finite(*c)) {
        let mut paint = solid_paint(overlay);
        paint.blend_mode = BlendMode::SourceAtop;
        paint.anti_alias = false;
        pixmap.fill_rect(rect, &paint, Transform::identity(), None);
    }
    // NaN opacity counts as 0 (scene.md, drawing semantics 10).
    let opacity = if layer.opacity.is_nan() {
        0.0
    } else {
        layer.opacity.clamp(0.0, 1.0)
    };
    if opacity <= 0.0 {
        return false;
    }
    if area == full {
        let paint = PixmapPaint {
            opacity,
            blend_mode: BlendMode::SourceOver,
            quality: FilterQuality::Nearest,
        };
        dest.draw_pixmap(0, 0, pixmap.as_ref(), &paint, Transform::identity(), None);
    } else {
        // What `draw_pixmap` does, over `area` instead of the whole pixmap.
        let paint = tiny_skia::Paint {
            shader: tiny_skia::Pattern::new(
                pixmap.as_ref(),
                tiny_skia::SpreadMode::Pad,
                FilterQuality::Nearest,
                opacity,
                Transform::identity(),
            ),
            blend_mode: BlendMode::SourceOver,
            anti_alias: false,
            ..tiny_skia::Paint::default()
        };
        dest.fill_rect(rect, &paint, Transform::identity(), None);
    }
    true
}

/// `v` (in 0..=255) rounded half to even, as tiny-skia's store does. Adding and removing 2^23
/// rounds in the default rounding mode, which is to nearest, ties to even; unlike
/// `f32::round_ties_even`, it needs no library call on targets without SSE 4.1.
fn round_ties_even(v: f32) -> f32 {
    const MAGIC: f32 = 8_388_608.0;
    (v + MAGIC) - MAGIC
}

/// tiny-skia's factor from 8-bit channels to floats.
const FACTOR: f32 = 1.0 / 255.0;

/// For each coverage value, the pixel the old path puts in a glyph's pixmap for `color`
/// (straight, channels in 0..=1), read back as tiny-skia's float pipeline reads it.
fn glyph_sources([r, g, b, a]: [f32; 4]) -> [[f32; 4]; 256] {
    let mut sources = [[0.0; 4]; 256];
    for (coverage, source) in sources.iter_mut().enumerate() {
        let alpha = a * coverage as f32 / 255.0;
        let channel = |c: f32| (c * alpha * 255.0).round() as u8;
        let alpha8 = (alpha * 255.0).round() as u8;
        // A pixel that isn't valid premultiplied color stays transparent in the old path.
        if let Some(src) =
            PremultipliedColorU8::from_rgba(channel(r), channel(g), channel(b), alpha8)
        {
            *source =
                [src.red(), src.green(), src.blue(), src.alpha()].map(|v| f32::from(v) * FACTOR);
        }
    }
    sources
}

/// Blends `mask`'s coverage into `target` with its top-left at device pixel (`x`, `y`),
/// through `clip`, with `sources` from [`glyph_sources`]: the same arithmetic as drawing the
/// glyph's pixmap source-over with tiny-skia (whose `draw_pixmap` runs its float pipeline: a
/// gather, the clip mask, source-over, a store rounding half to even), without the pixmap
/// (RENDER-SOFT-35, -36).
fn blend_glyph(
    target: &mut Pixmap,
    clip: Option<&Mask>,
    mask: &tantu_text::GlyphMask,
    x: i64,
    y: i64,
    sources: &[[f32; 4]; 256],
) {
    let (tw, th) = (i64::from(target.width()), i64::from(target.height()));
    let (mw, mh) = (i64::from(mask.width), i64::from(mask.height));
    let (x0, x1) = (x.max(0), (x + mw).min(tw));
    let (y0, y1) = (y.max(0), (y + mh).min(th));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let clip = clip.map(|m| m.data());
    let stride = tw as usize;
    let data = target.data_mut();
    for py in y0..y1 {
        let row = ((py - y) * mw) as usize;
        for px in x0..x1 {
            let coverage = mask.coverage[row + (px - x) as usize];
            if coverage == 0 {
                continue;
            }
            let index = py as usize * stride + px as usize;
            let mut src = sources[usize::from(coverage)];
            if let Some(clip) = clip {
                match clip[index] {
                    0 => continue,
                    255 => {}
                    m => {
                        let m = f32::from(m) / 255.0;
                        src = src.map(|v| v * m);
                    }
                }
            }
            let inv = 1.0 - src[3];
            let dst = &mut data[index * 4..index * 4 + 4];
            for (d, s) in dst.iter_mut().zip(src) {
                let v = f32::from(*d) * FACTOR * inv + s;
                *d = round_ties_even(v.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
}

/// Makes `area` of `pixmap` transparent.
fn clear_box(pixmap: &mut Pixmap, area: DeviceBox) {
    let width = pixmap.width() as usize * 4;
    let (l, r) = (area.l as usize * 4, area.r as usize * 4);
    let data = pixmap.data_mut();
    for y in area.t as usize..area.b as usize {
        data[y * width + l..y * width + r].fill(0);
    }
}

/// A rectangle of whole device pixels `l..r × t..b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DeviceBox {
    l: u32,
    t: u32,
    r: u32,
    b: u32,
}

impl DeviceBox {
    const EMPTY: DeviceBox = DeviceBox {
        l: 0,
        t: 0,
        r: 0,
        b: 0,
    };

    fn full(w: u32, h: u32) -> DeviceBox {
        DeviceBox {
            l: 0,
            t: 0,
            r: w,
            b: h,
        }
    }

    fn is_empty(&self) -> bool {
        self.r <= self.l || self.b <= self.t
    }

    fn area(&self) -> u64 {
        if self.is_empty() {
            0
        } else {
            u64::from(self.r - self.l) * u64::from(self.b - self.t)
        }
    }

    fn union(self, other: DeviceBox) -> DeviceBox {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        DeviceBox {
            l: self.l.min(other.l),
            t: self.t.min(other.t),
            r: self.r.max(other.r),
            b: self.b.max(other.b),
        }
    }

    fn intersect(self, other: DeviceBox) -> DeviceBox {
        let b = DeviceBox {
            l: self.l.max(other.l),
            t: self.t.max(other.t),
            r: self.r.min(other.r),
            b: self.b.min(other.b),
        };
        if b.is_empty() { DeviceBox::EMPTY } else { b }
    }

    /// The box's span of each row of a `width`-wide buffer.
    fn rows(&self, width: usize) -> impl Iterator<Item = std::ops::Range<usize>> + '_ {
        let (l, r) = (self.l as usize, self.r as usize);
        (self.t as usize..self.b as usize).map(move |y| y * width + l..y * width + r)
    }

    fn fill(&self, data: &mut [u8], width: usize, value: u8) {
        for row in self.rows(width) {
            data[row].fill(value);
        }
    }

    fn copy(&self, from: &[u8], to: &mut [u8], width: usize) {
        for row in self.rows(width) {
            to[row.clone()].copy_from_slice(&from[row]);
        }
    }

    /// `to *= from / 255` inside the box, rounded as tiny-skia's `Mask::intersect_path`.
    fn multiply(&self, from: &[u8], to: &mut [u8], width: usize) {
        for row in self.rows(width) {
            for (a, &b) in to[row.clone()].iter_mut().zip(&from[row]) {
                let prod = u32::from(*a) * u32::from(b) + 128;
                *a = ((prod + (prod >> 8)) >> 8) as u8;
            }
        }
    }
}

/// How far from a whole device pixel an edge may be and still count as on it.
const ALIGNED_EDGE: f32 = 1e-3;

/// Whether `rect` under `transform` × `scale` is a rectangle of whole device pixels: no
/// rotation or skew, and every edge within `ALIGNED_EDGE` of a whole number.
fn pixel_aligned(transform: &Affine, scale: f32, rect: Rect) -> bool {
    let device = Affine::scale(scale) * *transform;
    let [_, b, c, ..] = device.coeffs();
    if b.abs() > 1e-6 || c.abs() > 1e-6 {
        return false;
    }
    let r = device.transform_rect_bbox(rect);
    [r.left, r.top, r.right, r.bottom]
        .into_iter()
        .all(|v| v.is_finite() && (v - v.round()).abs() <= ALIGNED_EDGE)
}

/// `rect`'s device bounding box under `transform` × `scale`, in whole pixels (edges rounded
/// to the nearest pixel when `aligned`, else outward), clamped at 0 and `u32::MAX`.
fn device_box(transform: &Affine, scale: f32, rect: Rect, aligned: bool) -> DeviceBox {
    let r = (Affine::scale(scale) * *transform).transform_rect_bbox(rect);
    let lo = |v: f32| if aligned { v.round() } else { v.floor() };
    let hi = |v: f32| if aligned { v.round() } else { v.ceil() };
    let px = |v: f32| {
        if v.is_nan() {
            0
        } else {
            v.clamp(0.0, u32::MAX as f32) as u32
        }
    };
    let b = DeviceBox {
        l: px(lo(r.left)),
        t: px(lo(r.top)),
        r: px(hi(r.right)),
        b: px(hi(r.bottom)),
    };
    if b.is_empty() { DeviceBox::EMPTY } else { b }
}
