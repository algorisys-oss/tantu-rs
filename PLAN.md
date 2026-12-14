# PLAN.md — Tantu roadmap

## Vision

A Rust desktop UI framework with Flutter-style authoring and a renderer-agnostic core. It should be
able to ship a 200-screen enterprise app (grids, docking, forms, a11y, i18n) and also a small
utility app that starts fast and is a single small binary.

## What we take from Knots, and what we change

| Knots (Zig) | Tantu (Rust) | Why |
|---|---|---|
| UI engine decoupled from window + GPU; emits `render.Packet` | Keep: UI emits a data-only `Scene`; `Renderer` trait consumes it | Core idea: same UI logic, many targets |
| Immediate mode (rebuild every frame) | Retained element tree + fine-grained signals | Stable identity for focus/IME/a11y/animation; incremental work for huge UIs |
| Simple text (no shaping, bidi, IME, fallback) | Full text stack (parley/swash): shaping, bidi, fallback, IME from day one of text work | Enterprise and i18n hard requirement |
| Wayland only on Linux | winit: Wayland **and** X11, Windows, macOS | Enterprise Linux desktops still run X11 |
| Vulkan/WebGPU only | wgpu (Vulkan/Metal/DX12/GL) + CPU renderer (tiny-skia) | Runs on VMs, RDP/Citrix, old GPUs, CI |
| AccessKit (native only) | AccessKit as a first-class part of the pipeline | Accessibility compliance (Section 508 / EN 301 549) |
| HMR via WASM modules | Later phase: hot-reload of view code + live theme reload | Nice to have, not foundational |

## What we take from Clay (nicbarker/clay), and what we change

