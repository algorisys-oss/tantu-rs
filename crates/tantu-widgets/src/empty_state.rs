//! [`EmptyState`], a placeholder for a list or page with nothing to show (zen-ui's
//! `EmptyState`). Spec: `docs/specs/widgets/empty-state.md`.

use tantu_view::core::{EdgeInsets, Point};
use tantu_view::layout::{BoxConstraints, CrossAxisAlignment, MainAxisSize, RenderConstrainedBox};
use tantu_view::{AnyView, BuildCx, ElementId, IntoProp, Paint, PaintCx, Prop, View};

use tantu_theme::ColorScheme;

use crate::theme::ThemeHandle;
use crate::toggles::circle;
use crate::{Center, Column, ConstrainedBox, Icon, IconData, Padding, Row, SizedBox, Text};

/// The content's largest width.
const MAX_WIDTH: f32 = 360.0;
/// The icon circle's diameter and the icon's size.
const CIRCLE: f32 = 80.0;
const ICON: f32 = 48.0;

/// A placeholder for a list or page with nothing to show (zen-ui's `EmptyState`): an icon,
/// a title, a description and actions, centred in a column. Place it in a `Center`.
pub struct EmptyState {
    title: Prop<String>,
    icon: Option<IconData>,
    description: Option<Prop<String>>,
    actions: Vec<AnyView>,
}

impl EmptyState {
    /// An empty state titled `title`.
    pub fn new(title: impl IntoProp<String>) -> Self {
        EmptyState {
            title: title.into_prop(),
            icon: None,
            description: None,
            actions: Vec::new(),
        }
    }

    /// An icon above the title, in a tinted circle.
    pub fn icon(mut self, icon: IconData) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A line of explanation under the title.
    pub fn description(mut self, description: impl IntoProp<String>) -> Self {
        self.description = Some(description.into_prop());
        self
    }

    /// An action under the description (repeatable): usually a `Button`.
    pub fn action(mut self, action: impl View) -> Self {
        self.actions.push(AnyView::new(action));
        self
    }
}

impl View for EmptyState {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let theme = ThemeHandle::of(cx);
        let text = theme.snapshot().text;
        let mut column = Column::new()
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Center);
        if let Some(icon) = self.icon {
            column = column
                .child(IconCircle {
                    icon: AnyView::new(
                        Icon::new(icon)
                            .size(ICON)
                            .color(theme.color_prop(|c| c.on_surface_variant)),
                    ),
                })
                .child(SizedBox::height(16.0));
        }
        column = column.child(
            Text::new(self.title)
                .style(text.title)
                .color(theme.color_prop(|c| c.on_surface)),
        );
        if let Some(description) = self.description {
            column = column.child(SizedBox::height(8.0)).child(
                Text::new(description)
                    .style(text.body)
                    .color(theme.color_prop(|c| c.on_surface_variant)),
            );
        }
        if !self.actions.is_empty() {
            let row = self.actions.into_iter().fold(
                Row::new().main_axis_size(MainAxisSize::Min).spacing(8.0),
                Row::child,
            );
            column = column.child(SizedBox::height(24.0)).child(row);
        }
        Padding::new(EdgeInsets::all(24.0))
            .child(
                ConstrainedBox::new(BoxConstraints::new(0.0, MAX_WIDTH, 0.0, f32::INFINITY))
                    .child(column),
            )
            .build(cx)
    }
}

/// The icon in its tinted circle (WIDGETS-EMPTY-02).
struct IconCircle {
    icon: AnyView,
}

impl View for IconCircle {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let theme = ThemeHandle::of(cx);
        let id = cx.render(
            RenderConstrainedBox::new(BoxConstraints::tight_for(Some(CIRCLE), Some(CIRCLE))),
            [AnyView::new(Center::new().child(self.icon))],
        );
        cx.set_paint(
            id,
            CirclePaint {
                colors: theme.colors(),
            },
        );
        cx.bind(id, theme.colors_prop(), |e, colors| {
            e.update_paint::<CirclePaint>(|p| p.colors = colors);
        });
        id
    }
}

/// Paints the icon's circle.
struct CirclePaint {
    colors: ColorScheme,
}

impl Paint for CirclePaint {
    fn paint(&self, cx: &mut PaintCx<'_, '_>) {
        let size = cx.size();
        let radius = size.width.min(size.height) / 2.0;
        let center = Point::new(size.width / 2.0, size.height / 2.0);
        cx.scene().fill(
            circle(center, radius),
            self.colors.surface_container_highest,
        );
    }
}
