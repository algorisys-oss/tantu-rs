//! # Tantu: Widgets
//!
//! The standard Tantu widget set. Layout widgets follow Flutter's names, defaults and
//! semantics in `snake_case` (AGENTS.md); every widget is a [`View`](tantu_view::View) built
//! once, with reactive props that update their element at the next frame. Specs:
//! `docs/specs/widgets/`.
//!
//! ```
//! use tantu_view::ViewTree;
//! use tantu_view::layout::{BoxConstraints, NoTextMeasure};
//! use tantu_view::core::Size;
//! use tantu_widgets::{Column, Padding, SizedBox};
//!
//! let mut tree = ViewTree::new(|| {
//!     Padding::all(16.0).child(
//!         Column::new()
//!             .spacing(8.0)
//!             .child(SizedBox::new(50.0, 50.0))
//!             .child(SizedBox::new(50.0, 50.0)),
//!     )
//! });
//! let size = tree.layout(BoxConstraints::loose(Size::new(200.0, 200.0)), &mut NoTextMeasure);
//! assert_eq!(size, Size::new(200.0, 200.0));
//! ```

#![forbid(unsafe_code)]

mod alert;
mod bars;
mod basic;
mod card;
mod combo_box;
mod data_grid;
mod date_picker;
mod dialog;
mod directionality;
mod divider;
mod dock;
mod drag_and_drop;
mod empty_state;
mod file_drop;
mod focus_scope;
mod form;
mod formatter;
mod grid_selection;
mod icon;
#[cfg(feature = "material-icons")]
mod icons;
mod image;
mod layout;
mod layout_grid;
mod list_view;
mod localizations;
mod menu;
mod offstage;
mod opacity;
mod progress;
mod rich_text;
mod scroll;
mod skeleton;
mod slider;
mod split_view;
mod switcher;
mod tab_view;
mod text_editing;
mod text_field;
mod theme;
mod time_picker;
mod toast;
mod toggles;
mod tooltip;
mod tree_view;
mod util;

pub use alert::{Alert, AlertSeverity, Banner};
pub use bars::{StatusBar, Toolbar};
pub use basic::{Button, Text};
pub use card::{Card, CardVariant};
pub use combo_box::ComboBox;
pub use data_grid::{
    CellValue, DataGrid, DataSource, FnSource, GridColumn, GridEditError, RowFilter, SortState,
};
pub use date_picker::{CalendarDatePicker, DatePickerField};
pub use dialog::{AlertDialog, Dialog, DialogController};
pub use directionality::{Directionality, PositionedDirectional};
pub use divider::{Divider, VerticalDivider};
pub use dock::{
    DockArea, DockError, DockGroupId, DockLayout, DockLoadError, DockNode, DockSide, DockSplitId,
    DockTarget, DockView, PanelId,
};
pub use drag_and_drop::{DragTarget, Draggable};
pub use empty_state::EmptyState;
pub use file_drop::FileDropTarget;
pub use focus_scope::FocusScope;
pub use form::{AutovalidateMode, Form, FormController, TextFormField, Validator, validators};
pub use formatter::{
    FilteringFormatter, LengthLimitingFormatter, MaskFormatter, TextInputFormatter,
};
pub use grid_selection::{GridCell, GridSelection, GridSelectionController, GridSelectionMode};
pub use icon::{Icon, IconButton, IconData};
#[cfg(feature = "material-icons")]
pub use icon::{MATERIAL_ICONS_FAMILY, MATERIAL_ICONS_FONT};
#[cfg(feature = "material-icons")]
pub use icons::Icons;
pub use image::{BoxFit, Image, ImageError, decode_png};
pub use layout_grid::{GridPlacement, LayoutGrid};
pub use list_view::ListView;
pub use localizations::Localizations;
pub use menu::{
    ContextMenuRegion, MenuAnchor, MenuBar, MenuController, MenuItem, NativeMenuEntry,
    NativeMenuEntryKind, NativeMenuHost, NativeMenus, native_menu_entries,
};
pub use offstage::Offstage;
pub use opacity::Opacity;
pub use progress::{CircularProgressIndicator, LinearProgressIndicator};
pub use rich_text::{RichText, TextSpan};
pub use scroll::{ScrollController, ScrollView};
pub use skeleton::Skeleton;
pub use slider::Slider;
pub use split_view::{SplitPane, SplitView};
pub use switcher::AnimatedSwitcher;
pub use tab_view::{Tab, TabBar, TabBarView, TabView};
pub use tantu_i18n::{Date, Time, Weekday};
pub use text_editing::{
    Direction, EditingValue, Movement, TextEditingController, TextRange, TextSelection,
};
pub use text_field::{
    CopyIntent, CutIntent, PasteIntent, RedoIntent, SelectAllIntent, TextField, UndoIntent,
};
pub use time_picker::TimePickerField;
pub use toast::{Toast, ToastController, Toaster};
pub use toggles::{Checkbox, Radio, Switch};
pub use tooltip::Tooltip;
pub use tree_view::{TreeDataSource, TreeNodeId, TreeRowState, TreeView};

pub use layout::{
    Align, Center, Column, ConstrainedBox, Expanded, Flexible, LimitedBox, Padding, Positioned,
    Row, SizedBox, Spacer, Stack,
};
