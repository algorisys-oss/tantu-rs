//! [`Skeleton`], a placeholder for content that is still loading (zen-ui's `Skeleton`).
//! Spec: `docs/specs/widgets/skeleton.md`.

use tantu_view::core::Color;
use tantu_view::{BuildCx, ElementId, IntoProp, Prop, View};

/// A placeholder for content that is still loading (zen-ui's `Skeleton`): a grey shape
/// that pulses. Compose skeletons with the layout widgets and swap them for the content.
pub struct Skeleton {
    width: Option<f32>,
    height: f32,
    radius: f32,
    circle: bool,
    color: Option<Prop<Color>>,
    animate: Prop<bool>,
    label: Option<Prop<String>>,
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl Skeleton {
    /// A rectangle: fills a bounded width (200 px in an unbounded one), 16 px tall, with
    /// 4 px corners.
    pub fn new() -> Self {
        Skeleton {
            width: None,
            height: 16.0,
            radius: 4.0,
            circle: false,
            color: None,
            animate: Prop::Value(true),
            label: None,
        }
    }

    /// A circle `diameter` across.
    pub fn circle(diameter: f32) -> Self {
        Skeleton {
            width: Some(diameter),
            height: diameter,
            circle: true,
            ..Self::new()
        }
    }

    /// A fixed width instead of filling the available one.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The height (default 16; for a circle, the diameter).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        if self.circle {
            self.width = Some(height);
        }
        self
    }

    /// The corner radius (default 4), at most half the shorter side.
    pub fn border_radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The color (default: the theme's `surface_container_highest`).
    pub fn color(mut self, color: impl IntoProp<Color>) -> Self {
        self.color = Some(color.into_prop());
        self
    }

    /// Whether it pulses (default true).
    pub fn animate(mut self, animate: impl IntoProp<bool>) -> Self {
        self.animate = animate.into_prop();
        self
    }

    /// What a screen reader calls it; without one the skeleton has no accessibility node.
    pub fn semantics_label(mut self, label: impl IntoProp<String>) -> Self {
        self.label = Some(label.into_prop());
        self
    }
}

impl View for Skeleton {
    fn build(self, _cx: &mut BuildCx<'_>) -> ElementId {
        let _ = (
            self.width,
            self.height,
            self.radius,
            self.circle,
            self.color,
            self.animate,
            self.label,
        );
        todo!("WIDGETS-SKELETON-01")
    }
}
