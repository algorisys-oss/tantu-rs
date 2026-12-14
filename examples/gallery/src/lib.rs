//! The Tantu widget gallery (spec `docs/specs/examples/gallery.md`): a header, a sidebar of
//! sections and the selected section's samples.

mod dialogs;
mod dock;
mod forms;
mod i18n;
mod menus;
mod split;
mod tabs;
mod tree;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use tantu::core::Rect;
use tantu::layout::{BoxConstraints, RenderConstrainedBox};
use tantu::prelude::*;
use tantu::reactive::untrack;
use tantu::scene::{BorderRadius, ImageData, RoundedRect};
use tantu::view::{Anchor, BuildCx, ElementId, Keyed, OverlayPortal, Paint, PaintCx, Prop};

/// The section names, in sidebar order.
pub const SECTIONS: [&str; 13] = [
    "Buttons",
    "Text",
    "Selection",
    "Text field",
    "Lists",
    "Media",
    "Animation",
    "Data grid",
    "Tree view",
    "Docking",
    "Split view",
    "Tabs",
    "Kitchen sink",
];

/// The kitchen-sink cards, in page order: (card key, the widgets it shows, as sample keys
/// `sink-<widget>`) (GALLERY-12).
pub const SINK_CARDS: [(&str, &[&str]); 36] = [
    (
        "buttons",
        &["button", "icon_button", "tooltip", "overlay_portal"],
    ),
    ("toggles", &["checkbox", "radio", "switch"]),
    ("sliders", &["slider"]),
    (
        "typography",
        &["text", "rich_text", "divider", "vertical_divider"],
    ),
    ("fields", &["text_field"]),
    ("media", &["icon", "image"]),
    ("lists", &["list_view"]),
    ("tree", &["tree_view"]),
    ("tabs", &["tab_bar", "tab_view"]),
    ("split", &["split_view"]),
    ("dock", &["dock_area"]),
    ("menus", &["menu_anchor", "context_menu"]),
    ("bars", &["tool_bar", "status_bar"]),
    ("dialogs", &["dialog"]),
    ("form", &["text_form_field"]),
    ("combo", &["combo_box"]),
    ("mask", &["masked_field"]),
    ("date", &["calendar_date_picker"]),
    ("time", &["time_picker_field"]),
    ("dashboard", &["layout_grid"]),
    ("dnd", &["draggable", "drag_target"]),
    ("i18n", &["localizations"]),
    ("files", &["file_drop_target"]),
    ("clipboard", &["copy_image", "paste_image", "copy_html"]),
    ("desktop", &["open_file", "ask", "notify"]),
    (
        "progress",
        &[
            "progress_value",
            "linear_progress_indicator",
            "circular_progress_indicator",
            "spinner",
        ],
    ),
    ("skeleton", &["skeleton_circle", "skeleton_line", "loaded"]),
    ("toast", &["show_toast", "queue_toasts"]),
    (
        "alerts",
        &[
            "banner",
            "alert_info",
            "alert_success",
            "alert_warning",
            "alert_error",
        ],
    ),
    ("empty", &["empty_state", "compose"]),
    ("cards", &["card_elevated", "card_filled", "card_outlined"]),
    ("grid", &["data_grid"]),
    (
        "layout",
        &[
            "row",
            "column",
            "expanded",
            "flexible",
            "spacer",
            "stack",
            "positioned",
            "center",
            "align",
            "padding",
            "sized_box",
            "constrained_box",
            "limited_box",
        ],
    ),
    ("scrolling", &["scroll_view"]),
    ("animation", &["opacity", "animated_switcher"]),
    ("focus", &["focus_scope"]),
];

const PRIMARY: Color = Color::from_argb32(0xFF67_50A4);
const RED: Color = Color::from_argb32(0xFFB3_261E);

/// The key of a section's sidebar button.
fn nav_key(section: &str) -> String {
    format!("nav-{}", section.to_lowercase().replace(' ', "-"))
}

/// State the gallery's windows share (GALLERY-53): app-owned signals, provided by
/// [`app`] to every window.
#[derive(Clone, Copy)]
pub struct GalleryState {
    /// Whether the windows use the dark theme.
    pub dark: Signal<bool>,
    /// The main window's current section.
    pub section: Signal<&'static str>,
}

/// The gallery app: its main window and the shared [`GalleryState`] (GALLERY-53).
pub fn app() -> App {
    App::new()
        .provide(|| GalleryState {
            dark: signal(false),
            section: signal(SECTIONS[0]),
        })
        .window(Window::new("Tantu · Gallery").size(960.0, 640.0), gallery)
}

/// The gallery's view: a menu bar, the header, the sidebar and the section, and a status
/// bar (GALLERY-01, -31).
pub fn gallery() -> impl View {
    Builder::new(|cx| {
        let theme = Theme::signal(cx).unwrap_or_else(|| signal(Theme::light()));
        // App-owned under the runner (GALLERY-53), else this window's own.
        let state = cx
            .inherit::<GalleryState>()
            .unwrap_or_else(|| GalleryState {
                dark: signal(false),
                section: signal(SECTIONS[0]),
            });
        let (section, dark) = (state.section, state.dark);
        let windows = Windows::of(cx);
        let rtl = signal(false);
        // The gallery's languages (GALLERY-50).
        let loc = i18n::localization(cx);
        // A message shown in the status bar until the next navigation (Help → About).
        let note: Signal<Option<String>> = signal(None);
        effect(move || {
            theme.set(if dark.get() {
                Theme::dark()
            } else {
                Theme::light()
            });
        });
        effect(move || {
            section.get();
            untrack(|| {
                if note.get().is_some() {
                    note.set(None);
                }
            });
        });
        let window = Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .child(Keyed::new(
                "menubar",
                menu_bar(section, dark, note, windows.map(|w| (w, state))),
            ))
            // Everything between the bars follows the RTL switch (GALLERY-46).
            // Toasts show at the bottom of the area between the bars (GALLERY-61).
            .child(Expanded::new(
                SizedBox::expand().child(Toaster::new(
                    ToastController::new(),
                    Directionality::new(
                        move || {
                            if rtl.get() {
                                TextDirection::Rtl
                            } else {
                                loc.locale().direction()
                            }
                        },
                        Column::new()
                            .cross_axis_alignment(CrossAxisAlignment::Stretch)
                            .child(Keyed::new("header", header(section, dark, rtl, loc)))
                            .child(Expanded::new(
                                Row::new()
                                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                                    .child(Keyed::new("sidebar", sidebar(section, loc)))
                                    .child(Expanded::new(Keyed::new("content", content(section)))),
                            )),
                    ),
                )),
            ))
            .child(Keyed::new(
                "statusbar",
                status_bar(section, dark, note, loc),
            ))
            .child(match windows {
                Some(windows) => AnyView::new(gallery_tray(windows, state)),
                None => AnyView::new(SizedBox::new(0.0, 0.0)),
            });
        Localizations::new(loc, window)
    })
}

/// View (dark theme, and a new window under the runner), Go (every section) and Help
/// (GALLERY-31, -53).
fn menu_bar(
    section: Signal<&'static str>,
    dark: Signal<bool>,
    note: Signal<Option<String>>,
    windows: Option<(Windows, GalleryState)>,
) -> impl View {
    let mut view = vec![
        MenuItem::new("Dark theme")
            .checked(dark)
            .on_select(move || dark.update(|d| *d = !*d)),
    ];
    if let Some((windows, state)) = windows {
        view.push(MenuItem::new("New window").on_select(move || {
            windows.open(
                Window::new("Gallery · second window").size(360.0, 200.0),
                move || second_window(state),
            );
        }));
    }
    // Native on macOS and Windows under the runner; drawn elsewhere (GALLERY-57).
    MenuBar::new()
        .native(true)
        .menu("View", view)
        .menu(
            "Go",
            SECTIONS
                .iter()
                .map(move |name| MenuItem::new(*name).on_select(move || section.set(name))),
        )
        .menu(
            "Help",
            [MenuItem::new("About Tantu").on_select(move || {
                note.set(Some("Tantu: compose once, render your way.".to_owned()))
            })],
        )
}

/// The section (or a Help message) and the theme (GALLERY-31).
fn status_bar(
    section: Signal<&'static str>,
    dark: Signal<bool>,
    note: Signal<Option<String>>,
    loc: Localization,
) -> impl View {
    StatusBar::new()
        .leading(Keyed::new(
            "status-section",
            Text::new(move || {
                note.get().unwrap_or_else(|| {
                    let name = i18n::section_name(loc, section.get());
                    loc.text_with("section", &Args::new().set("name", name))
                })
            })
            .style(TextStyle::label()),
        ))
        .trailing(Keyed::new(
            "status-theme",
            Text::new(move || if dark.get() { "Dark" } else { "Light" }.to_owned())
                .style(TextStyle::label()),
        ))
}

