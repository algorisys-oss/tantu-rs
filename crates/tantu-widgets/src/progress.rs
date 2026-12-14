//! [`LinearProgressIndicator`] and [`CircularProgressIndicator`], zen-ui's `Progress` and
//! `Loading`. Spec: `docs/specs/widgets/progress.md`.

use tantu_view::core::Color;
use tantu_view::{BuildCx, ElementId, IntoProp, Prop, View};

/// A horizontal progress bar (Flutter's `LinearProgressIndicator`; zen-ui's `Progress`):
/// determinate with a value from 0 to 1, an endless animation without one.
pub struct LinearProgressIndicator {
    value: Prop<Option<f64>>,
    color: Option<Prop<Color>>,
    background_color: Option<Prop<Color>>,
    min_height: f32,
    border_radius: f32,
    label: Option<Prop<String>>,
}

impl Default for LinearProgressIndicator {
    fn default() -> Self {
        Self::new()
    }
}

impl LinearProgressIndicator {
    /// An indeterminate bar.
    pub fn new() -> Self {
        LinearProgressIndicator {
            value: Prop::Value(None),
            color: None,
            background_color: None,
            min_height: 4.0,
            border_radius: 0.0,
            label: None,
        }
    }

    /// Makes the bar determinate: the fraction done, 0 to 1 (clamped; NaN counts as 0).
    /// `None` (as a reactive value) makes it indeterminate again.
    pub fn value(mut self, value: impl IntoProp<Option<f64>>) -> Self {
        self.value = value.into_prop();
        self
    }

    /// The bar's color (default: the theme's `primary`).
    pub fn color(mut self, color: impl IntoProp<Color>) -> Self {
        self.color = Some(color.into_prop());
        self
    }

    /// The track's color (default: the theme's `surface_container_highest`).
    pub fn background_color(mut self, color: impl IntoProp<Color>) -> Self {
        self.background_color = Some(color.into_prop());
        self
    }

    /// The bar's height (default 4).
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = height;
        self
    }

    /// Corner radius of the track and the bar (default 0).
    pub fn border_radius(mut self, radius: f32) -> Self {
        self.border_radius = radius;
        self
    }

    /// What a screen reader calls it (default none).
    pub fn semantics_label(mut self, label: impl IntoProp<String>) -> Self {
        self.label = Some(label.into_prop());
        self
    }
}

impl View for LinearProgressIndicator {
    fn build(self, _cx: &mut BuildCx<'_>) -> ElementId {
        let _ = (
            self.value,
            self.color,
            self.background_color,
            self.min_height,
            self.border_radius,
            self.label,
        );
        todo!("WIDGETS-PROGRESS-01")
    }
}

/// A circular progress indicator, or a spinner (Flutter's `CircularProgressIndicator`;
/// zen-ui's `Loading`): determinate with a value from 0 to 1, spinning without one.
pub struct CircularProgressIndicator {
    value: Prop<Option<f64>>,
    color: Option<Prop<Color>>,
    track_color: Option<Prop<Color>>,
    stroke_width: f32,
    label: Option<Prop<String>>,
}

impl Default for CircularProgressIndicator {
    fn default() -> Self {
        Self::new()
    }
}

impl CircularProgressIndicator {
    /// An indeterminate spinner.
    pub fn new() -> Self {
        CircularProgressIndicator {
            value: Prop::Value(None),
            color: None,
            track_color: None,
            stroke_width: 4.0,
            label: None,
        }
    }

    /// As [`LinearProgressIndicator::value`].
    pub fn value(mut self, value: impl IntoProp<Option<f64>>) -> Self {
        self.value = value.into_prop();
        self
    }

    /// The arc's color (default: the theme's `primary`).
    pub fn color(mut self, color: impl IntoProp<Color>) -> Self {
        self.color = Some(color.into_prop());
        self
    }

    /// A full ring drawn under the arc (default: none).
    pub fn track_color(mut self, color: impl IntoProp<Color>) -> Self {
        self.track_color = Some(color.into_prop());
        self
    }

    /// The ring's thickness (default 4).
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = width;
        self
    }

    /// As [`LinearProgressIndicator::semantics_label`].
    pub fn semantics_label(mut self, label: impl IntoProp<String>) -> Self {
        self.label = Some(label.into_prop());
        self
    }
}

impl View for CircularProgressIndicator {
    fn build(self, _cx: &mut BuildCx<'_>) -> ElementId {
        let _ = (
            self.value,
            self.color,
            self.track_color,
            self.stroke_width,
            self.label,
        );
        todo!("WIDGETS-PROGRESS-01")
    }
}