[Clay](https://github.com/nicbarker/clay) is a small C layout library: renderer-agnostic,
arena-allocated, with layout times measured in microseconds. **The user-facing structure stays
Flutter's.** Flutter's widget composition and constraint protocol can express any layout, and that
is the API we commit to. From Clay we take only implementation techniques that make that structure
faster or more portable without changing how apps are written.

| Clay (C) | Tantu (Rust) | Why |
|---|---|---|
| Text measured through a callback, with a word-level measure cache | Text layout goes through a paragraph-level `TextMeasure` trait with a cache keyed by (text, style, width) and a one-line shortcut; the word-level cache lives inside `tantu-text`, where shaping happens (ADR 0010) | Keeps `tantu-layout` independent of `tantu-text`; big win for grids and lists; line breaking stays with the shaper, so bidi and CJK stay correct |
| Render commands carry element `id`, `z_index`, bounding box; `Scissor`, `OverlayColor`, `Custom` | `Scene` commands carry element id + z-index; add overlay-color and custom (user-drawn) commands | Stable ids let retained backends diff commands; custom commands are the escape hatch for charts / 3D viewports |
| Floating elements: 9-point attach anchors, offset, z-index, pointer capture or passthrough | Used as the anchoring options of Flutter-style `Overlay` + anchored positioning (`CompositedTransformTarget`/`Follower` equivalent) | Tooltips, menus, drop-downs and popovers share one positioning model |
| Visibility culling on by default | Cull off-screen render objects before emitting `Scene` | Cheap win for large scroll areas |
| Declarative enter/exit transitions keyed by stable id | Informs our implicit animations and `AnimatedSwitcher`/`AnimatedList`-style widgets | Common list/dialog animations without hand-written tickers |
| Debug inspector drawn as extra render commands | Devtools overlay emits ordinary `Scene` commands, so it works with every renderer | No per-backend debug tooling |
| Static arena, no malloc per frame, explicit context (multiple instances) | Arena-backed element/render storage, no per-frame allocation, no hidden global state (one context per app/window) | Predictable performance; testable; multi-window |
| `Fit`/`Grow`/`Fixed`/`Percent` sizing on every container | **Not adopted.** We use Flutter's `Expanded`, `Flexible`, `SizedBox`, `FractionallySizedBox`, `ConstrainedBox`, etc. | One layout model, Flutter's, which is proven for any kind of app |
| Immediate mode, C macros, no a11y / IME / text shaping | **Not adopted.** Retained + reactive tree, plain Rust builders, AccessKit, parley | Same reasons as for Knots above |

## Key design decisions (initial ADRs to write)

1. **Retained + reactive.** View → Element → RenderObject, driven by signals. (ADR-0001)
2. **Flutter structure and layout protocol.** Apps are built from composable widgets the way
   Flutter apps are: layout widgets (`Row`, `Column`, `Expanded`, `Flexible`, `Padding`, `Align`,
   `SizedBox`, `Stack`, …) wrap other widgets. `BoxConstraints` go down, `Size` comes up and the
   parent sets offsets, with relayout boundaries and intrinsic-size queries as an explicit opt-in.
   Custom layouts implement the same protocol (`RenderBox`-style), so any layout is possible. (ADR-0002)
3. **Scene as the renderer contract.** Flat, versioned, serializable command list with layers,
   clips, transforms, glyph runs, images, custom commands and a damage region. Every command
   carries its element id and z-index, and off-screen content is culled. (ADR-0003)
4. **Platform trait.** Windowing, input, IME, clipboard, DnD, menus, dialogs, tray are all behind
   `tantu-platform`; winit is the default implementation. (ADR-0004)
5. **Text stack = parley + swash + fontique.** (ADR-0005)
6. **Default GPU backend = wgpu; evaluate vello** for path-heavy content once it is stable enough. (ADR-0006)

## Phases

### Phase 0 — Foundations (weeks 1–2) — done 2026-09-30
- [x] Cargo workspace, `rust-toolchain.toml`, CI (fmt, clippy, test on Linux/Windows/macOS)
- [x] `docs/adr/` with ADRs 0001–0006
- [x] `docs/specs/` with a spec template (purpose, API, numbered rules, perf, open questions)
- [x] Spec-coverage check in CI (`cargo xtask spec-coverage`): every rule of an agreed spec has a test
- [x] `tantu-core`:
  - [x] geometry: `Point`, `Vec2`, `Size`, `Rect`, `EdgeInsets`, `Affine` (spec `docs/specs/core/geometry.md`)
  - [x] `Color` (spec `docs/specs/core/color.md`)
  - [x] `Id` and generational arena (spec `docs/specs/core/arena.md`)
- [x] `tantu-reactive`: `Signal`, `Memo`, `Effect`, batch, scoped disposal, and tests for glitch-freedom
- [x] Reactive micro-benchmarks (spec `docs/specs/reactive/benchmarks.md`)

### Phase 1 — Pixels on screen (weeks 3–5) — done 2026-10-10
- [x] `tantu-scene`:
  - [x] `Scene` and its builder: command set (with element id + z-index), clip/transform/layer scopes, overlay color, glyph runs, custom commands, resource handle types, damage, culling query (spec `docs/specs/scene/scene.md`)
  - [x] `Renderer` trait, image/font resource registry, custom-command handlers (spec `docs/specs/scene/renderer.md`)
- [x] `tantu-render-headless` and `tantu-render-soft`:
  - [x] Shared `RenderReport` counting in `tantu-scene` (amends spec `docs/specs/scene/renderer.md`)
  - [x] `tantu-render-headless`: recording renderer for tests (spec `docs/specs/render-headless/recorder.md`)
  - [x] `tantu-render-soft`: tiny-skia renderer, PNG output, golden-image helpers (spec `docs/specs/render-soft/renderer.md`)
- [x] `tantu-platform` trait + `tantu-platform-winit`: window, resize, DPI, pointer, keyboard
  - [x] `tantu-platform`: `Platform` trait, window/input event types, `FakePlatform` for tests (spec `docs/specs/platform/platform.md`)
  - [x] `tantu-platform-winit`: winit 0.30 shell, event conversion, window handles for renderers (spec `docs/specs/platform-winit/shell.md`)
- [x] `tantu-render-wgpu`: rects, rounded rects, borders, shadows, clips, images (spec `docs/specs/render-wgpu/renderer.md`)
- [x] `examples/scene-window`: Phase 1 demo, a hand-built Scene drawn in a winit window with wgpu (spec `docs/specs/examples/scene-window.md`; depends on the crates directly until the `tantu` facade exists in Phase 2)
- [x] **Milestone:** a hand-built Scene renders the same in wgpu and software (golden diff within the cross-backend tolerance); reference Scenes and goldens in a renderer conformance crate every backend is tested against (spec `docs/specs/render-conformance/conformance.md`, ADR 0008)

### Phase 2 — Layout, views and text (weeks 6–10) — done 2026-10-10
- [x] `tantu-layout`: `BoxConstraints` protocol, `RenderBox`-style trait for custom layouts; `Padding`, `Align`/`Center`, `SizedBox`, `ConstrainedBox`, `FractionallySizedBox`, `AspectRatio`, Flex (`Row`/`Column` with `Expanded`/`Flexible`/`Spacer`, main/cross-axis alignment, `spacing`), `Stack`/`Positioned`, `Wrap` (the layout tree lives in `tantu-layout`, ADR 0009)
  - [x] `BoxConstraints` (spec `docs/specs/layout/constraints.md`)
  - [x] Layout tree and protocol: `RenderBox` trait, `LayoutTree` arena, parent data, layout pass with caching, `mark_needs_layout`, relayout boundaries, opt-in intrinsic sizes (spec `docs/specs/layout/tree.md`)
  - [x] Single-child layouts: `Alignment`, `RenderPadding`, `RenderPositionedBox` (`Align`/`Center`), `RenderConstrainedBox` (`SizedBox`/`ConstrainedBox`), `RenderFractionallySizedBox`, `RenderAspectRatio` (spec `docs/specs/layout/single-child.md`)
  - [x] Flex: `RenderFlex` (`Row`/`Column`), flex parent data (`Expanded`/`Flexible`/`Spacer`), main/cross-axis alignment and size, `spacing`, overflow reporting (spec `docs/specs/layout/flex.md`)
  - [x] `RenderStack` with `Positioned` parent data (spec `docs/specs/layout/stack.md`)
  - [x] `RenderWrap` (spec `docs/specs/layout/wrap.md`)
- [x] `TextMeasure`, `MeasureCache` and `RenderParagraph`; the measurer passed into the layout pass (spec `docs/specs/layout/text.md`, ADR 0010)
- [x] Layout benchmark: 10k render objects, target < 1 ms full layout (635 µs; spec `docs/specs/layout/benchmarks.md`)
- [x] `tantu-view`: View/Element/RenderObject traits, keyed reconciliation, dirty tracking, relayout boundaries; `LayoutBuilder` (it builds views during layout, so it needs the element tree); visibility culling while painting (technique from Clay; `Scene::is_culled` exists). Design: ADR 0011
  - [x] View tree: `View`/`AnyView`, `BuildCx`, `ViewTree` (runtime, element arena, layout tree), render and region elements, element scopes, removal (spec `docs/specs/view/tree.md`)
  - [x] Paint: `Paint` trait, `PaintCx`, traversal with offsets and element ids, culling (spec `docs/specs/view/paint.md`)
  - [x] Reactive props and frames: `Prop<T>`, the update queue, `ViewTree::frame` (apply, layout, paint), needs-frame notification (spec `docs/specs/view/frame.md`)
  - [x] Dynamic content: `Dyn`, `Show`, `For` with keyed reconciliation (spec `docs/specs/view/dynamic.md`)
  - [x] `LayoutBuilder` (spec `docs/specs/view/layout-builder.md`)
- [x] `tantu-text`: shaping, line breaking, bidi, font fallback, glyph-run output into Scene
  - [x] Text system: fonts (registered and system, via fontique), styles as `TextStyleKey`s, `TextMeasure` over parley, glyph runs into a Scene (spec `docs/specs/text/system.md`)
  - [x] Text in views: frames carry a text context that measures and paints; the paragraph's paint (spec `docs/specs/view/text.md`)
  - [x] Bidi and font fallback: rules for right-to-left and mixed paragraphs; per-character fallback through every registered family (spec `docs/specs/text/scripts.md`)
- [x] Glyph rasterization: `tantu-render-soft` (swash) and `tantu-render-wgpu` (glyph atlas); text reference Scenes in `tantu-render-conformance`
  - [x] Glyph rasterizer: swash coverage masks with quarter-pixel subpixel positioning, cached, shared by both renderers (spec `docs/specs/text/raster.md`)
  - [x] Glyph runs in `tantu-render-soft` (amends `docs/specs/render-soft/renderer.md`)
  - [x] Glyph runs in `tantu-render-wgpu` with a glyph atlas (amends `docs/specs/render-wgpu/renderer.md`)
  - [x] A text reference Scene and golden in `tantu-render-conformance` (RENDER-CONF-14)
- [x] Event dispatch: hit-testing, bubbling/capture, pointer capture, cursor icons (spec `docs/specs/view/events.md`)
- [x] `tantu` facade + `App` runner; `counter` example matching the snippet in AGENTS.md
  - [x] Shared text styles: one style table for the text system and the view tree, `BuildCx::text_style`, style presets (spec `docs/specs/text/styles.md`)
  - [x] Layout widgets: `Padding`, `Center`, `Align`, `SizedBox`, `ConstrainedBox`, `Row`, `Column`, `Expanded`, `Flexible`, `Spacer`, `Stack`, `Positioned` (spec `docs/specs/widgets/layout.md`)
  - [x] `Text` and `Button` (fixed Phase 2 look until `tantu-theme`) (spec `docs/specs/widgets/basic.md`)
  - [x] `tantu` facade: `App`, `Window`, the runner (platform + view tree + renderer), `Error`, `prelude` (spec `docs/specs/facade/app.md`)
  - [x] `examples/counter`: the AGENTS.md snippet, verbatim (spec `docs/specs/examples/counter.md`)
- [x] `tantu-test::WidgetTester` (pump, tap, find by key/text/type, goldens; typing text moves to Phase 3 with focus and `TextField`) (spec `docs/specs/test/widget-tester.md`)
- [x] **Milestone:** counter + layout demo run on Linux (Wayland + X11), Windows and macOS (Linux checked by the agent, Windows and macOS by the user, 2026-10-10; `examples/counter`, `examples/layout-demo`, spec `docs/specs/examples/layout-demo.md`)

### Phase 3 — Core widget set and interaction (weeks 11–16) — done 2026-10-12 (the gallery under a real screen reader is still to be checked by the user)
- [x] Focus system, keyboard navigation, shortcuts/command registry
  - [x] Keyboard events and focus: focusable elements, key dispatch to the focused path, Tab traversal, focus changes, the runner forwarding keys, `WidgetTester::press_key` (spec `docs/specs/view/focus.md`)
  - [x] Shortcuts and commands: Flutter's `Shortcuts`/`Actions`/`Intent` (spec `docs/specs/view/shortcuts.md`)
  - [x] `Button`: Space/Enter activation when focused, focus indicator (spec `docs/specs/widgets/button-keyboard.md`)
- [x] `Overlay` + anchored positioning (target/follower): 9-point anchors, offset, z-index, pointer passthrough, flip/clamp to window (spec `docs/specs/view/overlay.md`)
- [x] Widgets: Text, RichText, Button, IconButton, Checkbox, Radio, Switch, Slider, TextField (with IME, selection, undo), Image, Icon, Divider, Tooltip
  - [x] `Text`, `Button` (Phase 2, `docs/specs/widgets/basic.md`; keyboard in `button-keyboard.md`)
  - [x] `Tooltip`: the overlay's first user (spec `docs/specs/widgets/tooltip.md`)
  - [x] `Divider` and `VerticalDivider` (brings Flutter's `LimitedBox`) (spec `docs/specs/widgets/divider.md`)
  - [x] `Slider` (spec `docs/specs/widgets/slider.md`)
  - [x] `Checkbox`, `Radio`, `Switch` (the check mark is two rotated bars in Scene transform scopes; spec `docs/specs/widgets/toggles.md`)
  - [x] `Icon` and `IconButton` (Material Icons Regular behind the `material-icons` feature; spec `docs/specs/widgets/icon.md`)
  - [x] `Image` (decoding, fit, sizing; specs `docs/specs/widgets/image.md` and `docs/specs/layout/image.md`)
  - [x] `RichText` (multi-style paragraphs in `tantu-text`; spec `docs/specs/widgets/rich-text.md`)
  - [x] `TextField`, in parts:
    - [x] editing model: text, selection, undo (spec `docs/specs/widgets/text-editing.md`)
    - [x] the widget: caret, selection painting, keys, pointer (spec `docs/specs/widgets/text-field.md`; clipboard waits for the platform)
    - [x] IME composition (spec `docs/specs/widgets/text-field-ime.md`)
- [x] Scroll: `ScrollView`, scrollbars, kinetic/wheel/trackpad handling (kinetic fling deferred until touch or trackpad gestures exist)
  - [x] `RenderViewport` and `ScrollView`: wheel/trackpad deltas, clamping, scrollbar, clipping (specs `docs/specs/layout/viewport.md`, `docs/specs/widgets/scroll.md`)
  - [x] keyboard scrolling (arrows, PageUp/Down, Home/End) (WIDGETS-SCROLL-06)
  - [x] smooth wheel animation and `ScrollController::animate_to` (WIDGETS-SCROLL-07, -08; kinetic fling deferred, see `docs/specs/widgets/transitions.md`)
  - [x] `ensure_visible` and focus scopes: Tab and `ScrollIntoView` reveal the focus through every enclosing `ScrollView`; `FocusScope` confines traversal and restores focus (spec `docs/specs/view/focus-scope.md`)
- [x] Virtualized `ListView` (100k items at 60fps)
  - [x] fixed-extent `ListView::builder` on the viewport (specs `docs/specs/layout/list.md`, `docs/specs/widgets/list-view.md`)
  - [x] variable item extents, separators, keyboard navigation (spec `docs/specs/widgets/list-view-advanced.md`)
- [x] `tantu-theme`: design tokens, light/dark, density, live theme switching (spec `docs/specs/theme/theme.md`, ADR 0012; `Builder` in `tantu-view`; the gallery's dark-mode switch)
- [x] Animation: tickers, tweens, curves, implicit property transitions keyed by stable id, enter/exit transitions
  - [x] timers and tickers: platform `now`/`wake_at` (winit `WaitUntil`), `Runtime::tick`, `timer`/`ticker`, `WidgetTester::advance`; the tooltip's show delay (spec `docs/specs/reactive/timers.md`)
  - [x] `AnimationController`, `Tween`, curves, and `animated()` props (implicit transitions on any reactive prop) (spec `docs/specs/view/animation.md`; the gallery's Animation section)
  - [x] enter/exit transitions: `Opacity`, `AnimatedSwitcher` (the animated `Show` is a switcher on a `bool`); caret blink, double-click and smooth wheel scrolling as users (spec `docs/specs/widgets/transitions.md`; kinetic fling deferred until touch or trackpad gestures exist)
- [x] `tantu-a11y`: AccessKit tree for every standard widget
  - [x] semantics on elements, the AccessKit tree built from the view tree, actions routed back, every widget annotated, `WidgetTester::a11y_tree` (spec `docs/specs/a11y/semantics.md`, ADR 0013)
  - [x] the platform side: AccessKit events and tree updates through the platform trait, the winit adapter, the runner (spec `docs/specs/a11y/platform.md`)
- [x] `examples/gallery` (spec `docs/specs/examples/gallery.md`)

### Phase 4 — Enterprise features (weeks 17–26) — done 2026-10-16 (native menus, dialogs and the tray still to be checked by the user on macOS and Windows)
- [x] `DataGrid`: virtualized rows **and** columns, frozen columns, sort/filter, resize/reorder, cell editors, selection models, 1M-row data source trait, in parts:
  - [x] data source, columns, header, row and column virtualization, scrolling on both axes, roles, the gallery section and the scrolling benchmark (1.30 ms per scroll step at 1280 × 720) (specs `docs/specs/layout/grid.md`, `docs/specs/widgets/data-grid.md`)
  - [x] frozen columns (pinned at the left, painted over the scrolling ones) (WIDGETS-GRID-09 in `docs/specs/widgets/data-grid.md`)
  - [x] sorting and filtering (header click, sort indicators, the source's sort and filter hooks) (spec `docs/specs/widgets/data-grid-sort.md`)
  - [x] column resize and reorder (header edge and header drag; widths and order as shared signals) (spec `docs/specs/widgets/data-grid-columns.md`)
  - [x] selection models (row, cell, range) with keyboard navigation, and row/column indices in the accessibility tree (spec `docs/specs/widgets/data-grid-selection.md`)
  - [x] cell editors (double-click or F2 opens a `TextField` in the cell, Enter commits, Escape cancels, `DataSource::set_cell`; spec `docs/specs/widgets/data-grid-editing.md`)
  - [x] `examples/data-grid-stress`: the 1M-row stress test against the 60 fps criterion (spec `docs/specs/examples/data-grid-stress.md`; native hardware verification recorded separately)
- [x] Overlay content inherits from its portal target (spec `docs/specs/view/overlay.md`, ADR 0014), with a themed-popup kitchen-sink sample
- [x] `TreeView`: stable node IDs, expansion, single selection, keyboard navigation, virtualized rows, accessibility, gallery and kitchen-sink samples (spec `docs/specs/widgets/tree-view.md`)
- [x] `TabView`, in parts:
  - [x] `Offstage`: retained but hidden subtrees (no layout, paint, hit-test, focus or semantics) (spec `docs/specs/view/offstage.md`)
  - [x] `TabBar`, `TabBarView` and `TabView`: fixed/scrollable bars, kept lazy pages, keyboard and tab semantics, gallery and kitchen-sink samples (spec `docs/specs/widgets/tab-view.md`)
- [x] `SplitView`, in parts:
  - [x] cursor icons through the platform: `PlatformContext::set_cursor`, the runner syncing `ViewTree::cursor`, capture keeps the cursor (spec `docs/specs/platform/cursor.md`)
  - [x] `RenderSplit` and `SplitView`: N panes, shared fractions, minimums, collapsing, drag and keyboard resizing, splitter semantics, gallery and kitchen-sink samples (spec `docs/specs/widgets/split-view.md`)
- [x] Docking layout manager (drag panels, persist layout), in parts:
  - [x] the dock layout model: splits and tab groups, panel ids, operations in a normal form, a versioned text format for persisting (spec `docs/specs/widgets/dock-layout.md`)
  - [x] `DockArea`: drawing a layout with nested splits and dynamic tab strips (close buttons, activation), panel content kept alive across moves, keyboard and semantics (spec `docs/specs/widgets/dock-area.md`)
  - [x] drag-to-dock: dragging tabs, drop indicators for tab, beside and edge targets (spec `docs/specs/widgets/dock-drag.md`); floating panels wait for multi-window
- [x] Menus (native + custom), context menus, toolbars, status bar, in parts:
  - [x] popup menus and context menus: `MenuItem`, `MenuController`, `MenuAnchor`, `ContextMenuRegion`, submenus, keyboard, semantics (spec `docs/specs/widgets/menu.md`)
  - [x] `MenuBar`, toolbars and the status bar; the gallery window uses them (spec `docs/specs/widgets/menu-bar.md`)
  - [x] native OS menus (macOS app menu, native menu bars on macOS and Windows with `muda`; ADR 0017 part 2; spec `docs/specs/platform/native-menus.md`)
- [x] Dialogs, native file dialogs, notifications, system tray, in parts:
  - [x] modal dialogs: `Dialog`, `DialogController`, `AlertDialog`, barrier, focus trap and restore (spec `docs/specs/widgets/dialog.md`)
  - [x] native file and message dialogs, notifications (`rfd`, `notify-rust`, opt-in features; spec `docs/specs/platform/native-dialogs.md`, ADR 0017)
  - [x] the system tray (`tray-icon` on macOS and Windows; ADR 0017 part 3; spec `docs/specs/platform/tray.md`)
- [x] Multi-window, drag & drop (intra-app + OS), clipboard (text, rich, images), in parts:
  - [x] plain-text clipboard through the platform, view and tester; `TextField` copy, cut and paste (spec `docs/specs/platform/clipboard.md`)
  - [x] rich text and image clipboard, primary selection (spec `docs/specs/platform/clipboard-rich.md`)
  - [x] multi-window: one runtime per app, `App::provide`, `Windows`/`WindowHandle` (spec `docs/specs/facade/windows.md`, ADR 0016)
  - [x] drag and drop inside the app: drag sessions in the view layer, `Draggable`, `DragTarget` (spec `docs/specs/widgets/drag-and-drop.md`)
  - [x] drag and drop with the OS: files dropped on windows, `FileDropTarget` (spec `docs/specs/platform/file-drop.md`)
- [x] Forms: validation, field binding, masked input, date/time pickers, combo box with search, in parts:
  - [x] validation and field binding: `Form`, `FormController`, `TextFormField`, validators, error semantics (spec `docs/specs/widgets/form.md`)
  - [x] combo box with search: `ComboBox` (spec `docs/specs/widgets/combo-box.md`)
  - [x] input formatters and masked input: `TextInputFormatter`, `MaskFormatter` (spec `docs/specs/widgets/masked-input.md`)
  - [x] date picker: `Date`, `CalendarDatePicker`, `DatePickerField` (spec `docs/specs/widgets/date-picker.md`)
  - [x] time picker: `Time`, `TimePickerField` (spec `docs/specs/widgets/time-picker.md`)
- [x] i18n: Fluent-based localisation, RTL layout mirroring, locale-aware formatting, in parts:
  - [x] RTL layout mirroring: `TextDirection`, `Directionality`, directional alignment, insets and positions, `Row`/`Column`/`Wrap` mirroring (spec `docs/specs/widgets/directionality.md`)
  - [x] RTL inside widgets: switch, slider, scrollbar, tree view, menus, combo arrow, calendar chevrons (spec `docs/specs/widgets/directionality-widgets.md`)
  - [x] Fluent-based localisation: `tantu-i18n`, `Locale`, `Translations`, `Localization`, `Localizations`, translated widget strings (spec `docs/specs/i18n/localization.md`, ADR 0015)
  - [x] locale-aware formatting of numbers, dates and times; the calendar's names and first weekday (spec `docs/specs/i18n/formatting.md`)
- [x] `Grid` layout (possibly via taffy) for dashboard-style screens: `LayoutGrid` with fixed, flexible and auto tracks, in-house (spec `docs/specs/widgets/layout-grid.md`)
- [x] Kitchen sink: a gallery section with every widget and layout widget on one scrolling page, state echoed as text, goldens (spec `docs/specs/examples/kitchen-sink.md`)
- [x] **Milestone:** `examples/enterprise-dashboard` (docking + grid + forms + charts area) (spec `docs/specs/examples/enterprise-dashboard.md`)

### Phase 5 — Polish, performance and tooling (weeks 27+)
- [ ] Damage tracking and partial repaint; layer caching; GPU texture atlas tuning, in parts:
  - [x] damage from Scene diffs by element id; partial repaint in the software renderer (spec `docs/specs/scene/damage.md`)
  - [x] partial repaint in the wgpu renderer (a retained target) (spec `docs/specs/render-wgpu/partial-repaint.md`); compositor damage waits for wgpu to support it
  - [x] cheap clips: pixel-aligned rectangle clips as scissors, bounded clip masks, fewer wgpu render passes (spec `docs/specs/scene/clips.md`; clips dominate the gallery's Data grid frame: 43 ms software, 21 ms wgpu CPU)
  - [x] bounded layers: layer offscreens cleared, tinted and composited only over what was drawn into them (spec `docs/specs/scene/layers.md`; a 100 × 100 layer added 6–7 ms to a software frame, now within noise)
  - [ ] retained layer textures (keep a layer's content between frames while only its opacity changes; waits for a use case)
  - [ ] glyph-atlas and texture-atlas tuning, in parts (measured first: the glyph atlas stays small and cheap in normal use, and no measured frame draws images):
    - [x] software glyph compositing: blend each glyph's coverage straight into the surface instead of a pixmap and a draw call per glyph (spec `docs/specs/render-soft/glyphs.md`; Data grid text 2.1 → 0.5 ms)
    - [ ] text whose size changes every frame (a zoom rasterizes every glyph each frame and refills the atlas; waits for a use case)
    - [ ] image texture atlas (waits for an image-heavy screen to measure)
- [ ] Widget set to zen-ui parity. The user's [zen-ui builder](https://algorisys-technologies.github.io/zen-ui/builder-solid/) (144 components) is the reference inventory beyond this plan; its components are the target, not its look. In parts, most useful first; each part is split further when its spec is drafted:
  - [x] feedback, in parts:
    - [x] progress indicators: `LinearProgressIndicator` and `CircularProgressIndicator`, zen-ui's `Progress` and `Loading` (spec `docs/specs/widgets/progress.md`)
    - [x] `Skeleton` (spec `docs/specs/widgets/skeleton.md`)
    - [x] `Toast` (Flutter's `SnackBar`) (spec `docs/specs/widgets/toast.md`)
    - [x] `Alert` and `Banner` (Flutter's `MaterialBanner`) (spec `docs/specs/widgets/alert.md`)
    - [x] `EmptyState` (spec `docs/specs/widgets/empty-state.md`)
  - [ ] surfaces and display, in parts:
    - [ ] `Card` (spec `docs/specs/widgets/card.md`)
    - [ ] `Badge` and `Avatar`
    - [ ] `StatCard` and `Tile`
    - [ ] `Link`, `Label`, `Kbd`/shortcut hints
  - [ ] disclosure and navigation: `Accordion`, `Collapsible`, `Breadcrumb`, `Pagination`, `Sidebar`, `Stepper`, `Popover`, `Sheet`/`Drawer`
  - [ ] inputs: `NumberField`, `PasswordInput`, `Search`, `TagInput`, `InputOTP`, range and vertical `Slider`, `MultiCombobox`, `TreeSelect`, `DateRangePicker`, `DateTimePicker`, `ColorPicker`, `Rating`
  - [ ] data and app frame: `TreeTable`, charts, `Timeline`, `SortableList`, `FilterBar`, `ShellBar`, `PageHeader`, object-page layouts
  - [ ] specialist (later, possibly separate crates): Gantt, event calendar, pivot, code editor, rich-text editor, map, QR codes, camera, manufacturing widgets
- [ ] Profiling overlay (frame time, rebuild/relayout counts); `tracing` spans throughout
- [ ] Hot reload (theme and assets first, then view code via dylib or WASM host, the Knots-style approach)
- [ ] Inspector / devtools (element tree, layout bounds, signals graph), drawn as ordinary Scene commands so it works on every renderer
- [ ] Optional `view!{}` macro DSL as sugar
- [ ] Packaging guide (MSI/MSIX, .app/.dmg + notarization, AppImage/Flatpak/deb)
- [ ] Docs site + book, API stabilisation, 0.1 release

### Later / exploratory
- Web target (wgpu on WebGPU + canvas platform shell), which the Scene/Platform split makes possible;
  a DOM renderer that diffs Scene commands by element id, like Clay's HTML renderer
- Remote/thin-client rendering by streaming `Scene` over the network
- Mobile shells (Android/iOS) through the same Platform trait
- Vello backend for vector-heavy apps; charts library on top of Scene paths

## Success criteria for 0.1

- Same app source runs on Windows, macOS, Linux (Wayland + X11) with GPU and software renderers
- 60fps scrolling a 1M-row DataGrid on mid-range hardware; cold start < 300 ms
  - Native GPU/compositor delivery remains unverified; `examples/data-grid-stress` now supplies the repeatable workload and measurement procedure.
- Screen readers (Narrator, VoiceOver, Orca) can operate the gallery
- Full IME (CJK) and RTL text in TextField
- Every widget has tests + goldens; CI green on all three OSes

## Performance budgets

A budget is an upper limit for a measurement. Going over a budget is a bug: find the cause
before merging, or raise the budget in this table with the reason in the commit message.

- Measurements are taken locally on the reference laptop (Intel Core i5-1235U, Linux,
  release build). GitHub CI runs no benchmarks.
- Frame-work numbers are criterion medians per step.
- A budget is about twice the recorded measurement, unless this plan already set a target.
- When a measurement changes, update its row and the spec it comes from.

### Frame work

| Scenario | Measured | Budget | Source |
|---|---|---|---|
| Full layout, 10 000 render objects | 635 µs | 1 ms (Phase 2 target) | `cargo bench -p tantu-layout`, `docs/specs/layout/benchmarks.md` |
| Relayout of one leaf among 10 000 | 7.5 µs | 15 µs | same |
| One row with 10 000 children | 1.22 ms | 2.5 ms | same |
| 10 000 paragraphs, measure-cache hits | 3.18 ms | 6.5 ms | same |
| DataGrid 1 000 000 × 20, one-row wheel step, 1280 × 720 | 0.79–1.59 ms | 8 ms (half a 60 Hz frame; the rest is the renderer's) | `cargo bench -p tantu-widgets`, `docs/specs/widgets/data-grid.md` |
| Scene diff, 10 000 elements, one changed | 0.47 ms | 1 ms, and under 10 % of the full paint | one-off measurement, `docs/specs/scene/damage.md` (no bench yet) |
| Partial software repaint of that change, 1280 × 720 | 0.58 ms | 1.2 ms | same |
| Full software repaint of that Scene, 1280 × 720 | 16.3 ms | 33 ms | same |
| Partial wgpu frame, CPU, one of 10 000 elements changed, 1280 × 720 | 0.565 ms (Intel Iris Xe) | 75 % of a full frame (0.813 ms) | one-off measurement, `docs/specs/render-wgpu/partial-repaint.md` (no bench yet) |
| Gallery Data grid frame (82 clips), software, 1280 × 720 | 5.54 ms | 12 ms | one-off measurement, `docs/specs/scene/clips.md` (no bench yet) |
| Gallery Data grid frame (82 clips), wgpu CPU, 1280 × 720 | 1.76 ms (Intel Iris Xe) | 4 ms | same |
| Fade frame of a 100 × 100 layer, partial repaint, software, 1280 × 720 | 0.8–1.1 ms | 2 ms | one-off measurement, `docs/specs/scene/layers.md` (no bench yet) |
| Gallery Data grid glyph runs (748 glyphs), software, 1280 × 720 | 0.44–0.61 ms | 1.2 ms | one-off measurement, `docs/specs/render-soft/glyphs.md` (no bench yet) |

### Reactive core

Measured 2026-09-30 with Rust 1.85 (`cargo bench -p tantu-reactive`,
`docs/specs/reactive/benchmarks.md`).

| Scenario, n = 1 000 | Measured | Budget |
|---|---|---|
| Signal read and write, one round trip | 29 ns | 60 ns |
| Create and dispose n signals, memos and effects | 881 µs | 1.8 ms |
| Fan-out: one signal, n dependents | 72 µs | 150 µs |
| Diamond | 102 µs | 200 µs |
| Deep chain of n memos | 108 µs | 220 µs |
| Scope churn | 853 µs | 1.7 ms |

### Native window

These need a real window and a compositor, so they are measured by hand. None of them has
been measured yet.

| Measurement | Measured | Budget |
|---|---|---|
| Time from `App::run` to the first frame on screen (`examples/counter`) | not yet (offscreen, a cold wgpu frame alone takes 34–49 ms, mostly first use of pipelines; `docs/specs/render-soft/glyphs.md`) | 300 ms (0.1 criterion) |
| Frames drawn while the window is idle for 5 seconds | not yet | 0 |
| Redraw cadence p95 while scrolling (`examples/data-grid-stress`, wgpu) | not yet | 16.7 ms (60 fps, 0.1 criterion) |
| Memory of an idle 800 × 600 `examples/counter` window | not yet | set after the first measurement |
| Size of the stripped release `examples/counter` binary | not yet | set after the first measurement |

## Risks

- **Scope.** A full UI toolkit takes years. Mitigate by staying phase-disciplined and building on
  proven crates (winit, wgpu, parley, accesskit) rather than rewriting them.
- **Text and IME** are where most toolkits fall short. Start them early in Phase 2, not at the end.
- **Reactivity + retained tree** ownership in Rust (no GC). Keep elements in an arena with ids,
  and have closures capture `Copy` signal handles, as Leptos/Floem/Xilem do.
- **Prior art to study:** Xilem/Masonry, Floem, Iced, Slint, egui, GPUI (Zed), Flutter's
  rendering layer, Knots' Packet design, and Clay's render commands and measure caching.