fn header(
    section: Signal<&'static str>,
    dark: Signal<bool>,
    rtl: Signal<bool>,
    loc: Localization,
) -> impl View {
    Padding::new(EdgeInsets::symmetric(16.0, 12.0)).child(
        Row::new()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .spacing(16.0)
            .child(Text::new(move || loc.text("title")).style(TextStyle::title()))
            .child(Spacer::new())
            .child(Keyed::new(
                "current",
                Text::new(move || i18n::section_name(loc, section.get())).style(TextStyle::label()),
            ))
            .child(Keyed::new("language", i18n::language_picker(loc)))
            .child(labeled_switch("RTL", "rtl", rtl))
            .child(dark_mode_switch(dark)),
    )
}

/// `label` and a switch keyed `key` over `value` (the RTL switch, GALLERY-46).
fn labeled_switch(label: &'static str, key: &'static str, value: Signal<bool>) -> impl View {
    Row::new()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .spacing(4.0)
        .child(Text::new(label).style(TextStyle::label()))
        .child(Keyed::new(
            key,
            Switch::new(value).on_change(move |v| value.set(v)),
        ))
}

/// The gallery's tray icon (GALLERY-58): the dark-mode flag, a new window and closing the
/// gallery. Only under the runner, which opened this window.
fn gallery_tray(windows: Windows, state: GalleryState) -> impl View {
    let dark = state.dark;
    let main = windows.current();
    let image = gradient(32, 32).unwrap_or_else(|_| {
        ImageData::rgba8(1, 1, vec![0x67, 0x50, 0xA4, 0xFF]).expect("a 1 × 1 image")
    });
    SystemTray::new(image).tooltip("Tantu gallery").menu([
        MenuItem::new("Dark theme")
            .checked(dark)
            .on_select(move || dark.update(|d| *d = !*d)),
        MenuItem::new("New window").on_select(move || {
            windows.open(
                Window::new("Gallery · second window").size(360.0, 200.0),
                move || second_window(state),
            );
        }),
        MenuItem::divider(),
        MenuItem::new("Close gallery").on_select(move || main.close()),
    ])
}

/// The gallery's second window (GALLERY-53): the main window's section and a dark-mode
/// switch on the same app-owned flag, so both windows change together.
fn second_window(state: GalleryState) -> impl View {
    Builder::new(move |cx: &mut BuildCx<'_>| {
        let theme = Theme::signal(cx).unwrap_or_else(|| signal(Theme::light()));
        let (section, dark) = (state.section, state.dark);
        effect(move || {
            theme.set(if dark.get() {
                Theme::dark()
            } else {
                Theme::light()
            });
        });
        Padding::all(16.0).child(
            Column::new()
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(12.0)
                .child(Keyed::new(
                    "second-section",
                    Text::new(move || format!("Section: {}", section.get())),
                ))
                .child(Keyed::new("second-dark", dark_mode_switch(dark))),
        )
    })
}

/// "Dark" and a switch that sets the window's theme to dark or light (GALLERY-05). The theme
/// signal comes from the runner (or the tester), so the whole window follows.
fn dark_mode_switch(dark: Signal<bool>) -> impl View {
    Row::new()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .spacing(4.0)
        .child(Text::new("Dark").style(TextStyle::label()))
        .child(Keyed::new(
            "dark",
            Switch::new(dark).on_change(move |v| dark.set(v)),
        ))
}

/// The section buttons, scrolling when the window is too short for all of them.
fn sidebar(section: Signal<&'static str>, loc: Localization) -> impl View {
    SizedBox::width(200.0).child(ScrollView::new(
        Padding::all(8.0).child(
            Column::new()
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(4.0)
                .children(SECTIONS.iter().map(|name| {
                    Keyed::new(
                        nav_key(name),
                        Button::new(move || i18n::section_name(loc, name))
                            .on_press(move || section.set(name)),
                    )
                })),
        ),
    ))
}

fn content(section: Signal<&'static str>) -> impl View {
    Padding::all(16.0).child(Dyn::new(move || {
        let name = section.get();
        let samples: AnyView = match name {
            "Text" => AnyView::new(text_section()),
            "Selection" => AnyView::new(selection_section()),
            "Text field" => AnyView::new(text_field_section()),
            "Lists" => AnyView::new(lists_section()),
            "Media" => AnyView::new(media_section()),
            "Animation" => AnyView::new(animation_section()),
            "Data grid" => AnyView::new(grid_section()),
            "Kitchen sink" => AnyView::new(kitchen_sink_section()),
            "Tree view" => AnyView::new(tree::section()),
            "Tabs" => AnyView::new(tabs::section()),
            "Split view" => AnyView::new(split::section()),
            "Docking" => AnyView::new(dock::section()),
            _ => AnyView::new(buttons_section()),
        };
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(16.0)
            .child(Keyed::new(
                "heading",
                Text::new(name).style(TextStyle::title()),
            ))
            .child(samples)
    }))
}

fn buttons_section() -> impl View {
    let presses = signal(0u32);
    Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0)
        .child(
            Row::new()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .spacing(12.0)
                .child(Keyed::new(
                    "press",
                    Button::new("Press me").on_press(move || presses.update(|n| *n += 1)),
                ))
                .child(Keyed::new(
                    "press-count",
                    Text::new(move || format!("Pressed {} times", presses.get())),
                )),
        )
        .child(
            Row::new()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .spacing(12.0)
                .child(Button::new("Disabled").enabled(false).on_press(|| {}))
                .child(Keyed::new(
                    "icon-button",
                    IconButton::new(Icons::FAVORITE).on_press(|| {}),
                ))
                .child(Tooltip::new(
                    "A tooltip",
                    Button::new("Hover me").on_press(|| {}),
                )),
        )
        .child(menus::samples())
        .child(dialogs::samples())
}

fn text_section() -> impl View {
    Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(8.0)
        .child(Text::new("Body text in the default style."))
        .child(Text::new("A title").style(TextStyle::title()))
        .child(Text::new("A label").style(TextStyle::label()))
        .child(Divider::new())
        .child(RichText::new(
            TextSpan::group()
                .child(TextSpan::new("Rich text with a "))
                .child(TextSpan::new("bold red").bold().color(RED))
                .child(TextSpan::new(" span and a "))
                .child(TextSpan::new("large").size(24.0))
                .child(TextSpan::new(" one.")),
        ))
        .child(Divider::new())
}

fn selection_section() -> impl View {
    let (checked, on, choice, value) = (signal(false), signal(false), signal('a'), signal(50.0f64));
    let on_off = |state: bool| if state { "on" } else { "off" };
    Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0)
        .child(
            Row::new()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .spacing(8.0)
                .child(Keyed::new(
                    "checkbox",
                    Checkbox::new(checked).on_change(move |v| checked.set(v)),
                ))
                .child(Keyed::new(
                    "checkbox-state",
                    Text::new(move || format!("Checkbox: {}", on_off(checked.get()))),
                )),
        )
        .child(
            Row::new()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .spacing(8.0)
                .child(Keyed::new(
                    "switch",
                    Switch::new(on).on_change(move |v| on.set(v)),
                ))
                .child(Keyed::new(
                    "switch-state",
                    Text::new(move || format!("Switch: {}", on_off(on.get()))),
                )),
        )
        .child(
            Row::new()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .spacing(8.0)
                .children(['a', 'b', 'c'].map(|letter| {
                    Keyed::new(
                        format!("radio-{letter}"),
                        Radio::new(letter, choice).on_change(move |v| choice.set(v)),
                    )
                }))
                .child(Keyed::new(
                    "radio-state",
                    Text::new(move || format!("Radio: {}", choice.get())),
                )),
        )
        .child(
            Row::new()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .spacing(8.0)
                .child(
                    SizedBox::width(300.0).child(Keyed::new(
                        "slider",
                        Slider::new(value)
                            .range(0.0, 100.0)
                            .on_change(move |v| value.set(v)),
                    )),
                )
                .child(Keyed::new(
                    "slider-state",
                    Text::new(move || format!("Slider: {:.0}", value.get())),
                )),
        )
        .child(forms::combo_sample())
        .child(forms::date_sample())
        .child(forms::time_sample())
}

fn text_field_section() -> impl View {
    let (name, notes) = (
        TextEditingController::new(""),
        TextEditingController::new(""),
    );
    let fields = Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0)
        .child(SizedBox::width(320.0).child(Keyed::new(
            "field",
            TextField::new(name).placeholder("Type here"),
        )))
        .child(Keyed::new(
            "echo",
            Text::new(move || format!("You typed: {}", name.text())),
        ))
        .child(
            SizedBox::width(320.0).child(Keyed::new(
                "notes",
                TextField::new(notes)
                    .placeholder("Notes (multi-line)")
                    .max_lines(None),
            )),
        );
    // The fields on the left, a validated form on the right (GALLERY-36).
    Row::new()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(32.0)
        .child(fields)
        .child(forms::sample())
}

