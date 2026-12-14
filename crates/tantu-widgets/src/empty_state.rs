//! [`EmptyState`], a placeholder for a list or page with nothing to show (zen-ui's
//! `EmptyState`). Spec: `docs/specs/widgets/empty-state.md`.

use tantu_view::{AnyView, BuildCx, ElementId, IntoProp, Prop, View};

use crate::IconData;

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
    fn build(self, _cx: &mut BuildCx<'_>) -> ElementId {
        let _ = (self.title, self.icon, self.description, self.actions);
        todo!("WIDGETS-EMPTY-01")
    }
}