fn lists_section() -> impl View {
    let selection = signal(None::<usize>);
    Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(8.0)
        .child(Text::new("10 000 rows, built as they scroll into view.").style(TextStyle::label()))
        .child(SizedBox::new(400.0, 200.0).child(Keyed::new(
            "list",
            ListView::builder(10_000usize, 32.0, |i| {
                Padding::new(EdgeInsets::symmetric(8.0, 0.0))
                    .child(Align::new(Alignment::CENTER_LEFT).child(Text::new(format!("Row {i}"))))
            }),
        )))
        .child(
            Text::new("Headers and rows of different heights; click or use the arrow keys.")
                .style(TextStyle::label()),
        )
        .child(
            SizedBox::new(400.0, 200.0).child(Keyed::new(
                "contacts",
                ListView::builder_with_extents(
                    200usize,
                    |i| if i % 11 == 0 { 24.0 } else { 32.0 },
                    move |i| contact_row(i, selection),
                )
                .selection(selection),
            )),
        )
        .child(Keyed::new(
            "selected",
            Text::new(move || match selection.get() {
                Some(i) => format!("Selected: {i}"),
                None => "Selected: none".to_owned(),
            }),
        ))
}

/// A row of the contacts list (GALLERY-08): a group header every eleventh row, else a
/// contact, highlighted in primary while selected, with a 1 px line under it.
fn contact_row(i: usize, selection: Signal<Option<usize>>) -> impl View {
    let header = i % 11 == 0;
    let label = if header {
        format!("Group {}", i / 11)
    } else {
        format!("Contact {i}")
    };
    let color = move || {
        if selection.get() == Some(i) {
            PRIMARY
        } else {
            Color::from_argb32(0xFF1C_1B1F)
        }
    };
    let style = if header {
        TextStyle::label()
    } else {
        TextStyle::body()
    };
    Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .child(Expanded::new(
            Padding::new(EdgeInsets::symmetric(8.0, 0.0)).child(
                Align::new(Alignment::CENTER_LEFT)
                    .child(Text::new(label).style(style).color(color)),
            ),
        ))
        .child(Divider::new().height(1.0))
}

fn media_section() -> impl View {
    let icons = [
        Icons::HOME,
        Icons::SEARCH,
        Icons::SETTINGS,
        Icons::FAVORITE,
        Icons::DELETE,
        Icons::CHECK,
    ];
    let image: AnyView = match gradient(64, 64) {
        Ok(data) => AnyView::new(Keyed::new(
            "image",
            Image::new(data).size(128.0, 128.0).fit(BoxFit::Contain),
        )),
        Err(_) => AnyView::new(SizedBox::shrink()),
    };
    Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0)
        .child(
            Row::new()
                .spacing(12.0)
                .children(icons.map(|icon| Icon::new(icon).size(32.0).color(PRIMARY))),
        )
        .child(image)
}

/// The Animation section (GALLERY-06): an implicitly animated box and a controller-driven
/// dot.
/// The Data grid section (GALLERY-10): a million generated rows in a `DataGrid`, and the
/// first visible row read from its vertical controller.
/// Generated data with memory proportional to committed edits, not the row count.
struct EditableGridSource {
    generated: FnSource,
    edits: RefCell<HashMap<(usize, usize), CellValue>>,
    error: Signal<String>,
    columns: usize,
    score_column: usize,
}
impl DataSource for EditableGridSource {
    fn row_count(&self) -> usize {
        self.generated.row_count()
    }
    fn cell(&self, row: usize, column: usize) -> CellValue {
        self.edits
            .borrow()
            .get(&(row, column))
            .cloned()
            .unwrap_or_else(|| self.generated.cell(row, column))
    }
    fn set_cell(
        &self,
        row: usize,
        column: usize,
        value: CellValue,
    ) -> std::result::Result<(), GridEditError> {
        if row >= self.row_count() || column == 0 || column >= self.columns {
            return Err(GridEditError::ReadOnly);
        }
        if column == self.score_column && !matches!(value, CellValue::Int(0..=100)) {
            return Err(GridEditError::Rejected(
                "Score must be between 0 and 100".to_owned(),
            ));
        }
        self.edits.borrow_mut().insert((row, column), value);
        self.error.set("none".to_owned());
        Ok(())
    }
}

fn grid_section() -> impl View {
    let (vertical, horizontal) = (ScrollController::new(), ScrollController::new());
    let sort = signal(None::<SortState>);
    let mode = signal(GridSelectionMode::Row);
    let selection = GridSelectionController::new();
    let grid_selection = selection.clone();
    let echo_selection = selection.clone();
    let mode_controls = Row::new().spacing(8.0).children(
        [
            ("none", GridSelectionMode::None),
            ("row", GridSelectionMode::Row),
            ("cell", GridSelectionMode::Cell),
            ("range", GridSelectionMode::Range),
        ]
        .into_iter()
        .map(|(name, next)| {
            let selection = selection.clone();
            Keyed::new(
                format!("grid-mode-{name}"),
                Button::new(format!("{next:?}"))
                    .enabled(move || mode.get() != next)
                    .on_press(move || {
                        selection.set_selection(None);
                        mode.set(next);
                    }),
            )
        }),
    );
    const TITLES: [&str; 6] = ["Id", "Name", "City", "Amount", "Active", "Score"];
    // The widths and the display order are the app's (GALLERY-15), so it could persist them.
    let widths = signal(vec![80.0f32, 200.0, 180.0, 140.0, 90.0, 140.0]);
    let order = signal((0..TITLES.len()).collect::<Vec<_>>());
    const CITIES: [&str; 7] = [
        "Mumbai",
        "Pune",
        "Bengaluru",
        "Chennai",
        "Delhi",
        "Kolkata",
        "Hyderabad",
    ];
    let edit_error = signal("none".to_owned());
    let source = Rc::new(EditableGridSource {
        error: edit_error,
        columns: 6,
        score_column: 5,
        edits: RefCell::default(),
        generated: FnSource::new(1_000_000, |row, column| match column {
            0 => CellValue::Int(row as i64),
            1 => CellValue::Text(format!("Person {row}")),
            2 => CellValue::Text(CITIES[row % CITIES.len()].to_owned()),
            3 => CellValue::Float((row % 1000) as f64 * 1.25),
            4 => CellValue::Bool(row % 3 == 0),
            _ => CellValue::Int((row * 37 % 101) as i64),
        }),
    });
    Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(8.0)
        .child(
            Text::new(
                "1 000 000 rows and 6 columns; only the visible cells are built. Scroll on both \
                 axes; resize/reorder headers. Double-click or F2 edits; Enter commits, Escape cancels.",
            )
            .style(TextStyle::label()),
        )
        .child(Keyed::new("grid-edit-error", Text::new(move || format!("Edit error: {}", edit_error.get()))))
        .child(Keyed::new("grid-selection-mode", mode_controls))
        .child(SizedBox::new(700.0, 400.0).child(Dyn::new(move || {
            let mode = mode.get();
            Keyed::new(
                "grid",
                DataGrid::new(
                    [
                        GridColumn::new("Id").width(80.0).sortable(true),
                        GridColumn::new("Name").width(200.0).sortable(true).editable(true),
                        GridColumn::new("City").width(180.0).sortable(true).editable(true),
                        GridColumn::new("Amount").width(140.0).sortable(true).editable(true),
                        GridColumn::new("Active").width(90.0).sortable(true).editable(true),
                        GridColumn::new("Score").width(140.0).sortable(true).editable(true),
                    ],
                    source.clone(),
                )
                .on_edit_error(move |_, error| edit_error.set(error.to_string()))
                .selection_mode(mode)
                .selection_controller(grid_selection.clone())
                .controllers(vertical, horizontal)
                .frozen_columns(1)
                .sort_state(sort)
                .column_widths(widths)
                .reorderable(true)
                .column_order(order),
            )
        })))
        .child(Keyed::new(
            "grid-selection",
            Text::new(move || {
                let Some(s) = echo_selection.selection() else {
                    return "Selection: none".to_owned();
                };
                match mode.get() {
                    GridSelectionMode::None => "Selection: none".to_owned(),
                    GridSelectionMode::Row => format!(
                        "Selection: rows {}..{}",
                        s.anchor.row.min(s.active.row),
                        s.anchor.row.max(s.active.row)
                    ),
                    GridSelectionMode::Cell => {
                        format!("Selection: cell ({}, {})", s.active.row, s.active.column)
                    }
                    GridSelectionMode::Range => format!(
                        "Selection: ({}, {})..({}, {})",
                        s.anchor.row, s.anchor.column, s.active.row, s.active.column
                    ),
                }
            }),
        ))
        // The sort state echoed (GALLERY-11); the source stays in its own order.
        .child(Keyed::new(
            "sort",
            Text::new(move || match sort.get() {
                None => "Sort: none".to_owned(),
                Some(state) => format!(
                    "Sort: {} {}",
                    TITLES[state.column],
                    if state.ascending {
                        "ascending"
                    } else {
                        "descending"
                    }
                ),
            }),
        ))
        .child(Keyed::new(
            "first-row",
            Text::new(move || format!("First row: {}", (vertical.offset() / 32.0) as usize)),
        ))
        // The Name column's width and the display order echoed (GALLERY-15).
        .child(Keyed::new(
            "name-width",
            Text::new(move || {
                let width = widths.with(|w| w.get(1).copied().unwrap_or(200.0));
                format!("Name width: {}", width.round() as i64)
            }),
        ))
        .child(Keyed::new(
            "order",
            Text::new(move || {
                let names = order.with(|o| {
                    o.iter()
                        .map(|&c| TITLES.get(c).copied().unwrap_or("?"))
                        .collect::<Vec<_>>()
                        .join(", ")
                });
                format!("Order: {names}")
            }),
        ))
}

fn animation_section() -> impl View {
    let grow = signal(false);
    let transition = Duration::from_millis(300);
    let width = animated(
        move || if grow.get() { 200.0f32 } else { 100.0 },
        transition,
    );
    let color = animated(move || if grow.get() { RED } else { PRIMARY }, transition);
    let controller = AnimationController::new(Duration::from_secs(1));
    controller.repeat(true);
    let card = signal(0usize);
    let x = controller
        .drive(Tween::new(0.0f32, 276.0))
        .curve(Curve::EaseInOut);
    Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0)
        .child(
            Row::new()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .spacing(8.0)
                .child(Keyed::new(
                    "grow",
                    Switch::new(grow).on_change(move |v| grow.set(v)),
                ))
                .child(Text::new("Grow the box (300 ms, ease in-out)")),
        )
        .child(Keyed::new(
            "box",
            ColorBox {
                width: width.into_prop(),
                color: color.into_prop(),
            },
        ))
        .child(
            Text::new("A controller repeating back and forth every second:")
                .style(TextStyle::label()),
        )
        .child(
            SizedBox::new(300.0, 24.0).child(
                Align::new(Alignment::CENTER_LEFT).child(
                    Padding::new(move || EdgeInsets {
                        left: x.get(),
                        top: 0.0,
                        right: 0.0,
                        bottom: 0.0,
                    })
                    .child(Keyed::new(
                        "dot",
                        Icon::new(Icons::CIRCLE).size(24.0).color(PRIMARY),
                    )),
                ),
            ),
        )
        .child(Text::new("A switcher cross-fading between cards:").style(TextStyle::label()))
        .child(
            Row::new()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .spacing(12.0)
                .child(Keyed::new(
                    "next",
                    Button::new("Next").on_press(move || card.update(|c| *c = (*c + 1) % 3)),
                ))
                .child(Keyed::new(
                    "switcher",
                    AnimatedSwitcher::new(card, |c| {
                        AnyView::new(Text::new(CARDS[c]).style(TextStyle::title()).color(PRIMARY))
                    }),
                )),
        )
}

/// The switcher's cards.
const CARDS: [&str; 3] = ["One", "Two", "Three"];

/// The Kitchen sink section (GALLERY-12..14): every widget on one scrolling page. It fills
/// the rest of the content column (`Expanded`) so the page scrolls.
fn kitchen_sink_section() -> impl View {
    let page = SizedBox::width(720.0).child(
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(24.0)
            .child(sink_buttons())
            .child(sink_toggles())
            .child(sink_slider())
            .child(sink_text())
            .child(sink_fields())
            .child(sink_media())
            .child(sink_lists())
            .child(tree::sink())
            .child(tabs::sink())
            .child(split::sink())
            .child(dock::sink())
            .child(menus::sink())
            .child(menus::bars_sink())
            .child(dialogs::sink())
            .child(forms::sink())
            .child(forms::combo_sink())
            .child(forms::mask_sink())
            .child(forms::date_sink())
            .child(forms::time_sink())
            .child(dashboard_sink())
            .child(dnd_sink())
            .child(Builder::new(|cx| {
                let loc = Localization::of(cx).unwrap_or_else(|| i18n::localization(cx));
                i18n::sink(loc)
            }))
            .child(files_sink())
            .child(clipboard_sink())
            .child(desktop_sink())
            .child(progress_sink())
            .child(skeleton_sink())
            .child(toast_sink())
            .child(alerts_sink())
            .child(empty_sink())
            .child(cards_sink())
            .child(sink_grid())
            .child(sink_layout())
            .child(sink_scrolling())
            .child(sink_animation())
            .child(sink_focus()),
    );
    Expanded::new(Keyed::new(
        "kitchen-sink",
        Padding::all(0.0).child(Keyed::new("sink", ScrollView::new(page))),
    ))
}

/// A labelled card keyed `sink-<key>`: a title, the body and an optional echo keyed
/// `sink-<key>-state`.
fn card(key: &str, title: &'static str, body: impl View, echo: Option<AnyView>) -> impl View {
    let mut column = Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(8.0)
        .child(Text::new(title).style(TextStyle::title()))
        .child(body);
    if let Some(echo) = echo {
        column = column.child(Keyed::new(format!("sink-{key}-state"), echo));
    }
    Keyed::new(format!("sink-{key}"), column)
}

/// The dashboard card: labels in an auto column, tiles in two flexible columns, a header
/// spanning all three (GALLERY-47).
fn dashboard_sink() -> impl View {
    let tile = |n: usize, color: u32| {
        Keyed::new(
            format!("dashboard-tile-{n}"),
            swatch(1.0, Color::from_argb32(color)),
        )
    };
    let label = |text: &'static str| {
        Align::new(Alignment::CENTER_LEFT).child(Text::new(text).style(TextStyle::label()))
    };
    let mut grid = LayoutGrid::new([TrackSize::AUTO, TrackSize::fr(1.0), TrackSize::fr(1.0)])
        .column_gap(8.0)
        .row_gap(8.0)
        .child(
            GridPlacement::new(Keyed::new(
                "dashboard-header",
                swatch(1.0, Color::from_argb32(0xFF67_50A4)),
            ))
            .column(0)
            .row(0)
            .column_span(3),
        );
    let rows = [
        ("Sales", 0xFF7D_5260),
        ("Users", 0xFF62_5B71),
        ("Errors", 0xFFB3_261E),
    ];
    let mut tiles = 0;
    for (name, color) in rows {
        grid = grid
            .child(label(name))
            .child(tile(tiles + 1, color))
            .child(tile(tiles + 2, color));
        tiles += 2;
    }
    card(
        "dashboard",
        "Layout grid",
        SizedBox::width(480.0).child(Keyed::new("sink-layout_grid", grid)),
        echo(move || format!("Tiles: {tiles}")),
    )
}

/// A labelled 80 × 40 tile in `color`.
fn tile(label: &'static str, color: Color) -> impl View {
    Stack::new()
        .child(swatch(80.0, color))
        .child(Positioned::fill(
            Center::new().child(
                Text::new(label)
                    .style(TextStyle::label())
                    .color(Color::WHITE),
            ),
        ))
}

/// The drag-and-drop card: three chips and two bins, Warm taking only Red (GALLERY-49).
fn dnd_sink() -> impl View {
    let warm = signal(None::<&'static str>);
    let any = signal(None::<&'static str>);
    let chip = |name: &'static str, color: u32| {
        let color = Color::from_argb32(color);
        Draggable::new(
            name,
            Keyed::new(
                format!("dnd-chip-{}", name.to_lowercase()),
                tile(name, color),
            ),
        )
        .feedback(move || tile(name, color.with_alpha(0.7)))
        .child_when_dragging(|| swatch(80.0, Color::from_argb32(0x1F1C_1B1F)))
    };
    let bin = |name: &'static str, into: Signal<Option<&'static str>>, warm_only: bool| {
        let candidate = signal(false);
        let body = Stack::new()
            .child(ColorBox {
                width: 160.0.into_prop(),
                color: (move || {
                    Color::from_argb32(if candidate.get() {
                        0xFF67_50A4
                    } else {
                        0xFF62_5B71
                    })
                })
                .into_prop(),
            })
            .child(Positioned::fill(
                Center::new().child(
                    Text::new(name)
                        .style(TextStyle::label())
                        .color(Color::WHITE),
                ),
            ));
        DragTarget::<&'static str>::new(Keyed::new(
            format!("dnd-bin-{}", name.to_lowercase()),
            body,
        ))
        .on_will_accept(move |chip| !warm_only || *chip == "Red")
        .on_accept(move |chip| into.set(Some(chip)))
        .candidate(candidate)
    };
    let body = Column::new()
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0)
        .child(Keyed::new(
            "sink-draggable",
            Row::new()
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0)
                .child(chip("Red", 0xFFB3_261E))
                .child(chip("Green", 0xFF38_6A20))
                .child(chip("Blue", 0xFF00_639B)),
        ))
        .child(Keyed::new(
            "sink-drag_target",
            Row::new()
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0)
                .child(bin("Warm", warm, true))
                .child(bin("Any", any, false)),
        ));
    card(
        "dnd",
        "Drag and drop",
        body,
        echo(move || {
            let show = |v: Option<&str>| v.unwrap_or("none").to_owned();
            format!("Warm: {}, Any: {}", show(warm.get()), show(any.get()))
        }),
    )
}

/// A reactive-text echo for a card.
fn echo(text: impl Fn() -> String + 'static) -> Option<AnyView> {
    Some(AnyView::new(Text::new(text)))
}

/// The files card (GALLERY-54): a drop area for files from the OS, highlighted while files
/// hover over it, and the names of the last dropped files.
fn files_sink() -> impl View {
    let hovering = signal(false);
    let dropped: Signal<Vec<String>> = signal(Vec::new());
    let area = Builder::new(move |cx: &mut BuildCx<'_>| {
        let theme = Theme::signal(cx).unwrap_or_else(|| signal(Theme::light()));
        let color = move || {
            theme.with(|t| {
                if hovering.get() {
                    // Primary at 16 % over the surface (GALLERY-54).
                    let (p, s) = (t.colors.primary, t.colors.surface);
                    let mix = |a: f32, b: f32| b + (a - b) * 0.16;
                    Color {
                        r: mix(p.r, s.r),
                        g: mix(p.g, s.g),
                        b: mix(p.b, s.b),
                        a: 1.0,
                    }
                } else {
                    t.colors.surface_container_highest
                }
            })
        };
        Keyed::new(
            "sink-file_drop_target",
            FileDropTarget::new(FillBox {
                size: Size::new(480.0, 120.0),
                color: color.into_prop(),
                child: AnyView::new(Center::new().child(Text::new("Drop files here"))),
            })
            .hovering(hovering)
            .on_drop(move |paths| {
                dropped.set(
                    paths
                        .iter()
                        .map(|p| {
                            p.file_name()
                                .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
                        })
                        .collect(),
                );
            }),
        )
    });
    card(
        "files",
        "Files from the OS",
        area,
        echo(move || {
            let names = dropped.get();
            if names.is_empty() {
                "Dropped: none".to_owned()
            } else {
                format!("Dropped: {}", names.join(", "))
            }
        }),
    )
}

/// The desktop card (GALLERY-56): the OS's file and message dialogs and a notification,
/// through the runner's `Desktop` (absent under the tester).
fn desktop_sink() -> impl View {
    Builder::new(|cx: &mut BuildCx<'_>| {
        let desktop = Desktop::of(cx);
        let state = signal("Nothing asked yet".to_owned());
        let unsupported = move || state.set("Not supported in this build".to_owned());
        let open = move || match desktop.filter(|d| d.has_native_dialogs()) {
            Some(desktop) => desktop.file_dialog(
                FileDialogRequest::new(FileDialogKind::Open)
                    .title("Open a file")
                    .filter("Text", &["txt", "md"]),
                move |paths| {
                    state.set(match paths.first().and_then(|p| p.file_name()) {
                        Some(name) => format!("Opened: {}", name.to_string_lossy()),
                        None => "Open cancelled".to_owned(),
                    })
                },
            ),
            None => unsupported(),
        };
        let ask = move || match desktop.filter(|d| d.has_native_dialogs()) {
            Some(desktop) => desktop.message(
                MessageRequest {
                    level: MessageLevel::Info,
                    title: "Tantu".into(),
                    description: "Do you like native dialogs?".into(),
                    buttons: MessageButtons::YesNo,
                },
                move |result| state.set(format!("Answer: {result:?}")),
            ),
            None => unsupported(),
        };
        let notify = move || match desktop {
            Some(desktop) if desktop.notify("Tantu", "Hello from the gallery") => {
                state.set("Notified".to_owned())
            }
            _ => unsupported(),
        };
        card(
            "desktop",
            "Desktop",
            Row::new()
                .spacing(12.0)
                .child(Keyed::new(
                    "sink-open_file",
                    Button::new("Open file…").on_press(open),
                ))
                .child(Keyed::new("sink-ask", Button::new("Ask…").on_press(ask)))
                .child(Keyed::new(
                    "sink-notify",
                    Button::new("Notify").on_press(notify),
                )),
            echo(move || state.get()),
        )
    })
}

/// The progress card (GALLERY-59): a slider driving a determinate bar and ring, and the
/// indeterminate pair.
fn progress_sink() -> impl View {
    let value = signal(0.3f64);
    card(
        "progress",
        "Progress",
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0)
            .child(SizedBox::width(320.0).child(Keyed::new(
                "sink-progress_value",
                Slider::new(value).on_change(move |v| value.set(v)),
            )))
            .child(
                Row::new()
                    .spacing(16.0)
                    .child(
                        SizedBox::width(240.0).child(Keyed::new(
                            "sink-linear_progress_indicator",
                            LinearProgressIndicator::new()
                                .value(move || Some(value.get()))
                                .semantics_label("Linear progress"),
                        )),
                    )
                    .child(Keyed::new(
                        "sink-circular_progress_indicator",
                        CircularProgressIndicator::new()
                            .value(move || Some(value.get()))
                            .track_color(Color::from_argb32(0xFFE6_E0E9))
                            .semantics_label("Circular progress"),
                    )),
            )
            .child(
                Row::new()
                    .spacing(16.0)
                    .child(
                        SizedBox::width(240.0)
                            .child(LinearProgressIndicator::new().semantics_label("Working")),
                    )
                    .child(Keyed::new(
                        "sink-spinner",
                        CircularProgressIndicator::new().semantics_label("Loading"),
                    )),
            ),
        echo(move || format!("Progress: {} %", (value.get() * 100.0).round())),
    )
}

/// The skeleton card (GALLERY-60): two list rows as skeletons until "Loaded" is on.
fn skeleton_sink() -> impl View {
    let loaded = signal(false);
    let row = |n: usize, name: &'static str, detail: &'static str| {
        Show::new(
            move || loaded.get(),
            move || {
                Row::new()
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(12.0)
                    .child(Text::new(&name[..1]).style(TextStyle::title()))
                    .child(
                        Column::new()
                            .main_axis_size(MainAxisSize::Min)
                            .cross_axis_alignment(CrossAxisAlignment::Start)
                            .child(Text::new(name))
                            .child(Text::new(detail)),
                    )
            },
        )
        .fallback(move || {
            let keyed = |key: &str, view: Skeleton| -> AnyView {
                if n == 0 {
                    AnyView::new(Keyed::new(format!("sink-{key}"), view))
                } else {
                    AnyView::new(view)
                }
            };
            Row::new()
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0)
                .child(keyed("skeleton_circle", Skeleton::circle(40.0)))
                .child(
                    Column::new()
                        .main_axis_size(MainAxisSize::Min)
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .spacing(8.0)
                        .child(keyed("skeleton_line", Skeleton::new().width(160.0)))
                        .child(Skeleton::new().width(100.0).height(12.0)),
                )
        })
    };
    card(
        "skeleton",
        "Skeleton",
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0)
            .child(
                Row::new()
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(8.0)
                    .child(Text::new("Loaded"))
                    .child(Keyed::new(
                        "sink-loaded",
                        Switch::new(loaded).on_change(move |v| loaded.set(v)),
                    )),
            )
            .child(row(0, "Ada Lovelace", "Analytical Engine"))
            .child(row(1, "Alan Turing", "Computable numbers")),
        echo(move || if loaded.get() { "Loaded" } else { "Loading…" }.to_owned()),
    )
}

/// The toast card (GALLERY-61): toasts through the gallery's toaster.
fn toast_sink() -> impl View {
    Builder::new(|cx: &mut BuildCx<'_>| {
        let toasts = ToastController::of(cx);
        let undone = signal(false);
        let show = move || {
            if let Some(toasts) = toasts {
                undone.set(false);
                toasts.show(Toast::new("Saved").action("Undo", move || undone.set(true)));
            }
        };
        let queue = move || {
            if let Some(toasts) = toasts {
                undone.set(false);
                toasts.show(Toast::new("First"));
                toasts.show(Toast::new("Second").close_icon(true));
            }
        };
        card(
            "toast",
            "Toast",
            Row::new()
                .spacing(12.0)
                .child(Keyed::new(
                    "sink-show_toast",
                    Button::new("Show toast").on_press(show),
                ))
                .child(Keyed::new(
                    "sink-queue_toasts",
                    Button::new("Queue two").on_press(queue),
                )),
            echo(move || {
                if undone.get() {
                    return "Undone".to_owned();
                }
                match toasts {
                    Some(toasts) => format!(
                        "Toasts: {}, {} queued",
                        toasts.message().unwrap_or_else(|| "none".to_owned()),
                        toasts.queued()
                    ),
                    None => "No toaster".to_owned(),
                }
            }),
        )
    })
}

/// The alerts card (GALLERY-62): a banner and the four alert severities.
fn alerts_sink() -> impl View {
    let (banner, error) = (signal(true), signal(true));
    card(
        "alerts",
        "Alerts",
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0)
            .child(Show::new(
                move || banner.get(),
                move || {
                    Keyed::new(
                        "sink-banner",
                        Banner::new("A new version is available.")
                            .leading(Icons::SYSTEM_UPDATE)
                            .action("Later", move || banner.set(false))
                            .action("Update", move || banner.set(false)),
                    )
                },
            ))
            .child(Keyed::new(
                "sink-alert_info",
                Alert::new("Sync is paused while you are offline."),
            ))
            .child(Keyed::new(
                "sink-alert_success",
                Alert::new("Your changes were saved.")
                    .severity(AlertSeverity::Success)
                    .title("Saved"),
            ))
            .child(Keyed::new(
                "sink-alert_warning",
                Alert::new("The disk is almost full.")
                    .severity(AlertSeverity::Warning)
                    .action("Free space", || {}),
            ))
            .child(Show::new(
                move || error.get(),
                move || {
                    Keyed::new(
                        "sink-alert_error",
                        Alert::new("The upload failed.")
                            .severity(AlertSeverity::Error)
                            .title("Error")
                            .on_close(move || error.set(false)),
                    )
                },
            )),
        echo(move || {
            format!(
                "Banner {}, {} alerts",
                if banner.get() { "shown" } else { "hidden" },
                if error.get() { 4 } else { 3 }
            )
        }),
    )
}

/// The empty-state card (GALLERY-63).
fn empty_sink() -> impl View {
    let composed = signal(0u32);
    card(
        "empty",
        "Empty state",
        Keyed::new(
            "sink-empty_state",
            EmptyState::new("No messages")
                .icon(Icons::INBOX)
                .description("Messages you receive will show up here.")
                .action(Keyed::new(
                    "sink-compose",
                    Button::new("Compose").on_press(move || composed.update(|n| *n += 1)),
                )),
        ),
        echo(move || format!("Composed {}", composed.get())),
    )
}

/// The cards card (GALLERY-64): the three card variants, the outlined one pressable.
fn cards_sink() -> impl View {
    let opened = signal(0u32);
    let content = |title: &str, body: &str| {
        Padding::new(EdgeInsets::all(16.0)).child(
            Column::new()
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(4.0)
                .child(Text::new(title.to_owned()).style(TextStyle::label()))
                .child(Text::new(body.to_owned())),
        )
    };
    card(
        "cards",
        "Cards",
        Row::new()
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0)
            .child(Keyed::new(
                "sink-card_elevated",
                Card::new().child(content("Elevated", "Level-1 shadow")),
            ))
            .child(Keyed::new(
                "sink-card_filled",
                Card::filled().child(content("Filled", "Container color")),
            ))
            .child(Keyed::new(
                "sink-card_outlined",
                Card::outlined()
                    .semantics_label("Open report")
                    .on_press(move || opened.update(|n| *n += 1))
                    .child(content("Outlined", "Press to open")),
            )),
        echo(move || format!("Opened {}", opened.get())),
    )
}

/// The clipboard card (GALLERY-55): copy the gallery's gradient, paste an image back, copy
/// HTML with a plain-text alternative.
fn clipboard_sink() -> impl View {
    Builder::new(|cx: &mut BuildCx<'_>| {
        let clipboard = cx.clipboard();
        let state = signal("Nothing copied yet".to_owned());
        let pasted: Signal<Option<ImageData>> = signal(None);
        let size = |image: &ImageData| format!("{} × {}", image.width(), image.height());
        let copy_image = {
            let clipboard = Rc::clone(&clipboard);
            move || match gradient(64, 64) {
                Ok(image) if clipboard.write_image(&image) => {
                    state.set(format!("Copied image {}", size(&image)));
                }
                _ => state.set("Couldn't copy the image".to_owned()),
            }
        };
        let paste_image = {
            let clipboard = Rc::clone(&clipboard);
            move || match clipboard.read_image() {
                Some(image) => {
                    state.set(format!("Pasted image {}", size(&image)));
                    pasted.set(Some(image));
                }
                None => state.set("No image on the clipboard".to_owned()),
            }
        };
        let copy_html = move || {
            if clipboard.write_html("<b>Tantu</b>", "Tantu") {
                state.set("Copied HTML".to_owned());
            }
        };
        let buttons = Row::new()
            .spacing(12.0)
            .child(Keyed::new(
                "sink-copy_image",
                Button::new("Copy image").on_press(copy_image),
            ))
            .child(Keyed::new(
                "sink-paste_image",
                Button::new("Paste image").on_press(paste_image),
            ))
            .child(Keyed::new(
                "sink-copy_html",
                Button::new("Copy as HTML").on_press(copy_html),
            ));
        // The pasted image, at most 96 px tall.
        let shown = Dyn::new(move || -> AnyView {
            match pasted.get() {
                Some(image) => {
                    let scale = (96.0 / image.height() as f32).min(1.0);
                    let (w, h) = (image.width() as f32 * scale, image.height() as f32 * scale);
                    AnyView::new(Keyed::new(
                        "sink-clipboard-image",
                        Image::new(image).size(w, h).fit(BoxFit::Contain),
                    ))
                }
                None => AnyView::new(SizedBox::new(0.0, 0.0)),
            }
        });
        card(
            "clipboard",
            "Clipboard",
            Column::new()
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(8.0)
                .child(buttons)
                .child(shown),
            echo(move || state.get()),
        )
    })
}

/// A `size` box filled with a reactive color, rounded, holding `child`.
struct FillBox {
    size: Size,
    color: Prop<Color>,
    child: AnyView,
}

impl View for FillBox {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let id = cx.render(
            RenderConstrainedBox::new(BoxConstraints::tight(self.size)),
            [self.child],
        );
        cx.set_paint(id, ColorBoxPaint(PRIMARY));
        cx.bind(id, self.color, |e, color| {
            e.update_paint::<ColorBoxPaint>(|p| p.0 = color);
        });
        id
    }
}

/// A filled, rounded `width` × 40 box (the gallery's `ColorBox`).
fn swatch(width: f32, color: Color) -> ColorBox {
    ColorBox {
        width: width.into_prop(),
        color: color.into_prop(),
    }
}

fn on_off(state: bool) -> &'static str {
    if state { "on" } else { "off" }
}

fn sink_buttons() -> impl View {
    let presses = signal(0u32);
    card(
        "buttons",
        "Buttons",
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0)
            .child(
                Row::new()
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .spacing(12.0)
                    .child(Keyed::new(
                        "sink-button",
                        Button::new("Press").on_press(move || presses.update(|n| *n += 1)),
                    ))
                    .child(Button::new("Disabled").enabled(false))
                    .child(Keyed::new(
                        "sink-icon_button",
                        IconButton::new(Icons::FAVORITE).on_press(|| {}),
                    ))
                    .child(Keyed::new(
                        "sink-tooltip",
                        Tooltip::new("A tooltip", Button::new("Hover me")),
                    )),
            )
            .child(sink_popup()),
        echo(move || format!("Pressed {}", presses.get())),
    )
}

/// An overlay inheriting an independently controlled local theme (GALLERY-19).
fn sink_popup() -> impl View {
    let (shown, dark) = (signal(false), signal(true));
    let local_theme = signal(Theme::dark());
    Builder::new(move |cx| {
        let label_theme = Theme::signal(cx).unwrap_or_else(|| signal(Theme::light()));
        let target = Keyed::new(
            "sink-popup-target",
            Row::new()
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .spacing(12.0)
                .child(Keyed::new(
                    "sink-overlay_portal",
                    Button::new("Open popup").on_press(move || shown.set(true)),
                ))
                .child(Keyed::new(
                    "sink-popup-dark",
                    Switch::new(dark).on_change(move |value| {
                        dark.set(value);
                        local_theme.set(if value { Theme::dark() } else { Theme::light() });
                    }),
                ))
                .child(ThemeProvider::new(label_theme, Text::new("Local dark"))),
        );
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0)
            .child(ThemeProvider::new(
                local_theme,
                OverlayPortal::new(target)
                    .visible(shown)
                    .anchor(
                        Anchor::new(Alignment::CENTER_RIGHT, Alignment::CENTER_LEFT)
                            .offset(12.0, 0.0),
                    )
                    .on_outside_press(move || shown.set(false))
                    .overlay(move || {
                        SizedBox::width(220.0).child(Keyed::new(
                            "sink-popup-close",
                            Button::new("Close themed popup").on_press(move || shown.set(false)),
                        ))
                    }),
            ))
            .child(Keyed::new(
                "sink-popup-state",
                Text::new(move || {
                    format!(
                        "Popup: {}, theme: {}",
                        if shown.get() { "visible" } else { "hidden" },
                        if dark.get() { "dark" } else { "light" }
                    )
                }),
            ))
    })
}

fn sink_toggles() -> impl View {
    let (checked, choice, on) = (signal(true), signal('b'), signal(false));
    card(
        "toggles",
        "Toggles",
        Row::new()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .spacing(12.0)
            .child(Keyed::new(
                "sink-checkbox",
                Checkbox::new(checked).on_change(move |v| checked.set(v)),
            ))
            .child(Checkbox::new(false).indeterminate(true))
            .child(Checkbox::new(true).enabled(false))
            .child(Keyed::new(
                "sink-radio",
                Radio::new('a', choice).on_change(move |v| choice.set(v)),
            ))
            .child(Keyed::new(
                "sink-radio-b",
                Radio::new('b', choice).on_change(move |v| choice.set(v)),
            ))
            .child(Keyed::new(
                "sink-radio-c",
                Radio::new('c', choice).on_change(move |v| choice.set(v)),
            ))
            .child(Keyed::new(
                "sink-switch",
                Switch::new(on).on_change(move |v| on.set(v)),
            )),
        echo(move || {
            format!(
                "Checkbox {}, Radio {}, Switch {}",
                on_off(checked.get()),
                choice.get(),
                on_off(on.get())
            )
        }),
    )
}

fn sink_slider() -> impl View {
    let (a, b) = (signal(50.0f64), signal(25.0f64));
    card(
        "sliders",
        "Slider",
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(4.0)
            .child(
                SizedBox::width(320.0).child(Keyed::new(
                    "sink-slider",
                    Slider::new(a)
                        .range(0.0, 100.0)
                        .on_change(move |v| a.set(v)),
                )),
            )
            .child(
                SizedBox::width(320.0).child(
                    Slider::new(b)
                        .range(0.0, 100.0)
                        .divisions(4)
                        .on_change(move |v| b.set(v)),
                ),
            ),
        echo(move || format!("Slider {} / {}", a.get().round(), b.get().round())),
    )
}

fn sink_text() -> impl View {
    card(
        "typography",
        "Text",
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0)
            .child(Keyed::new("sink-text", Text::new("Body text")))
            .child(Text::new("Title text").style(TextStyle::title()))
            .child(Text::new("Label text").style(TextStyle::label()))
            .child(Keyed::new(
                "sink-rich_text",
                RichText::new(
                    TextSpan::group()
                        .child(TextSpan::new("Rich "))
                        .child(TextSpan::new("bold").bold().color(RED))
                        .child(TextSpan::new(" text")),
                ),
            ))
            .child(Keyed::new("sink-divider", Divider::new()))
            .child(
                SizedBox::height(24.0).child(
                    Row::new()
                        .spacing(8.0)
                        .child(Text::new("Left"))
                        .child(Keyed::new("sink-vertical_divider", VerticalDivider::new()))
                        .child(Text::new("Right")),
                ),
            ),
        None,
    )
}

fn sink_fields() -> impl View {
    let (single, multi, off) = (
        TextEditingController::new(""),
        TextEditingController::new("Many lines\nof text"),
        TextEditingController::new("Disabled"),
    );
    card(
        "fields",
        "Text fields",
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0)
            .child(SizedBox::width(320.0).child(Keyed::new(
                "sink-text_field",
                TextField::new(single).placeholder("Type here"),
            )))
            .child(SizedBox::width(320.0).child(TextField::new(multi).max_lines(None)))
            .child(SizedBox::width(320.0).child(TextField::new(off).enabled(false))),
        echo(move || format!("Typed: {}", single.text())),
    )
}

fn sink_media() -> impl View {
    let images: AnyView = match (gradient(64, 64), gradient(64, 64), gradient(64, 64)) {
        (Ok(a), Ok(b), Ok(c)) => AnyView::new(
            Row::new()
                .spacing(12.0)
                .child(Keyed::new(
                    "sink-image",
                    Image::new(a).size(96.0, 64.0).fit(BoxFit::Contain),
                ))
                .child(Image::new(b).size(96.0, 64.0).fit(BoxFit::Cover))
                .child(Image::new(c).size(96.0, 64.0).fit(BoxFit::Fill)),
        ),
        _ => AnyView::new(SizedBox::shrink()),
    };
    card(
        "media",
        "Media",
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0)
            .child(
                Row::new()
                    .spacing(12.0)
                    .child(Keyed::new(
                        "sink-icon",
                        Icon::new(Icons::HOME).size(32.0).color(PRIMARY),
                    ))
                    .child(Icon::new(Icons::SEARCH).size(32.0).color(PRIMARY))
                    .child(Icon::new(Icons::SETTINGS).size(32.0).color(PRIMARY)),
            )
            .child(images),
        None,
    )
}

fn sink_lists() -> impl View {
    let selection = signal(None::<usize>);
    card(
        "lists",
        "Lists",
        SizedBox::new(400.0, 160.0).child(Keyed::new(
            "sink-list_view",
            ListView::separated(
                1000usize,
                32.0,
                |i| {
                    Padding::new(EdgeInsets::symmetric(8.0, 0.0)).child(
                        Align::new(Alignment::CENTER_LEFT).child(Text::new(format!("Row {i}"))),
                    )
                },
                1.0,
                |_| Divider::new(),
            )
            .selection(selection),
        )),
        echo(move || match selection.get() {
            Some(i) => format!("Selected {i}"),
            None => "Selected none".to_owned(),
        }),
    )
}

fn sink_grid() -> impl View {
    const TITLES: [&str; 3] = ["Id", "Name", "Score"];
    let (sort, filter, even) = (
        signal(None::<SortState>),
        signal(None::<RowFilter>),
        signal(false),
    );
    let edit_error = signal("none".to_owned());
    let selection = GridSelectionController::new();
    let grid_selection = selection.clone();
    let widths = signal(vec![80.0f32, 200.0, 120.0]);
    let order = signal(vec![0usize, 1, 2]);
    let source = Rc::new(EditableGridSource {
        error: edit_error,
        columns: 3,
        score_column: 2,
        edits: RefCell::default(),
        generated: FnSource::new(1000, |row, column| match column {
            0 => CellValue::Int(row as i64),
            1 => CellValue::Text(format!("Item {row}")),
            _ => CellValue::Int((row * 37 % 101) as i64),
        }),
    });
    card(
        "grid",
        "Data grid",
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0)
            .child(
                Row::new()
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .spacing(8.0)
                    .child(Keyed::new(
                        "sink-grid-filter",
                        Switch::new(even).on_change(move |v| {
                            even.set(v);
                            let predicate: Option<RowFilter> = v.then(|| {
                                Rc::new(|source: &dyn DataSource, row: usize| {
                                    matches!(source.cell(row, 0), CellValue::Int(n) if n % 2 == 0)
                                }) as RowFilter
                            });
                            filter.set(predicate);
                        }),
                    ))
                    .child(Text::new("Even rows only")),
            )
            .child(
                SizedBox::new(600.0, 240.0).child(Keyed::new(
                    "sink-data_grid",
                    DataGrid::new(
                        [
                            GridColumn::new("Id").width(80.0),
                            GridColumn::new("Name").width(200.0).editable(true),
                            GridColumn::new("Score").width(120.0).editable(true),
                        ],
                        source,
                    )
                    .frozen_columns(1)
                    .column_widths(widths)
                    .column_order(order)
                    .reorderable(true)
                    .selection_mode(GridSelectionMode::Range)
                    .selection_controller(grid_selection)
                    .on_edit_error(move |_, error| edit_error.set(error.to_string()))
                    .client_sort(true)
                    .sort_state(sort)
                    .filter(filter),
                )),
            )
            .child(Text::new("Resize/drag headers; Shift+arrows selects a range. Double-click or F2 edits; Enter commits, Escape cancels.").style(TextStyle::label()))
            .child(Keyed::new("sink-grid-selection", Text::new(move || match selection.selection() {
                None => "Selection: none".to_owned(),
                Some(s) => format!("Selection: ({}, {})..({}, {})", s.anchor.row, s.anchor.column, s.active.row, s.active.column),
            })))
            .child(Keyed::new("sink-grid-edit-error", Text::new(move || format!("Edit error: {}", edit_error.get()))))
            .child(Row::new().spacing(24.0)
                .child(Keyed::new("sink-grid-name-width", Text::new(move || format!("Name width: {}", widths.with(|w| w.get(1).copied().unwrap_or(200.0)).round() as i64))))
                .child(Keyed::new("sink-grid-order", Text::new(move || format!("Order: {}", order.with(|o| o.iter().map(|&c| TITLES.get(c).copied().unwrap_or("?")).collect::<Vec<_>>().join(", ")))))))
            .child(Text::new("Million-row scrolling and cadence trial:").style(TextStyle::label()))
            .child(Keyed::new("sink-grid-stress-command", Text::new("cargo run --release -p data-grid-stress").style(TextStyle::label()))),
        echo(move || {
            let sort = match sort.get() {
                None => "none".to_owned(),
                Some(state) => format!(
                    "{} {}",
                    TITLES[state.column],
                    if state.ascending {
                        "ascending"
                    } else {
                        "descending"
                    }
                ),
            };
            format!("Sort: {sort}, rows {}", if even.get() { 500 } else { 1000 })
        }),
    )
}

fn sink_layout() -> impl View {
    card(
        "layout",
        "Layout",
        Column::new()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0)
            .child(Keyed::new(
                "sink-row",
                Row::new()
                    .spacing(8.0)
                    .child(Keyed::new(
                        "sink-expanded",
                        Expanded::new(swatch(100.0, PRIMARY)),
                    ))
                    .child(Keyed::new(
                        "sink-flexible",
                        Flexible::new(swatch(100.0, RED)),
                    ))
                    .child(Keyed::new("sink-spacer", Spacer::new()))
                    .child(swatch(60.0, PRIMARY)),
            ))
            .child(Keyed::new(
                "sink-column",
                Column::new()
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(4.0)
                    .child(swatch(100.0, PRIMARY))
                    .child(swatch(60.0, RED)),
            ))
            .child(
                SizedBox::new(200.0, 80.0).child(Keyed::new(
                    "sink-stack",
                    Stack::new()
                        .child(Keyed::new(
                            "sink-positioned",
                            Positioned::new(swatch(80.0, PRIMARY)).left(0.0).top(0.0),
                        ))
                        .child(Positioned::new(swatch(80.0, RED)).right(0.0).bottom(0.0)),
                )),
            )
            .child(
                Row::new()
                    .spacing(8.0)
                    .child(SizedBox::new(100.0, 60.0).child(Keyed::new(
                        "sink-center",
                        Center::new().child(swatch(40.0, PRIMARY)),
                    )))
                    .child(SizedBox::new(100.0, 60.0).child(Keyed::new(
                        "sink-align",
                        Align::new(Alignment::BOTTOM_RIGHT).child(swatch(40.0, RED)),
                    )))
                    .child(SizedBox::new(100.0, 60.0).child(Keyed::new(
                        "sink-padding",
                        Padding::all(8.0).child(swatch(100.0, PRIMARY)),
                    )))
                    .child(Keyed::new(
                        "sink-sized_box",
                        SizedBox::new(50.0, 30.0).child(swatch(100.0, RED)),
                    ))
                    .child(Keyed::new(
                        "sink-constrained_box",
                        ConstrainedBox::new(BoxConstraints::loose(Size::new(60.0, 20.0)))
                            .child(swatch(100.0, PRIMARY)),
                    ))
                    .child(Keyed::new(
                        "sink-limited_box",
                        LimitedBox::new().max_width(60.0).child(swatch(100.0, RED)),
                    )),
            ),
        None,
    )
}

fn sink_scrolling() -> impl View {
    let vertical = ScrollController::new();
    card(
        "scrolling",
        "Scrolling",
        Row::new()
            .spacing(16.0)
            .child(
                SizedBox::new(300.0, 240.0).child(Keyed::new(
                    "sink-scroll_view",
                    ScrollView::new(
                        Column::new()
                            .cross_axis_alignment(CrossAxisAlignment::Start)
                            .children((0..30).map(|i| {
                                SizedBox::height(28.0).child(
                                    Align::new(Alignment::CENTER_LEFT)
                                        .child(Text::new(format!("Line {i}"))),
                                )
                            })),
                    )
                    .controller(vertical),
                )),
            )
            .child(
                SizedBox::new(300.0, 60.0).child(
                    ScrollView::new(Row::new().spacing(8.0).children(
                        (0..20).map(|i| swatch(60.0, if i % 2 == 0 { PRIMARY } else { RED })),
                    ))
                    .horizontal(),
                ),
            ),
        echo(move || format!("Offset {}", vertical.offset().round())),
    )
}

fn sink_animation() -> impl View {
    let (alpha, on) = (signal(1.0f64), signal(false));
    card(
        "animation",
        "Animation",
        Row::new()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .spacing(16.0)
            .child(
                SizedBox::width(200.0).child(
                    Slider::new(alpha)
                        .range(0.0, 1.0)
                        .on_change(move |v| alpha.set(v)),
                ),
            )
            .child(Keyed::new(
                "sink-opacity",
                Opacity::new(move || alpha.get() as f32, swatch(100.0, PRIMARY)),
            ))
            .child(Keyed::new(
                "sink-switcher-toggle",
                Switch::new(on).on_change(move |v| on.set(v)),
            ))
            .child(Keyed::new(
                "sink-animated_switcher",
                AnimatedSwitcher::new(on, |on| {
                    AnyView::new(
                        Text::new(if on { "On" } else { "Off" })
                            .style(TextStyle::title())
                            .color(PRIMARY),
                    )
                }),
            )),
        None,
    )
}

fn sink_focus() -> impl View {
    let focus = signal("none");
    let button = move |key: &'static str, name: &'static str| {
        Keyed::new(
            key,
            FocusEcho {
                name,
                focus,
                child: AnyView::new(Button::new(name)),
            },
        )
    };
    card(
        "focus",
        "Focus scope",
        Row::new()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .spacing(8.0)
            .child(Keyed::new(
                "sink-focus_scope",
                FocusScope::new(
                    Row::new()
                        .spacing(8.0)
                        .child(button("sink-focus-one", "One"))
                        .child(button("sink-focus-two", "Two"))
                        .child(button("sink-focus-three", "Three")),
                ),
            ))
            .child(Text::new("| outside the scope:"))
            .child(button("sink-focus-outside", "Outside")),
        echo(move || format!("Focus: {}", focus.get())),
    )
}

/// Reports its child's focus into a signal (the focus card's echo).
struct FocusEcho {
    name: &'static str,
    focus: Signal<&'static str>,
    child: AnyView,
}

impl View for FocusEcho {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let id = self.child.build(cx);
        let (name, focus) = (self.name, self.focus);
        cx.on_focus_change(id, move |focused| {
            if focused {
                focus.set(name);
            }
        });
        id
    }
}

/// A 40 px tall filled box whose width and color are reactive (the animated props' target).
struct ColorBox {
    width: Prop<f32>,
    color: Prop<Color>,
}

impl View for ColorBox {
    fn build(self, cx: &mut BuildCx<'_>) -> ElementId {
        let id = cx.render(
            RenderConstrainedBox::new(BoxConstraints::tight(Size::new(100.0, 40.0))),
            [],
        );
        cx.set_paint(id, ColorBoxPaint(PRIMARY));
        cx.bind(id, self.width, |e, width| {
            e.update_render::<RenderConstrainedBox>(|r| {
                r.additional = BoxConstraints::tight(Size::new(width, 40.0));
            });
        });
        cx.bind(id, self.color, |e, color| {
            e.update_paint::<ColorBoxPaint>(|p| p.0 = color);
        });
        id
    }
}

/// Fills the box with its color, rounded.
struct ColorBoxPaint(Color);

impl Paint for ColorBoxPaint {
    fn paint(&self, cx: &mut PaintCx<'_, '_>) {
        let size = cx.size();
        cx.scene().fill(
            RoundedRect::new(
                Rect::from_ltwh(0.0, 0.0, size.width, size.height),
                BorderRadius::circular(8.0),
            ),
            self.0,
        );
    }
}

/// A `width` × `height` image fading from the primary color to white.
fn gradient(
    width: u32,
    height: u32,
) -> std::result::Result<ImageData, tantu::scene::ResourceError> {
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let t = (x + y) as f32 / (width + height - 2) as f32;
            let mix = |c: f32| ((c * (1.0 - t) + t) * 255.0).round() as u8;
            pixels.extend_from_slice(&[mix(PRIMARY.r), mix(PRIMARY.g), mix(PRIMARY.b), 255]);
        }
    }
    ImageData::rgba8(width, height, pixels)
}
