# HANDOFF.md

Where the project stands, so the next session (human or agent) can pick up without re-reading the
whole history. Update this file in every commit (see `AGENTS.md` → General rules).

_Last updated: 2026-12-14 (Phase 5: Card done; the zen-ui feedback part done (EmptyState); README screenshots; Alert and Banner done; Toast done; Skeleton done; progress indicators done; software glyph compositing done; bounded layers done; cheap clips done; wgpu partial repaint done; performance budgets in PLAN.md; zen-ui parity item added)_

## Resume here (2026-12-14)

- **Overnight (2026-12-14, the user away; every choice by the agent, marked review).**
  The user said "yes and continue" and "if you complete this early then pick up other
  items": the agent works through the zen-ui feedback part (then the next PLAN.md items),
  merging and pushing each widget.
- **`Skeleton` is done** (decision 117): a pulsing placeholder rectangle or circle, silent
  to screen readers unless labeled, and a "skeleton" kitchen-sink card (32 cards).
- **`Toast` is done** (decision 118): `Toaster`, `ToastController` and `Toast` (Flutter's
  `ScaffoldMessenger` and `SnackBar`), queued one at a time, auto-dismissed after 4 s
  unless hovered; the theme gained `inverse_primary`; the gallery's content area is a
  toaster, with a "toast" kitchen-sink card (33 cards).
- **`Alert` and `Banner` are done** (decision 119): inline notices in four severities
  (the theme gained `success` and `warning`) and Flutter's `MaterialBanner`, with a new
  `Role::Alert`; an "alerts" kitchen-sink card (34 cards).
- **`EmptyState` is done** (decision 120), which completes the zen-ui feedback part: an
  icon in a tinted circle, a title, a description and actions, centred; an "empty"
  kitchen-sink card (35 cards). Multi-line descriptions stay start-aligned until paragraphs
  gain alignment (a follow-up).
- **`Card` is done** (decision 121), the first of the surfaces part (split in four in
  PLAN.md): elevated, filled and outlined, optionally pressable; a "cards" kitchen-sink
  card (36 cards). **Review:** the dark elevated card needs `surface_container_low`.
- **README screenshots** (the user asked, 2026-12-14: "keep adding screenshots to
  README.md as needed"): a Screenshots section linking the golden PNGs directly, so they
  stay current. Add new widgets' goldens there as they land.
- **CI:** macOS jobs of runs 49326393316 and 49329349158 were cancelled without ever
  getting a runner (`runner_name` empty, cancelled after 15 minutes; the re-run too), a
  GitHub capacity problem. Run 49333283402 (`415d203`, Toast, which contains the progress
  and skeleton commits) passed every job, macOS included.

- **Progress indicators are done** (decision 116, the first zen-ui parity part):
  `LinearProgressIndicator` and `CircularProgressIndicator` (zen-ui's `Progress` and
  `Loading`), determinate and indeterminate, with `Role::ProgressIndicator` and a
  "progress" kitchen-sink card (31 cards). Pushed and merged. Glyph compositing (below) passed CI on all six jobs (run 49294157585).
  Next in PLAN.md's feedback part: `Skeleton`, `Toast`, `Alert`/`Banner`, `EmptyState`.

- **Software glyph compositing is done** (decision 115, the first part of "glyph-atlas and
  texture-atlas tuning"). Measured first: the glyph atlas is small and cheap in normal use
  and no measured frame draws images, but the software renderer built a pixmap and ran a
  tiny-skia draw per glyph. Glyphs are now blended straight into the surface with
  tiny-skia's float arithmetic, pixel-identical: Data grid text 2.1 → 0.5 ms. Zooming text
  and an image atlas wait for a use case. Pushed and merged. Bounded layers (below) passed CI on all six jobs (run 49282814295).

- **Bounded layers are done** (decision 114, Phase 5 item 1 part 3b). Measured first: a
  layer cleared and composited the whole window, so one 100 × 100 layer added 6–7 ms to a
  software frame and 5–6 ms on lavapipe. Layers are now cleared, tinted and composited only
  over their dirty box, pixel-identical to the old path. Retained layer textures are part 3c,
  waiting for a use case. **Committed on `phase5/layer-cache`, not pushed or merged yet.**
  Cheap clips (below) passed CI on all six jobs (run 49274599975).

- **Cheap clips are done** (decision 113, Phase 5 item 1 part 3a). Measuring gallery frames
  showed clips, not layers, dominated: the Data grid frame took 44 ms in software and
  17–21 ms of wgpu CPU. Pixel-aligned rectangle clips are scissors (wgpu) or plain box
  copies (software), other clips build masks only in their box, and wgpu draws share render
  passes: 5.5 ms and 1.8 ms now, pixel-identical to the old path. Part 3b, layer caching, is
  next in PLAN.md. **Not checked in a real window yet**, like partial repaint: run
  `cargo run -p gallery` (Data grid, Kitchen sink).

- **Performance budgets** are in `PLAN.md` (decision 110), modelled on cpui's table
  (https://github.com/DEEIX-AI/cpui, reviewed this session: a CPU-only, immediate-mode Rust
  toolkit on winit, harfrust/skrifa/zeno and softbuffer, with most OS integration in-house).
- **wgpu partial repaint is done** (decision 112, Phase 5 item 1 part 2). Three
  amendments found while implementing are marked review: damage widened by 2 device
  pixels, RENDER-WGPU-26 (draws stretched more than 4:1 repaint fully), and the CPU target
  moved from 25 % to 75 % of a full frame. **Not checked in a real window yet:** run
  `cargo run -p gallery` and look for trails around the caret, hover and scrolling.
- **CI:** the Linux job sets `WGPU_DEBUG=0` (a Vulkan loader race on ubuntu-26.04).
- **Widget parity with zen-ui** is a new Phase 5 item (decision 111), split in six parts.

## Resume here (2026-10-16, morning)

**Overnight (the user was away; every item decided by the agent and marked "review"):**
forms parts 2–4 (`ComboBox`, input formatters and `MaskFormatter`, `Date`/
`CalendarDatePicker`/`DatePickerField`, `Time`/`TimePickerField` with a new
`Role::SpinButton`), so **Forms is complete**; i18n part 1, **RTL layout mirroring**
(`TextDirection`, `Directionality`, directional `Padding`/`Align`/`PositionedDirectional`,
mirrored flex/wrap, a gallery RTL switch) and part 1b, **RTL inside widgets** (switch,
slider, scrollbar, tree view, menus, combo arrow, calendar chevrons); **`LayoutGrid`**
(in-house track grid, no taffy); **drag and drop inside the app** (view-level drag
sessions, `Draggable`, `DragTarget`); and the **handler-ownership fix** (VIEW-EVENT-10).
Decisions 92–100; every push passed CI. Spec amendments found while implementing are
marked "review" in the specs (A11Y-TREE-13 enclosing popup targets, WIDGETS-DATE-09,
LAYOUT-LGRID-04 stretch, VIEW-DRAG-05, WIDGETS-COMBO-03).

**Later on 2026-10-16** the user asked to implement translations and locale formatting,
then went away for five hours asking the agent to complete pending items: **i18n is
complete** (decision 101, ADR 0015 accepted on that request, review), and the **Phase 4
milestone `examples/enterprise-dashboard` is done** (decision 102, review):
`cargo run -p enterprise-dashboard`.

**Multi-window is done** (decision 103, ADR 0016 accepted on the user's "continue"):
`gallery`'s View → New window opens a second window sharing the dark-mode switch.

**Waiting for the user's decisions** (the rest of Phase 4 needs them):
1. (done: multi-window)
2. (done: the rich clipboard, decision 105; no new dependency was needed)
3. **Native desktop integration (ADR 0017, accepted):** part 1, native file and message
   dialogs and notifications, is done (decision 106), and so is part 2, native menu bars
   (decision 107). **Please check the gallery on a Mac and on Windows**: the menu bar
   should be the native one (macOS: at the top of the screen, with the application menu).
   Part 3, the tray, is done too (decision 108). **Phase 4 is complete.** Please check
   the gallery on a Mac and on Windows: native menu bar, tray icon (Dark theme, New
   window, Close gallery), and Kitchen sink → Desktop (dialogs, notification).
4. (done: OS file drops, decision 104; exact positions wait for winit 0.31)

## Earlier (2026-10-15)

**TabView is done** (decisions 80 and 81): `Offstage` keeps retained pages hidden, and
`TabBar`, `TabBarView` and `TabView` share one `Signal<usize>`, with fixed and scrollable bars,
visited pages kept alive and built lazily, the WAI-ARIA keyboard model, AccessKit tab roles,
a gallery "Tabs" section and a kitchen-sink card.

**SplitView is done** (decisions 82 and 83): cursor icons now reach the window
(`PlatformContext::set_cursor`, the runner syncing `ViewTree::cursor`, a drag keeping its
cursor), and `RenderSplit` + `SplitView` give N resizable, collapsible panes with shared
fractions, keyboard resizing, splitter semantics, a gallery "Split view" section and a
kitchen-sink card. The grid's column handles show the resize cursor too. CI passed on
Linux, Windows and macOS for `fda6c46` (run 38785174844).

**Docking part 1 is done** (decision 84): `DockLayout` in `tantu-widgets`, a normalized tree
of splits and tab groups of app-named panels, with activate/close/add/move/set_fractions
and a versioned text format (`save`/`load`). **Part 2 is done** (decision 85): `DockArea`
draws a layout through one flat `RenderDock` (panels keep their state across tab switches
and moves), with compact closable tabs, an active group, keyboard shortcuts, dividers,
semantics, a gallery "Docking" section (Reset/Save/Restore) and a kitchen-sink card.
**Part 3 is done** (decision 86): dragging tabs onto strips, five zones per group and the
dock's edges, with indicators, Escape and a keyboard reorder. **Docking is complete.**
The user went away until the morning (2026-10-16) and asked the agent to keep adding
features, committing and pushing (autonomy rules apply: recommended options, marked for
review). **Next (PLAN.md order):** menus (native + custom), context menus, toolbars, status
bar. **Menus part 1 is done** (decision 87): popup and context menus, and **part 2** (decision
88): `MenuBar`, `Toolbar`, `StatusBar`, with the gallery window using a menu bar, a status
bar and a scrolling sidebar. Native OS menus (part 3) wait for the user. **Dialogs part 1
is done** (decision 89): modal `Dialog`s and `AlertDialog`; native file dialogs,
notifications and the tray wait for the user (platform dependencies, ADR). **Clipboard
part 1 is done** (decision 90): plain text through the platform (`arboard`), the view layer
and the tester, with `TextField` copy/cut/paste. **Forms part 1 is done** (decision 91):
`Form`, `FormController`, `TextFormField`, validators, error semantics. **Next:** forms
part 2, a combo box with search. Commit/push authorization persists.

**Environment note (2026-10-15):** VS Code was being killed by `systemd-oomd` (memory pressure
over 50 %): agents started from VS Code run cargo inside VS Code's cgroup, so a heavy
workspace build took the editor down with it. `~/.cargo/config.toml` now caps `build.jobs`
at 6 (machine-local, not in the repo). Prefer running agents from a standalone terminal.

DataGrid parts 1–7 and overlay inheritance are complete. Main `c37b814` passed CI:
https://github.com/algorisys-oss/tantu-rs/actions/runs/38234613244 (checked this session).
`cargo run -p gallery` shows the editable kitchen-sink grid and locally themed popup.
`cargo run --release -p data-grid-stress` provides the local 1M x 20 cadence workload;
native GPU/compositor 60 fps remains unverified. See decisions 77–78 and open questions.

**Where things stand:**

- **Phases 0, 1 and 2 are done** (Phase 2 on 2026-10-10, checked on Linux by the agent and on
  Windows and macOS by the user).
- **Phase 3 is done.** Included: focus, keyboard navigation and shortcuts; the overlay and
  anchored positioning; the whole widget item (`Text`, `Button`, `Tooltip`, `Divider`, `Slider`,
  `Checkbox`/`Radio`/`Switch`, `Icon`/`IconButton`, `Image`, `RichText`, `TextField` with undo
  and IME); `ScrollView` with wheel, scrollbar and keyboard scrolling; fixed-extent
  `ListView::builder`; inherited values; `examples/gallery`; on 2026-10-11 **the theme**
  (decision 62), **timers and tickers** (decision 63: the reactive runtime has a clock, the
  platform wakes the loop up at deadlines, the tester has `advance`, the tooltip waits 500 ms)
  **the animation controller, tweens, curves and `animated()` props** (decision 64; the
  gallery has an Animation section) and **transitions** (decision 65: `Opacity`,
  `AnimatedSwitcher`, the caret blink, double-click word selection, smooth wheel scrolling
  and `ScrollController::animate_to`), and on 2026-10-12 **the `ListView` leftovers**
  (decision 66: per-item extents, separators, selection and keys) and **accessibility**
  (decisions 67 and 68, ADR 0013: `Semantics` on elements, the AccessKit tree built by
  `tantu-a11y`, actions routed back as synthesized input, every widget annotated, the
  platform events and `update_accessibility`, the `accesskit_winit` adapter per window, the
  runner sending a tree per frame while a screen reader is attached), and **focus scopes
  and scrolling into view** (decision 69: `ensure_visible` through every enclosing
  `ScrollView`, Tab reveals the focus, `FocusScope` confines Tab and remembers the focus).
  **Phase 3 is done** (2026-10-12), except that the gallery is **not checked with a real
  screen reader** (see open questions).
- **The end goal** (the user, 2026-10-11): a general-purpose GUI library for building desktop
  apps, from small utilities to enterprise applications. README, AGENTS.md and the
  architecture doc now say so.
- Workspace: 80 implemented specs, every agreed rule covered (`cargo xtask spec-coverage`); `fmt`, `clippy -D
  warnings`, `cargo test --workspace`, `cargo test -p tantu --no-default-features` and full-workspace/all-feature rustdoc
  (`-D warnings`) are green locally (checked 2026-10-12 before this push). **CI:** inspect the
  new run on `main` after this push; the prior macOS Control/Command chord issue is fixed.

**Working pattern:** the agent writes each spec as a Draft with open questions and proposals and
stops; the user says "continue" to accept the proposals; the agent then does
`spec:`/`test:`/`impl:` commits, checks with `fmt`, `clippy -D warnings`, `test` and
`spec-coverage`, and pushes with this file updated. When the user is away, the agent takes the
recommended option at forks, marks it for review and pushes at each milestone (decision 34).
Additions made while agreeing a spec are marked "review" in its Open questions.

**For the user to review:** decisions 49 to 68 (made by the agent, marked in the specs), and the
open questions below. **Please run the gallery under a screen reader** (Orca on Linux,
Narrator on Windows, VoiceOver on macOS) and report what is read and what isn't.

**Phase 4 has started.** **`DataGrid` part 1 is done** (decision 70, 2026-10-12): the data
source, columns, pinned header, two-dimensional virtualization and scrolling, roles, the
gallery's Data grid section and the `GridScroll` benchmark (1.30 ms per one-row wheel step on a
1 000 000 × 20 grid at 1280 × 720, target under 8 ms). PLAN.md splits the item in seven parts.

**`DataGrid` part 2, frozen columns, is done** too (decision 71, 2026-10-12, on the user's
"continue and then commit and push"; its three proposals are marked for review).

**Next (PLAN.md order): Phase 4, enterprise features.**

1. **`DataGrid` part 3, sorting and filtering, is done** (decision 72, 2026-10-12; the user
   said "continue" on the draft's seven proposals).
2. **The kitchen sink is done** (decision 73, 2026-10-12; the user asked for "a kitchen sink
   like demo to show case all component examples" and said "continue" on the draft's six
   proposals): the gallery's last section, "Kitchen sink", is one scrolling page of twelve
   cards with every exported widget; `cargo run -p gallery` shows it.
3. **`DataGrid` part 4, column resize and reorder, is done** (decision 74, 2026-10-12; the
   user said "continue" on the draft's seven proposals): widths and display order as shared
   signals, a 6 px resize handle, an opt-in reorder drag with a drop line, sorting on the
   click. The gallery's Data grid section echoes "Name width: …" and "Order: …".
4. **`DataGrid` part 5 is done** (decision 75, 2026-10-12, spec
   `docs/specs/widgets/data-grid-selection.md`). The user said "YOu have all the permissions"
   after the draft; the agent took its recommended options and continued autonomously.
   Opt-in None/Row/Cell/Range selection, an app-visible controller with source-cell mapping,
   Shift ranges, a single Tab stop, F6 header navigation, keyboard sort/resize/reorder,
   immediate active-cell reveal, accessibility dimensions/indices/values/sort direction and
   validated active descendants. Pointer modifiers are forwarded per window; the tester has
   `tap_with_modifiers`. The gallery offers all modes and has row/range selection goldens.
   Selection resets on sort/filter/revision/actual reorder; widths and scrolling preserve it.
   **Validation:** workspace tests, strict workspace Clippy, formatting, spec coverage
   (75 checked, no draft/problems), no-default-feature facade tests and rustdoc with
   warnings denied pass. Standalone GridScroll median **0.793 ms** (part 4: 0.797 ms);
   the initial concurrent validation measurement was noisy. No dependency/pipeline change.
5. **`DataGrid` part 6 is done** (decision 76, 2026-10-12, spec
   `docs/specs/widgets/data-grid-editing.md`). The user said "continue" on the eight
   proposals. Columns opt into editing; double-click/F2 opens a focused single-line
   TextField, Enter commits typed values, Escape/blur/Tab cancel. Default sources remain
   read-only. Rejected writes preserve the draft and report source coordinates and errors.
   Sort/filter/order/revision changes and complete viewport exit cancel safely. A successful
   write refreshes this grid without an app revision bump, recomputing active row maps.
   The million-row gallery uses sparse overrides, rejects Score outside 0..=100, and has
   an editor golden. Integration amendment (review): `BuildCx::focus` (VIEW-FOCUS-10)
   permits entry/restoration after building without exposing mutable tree access.
   **Validation:** 16 editor tests, the focus amendment, gallery behaviors/goldens, all
   workspace tests, strict workspace Clippy, formatting, spec coverage (76, no problems),
   no-default-feature facade tests and rustdoc with warnings denied pass. Standalone
   GridScroll estimate **0.804 ms** (0.795–0.814 ms), no measured performance regression.
   Existing WIDGETS-GRID-06 behavior is preserved: a custom builder refreshes on revision
   even if its CellValue is unchanged. No architecture edges or pipeline stages changed.
6. **`DataGrid` part 7 is done** (decision 77, 2026-10-12, spec
   `docs/specs/examples/data-grid-stress.md`). A standalone 1M × 20 generated text-cell app
   scrolls one row per scoped ticker callback, with Start/Stop, three jumps and optional
   two frozen columns. Cadence collection uses a fixed 600-interval ring, two-second warmup,
   nearest-rank p95, exact 60 Hz budget comparison and status refreshes at most twice per
   second. Seven tests cover generation, viewport dimensions, lifecycle, jumps, freezing,
   manual two-axis scrolling, statistics, bounded cell reads/live cells and a software golden.
   The kitchen-sink GALLERY-18 amendment (review) adds resize/reorder, range selection,
   sparse Name/Score edits, Score validation, echoes and the stress command; two new behavior
   tests and a grid golden pass, and the top/end scrollbar goldens are refreshed.
   **Validation:** workspace tests, strict workspace Clippy, formatting, coverage (77, no
   drafts/problems), no-default-feature facade tests and touched-example rustdoc pass.
   Latest CPU GridScroll estimate **1.593 ms** (1.540–1.651 ms), below the 8 ms target;
   this is slower than the prior 0.804 ms host measurement despite unchanged framework and
   benchmark code. It is not evidence of native presentation. No new library API/edge;
   architecture docs/diagram now identify the new facade-only example.
   **Integration detail:** Expanded cannot attach flex data to a Dyn region; a concrete
   SizedBox::expand holds the grid region's flex so the viewport stays bounded. Initial
   testing exposed the unbounded configuration; the dimensions/bounded-work tests now pass.
7. **Overlay inheritance is done** (decision 78, 2026-10-12). One private inherited-parent
   redirect is installed on a popup wrapper before content builds. `BuildCx::inherit` follows
   it to the portal target, preserving local shadowing, generic types, signal identity and
   nested popup context. Structural ancestry and all placement/paint/hit-test/focus behavior
   remain unchanged. No new public API or dependency edge. Tooltip's manual theme capture
   is removed. The kitchen-sink Buttons card gains the themed popup (GALLERY-19), with a
   visually inspected golden; top/end/grid goldens reflect the additional demo content.
   **Validation:** three new view regressions, one tooltip regression and one gallery
   regression were confirmed failing before implementation, then pass. All 10 overlay and
   8 tooltip tests and all 20 gallery tests pass; full workspace tests/all-features, strict
   workspace Clippy/all-targets/all-features, formatting, coverage (77 checked, no problems),
   no-default-feature facade tests and full-workspace/all-feature rustdoc (`-D warnings`)
   pass. ADR 0014 and the architecture doc/SVG/regenerated PNG describe the context path.
   Internal representation and demo presentation details are marked review. No performance
   stress runs were added to GitHub; benchmarks/native performance remain local only.

## Current state

- **Name:** **Tantu** (pronounced "tan-too", Sanskrit for "thread"). Tagline: *Compose once. Render
  your way.* Crates: `tantu`, `tantu-core`, `tantu-reactive`, `tantu-layout`, `tantu-widgets`,
  `tantu-render-wgpu`, … (full list in AGENTS.md). App import: `use tantu::prelude::*;`
- **Phase:** Phases 0 to 3 are done (Phase 2 on 2026-10-10, Phase 3 on 2026-10-12); Phase 4
  (enterprise features) is next, see "Resume here". Earlier detail: Phase 2 (Layout, views
  and text) is in progress: `tantu-layout` (constraints, layout tree, all Flutter layout
  objects in scope, text measurement, benchmarks) is done. Phase 1 delivered:
  `tantu-scene`, `tantu-render-headless`, `tantu-render-soft`, `tantu-platform`,
  `tantu-platform-winit`, `tantu-render-wgpu`, `examples/scene-window` and the milestone
  (`tantu-render-conformance`, decision 31). The workspace has 17 crates under `crates/`
  (the AGENTS.md table), with the internal dependency edges from that table already declared.
  `tantu-core` is complete: geometry, color and arena modules (specs in `docs/specs/core/`,
  all Implemented). `tantu-reactive` is implemented (specs `docs/specs/reactive/signals.md` and
  `benchmarks.md`, both Implemented; `cargo bench -p tantu-reactive`). `tantu-scene` is
  implemented (see decisions 23 and 24), and so are `tantu-render-headless` and
  `tantu-render-soft` (decisions 25 and 26), and `tantu-platform` with `tantu-platform-winit`
  (decision 28), `tantu-render-wgpu` (decision 29), the `scene-window` demo (decision 30) and
  `tantu-render-conformance` (decision 31).
  `tantu-theme` is implemented (decision 62) and so is `tantu-a11y` (decision 67).
- **Repo:** https://github.com/algorisys-oss/tantu-rs (public). Feature branch: `phase4/tree-view`; draft documentation is fast-forwarded to `main` for the authorized push.
- **Files:**
  - `AGENTS.md`: architecture, crate layout, dependency rules, conventions, workflow
  - `CLAUDE.md`: Claude Code notes (imports AGENTS.md and PLAN.md)
  - `PLAN.md`: roadmap, comparisons with Knots and Clay, ADR list, phases
  - `README.md`: public-facing overview
  - `docs/architecture.md`: architecture write-up; diagram in `docs/architecture/`
    (`tantu-architecture.svg` is the source, `.png` is rendered from it, `rough-sketch.png` is the original sketch)
  - `LICENSE-MIT`, `LICENSE-APACHE`: dual license
  - `Cargo.toml`: workspace manifest (`[workspace.package]`, internal crates in
    `[workspace.dependencies]`, shared lints in `[workspace.lints]`)
  - `rust-toolchain.toml`: pins Rust 1.88, which is also the MSRV, with `rustfmt` and `clippy`
    (rust-analyzer was removed on 2026-10-12 at the user's request: it slowed the machine, and
    the agent works from cargo; `rust-analyzer.toml` stays for an editor's own server); `clippy.toml`
  - `crates/`: one directory per crate; `crates/tantu` is the facade
  - `docs/adr/`: ADRs 0001–0013 plus `README.md` (index, template, how to supersede)
  - `docs/specs/`: `TEMPLATE.md` and `README.md` (location, rule-id and test-name conventions)
  - `.github/workflows/ci.yml`: fmt, clippy + rustdoc (`-D warnings`), test on Linux/Windows/macOS,
    spec coverage
  - `xtask/`: dev tooling (`cargo xtask spec-coverage`); alias in `.cargo/config.toml`

## Decisions made so far

1. **Flutter-like structure is the API.** Apps compose widgets; layout uses Flutter's layout widgets
   (`Row`, `Column`, `Expanded`, `Padding`, `Stack`, …) and its constraint protocol, with Flutter
   names in snake_case. No alternative layout vocabulary.
2. **Retained tree + fine-grained signals.** Not immediate mode, unlike Knots and Clay.
3. **Renderer independence via `Scene`,** a data-only display list (from Knots' `render.Packet`
   and Clay's render commands). Backends: wgpu, tiny-skia (software), headless.
4. **From Clay, only internals:**
   - text measurement through a trait, with a per-word cache
   - element id + z-index on each Scene command
   - culling of off-screen content
   - anchored overlay positioning
   - arena storage, no allocation per frame
   - devtools drawn as Scene commands

   Clay's Fit/Grow sizing was explicitly **rejected**.
5. **Platform:** winit behind a `Platform` trait; Linux targets both Wayland and X11.
6. **Text:** parley/swash/fontique. **A11y:** AccessKit.
7. **Workflow:** Plan → Spec (`docs/specs/`) → failing unit tests → implementation.
8. **License:** MIT OR Apache-2.0. Copyright: "Rajesh Pillai - Algorisys Technologies"
   (use the same in `[workspace.package] authors`).
9. **Architecture doc is kept current.** `docs/architecture.md` and its diagram must be updated in
   the same change as any design decision that affects them (rule in AGENTS.md).
10. **Name: Tantu** (was dkui). Chosen over YappyUI, Vayra and keeping dkui: short, has a story
    (the thread metaphor stands for composition, not multithreading), and doesn't tie the brand to
    Rust or a backend. Room for an ecosystem: Tantu Inspector, Studio, Themes, Gallery. Attribution
    "by Algorisys". Crate prefix `tantu-`; golden-update env var `TANTU_UPDATE_GOLDENS`.
11. **Public from the start** (2026-09-30), not at 0.1 as first planned. Repo: `algorisys-oss/tantu-rs`.
12. **MSRV = Rust 1.87** (was 1.85, the first release with edition 2024; raised on 2026-10-06
    for wgpu 30), pinned in `rust-toolchain.toml`, so local and CI builds run the MSRV itself.
    `rust-version` in `Cargo.toml` must match. Raise both together when a dependency needs a
    newer compiler.
13. **Workspace setup:** crates live in `crates/<name>`. Internal crates are declared once in
    `[workspace.dependencies]` and each crate depends only on what the AGENTS.md table allows.
    Shared lints: `missing_docs`, `unsafe_op_in_unsafe_fn`, `clippy::undocumented_unsafe_blocks`,
    `clippy::unwrap_used`, `clippy::print_stdout`/`print_stderr` (unwrap/print allowed in tests via
    `clippy.toml`). `#![forbid(unsafe_code)]` in every crate except `tantu-platform-*` and
    `tantu-render-*` (`tantu-core` lost its exception with the arena, decision 19). Facade features: `wgpu`, `winit`, `default-theme`
    (default) and `soft`. `Cargo.lock` is committed.
14. **No PRs for now.** Rajesh is the only developer: do feature work on a branch, then
    fast-forward merge into `main` and push. CI runs on the push to `main`.
15. **ADRs and specs conventions.** ADRs 0001–0006 are Accepted and record decisions 1–6 above
    (retained + signals, Flutter layout, Scene contract, Platform trait, text stack, wgpu). Accepted
    ADRs are not rewritten; a new ADR supersedes them. Specs live in `docs/specs/<crate>/<feature>.md`
    (crate name without `tantu-`), with rule ids like `LAYOUT-FLEX-03` that are never renumbered,
    and statuses Draft → Agreed → Implemented.
16. **Spec → TDD → code for all code, one commit per step** (2026-09-30). Every item lands as
    `spec:` (spec Agreed), `test:` (failing tests) and `impl:` commits, pushed together. This
    covers tooling too. `HANDOFF.md` is updated in the last commit of each push (it used to be every
    commit). `cargo xtask spec-coverage` (in CI) fails when a rule of an Agreed/Implemented spec has
    no test named after it (`LAYOUT-FLEX-03` → `layout_flex_03` or `layout_flex_03_*`). `xtask` is
    dev tooling: in the AGENTS.md table, not in the architecture diagram.
17. **Geometry shape** (2026-09-30, spec `docs/specs/core/geometry.md`):
    - `Point` (where) and `Vec2` (how far) are separate types, unlike Flutter's single `Offset`.
      The parent-to-child offset in layout is a `Vec2`.
    - `EdgeInsets`, Flutter's name, not `Insets`.
    - `Rect` stores edges (`left, top, right, bottom`) like Flutter.
    - Values are stored as given: no clamping, no reordering, nothing panics, NaN propagates. The
      one exception is `EdgeInsets::deflate_size`, which clamps to 0 as layout needs.
    - `Affine::inverse` is computed in f64, but whether a transform is invertible follows the f32
      `determinant()`, so the two agree. Its accuracy is only promised for well-conditioned
      transforms (CORE-GEOM-28 was corrected when writing the tests).
18. **Color shape** (2026-09-30, spec `docs/specs/core/color.md`):
    - `Color { r, g, b, a: f32 }`, sRGB-encoded with straight alpha, 16 bytes, stored as given.
      Chosen over packed `u8` for banding-free animation, wgpu's float input and room for wide
      gamut (Flutter made the same move in 3.27).
    - Packed form is Flutter's `0xAARRGGBB` only (`from_argb32`/`to_argb32`); no CSS-order variant.
    - sRGB ↔ linear conversion lives in `tantu-core` (`to_linear`/`from_linear`, returning and
      taking `[f32; 4]`) so every renderer uses the same function. Both map 0 and 1 exactly
      (encoding is evaluated in f64 for that).
    - Named palettes belong to `tantu-theme`, gradients and blend modes to the Scene.
19. **Arena shape** (2026-09-30, spec `docs/specs/core/arena.md`):
    - One untyped `Id { index: u32, generation: NonZeroU32 }` (8 bytes, `Option<Id>` too).
      Crates wrap it in newtypes (`ElementId(Id)`) for type safety.
    - Stable `to_bits`: generation in the high 32 bits, index in the low 32 bits, never 0. Used
      for Scene element ids and AccessKit node ids.
    - Written in-house, no `slotmap` (`tantu-core` stays dependency-free) and no `unsafe`: slots
      are a `Vec` of an enum, `get_pair_mut` uses `split_at_mut`. `tantu-core` is
      `#![forbid(unsafe_code)]`, and the AGENTS.md exception for it was removed.
    - Freed slots are reused LIFO. A slot whose generation would overflow is retired, never
      reused. Stale and foreign ids return `None`, never panic; no `Index` impls.
20. **Reactive shape** (2026-09-30, spec `docs/specs/reactive/signals.md`, decided in autopilot):
    - An explicit `Runtime` per app/window, entered with `Runtime::enter`; a thread-local stack
      records the current one, so view code writes `signal(0)` with no context argument.
    - `Copy` handles (`Signal`, `Memo`, `Effect`, `Scope`): arena `Id` + runtime id, 16 bytes.
      A handle never resolves in another runtime.
    - Push-pull, glitch-free graph (clean/check/dirty, as in Reactively/Leptos). Memos are lazy
      with `PartialEq` cut-off; `Signal::set` always notifies. Effects run synchronously when the
      write or outermost `batch` ends; a frame scheduler is left to `tantu-view`.
    - Ownership: nodes belong to the scope or computation that created them; re-runs dispose
      the previous run's nodes; `on_cleanup` runs children first, then in registration order.
    - **ADR 0007**: reads of disposed handles panic, `try_*` reads return `None`, writes are
      ignored. It supersedes ADR 0001's "no panics in release builds", which `get() -> T` can't
      meet. Review it; it was decided without you.
21. **Reactive benchmarks** (2026-09-30, spec `docs/specs/reactive/benchmarks.md`, autopilot):
    - `criterion` 0.7 as a dev-dependency of `tantu-reactive` with default features off (no
      plotting or rayon). It is the benchmark harness used by taffy, kurbo and vello.
    - Scenarios live in `benches/scenarios.rs` and are included by both the bench and
      `tests/bench_scenarios.rs`, so what is timed is also checked. `autobenches = false`.
    - No timing assertions in CI; baselines are in the spec. Compare by hand, and investigate
      regressions over ~20 %.
    - The first run found fan-out, fan-in and diamonds quadratic in `n`. Dependency tracking was
      reworked so a re-run that reads the same sources doesn't touch subscriber lists (3–6× faster
      at n = 1 000, node creation ~10 % slower).
    - Memo reads recurse: a chain overflows a 2 MiB stack at about 1 200 levels in debug and 4 000
      in release. The spec promises 500 in debug; an iterative update is deferred.
22. (Looked at and dropped: Liferay's clayui.com. That was the wrong Clay.)
23. **Scene shape** (2026-10-06, spec `docs/specs/scene/scene.md`, agreed):
    - A reusable `Scene` recorded through `scene.begin(size) -> SceneBuilder`; `finish()` ends
      the frame. A dropped builder leaves the Scene empty. Buffers are kept between frames, and
      recording does not allocate once warm (checked with a counting allocator).
    - Each `Entry` = command + `Option<ElementId>` + `z_index: i32`. Element id and z-index are
      sticky builder state, restored by `pop`.
    - Clip, transform and layer are scopes (`push_*`/`pop`). **Z-index orders siblings within a
      scope** (CSS stacking contexts); a nested scope moves as one unit. Popups that must escape
      a clip go through `Overlay` at the root, as in Flutter.
    - Unbalanced scopes don't panic: `finish` auto-closes and returns `Err(SceneError)` with
      counts; the Scene is always well-formed.
    - Phase 1 commands: `Fill`/`Stroke` of a `RoundedRect` (zero radii = plain rect),
      `BoxShadow` (Flutter's), `Image`, `GlyphRun` (glyphs in a side buffer), `Custom`
      (kind + bounds + bytes in a side buffer). A layer = group opacity + optional overlay color
      (source-atop). Gradients, paths, blend modes and inner shadows come later.
    - `is_culled(bounds)` is a conservative query (transformed bounding box vs. clip bounding
      boxes); recording never culls. Damage is `Full` or a list of rects.
    - No serde yet; `Scene::FORMAT_VERSION = 1`.
    - Two spec corrections while implementing: the `Entry` size budget is 96 bytes, not 64
      (`BoxShadow` alone is 64), and `Scene::glyphs` only promises an empty slice for runs that
      index past the buffer (a frame stamp would break Scene equality).
24. **Renderer and resources shape** (2026-10-06, spec `docs/specs/scene/renderer.md`, agreed):
    - `Resources` (one per app) holds `ImageData` (straight-alpha RGBA8 only) and `FontData`
      (file bytes + face index, not parsed), with `Arc` buffers. Handles come from **one
      process-wide atomic counter**, so they are unique across `Resources` and never reused.
      `revision()` lets renderers prune their caches. No internal locking: the app runner
      shares it (`Arc<RwLock<_>>`).
    - `Renderer` is object-safe: `resize(width, height, scale_factor)` and
      `render(&Scene, &Resources) -> Result<RenderReport, RenderError>`. Missing images, fonts,
      custom handlers and invalid values are counted in `RenderReport`, not errors; `Err` is
      only for target/backend failures.
    - Custom-command handlers are registered per backend crate (they need the backend's API).
    - No in-place image updates (add a new image, remove the old one); revisit for video and
      canvases.
    - **Shared counting** (amendment, agreed): `RenderReport::for_scene(scene, resources,
      handles_custom)` gives every backend the same counts. Non-finite transforms/clips count
      once and hide their scope; non-finite draws are invalid; then missing images, fonts and
      unhandled custom kinds. Backends add their own failures on top.
25. **Headless renderer** (2026-10-06, spec `docs/specs/render-headless/recorder.md`, agreed):
    records a `RecordedFrame` (Scene copy, size, scale factor, resources revision, report) per
    frame, keeps them until `take_frames`, `register_custom` marks kinds handled,
    `fail_next_render` injects one error. Rule ids `RENDER-HEADLESS-NN` (and `RENDER-SOFT-NN`).
    `#![forbid(unsafe_code)]` even though render crates are exempt.
26. **Software renderer** (2026-10-06, spec `docs/specs/render-soft/renderer.md`, open questions
    decided in autopilot):
    - `tiny-skia` 0.12 (std + simd, no png-format; BSD-3-Clause) and `png` 0.18 for lossless
      straight-alpha PNGs (tiny-skia's PNG path premultiplies and loses precision).
    - Everything is rasterized in device space; points are clamped to ±2^24 px because tiny-skia
      asserts on paths spanning ~±1e30.
    - Box-shadow blur: three box blurs per axis on a padded mask (margin 3 sigma, capped at the
      target size), sigma scaled by the transform's average scale.
    - Layers draw into pooled target-sized offscreens; overlay color is a SourceAtop fill.
    - No text in Phase 1: glyph runs with a present font count as `missing_fonts`.
    - Custom handlers get `tiny_skia` types (re-exported as `tantu_render_soft::tiny_skia`).
    - Goldens run in plain `cargo test`, tolerance 2, no differing pixels. A 1e-6 rad change
      moved 9 pixel-boundary edge pixels by 14, so cross-architecture CI may need a small
      differing-pixel allowance.
    - Depends on `tantu-core` directly (see open questions).
27. **code-to-docs skill** (2026-10-06): `.claude/skills/code-to-docs/` generates one
    self-contained interactive HTML page (architecture and dependency graph, crate panels, spec
    explorer with rule-to-test coverage, ADRs, roadmap, API search) from the repo, read-only.
    Python helpers outside the Rust workspace; `verify.py` checks the page against
    `cargo xtask spec-coverage` and `cargo metadata`. The page, `.claude/worktrees/` and
    `.playwright-mcp/` are gitignored.
28. **Platform shape** (2026-10-06, specs `docs/specs/platform/platform.md` and
    `docs/specs/platform-winit/shell.md`, open questions decided in autopilot):
    - `Platform::run(self, &mut dyn PlatformHandler)`; the handler gets `started`,
      `window_event` and `idle` with a `&mut dyn PlatformContext` (create/close windows, request
      redraw, size, scale factor, title, `surface_target`, exit). winit's model: the shell owns
      the loop.
    - Tantu's own event types, Flutter/W3C-shaped: logical pointer positions, physical sizes in
      `Resized`, `Key::Named`/`Character` (Space is `" "`), `Modifiers` as four bools, positive
      wheel `y` scrolls down. Mouse only; IME, touch, clipboard, cursors come later.
    - A new window always gets one `RedrawRequested`; read its size and scale factor from the
      context (winit doesn't send an initial `Resized` everywhere). `CloseRequested` doesn't
      close anything by itself.
    - `SurfaceTarget = Arc<dyn WindowHandles>` (raw-window-handle 0.6), so `tantu-render-wgpu`
      doesn't depend on the platform crates.
    - `FakePlatform` (in `tantu-platform`) runs a handler against a script: coalesced redraw
      rounds after each step, then `idle`, and a `FakeLog` of what the handler asked for.
    - winit 0.30.13 with default features. Its Wayland decorations pull in tiny-skia 0.11
      transitively; accepted (winit drawing its own title bars). Synthetic key events dropped.
    - Window tests need the main thread: `tests/window.rs` with `harness = false`, opt-in via
      `TANTU_WINDOW_TESTS=1`. Passed locally on Wayland and X11; not run in CI.
29. **wgpu renderer** (2026-10-06, spec `docs/specs/render-wgpu/renderer.md`, open questions
    decided in autopilot):
    - wgpu 30 (MSRV 1.87), `pollster`; `new_offscreen` (readback via `snapshot`) and
      `for_window` (any raw-window-handle 0.6 window, so no dependency on the platform crates;
      the platform's `SurfaceTarget` passes straight in). wgpu's env vars apply (`WGPU_BACKEND`).
    - Rules are the software renderer's, restated; the tests reuse its pixel probes. Passed on
      Vulkan (Intel Iris Xe), Vulkan (llvmpipe) and GL locally. Linux CI installs lavapipe and
      sets `TANTU_REQUIRE_GPU=1`; Windows/macOS run the tests only if an adapter is found.
    - Rendering: a frame is planned (ops + instance data) then encoded in order. Rounded-rect
      SDF quads for fills and strokes, Evan Wallace's closed-form blurred rounded rect for
      shadows, R8 clip masks (parent × clip), layer offscreens with source-atop overlay,
      `Rgba8Unorm`/non-sRGB surfaces so blending matches the software renderer.
    - Anti-aliasing width comes from the derivatives of the local position (the distance's own
      gradient jumps at corners and left fully covered corner pixels at 85 %).
    - Validation errors are caught (`on_uncaptured_error`) and returned from `render`.
    - Custom handlers get device, queue, encoder, target view, transform and a scissor-sized
      clip box.
30. **scene-window demo** (2026-10-06, spec `docs/specs/examples/scene-window.md`): the first
    runnable example; depends on the crates directly until the facade exists (agreed with the
    user as a Phase 1 exception to "examples depend only on `tantu`"). Workspace members now
    include `examples/*`. Its frame from wgpu and from the software renderer differ in 0.14 % of
    pixels by more than 8 levels.
31. **Renderer conformance** (2026-10-10, ADR 0008, spec
    `docs/specs/render-conformance/conformance.md`; the user said "your pick", aiming for an
    extensible framework that will later render in a browser and inside eframe):
    - New crate `tantu-render-conformance` (core, scene, png; no rasterizer): reference Scenes,
      embedded goldens, `match_images`. Backends take it as a dev-dependency. The software
      renderer produces the goldens (`TANTU_UPDATE_GOLDENS=1 cargo test -p tantu-render-soft
      --test goldens`) and is held to them strictly (tolerance 2).
    - `match_images` compares premultiplied pixels (straight alpha gave 255-level differences on
      near-transparent edges). Edge pixels = a reference change > 8 in the 3 × 3 neighbourhood.
      `CROSS_BACKEND`: interior ≤ 10, edge ≤ 96, at most 5 % of edge pixels > 16. Measured
      worst cases: interior 8 (llvmpipe), edge 58, 1.8 %.
    - The demo frame is compared live (soft vs. wgpu), no golden.
    - PLAN.md milestone reworded from "identically" to "the same … within the cross-backend
      tolerance".
    - Bug found and fixed: the wgpu shape shader picked corner radii by quadrant; now each
      corner owns the square of its radius.
    - Tantu does not use egui; an egui/eframe host would be a future `Renderer` backend checked
      by this crate.

32. **Layout tree** (2026-10-10, ADR 0009, specs `docs/specs/layout/constraints.md` and
    `tree.md`, agreed with the user):
    - `tantu-layout` owns a `LayoutTree` arena (`LayoutId`, 8 bytes) of nodes holding a
      `Box<dyn RenderBox>`, children, typed parent data (`Any`) and the last constraints, size
      and offset. `tantu-view` will keep it in step with elements and paint and hit-test from
      its geometry. Built-in layouts use Flutter's render-object names (`RenderPadding`, …).
    - `BoxConstraints` is Flutter's API; malformed values are defined, not asserted ("the
      minimum wins", NaN rules), never panic.
    - Instead of Flutter's property setters: `set(id, value)` replaces a layout object and marks
      it only when it differs (`PartialEq`); `get_mut` marks unconditionally. Layout objects
      hold only layout-affecting state (paint state lives in `tantu-view`).
    - Boundaries as in Flutter (root, size ignored, tight constraints, `sized_by_parent`);
      marking queues where it stops, and `layout()` runs the root then the queued boundaries in
      its subtree, shallowest first. Cached intrinsics make marking continue past a boundary.
    - A size outside the constraints is constrained, with a debug `tracing` warning. First
      direct `tracing` dependency (0.1, default features off).
    - `remove` drops a subtree; `set_children` only detaches. Foreign ids aren't detected (as
      CORE-ARENA-07).
    - `LayoutBuilder` moved to the `tantu-view` item (it builds views during layout).

33. **Layout objects** (2026-10-10, specs `single-child.md` (agreed with the user), `flex.md`,
    `stack.md`, `wrap.md` (open questions decided by the agent; review)):
    - Flutter's render objects and semantics; malformed properties get defined fallbacks
      (negative/NaN factors and spacings count as 0, a bad aspect ratio gives the smallest
      size, a NaN `Positioned` field counts as not set), never panics.
    - Value types with public fields deriving `PartialEq`, updated through `LayoutTree::set`;
      `RenderFlex` keeps its last overflow privately (`overflow()`), excluded from equality.
    - Flexible children in an unbounded main axis are laid out as inflexible (debug warning).
    - A stack with only positioned children takes the minimum on an unbounded axis.
    - `RenderWrap` intrinsic heights use Flutter's pre-dry-layout estimate; runs are found by
      one scan used to measure and to place, so layout allocates nothing.
    - `LayoutChildren::size` (LAYOUT-TREE-19) was added for flex and wrap (Flutter's
      `child.size`).
    - Directional variants (RTL start/end) are deferred to Phase 4.

34. **Text measurement and benchmarks** (2026-10-10): ADR 0010 (the user's three choices:
    paragraph-level `TextMeasure` cached in layout, the measurer passed into the layout pass,
    `RenderParagraph` in `tantu-layout`); spec `text.md` (two-generation cache, `max_lines` in
    the key, `TextStyleKey(u64)`, agreed); spec `benchmarks.md` (baselines recorded; "leaves count
    their own layouts" decided by the agent). **Autonomy:** the user, going away, chose "decide
    and mark for review" for architecture-level forks and asked for a push at each milestone.
    **Reactivity model for `tantu-view`:** components run once; reactive props are fine-grained
    effects; dynamic parts are explicit reactive views reconciled by key (the user's choice).

35. **View layer** (2026-10-10, ADR 0011; reactivity model by the user, the rest decided by the
    agent while the user was away; review): views are one-shot builders (`View::build(self,
    &mut BuildCx) -> ElementId`, `AnyView`); a `ViewTree` per window owns an `Rc<Runtime>`, the
    element arena and the `LayoutTree`; render elements own a layout node, region elements
    don't and are flattened into their render ancestor's layout children; every element has a
    reactive scope owned by its parent's; effects will queue updates applied per frame;
    element ids are Scene `ElementId`s; an implicit root element passes the window constraints
    to the app's view. Paint: a `Paint` trait per render element, a transform scope per render
    element (restores element id and z-index), children painted once (explicitly or after
    `paint`), conservative culling of leaves and clipping elements. Frames: `Prop<T>` /
    `IntoProp` (closures, `Signal`, `Memo`, a macro-listed set of value types, since a blanket
    value impl would conflict with the closure impl); `BuildCx::bind` applies the first value at
    once and later values at the next `frame`, coalesced per binding; `frame` applies, lays out
    and repaints the whole Scene; a frame requester tells the app runner to redraw. Dynamic
    content: `Dyn`/`Show`/`For` are regions; each `Dyn` version's content is owned by a scope
    under the region (not by the effect), so old content keeps working until the frame that
    removes it; `For` keeps elements (and their first item value) for kept keys.
    `LayoutBuilder`: records its constraints; its content is a `Dyn` over a constraints signal;
    `ViewTree::layout` rebuilds after the pass and lays out again (bits comparison, 16 rounds).
36. **Text system** (2026-10-10, spec `docs/specs/text/system.md`, decided by the agent while
    the user was away; review): parley 0.12 (needs Rust 1.88: MSRV and toolchain raised in
    `533335a`); `TextSystem::new()` (system fonts via fontique) or `without_system_fonts()`;
    `register_font`; a default family used as the fallback in a two-entry family stack;
    interned, sanitized `TextStyle`s as `TextStyleKey(index)`; shaped layouts cached by
    (text, style), re-broken per width; `paint` emits one Scene glyph run per parley run with
    fonts added to `Resources` once. **AGENTS.md change:** the `tantu-text` row may depend on
    `layout` (for `TextMeasure`, as ADR 0010 says). Tests use a committed Liberation Sans
    (OFL) so they don't depend on installed fonts. fontique's `fontconfig-dlopen` feature loads
    fontconfig at run time on Linux, so building needs no fontconfig development package.
37. **Text in views** (2026-10-10, spec `docs/specs/view/text.md`, decided by the agent while the
    user was away; review): `TextPainter` and `TextContext` (= `TextMeasure + TextPainter`) live
    in `tantu-view`; `NoTextMeasure` implements `TextPainter`; `PaintCx::paint_text` exists
    because a `Paint` can't borrow `text()` and `scene()` at once; paint wraps at the layout
    constraints; `ParagraphPaint` reads the `RenderParagraph` instead of duplicating it.
38. **Event dispatch** (2026-10-10, spec `docs/specs/view/events.md`; the draft's proposals,
    taken when the user said "continue"): `tantu-view` has its own `PointerEvent` (the runner
    converts platform events); handlers per element and phase (capture root to target, then
    bubble), `Handled::Stop` ends dispatch; hit-testing by layout bounds only, regions
    transparent, a subtree searched only inside its parent's bounds; a handled `Down` captures
    its path until the matching `Up`; hover changes only on `Move`/`Leave` and `Enter`/`Leave`
    go to that element alone (bubble phase); a window `Leave` only ends hover. Handlers can't
    touch the tree, only signals, so removal during dispatch is safe by construction.
39. **Facade groundwork** (2026-10-10; the drafts' proposals, taken when the user said
    "continue"; additions made while agreeing are marked for review):
    - Shared text styles: `TextStyles` (an `Rc<RefCell<Vec<TextStyle>>>` handle) owned by the
      `TextSystem` and cloned into each `ViewTree` (`with_text_styles`); `BuildCx::text_style`;
      `TextStyle::body/title/label` with Material 3 sizes. `TextSystem::text_style` returns a copy.
    - Layout widgets in `tantu-widgets` over the layout render objects; every prop reactive via
      `bind` + `update_render`; parent data (`flex`, `Positioned`) plain values; a region child
      of `Expanded`/`Positioned` warns. **Review:** `tantu-view` re-exports `core`, `layout`,
      `reactive`, `scene` and `text` so `tantu-widgets` keeps its single AGENTS.md edge (its
      private `text` module became `text_context`); `BoxConstraints` is an `IntoProp` value.
    - `Text` and `Button`: Material 3 filled-button metrics and colors until `tantu-theme`;
      `on_press` on a primary release inside (`PointerCx::size`, VIEW-EVENT-07); a centered
      `Align` (factors 1) keeps the label centered. New widgets lack the goldens and gallery
      entries AGENTS.md asks for: the gallery is a Phase 3 item; add both then.
40. **Facade and counter** (2026-10-10; proposals taken when the user said "continue",
    additions while agreeing marked for review): `App` (windows, fonts, `without_system_fonts`),
    `run` (winit + wgpu; `Unsupported` without those features), `run_with`, and **`App::handler`
    → `AppHandler`** (a `PlatformHandler`, so tests use `FakePlatform::run_logged` and other
    shells can drive it; review). One `TextSystem` + `Resources` per app; redraws by polling
    `needs_frame()` after events and at idle; 40 px per wheel line; Back/Forward as
    `Other(3)`/`Other(4)`; `TargetLost` retried. **FACADE-APP-09** (review): the first
    registered font's family becomes the default family (generic families find no registered
    font). CI also runs `cargo test -p tantu --no-default-features`. `examples/counter`:
    `main.rs` is the AGENTS.md snippet, compared ignoring whitespace (rustfmt splits its last
    chain); tests `include!` it in a module; the example lists the workspace lints minus
    `missing_docs` (the snippet has no crate docs); `tantu-render-headless` as a dev-dependency.
41. **WidgetTester** (2026-10-10, the draft's proposals): `Keyed` wrapper view and
    `ViewTree::find_key` (no `.key()` on widgets yet); a third copy of Liberation Sans in
    `tantu-test`; finders and asserts panic with the finder's description; a region's `rect` is
    the union of its children; goldens at scale 1, tolerance 2, written with
    `TANTU_UPDATE_GOLDENS=1` (the update mode is tested in its own test binary because it sets
    an environment variable).
42. **Layout demo and window backgrounds** (2026-10-10): the demo uses a local `Swatch` (a box
    with a custom `Paint`) until decorated boxes come with the theme; its tests use
    `WidgetTester` and a golden. FACADE-APP-10: the runner wraps each window's content in a
    background element (fills with `Window::background`, default `Color::WHITE`), so the color
    is part of the Scene (renderer-independent, visible in goldens) rather than a renderer clear
    color.
43. **Bidi and font fallback** (2026-10-10, spec `docs/specs/text/scripts.md`, the draft's
    proposals): bidi needed only rules (parley handles it). Fallback order: the style's family,
    the default family, the other registered families in registration order, then system
    fallback. Noto Sans Hebrew (OFL 1.1) is a second test font. CJK and Thai segmentation
    (parley's `complex-scripts`) is deferred to Phase 4 i18n. A debug build printed an ICU4X
    "No segmentation model" message to stderr for Japanese; find where it comes from then.
44. **Keyboard events and focus** (2026-10-10, spec `docs/specs/view/focus.md`, the draft's
    proposals): own `LogicalKey`/`NamedKey`/`Modifiers`/`KeyEvent` in `tantu-view` (`Key` is the
    element key from `Keyed`); traversal in tree order; buttons don't take focus on press; one
    focus per window, no scopes; with nothing focused, keys go to the root's handlers; a key
    event counts as handled when any handler ran (as for pointers), and Tab moves focus unless a
    handler returned `Stop`.
45. **Shortcuts and commands** (2026-10-10, spec `docs/specs/view/shortcuts.md`, the draft's
    proposals): Flutter's three parts; exact modifiers, characters without case; actions always
    enabled until menus; bindings are tried per element in the bubble phase before that
    element's key handlers, so capture handlers can intercept first. An element holds one
    `Keyed` key; an outer `Keyed` on the same element replaces an inner one.
46. **Button keyboard** (2026-10-10, spec `docs/specs/widgets/button-keyboard.md`, the draft's
    proposals): Material 3 focus outline (3 px, 2 px outside) and 10 % focus layer; activation
    on press (not release), repeats ignored; indicator whenever focused. **Review:**
    VIEW-FOCUS-08 `ElementMut::set_focusable`, added so a disabled button leaves traversal.
47. **Overlay** (2026-10-11, spec `docs/specs/view/overlay.md`, the draft's proposals):
    declarative `OverlayPortal`; `Alignment` for both anchor points; flip vertically, then
    horizontally, then clamp; one overlay layer per window, created lazily so trees without
    overlays are unchanged; each overlay sits in a wrapper render element (so regions work as
    content); placement runs after layout, with one extra pass when it changed.
48. **Tooltip** (2026-10-11, spec `docs/specs/widgets/tooltip.md`, the draft's proposals): no
    show delay until timers exist (animation item); shows on hover and on focus within the
    child; Material 3 plain-tooltip look; passthrough overlay 4 px below (or above). **Review:**
    VIEW-FOCUS-09 `BuildCx::on_focus_within`, added for it.
49. **Divider** (2026-10-11, spec `docs/specs/widgets/divider.md`, the draft's proposals):
    Flutter's `LimitedBox` added to `tantu-layout` and the layout widgets rather than a private
    leaf render object, so "fill a bounded width, else a fixed one" is one Flutter idiom (a
    `LimitedBox` around an expanding box; the Slider reuses it); default thickness 1 px
    (Material 3), not Flutter's hairline, until paint can see the scale factor; one golden per
    widget from here on under `crates/tantu-widgets/tests/goldens/` (`Button` and `Tooltip`
    get theirs with the gallery).
50. **Slider** (2026-10-11, spec `docs/specs/widgets/slider.md`, the draft's proposals): `f64`
    values; strictly controlled like Flutter (the thumb shows `value`, `on_change` reports);
    Flutter's keyboard model (5 % or one-division steps, Home/End, repeats, `on_change` only);
    focus on press; a slider without `on_change` counts as disabled; a fixed 48 px height
    where Flutter takes the bounded maximum height; `WidgetTester::drag` (TEST-WT-08).
51. **Checkbox, Radio, Switch** (2026-10-11, spec `docs/specs/widgets/toggles.md`, decided by
    the agent while the user was away; review): the check mark is two rotated bars in Scene
    transform scopes (no Scene path command yet, no icon font yet); app-driven
    `indeterminate` instead of Flutter's user-cycled `tristate`, activation always reports
    `!value`; desktop tap targets (40 × 40, switch 60 × 40); direct Space/Enter handlers as
    `Button` (shortcuts fire on repeats and intents carry no repeat flag, so the shared
    `ActivateIntent` stays deferred); `Radio::new(value, group)` as Flutter's `groupValue`;
    no focus on press, as `Button`. Material 3 colors and metrics are in the spec's table.
52. **Icon and IconButton** (2026-10-11, spec `docs/specs/widgets/icon.md`, decided by the
    agent while the user was away; review): Material Icons Regular embedded in
    `tantu-widgets` (feature `material-icons`, default on, forwarded by the facade) with a
    generated constant table (names upper snake case, digit-leading names prefixed `N`, the
    first of duplicate names wins; regenerate by hand from the codepoints file until an
    `xtask icons` exists); **fonts queued through the shared `TextStyles` handle**
    (`ensure_font`, once per table by address; the `TextSystem` registers queued fonts
    before its next layout), so a widget or theme registers its own font with no app or
    tester setup; `IconData { code_point, family, font }`; `Icon::size` not reactive and the
    family fixed at build; `IconButton` on the toggles' pressable core (no `on_press` =
    disabled, on-surface state layer).
53. **Image** (2026-10-11, specs `docs/specs/widgets/image.md` and `docs/specs/layout/image.md`,
    decided by the agent while the user was away; review): `RenderImage` sizing in
    `tantu-layout` (Flutter's, with `BoxConstraints::constrain_size_and_attempt_to_preserve_aspect_ratio`),
    the fit paint-only in the widget (Flutter's `applyBoxFit` table in the spec); PNG decoding
    in `tantu-widgets` with the `png` crate (`decode_png`; the software renderer keeps its
    copy); images reach the renderer's resources through the frame's painter
    (`TextPainter::image_id` → `Resources::intern_image`, once per pixel buffer; renaming the
    trait `FramePainter` is a later cleanup); no eviction yet; `Image::new` takes decoded
    `ImageData`.
54. **RichText** (2026-10-11, spec `docs/specs/widgets/rich-text.md`, decided by the agent
    while the user was away; review): spans as a parallel `&[StyleSpan]` list (byte range,
    style key, optional color) rather than a new text model, with `measure_rich` /
    `min_intrinsic_width_rich` / `paint_rich` defaulting to the plain methods so every
    measurer and painter stays valid; colors ride as parley brushes (`Layout<SpanBrush>`), so
    runs split by color and the painter emits one glyph run per parley run; `TextSpan` sets
    a full style or field overrides (`size`, `bold`, `italic`, `family`, `color`) instead of
    Flutter's partial `TextStyle.merge`; the measure and layout caches key by the spans too;
    underline/strikethrough, inline widgets and tap recognizers deferred to `TextField`/links.
55. **Text editing model** (2026-10-11, spec `docs/specs/widgets/text-editing.md`, decided by
    the agent while the user was away; review): byte offsets on character boundaries (not
    Flutter's UTF-16 units); `unicode-segmentation` 1.13 (already a transitive dependency)
    for graphemes and words, a word being a UAX #29 segment with an alphanumeric character;
    forward-by-word goes to the next word's end, backward to the previous word's start;
    undo coalescing by edit kind (single graphemes typed at the caret; whitespace joins and
    ends the group) instead of Flutter's 500 ms throttle; `edit`s that only move the
    selection record no step, like `select`; the model lives in `tantu-widgets`.
56. **TextField widget** (2026-10-11, spec `docs/specs/widgets/text-field.md`, decided by the
    agent while the user was away; review): the paragraph's geometry as plain data from the
    frame's painter (`TextGeometry`), kept by the widget so handlers (which have no text
    context) hit-test and move vertically between frames; keys through `on_key` (repeats and
    modifiers), chords through the shortcut machinery (apps can rebind); the outer element
    holds focus, handlers and outline (as the Slider); the field fills a bounded width, 280 px
    in an unbounded one; typed text comes from `KeyEvent::text` or the `Character` key; no
    clipboard (platform), double-click (timers), scrolling (scroll item) or IME (next part).
57. **TextField IME** (2026-10-12, spec `docs/specs/widgets/text-field-ime.md`, the draft's
    proposals): winit's event shape as the platform's (byte offsets); the IME allowed only
    while the focused element provides an area (a provider registered at build time,
    `BuildCx::ime_area`, since the caret rect is paint-time data); the composing underline as
    a 1 px Scene rect; composition and commit one undo step; `Disabled` commits the pending
    preedit. The runner syncs the area after each frame, so a widget wanting the IME must
    request a frame when its focus changes (text fields do through their `focused` signal).
58. **ScrollView** (2026-10-12, specs `docs/specs/layout/viewport.md` and
    `docs/specs/widgets/scroll.md`, decided by the agent while the user was away; review):
    the scroll offset is the child's *layout* offset (hit-testing and culling need nothing
    new; a changed offset is a cheap re-layout); the viewport doesn't clamp, the widget does
    from the extents it records at paint (which is why paint now enters the runtime,
    VIEW-PAINT-07); deltas apply at once (no kinetic phase until timers); the innermost view
    that can move takes the wheel (it stops the event only when it moved); only the axis's
    delta component scrolls; a `Copy` controller of two signals; a fixed-look scrollbar shown
    whenever there is overflow, draggable, 24 px minimum thumb.
59. **ListView** (2026-10-12, specs `docs/specs/layout/list.md` and
    `docs/specs/widgets/list-view.md`, decided by the agent while the user was away; review):
    fixed item extents only (the fast path); the content is a box as long as all items
    (`count · extent`) holding only the built ones, placed by `ListIndex` parent data; the
    visible range comes from the scroll controller's offset and viewport extent with one item
    of buffer each side (not Flutter's 250 px cache extent); items keyed by index keep their
    elements across scrolls; the first frame shows no items because the extents come from it.
60. **Gallery** (2026-10-12, spec `docs/specs/examples/gallery.md`, decided by the agent while
    the user was away; review): six sections keyed by name, state echoed as text so tests and
    readers see it, a generated gradient image (no asset file), goldens of two sections.
61. **Inherited values** (2026-10-12, spec `docs/specs/view/inherited.md`, decided by the agent
    while the user was away; review): values attach to the element being built (for a leaf,
    its parent) and are found by walking up at build time; reactivity comes from providing
    `Copy` signal handles; no reactive re-lookup (a provider must be above its consumers when
    they build).
62. **Theme** (2026-10-11, spec `docs/specs/theme/theme.md`, ADR 0012; the user said
    "continue" on the draft's five proposals; additions marked *review*): `tantu-theme` holds
    `Theme { colors: ColorScheme, text: TextTheme, shape: Shape, density: Density }` with
    `Theme::light()` (the widgets' old constants; `surface` is white, not Material's
    `0xFFFFFBFE`) and `Theme::dark()` (Material 3 baseline dark). The carrier is a
    `Signal<Theme>` provided as an inherited value (`Theme::of`, `Theme::signal`,
    `ThemeProvider`); **AGENTS.md table change:** `tantu-widgets | view, theme` and
    `tantu-test | view, theme, render-soft, render-headless`. Widgets keep a `ColorScheme`
    snapshot in their paints, bound to the signal; density (4 px per step, clamped to ±3)
    adjusts the minimum extents of buttons, toggles, icon buttons and text fields; text presets
    are read at build time only. The runner provides the light theme per window
    (`default-theme` feature, now a behavior flag, `tantu-theme` always compiled) and the
    window background follows the theme's `surface` unless `Window::background` was set; the
    tester provides it too (`tester.theme()`) and composites goldens over the surface (every
    golden regenerated, opaque now). `Builder` (Flutter's) added to `tantu-view` so app code
    reaches a `BuildCx`. The tooltip captures the theme at the portal, because the overlay
    layer hangs off the root and inherits nothing from the app (open question). The gallery
    has a "Dark" switch and a dark golden.
63. **Timers and tickers** (2026-10-11, spec `docs/specs/reactive/timers.md`; the user said
    "continue" on the draft's seven proposals): the clock lives in `tantu-reactive`
    (`timer`, `Timer`, `ticker`, `Ticker`, `Wake`, `Runtime::tick/now/next_wake`), timers and
    tickers being arena nodes owned like signals, so handlers can create them and scopes
    dispose them; plain `std::time::Instant`/`Duration`; one tick per frame at the start of
    the redraw, `idle` only scheduling (a due tree gets a redraw, a future deadline goes to
    `PlatformContext::wake_at`, a passed or changed one is cleared, since winit's `WaitUntil`
    would fire again at once); the fake platform has a clock moved by `FakeStep::Advance` and
    logs `wakes`; `WidgetTester::advance` is one frame; the tooltip waits Flutter's 500 ms on
    hover (`wait_duration`), focus shows at once, and its timer runs in the portal's scope
    (`BuildCx::tree().scope(id)`), the first workaround for the handler-ownership question.
    PLATFORM-WINIT-14 was checked in a real window on Wayland.
64. **Animation** (2026-10-11, spec `docs/specs/view/animation.md`; the user said "ok" on the
    draft's six proposals): the module lives in `tantu-view`; `Curve` is an enum (Flutter's
    named curves plus `Cubic`, solved by bisection); `Lerp` for the core value types and
    `Tween`; `AnimationController` is a `Copy` handle over two signals, a plan signal and a
    ticker (Flutter's `forward`/`reverse`/`animate_to`/`animate_back`/`repeat`/`stop`/
    `reset`/`set_value`, remaining-fraction durations, repeats carrying the overshoot over);
    `Animation<T>` and `Animated<T>` are `IntoProp`, `animated(target, d)` being the implicit
    form (a transition from the shown value on each target change, default `EaseInOut`).
    **VIEW-ANIM-08**, found when the gallery hung: control methods and `animated()`'s first
    read are untracked, otherwise a `Dyn` building them subscribes to the controller's value
    (or the target) and rebuilds on every tick. Rule of thumb for the future: anything
    constructed while views are built must read signals untracked unless it means to re-run
    the enclosing `Dyn`. The gallery's Animation section has a painted `ColorBox` (a local
    custom-paint view, the first in an example since the layout demo's `Swatch`).
65. **Transitions** (2026-10-11, spec `docs/specs/widgets/transitions.md`; the user said "next"
    on the draft's seven proposals): `Opacity` pushes a Scene layer only between 0 and 1
    (nothing at 0, no layer at 1; hit-testing unchanged); `AnimatedSwitcher` is a `Stack` over
    a keyed `For` of entries (key, fade controller, leaving flag) with per-entry effects that
    drop an entry once its fade out reaches `Dismissed`, so a key coming back reverses its
    fade in place; the animated `Show` is a switcher on a `bool`, not a change to `Show`; the
    caret blinks with a chain of 500 ms timers in the field's scope, restarted by an effect on
    focus, text and selection; double-click uses a pending 500 ms timer as the click interval
    (handlers have no clock), Flutter's 4 px slop, and UAX #29 segments (`segment_at`), with
    drags extending by whole segments; wheel steps animate to an accumulating target over
    150 ms with `EaseOut` (`ScrollView::wheel_duration`, zero for the old behavior), driven by
    an `AnimationController` inside `ScrollController` whose effect writes the offset while
    animating; `jump_to`, keys, the thumb and `animate_to` interrupt it. Kinetic fling is
    deferred until touch or trackpad gesture events exist. The older wheel tests set a zero
    wheel duration.
66. **ListView extents, separators and keys** (2026-10-12, spec
    `docs/specs/widgets/list-view-advanced.md`; the user said "continue" on the draft's five
    proposals): `ListExtents` (`Fixed` or a `Table` of prefix sums, `Arc<[f32]>`) on
    `RenderListContent`, which is no longer `Copy`; the widget maps "slots" (items, or items
    interleaved with separators) to a table built by a memo once per count change (the
    extent builder runs exactly `count` times) and finds the visible range by binary search,
    excluding the slot that starts exactly at the viewport's end; `builder_with_extents` and
    `separated` share the engine; selection is an app-owned `Signal<Option<usize>>`, the
    list's capture-phase key handler (before the scroll view's own keys) moves it with
    arrows, Home/End, PageUp/Down (items that fit) and jumps it into view, Enter and
    double-click call `on_activate`, a press selects and still bubbles to the item. Measured
    extents stay a later mode. The gallery's Lists section has a contacts list with headers.

67. **Semantics and the AccessKit tree** (2026-10-12, spec `docs/specs/a11y/semantics.md`,
    ADR 0013; the user said "continue" on the draft's seven proposals; VIEW-SEM-03 amended
    twice while implementing): `Semantics { role, label, value, states, range }` with a
    `Role` enum is plain data on elements in `tantu-view` (`BuildCx::set_semantics`,
    `ElementMut::update_semantics`), so the view layer and the widgets never see AccessKit;
    `tantu-a11y` walks the element tree and emits one node per semantic element (unsemantic
    layout and region elements are skipped and their descendants re-parented, so trees stay
    shallow), node ids are the element ids' bits, bounds come from the layout tree, focus
    from the tree; full-tree updates, AccessKit diffs; `Focus`, `Click`, `Increment` and
    `Decrement` are synthesized as user input (a click is a press and release at the
    center, increment an arrow key), while `SetValue` and `ScrollIntoView` go to `on_action`
    handlers that take an `ActionCx` and bubble up from the target (the scroll view's offset
    lives in the widget), and `ScrollIntoView` is accepted on any semantic element;
    `semantics_label` builders on `Icon`, `IconButton` and `Image` instead of a `Semantics`
    wrapper widget; `WidgetTester::a11y_tree` and `perform_action` (**AGENTS.md table
    change:** `tantu-test` may depend on `tantu-a11y`); a gallery test checks every widget
    has a node. AccessKit 0.24 as a plain dependency of `tantu-a11y` and `tantu-platform`.
    Text-editing semantics (caret and selection ranges) are a later addition.
68. **Accessibility through the platform** (2026-10-12, spec `docs/specs/a11y/platform.md`;
    the user said "continue" on the draft's four proposals): AccessKit's own `TreeUpdate`
    and `ActionRequest` cross the `Platform` trait, as `AccessibilityEvent::{Activated,
    Deactivated, Action}` in `WindowEvent::Accessibility` and
    `PlatformContext::update_accessibility`; `FakePlatform` scripts the events and records
    every update in `FakeWindow::accessibility_updates`; the winit shell creates an
    `accesskit_winit` 0.32 adapter per window before showing it (the window is created
    hidden, then shown), its events arrive through an event-loop proxy as the loop's user
    event, every winit window event goes to the adapter first, and updates use
    `update_if_active`; the runner sends a full tree on activation and after every frame of
    an active window, nothing while inactive, and maps actions with
    `AccessibilityTree::map_action` to `ViewTree::perform_action`; the app name is the first
    window's title. Checked by the opt-in window test (an update is sent after the adapter
    requests the tree), not by a screen reader.
69. **Focus scopes and scrolling into view** (2026-10-12, spec
    `docs/specs/view/focus-scope.md`; decided by the agent while the user was away, review):
    `ViewTree::ensure_visible(element)` delivers the `ScrollIntoView` action to the
    `on_action` handlers of every ancestor, parent to root, and a container that handles it
    becomes the target for the containers above it (Flutter's `Scrollable.ensureVisible`
    walk-up, so nested scroll views both scroll from current bounds); `focus_next` and
    `focus_previous` (so Tab) call it on the new focus, while `focus`, a focusing press and
    `focus_into` don't; `perform_action(ScrollIntoView)` is `ensure_visible` (VIEW-SEM-03
    amended: every container, not the first). The `ScrollView` aligns a target's start when
    it is longer than the viewport or starts before it, else its end, immediately and
    clamped, and takes its extents from the last layout so a culled (never painted) view
    still scrolls. Focus scopes: `BuildCx::focus_scope` marks a render or region element;
    traversal is confined to the innermost scope enclosing the focus (nested scopes'
    contents included, so Tab enters a nested scope and is then trapped there, as in
    Flutter); every enclosing scope remembers the focus and `ViewTree::focus_into(scope)`
    restores it or focuses the first traversable descendant; removal forgets. `FocusScope`
    widget (a region), with no golden or gallery entry since it paints nothing (review).
    `WidgetTester::ensure_visible`. Phase 3 is complete with this item.
70. **DataGrid part 1** (2026-10-12, specs `docs/specs/layout/grid.md` and
    `docs/specs/widgets/data-grid.md`; the user said "continue" on the drafts' twelve
    proposals): `RenderGridBody` in `tantu-layout` is the two-dimensional
    `RenderListContent` (row and column `ListExtents`, a `Vec2` offset, `GridSlot` parent
    data, the incoming maximum on bounded axes, frozen columns placed from the start);
    `DataSource` is synchronous and pull-based (`row_count`, `cell(row, column) ->
    CellValue`) with an optional `revision` signal for changes (default text cells re-read
    in place, builder cells rebuild through a `Dyn`); `FnSource` for generated data;
    `GridColumn` (title, width, optional cell builder); `DataGrid` composes a column of two
    `RenderGridBody` instances (a one-row header strip following the horizontal offset only,
    and the body) and paints its own two scrollbars, sharing the scroll view's bar geometry
    and controller internals (`pub(crate)` in `scroll.rs`); cells are one `For` keyed by
    (row, column) over the visible range with one of buffer each side, each a clipping
    wrapper with grid lines; wheel `y` scrolls rows and `x` columns (the smooth wheel
    animation applies), the thumbs drag, provisional keys scroll (arrows one row or 40 px,
    PageUp/Down the body, Home/End) until the selection part; roles `Grid`, `ColumnHeader`
    and `Cell` in `tantu-view` and the AccessKit mapping; the gallery's Data grid section
    (every gallery golden regenerated because the sidebar gained a button). **Benchmark:**
    `cargo bench -p tantu-widgets`, scenario shared with a test; 1.30 ms per step. The first
    measurement read 30 ms because `WidgetTester::scroll` looks its element up by key on
    every call and that walk dominated; the scenario now dispatches at a cached position
    (open question below). Found while writing the tests: cells appear one frame after the
    first paint records the extents (as list items), so the tests pump twice.
71. **DataGrid frozen columns** (2026-10-12, WIDGETS-GRID-09 in
    `docs/specs/widgets/data-grid.md`; decided by the agent, review): `frozen_columns(n)`
    (clamped to the column count) sets `RenderGridBody::frozen_columns` on the header and
    the body, so the first `n` columns are placed at their starts (LAYOUT-GRID-04); the
    visible-column list is the scrolling columns between the frozen width and the right edge
    (buffer one each side, never a frozen one) followed by the frozen ones, so the `For`
    orders frozen cells last and they paint on top (element order rather than a z-index,
    which set inside a cell's paint wouldn't reorder its scope among its siblings); frozen
    cells fill a `surface` background (opaque, since `paint_children` can't clip the
    scrolling cells per child) and the last frozen column's right line is the theme's
    `outline`; the horizontal extents are unchanged. The gallery freezes its Id column with
    wider columns (its golden regenerated). Found while testing: a cell one buffer row below
    the window is culled (no commands), and the gallery's grid scrolls horizontally by only
    its overflow, so the tests count painted rows and check direction, not distance.
72. **DataGrid sorting and filtering** (2026-10-12, spec
    `docs/specs/widgets/data-grid-sort.md`, its own file because the coverage check reads a
    file's status and draft rules can't sit in an Implemented spec; the user said
    "continue" on the draft's seven proposals): the sort state is a `Signal<Option<SortState>>`
    the grid owns or shares (`sort_state`), cycled by a primary press on a sortable header
    (ascending, descending, none; sortable = `GridColumn::sortable(true)` or `client_sort`),
    shown as a painted two-bar chevron in `on_surface_variant` (no font); ordering is the
    app's job by default (read the state, reorder the source, bump `revision`), and
    `client_sort(true)` makes the grid order a row map by `CellValue::compare` (Empty <
    Bool < numbers as f64 with NaN lowest < Text in byte order; a stable sort, descending
    reversing the comparison); `filter(signal)` holds an `Rc<dyn Fn(&dyn DataSource, usize)
    -> bool>` applied before sorting, in its own memo so a sort change doesn't re-run it;
    display rows map to source rows through `Rc<[usize]>` memos (none without a filter or
    client sort), the default text re-reading in place and builders seeing source rows; the
    gallery's columns are sortable with a "Sort: …" echo and no client sort. Found while
    testing: the gallery's Score header sits mostly past the grid's edge (its test taps
    City), and one-letter column titles collided with one-letter cell texts in a test.
73. **Kitchen sink** (2026-10-12, spec `docs/specs/examples/kitchen-sink.md`; the user said
    "continue" on the draft's six proposals): a ninth gallery section, "Kitchen sink", rather
    than a new example crate; one `ScrollView` (key `sink`, inside an `Expanded` so the
    content column bounds it) over a 720 px column of twelve cards (`sink-<card>`: buttons,
    toggles, sliders, typography, fields, media, lists, grid, layout, scrolling, animation,
    focus), each a title, samples keyed `sink-<widget>` and an echo `Text` keyed
    `sink-<card>-state`; the public `SINK_CARDS` constant lists the card keys and their
    sample keys and the test iterates it (no reflection over exports); the grid card is the
    first use of `client_sort` with a filter switch (1 000 rows); the focus card wraps its
    buttons in a local `FocusEcho` view registering `on_focus_change`; two goldens (top, and
    the end after a tap near the top focuses the page and End scrolls it). Found while
    testing: card keys must not equal sample keys (`sliders`, `typography`), a tap or wheel
    at the center of a card below the window hits nothing (the test taps the "Toggles"
    title), and buttons don't take focus on press (the test uses `WidgetTester::focus`).
    Every gallery golden was regenerated for the sidebar's new button.
74. **DataGrid column resize and reorder** (2026-10-12, spec
    `docs/specs/widgets/data-grid-columns.md`; the user said "continue" on the draft's seven
    proposals): column widths (`column_widths`) and the display order (`column_order`) are
    `Signal<Vec<f32>>` / `Signal<Vec<usize>>` indexed by source column, the grid's own
    unless the app shares them, so sort state, builders, filters and widths keep addressing
    columns by their stable source index; the grid's geometry holds a memo of the display
    layout (normalized order plus an extent table in display order; a short widths vector
    falls back to `GridColumn::width`, entries are cleaned then floored at `min_width`,
    default 40 px), both strips bind their `RenderGridBody` extents to it, and cells are
    keyed by (row, display, source) so a moved column's cells are rebuilt at their new
    position; a header cell's one pointer handler tells apart a resize (a press in the 6 px
    handle inside the column's right edge, live width updates, `resizable(false)` has no
    handle), a reorder drag (over 4 px with `reorderable(true)`: a 2 px `primary` drop line
    at the display boundary nearest the pointer, painted by the header strip, and the held
    header filled `surface_container_highest`; a drop at the column's own boundary or the
    next changes nothing) and a click (press and release within the slop, which is what
    sorts now, WIDGETS-GRID-15 amending -10); frozen columns count display positions. No
    resize cursor (`CursorIcon` has no such variant; a later view/platform amendment).
    Three slips fixed while agreeing: the handle lies inside the column it resizes, the
    scheme has no `surface_variant`, and the gallery's City drag needs 200 px to pass the
    middle of Name. Found while testing: a press at x = 300 in a 300 px window hits
    nothing (WIDGETS-GRID-14's grid got 600 px). The README's "today/planned" lines were
    stale since Phase 3 and now mention the grid and accessibility.

75. **DataGrid selection and keyboard navigation** (2026-10-12, spec
    `docs/specs/widgets/data-grid-selection.md`; recommended decisions taken on the user's
    authorization to continue autonomously). Display-coordinate anchor/active endpoints
    represent Row intervals, single Cell selection or Range rectangles, without materializing
    the selected area. `GridSelectionController` maps any display cell through the shared
    row map and normalized column order. Selection is opt-in; model changes clear it because
    `DataSource` has no stable row identities. Keyboard focus stays on the grid while cells
    virtualize; F6 switches its body/header cursor and semantics exposes a validated
    `active_descendant`. Header keys sort, resize and reorder. Shift-click required adding
    modifiers to view pointer events and per-window runner snapshots. Existing theme tokens
    supply an opaque 12% primary tint over surface; the draft's nonexistent secondary
    tokens were corrected in a spec/test amendment. `ensure_visible` walks from a buffered
    cell's descendant to its cell metadata. No architecture edges or stages changed.

76. **DataGrid cell editors** (2026-10-12, spec `docs/specs/widgets/data-grid-editing.md`;
    the user accepted eight proposals with "continue"). Editable columns replace one cell's
    content with a scoped TextField; sessions snapshot source indices and the original value
    type. `DataSource::set_cell(&self, ...)` is synchronous with a default ReadOnly error;
    `GridEditError` and `on_edit_error` let the app surface conversion/source rejection.
    Enter writes once, composition blocks submission, and failed writes retain drafts.
    Cancellation follows Escape, Tab, blur, model changes and complete viewport exit; no
    hidden editor is pinned. Local refresh keeps read-only scrolling unchanged and rebuilds
    active client maps after successful writes. Field controllers/undo live in the dynamic
    cell's version scope. The integration amendment `BuildCx::focus` is marked review;
    it follows ViewTree::focus and enables post-build entry and restoration. The gallery
    stores only edited overrides and validates Score; its editor and selection goldens
    show the existing 32 px rows. Benchmark: 0.804 ms, no measured regression.

77. **DataGrid stress example and kitchen-sink refresh** (2026-10-12; four stress proposals
    accepted by the user's "continue"; kitchen sink and commit/push explicitly requested).
    Match the existing CPU workload, keep source generation constant-space, and use the
    existing owner-scoped ticker rather than add a Phase 5 profiler. Report UI tick cadence
    honestly and document a repeatable native measurement procedure. The example is complete;
    the project-wide native hardware criterion stays open. The kitchen sink composes the
    completed grid APIs and shares sparse editable-source logic with the Data grid section.

78. **Overlay inherited context** (2026-10-12; the user said "ok, then continue"). Keep the
    root layer's structural tree intact and redirect only inherited-value lookup from each
    popup wrapper to its target (ADR 0014). Target providers, popup-local shadows, nested
    portals, independent siblings and shared signals all follow nearest-provider semantics.
    Owner removal and hiding dispose popup consumers without retaining provider values.
    Tooltip uses the same context; the gallery demonstrates local themes in a popup.
    This removes the overlay-inheritance open question before menus/dialogs. Representation
    and demo details are marked review; public APIs remain unchanged.

79. **TreeView** (2026-10-15, spec `docs/specs/widgets/tree-view.md`; the user accepted the
    six proposals with "implement it and also update kitchen sink with this example").
    A synchronous `TreeDataSource` with app-assigned stable `TreeNodeId`s; expansion and the
    single selection are signals the app may share; the widget keeps an expanded preorder
    index rebuilt on expansion or revision changes only (unchanged notifications don't
    re-enumerate), and virtualizes fixed-height rows over a `ScrollView`. Collapsing keeps the
    descendants' expansion state. Arrows navigate/expand/collapse, Space toggles, Enter
    activates. `Role::Tree`/`TreeItem` now map to AccessKit's tree roles with level, set
    position/size and expanded state; `SemanticsAction::Expand`/`Collapse` are delivered to
    `on_action` handlers and a TreeItem's Click goes to its handler first. Integration
    amendment: `ScrollView` leaves modified keys to app shortcuts. No new crate, edge or
    pipeline stage, so the architecture doc is unchanged.

80. **Offstage** (2026-10-15, spec `docs/specs/view/offstage.md`; the user said "continue" on
    the three proposals): one `offstage` flag on elements honored by every walk (layout
    children collection, paint, hit-testing, focus preorder, `focus`, `ensure_visible`,
    `perform_action`, overlay outside-press, the AccessKit walk). Toggling re-syncs the
    parent's layout children, clears focus inside, releases capture/hover and hides overlays
    whose target is offstage (their root gets the flag, so content isn't rebuilt). Hidden
    content is not laid out (a deviation from Flutter, review). `Offstage` is a region
    binding its prop; no golden or gallery entry since it paints nothing (as `FocusScope`).
    No new crate, edge or pipeline stage.

81. **TabBar, TabBarView and TabView** (2026-10-15, spec `docs/specs/widgets/tab-view.md`;
    the user said "continue" on the six proposals): Flutter's split over one shared
    `Signal<usize>` plus a composed `TabView`; visited pages are built lazily and kept
    offstage (`keep_alive(false)` drops them); static tab sets; one Tab stop, arrows with
    automatic activation that wrap and skip disabled tabs, Control+Tab / Control+PageDown
    cycling from anywhere inside; Material 3 primary tabs with a sliding 3 px indicator.
    Scrollable bars use a `ScrollView` without its scrollbar (a crate-private
    `without_scrollbar`, no public API change). `Role::TabList`/`Tab`/`TabPanel` map to
    AccessKit's roles (A11Y-TREE-07). The gallery gained a "Tabs" section and a kitchen-sink
    card (every gallery golden regenerated for the sidebar's new button). No new crate,
    edge or pipeline stage.

82. **Cursor icons through the platform** (2026-10-15, spec `docs/specs/platform/cursor.md`;
    the user said "continue" on the four proposals). The view tree already chose cursors but
    the `Platform` trait could not show them, so every window kept the arrow. A platform-side
    `CursorIcon` copy (no new edge; the runner converts) and `PlatformContext::set_cursor`;
    the fake platform records calls in `FakeWindow::cursors`; winit maps the resize shapes to
    `EwResize`/`NsResize`; a held capture keeps its path's cursor (VIEW-EVENT-09); the runner
    sends only changes, after pointer events and frames, and nothing while the pointer is
    outside the window (it tracks that itself, since a window `Leave` clears the tree's
    pointer position). `WidgetTester::cursor`. Checked on Wayland by the opt-in window test.

83. **SplitView** (2026-10-15, spec `docs/specs/widgets/split-view.md`; the user said
    "continue" on the seven proposals): `RenderSplit` in `tantu-layout` lays out N panes
    from cleaned fractions with minimums (raised panes take space from the others in
    proportion to their size above their own minimum; minimums that don't fit are scaled
    down together), collapsible panes at 0, and divider handles centred on the gaps as the
    last children so they win the hit test. `SplitView` keeps fractions in a shareable
    signal; the split's paint records the laid-out sizes in a signal that the dividers'
    drag, keys and numeric semantics read. Each divider moves only its two neighbours;
    dragging below half a collapsible pane's minimum collapses it; arrows (both axes) move
    10 px, Home/End go to the minimums, Enter collapses and restores. Added while agreeing
    or implementing (review): dividers come after all panes in Tab order (they must be last
    to win the hit test); `RenderSplit::panes()`; `Finder::semantics_label` (TEST-WT-18) to
    find dividers; the grid's resize handles are a 6 px strip element with the resize cursor
    (WIDGETS-GRID-29); the gallery's Folders minimum is 160 px. No new crate, edge or
    pipeline stage; the architecture doc notes the cursor path.

84. **Dock layout model** (2026-10-16, spec `docs/specs/widgets/dock-layout.md`; the user
    said "continue" on the six proposals): docking is three parts (model, `DockArea`,
    drag-to-dock; floating panels wait for multi-window). `DockLayout` is a plain value an
    app keeps in a signal; panels are app-chosen string `PanelId`s; groups and splits have
    layout-local ids that survive operations (for widget keys) and that equality ignores.
    Every operation leaves a normal form (no empty groups, no one-child splits, same-axis
    splits flattened, fractions summing to 1) and fails without changes. Beside halves the
    target group, an edge takes a quarter, closing gives the share back proportionally and
    activates the right neighbour. Persistence is an in-house versioned text format
    (`tantu-dock 1`, then `row(0.2 tabs(0 "explorer") 0.8 …)`), lenient where normalizing
    can repair, with byte-offset syntax errors and a 256-level nesting bound. Added while
    agreeing (review): equality compares fractions within 1e-5. No new crate or dependency.

85. **DockArea** (2026-10-16, spec `docs/specs/widgets/dock-area.md`; the user said
    "continue" on the seven proposals): `RenderDock` in `tantu-layout` lays out a
    `DockPlan` (groups sized as split panes with the shared, now crate-level
    `clean_fractions`/`resolve_sizes` from `RenderSplit`, a strip on top of each group,
    dividers centred on the gaps) and records node rects. `DockSlot` parent data names
    stable group, panel and split keys rather than node indices, because parent data is set
    once at build and panels move between groups (spec amended while implementing, review).
    `DockArea` keeps every strip, panel host and divider as children of that one element
    through keyed `For`s, so a panel moving between groups keeps its elements; inactive
    panels are offstage. Compact 36 px tabs (closable ones with a close icon on the active
    or hovered tab), middle-click and `on_close_request` veto, an active group (presses and
    focus, falling back to the first group), strip arrows, Control+Tab/PageUp/PageDown
    cycling and Control+W/F4 closing from anywhere, dividers reusing the split view's paint
    with an 80 px group minimum, and focus moving to the strip when a focused panel hides
    or closes. The strip's inner `ScrollView` uses a crate-private `unfocusable()` so a tab
    press focuses the strip; the tab row publishes its tab places at paint so the strip
    reveals the active tab. Gallery: a "Docking" section before Split view and a "dock"
    kitchen-sink card; the sidebar spacing went from 8 to 4 px so thirteen buttons fit the
    640 px test window (every gallery golden regenerated). No new crate or edge.

86. **Drag-to-dock** (2026-10-16, spec `docs/specs/widgets/dock-drag.md`; the user said
    "continue" on the six proposals): the dock root follows a tab drag in its capture phase
    (it records where each press lands; a tab's primary press marks it as the candidate;
    past 4 px the drag starts and every move recomputes the target; the release drops or
    cancels and stops the tab's own click). Targets come from `dock/drag.rs`, a pure
    function of the layout, plan, node rects and each strip's published tab places and
    scroll offset: strip insertion points (drop line), five zones per group content (quarter
    bands, 16 % fill and outline), 16 px dock-edge bands, nothing over dividers or outside.
    A target is kept only if `move_panel` would change the layout and isn't the tab's own
    place (a same-place drop would only activate it; found while testing). The drop
    activates the panel's group and focuses its strip (a strip built later focuses itself
    through `focus_request`). Escape and the panel leaving the layout cancel. The dragged
    tab is dimmed to 38 % with `Opacity`; Control+Shift+Left/Right reorder tabs. Gallery
    hint updated, GALLERY-28 test and the mid-drag golden. No new public API, crate or edge.

87. **Popup menus and context menus** (2026-10-16, spec `docs/specs/widgets/menu.md`;
    decided by the agent while the user was away, review). The menus item is split in three:
    popup/context menus (this), `MenuBar` + toolbars + status bar, and native OS menus
    (deferred: needs an ADR and a `muda`-style platform dependency). Flutter's model:
    `MenuItem` values (actions, dividers, submenus, shortcut hints, icons, check marks,
    disabled), a `Copy` `MenuController`, `MenuAnchor` (below a widget) and
    `ContextMenuRegion` (at the pointer on a secondary press, Shift+F10 at the top-left).
    Menus are overlays with 40 px items, 112–280 px wide, the theme surface with a
    level-2 shadow; an open menu is a focus scope that takes the focus and gives it back on
    close (only if nothing else took it); arrows/Home/End/Enter/Space/Right/Left/Escape,
    hover highlighting and hover-opened submenus (keyboard-opened ones take the focus and
    highlight their first item); `Menu`/`MenuItem`/`MenuItemCheckBox` roles. View
    amendments: a reactive `OverlayPortal::anchor` (VIEW-OVERLAY-11); a press inside a
    nested overlay counts as inside its outer overlay (VIEW-OVERLAY-12, found while
    implementing); and a fix: overlay placement repeats (up to 8 rounds) so nested
    overlays follow their popup in the same frame. Gallery: menus in the Buttons section
    (the sidebar is full) and a "menus" kitchen-sink card. No new crate or edge.

88. **Menu bar, toolbars and status bar** (2026-10-16, spec `docs/specs/widgets/menu-bar.md`;
    decided by the agent while the user was away, review). `MenuBar` reuses part 1's menus
    (the menu chain now closes through a callback, a root menu can hand Left/Right to its
    bar, and the first focus recorded is kept while switching menus): one Tab stop with a
    current item, a press doesn't take the focus, hover switches open menus, arrows move
    between menus. Found while testing: a closing menu's content `Dyn` rebuilt when its
    "opened by keyboard" flag went to `None`, taking the focus on its way out; the flag is
    now sticky (also for submenus). `Toolbar` (8 px padding, 4 px gaps, 9 px separators,
    at least 48 px, arrows/Home/End between controls while they stay in Tab order) and
    `StatusBar` (28 px, leading/trailing items, `Status` role). Roles `MenuBar`, `Toolbar`,
    `Status`. The gallery window has a menu bar (View → Dark theme, Go → every section,
    Help → About), a status bar and a scrolling sidebar (closing the "sidebar is full"
    question); tests open sections through `go`, which reveals the button first; the
    Docking demo is 340 px tall to fit. Kitchen-sink "bars" card. No new crate or edge.

89. **Modal dialogs** (2026-10-16, spec `docs/specs/widgets/dialog.md`; decided by the agent
    while the user was away, review). The dialogs item is split: modal dialogs (this) and
    native file dialogs, notifications and the tray (deferred: `rfd`, `notify-rust`,
    `tray-icon`-style dependencies and an ADR). A declarative `Dialog` with a `Copy`
    `DialogController` (no async `show_dialog`); a window-covering overlay mode
    (VIEW-OVERLAY-13, `cover_window`) holds a 32 % black barrier that absorbs every
    pointer event and dismisses on a press when dismissible, and the content centred within
    24 px margins. The content root (or an `AlertDialog`) takes the focus, is a focus scope,
    closes on Escape when dismissible, and the focus returns on close if nothing else took
    it. `AlertDialog` (Material 3 basic dialog: 28 px radius, 24 px padding, 280–560 px,
    title/content/actions). `Role::Dialog`/`AlertDialog` and a new `Semantics::modal`
    mapped to AccessKit's modal flag. Window shortcuts still reach the root while a dialog
    is open (review). Gallery "Delete…" sample and a "dialogs" kitchen-sink card.

90. **Plain-text clipboard** (2026-10-16, spec `docs/specs/platform/clipboard.md`; decided by
    the agent while the user was away, review). The clipboard item is split (plain text;
    rich text, images and the primary selection; multi-window; drag and drop).
    `tantu_platform::Clipboard` (`read_text`/`write_text`) from `PlatformContext::clipboard`;
    the fake platform keeps it in memory (`FakePlatform::clipboard_text`,
    `FakeLog::clipboard_text`); the winit shell uses **`arboard` 3.7** (new dependency of
    `tantu-platform-winit` only, the clipboard crate egui uses; default features, so
    Wayland goes through XWayland) and `tracing` for failures. The view layer has its own
    `Clipboard` trait and `MemoryClipboard`; each tree holds a slot that `BuildCx::clipboard`
    handles forward through, so the runner can install the platform clipboard right after
    building (VIEW-CLIP-01 amended while implementing). The tester keeps a memory clipboard
    (`clipboard_text`/`set_clipboard_text`). `TextField` binds primary+C/X/V to
    `CopyIntent`/`CutIntent`/`PasteIntent` (one undo step each; line breaks become spaces in
    single-line fields). The opt-in window test round-trips the real clipboard (it passed
    here; note it overwrites the desktop clipboard).

91. **Forms part 1: validation and field binding** (2026-10-16, spec
    `docs/specs/widgets/form.md`; decided by the agent while the user was away, review).
    The forms item is split (validation; combo box with search; masked input; date/time
    pickers). Flutter's model: `Form` provides a `Copy` `FormController` as an inherited
    value; `TextFormField`s register (validate/reset/focus target) when they build and
    leave on cleanup. `validate` shows every field's first validator message and focuses
    the first invalid field (through a `Dyn` focus mover in the form); `reset` restores
    the initial text and clears errors; `is_valid` checks silently and reactively.
    `AutovalidateMode` `Disabled`/`OnUserInteraction`/`Always`, per form or per field.
    `validators::{required, min_length, max_length, custom}` return `Rc` closures.
    `TextField` gained a crate-private decoration (name, reactive error, helper) that
    sets the error outline and the new `Semantics::invalid`/`description`, mapped to
    AccessKit's `Invalid::True` and description. Gallery: a form beside the Text field
    section's fields and a "form" kitchen-sink card. No new crate or edge.
92. **Forms part 2: combo box with search** (2026-10-16, spec
    `docs/specs/widgets/combo-box.md`; decided by the agent while the user was away,
    review). `ComboBox::new(Signal<Option<usize>>, options)`: string options and an index
    signal; a `TextField` with a drop-down arrow and an overlay list below it (at most six
    40 px rows, scrolling, "No matches" when empty). Opening by a press selects the field's
    text so typing replaces it; typing filters by case-insensitive substring; Down/Up wrap,
    Home/End, hover highlights; Enter or a click chooses (`on_change` only on a change);
    Escape, an outside press or Tab restore the chosen text (no free text). The focus stays
    in the field: roles `ComboBox`/`ListBox`/`ListBoxOption`, with the highlighted option as
    the field's `active_descendant`. Amendments found while implementing (review):
    A11Y-TREE-13 accepts an active descendant inside a popup the element owns, through the
    new `ViewTree::popup_owner` (VIEW-OVERLAY-14), and the portal targets the field itself.
    Gallery: a "Fruit" combo box in Selection and a "combo" kitchen-sink card. No new crate
    or edge.
93. **Forms part 3: input formatters and masked input** (2026-10-16, spec
    `docs/specs/widgets/masked-input.md`; decided by the agent while the user was away,
    review). Flutter's `TextInputFormatter` chain on `TextField` (and forwarded by
    `TextFormField`) rather than a masked-field widget: formatters rewrite every user edit
    that changes the text (typing, deleting, IME commits, paste, cut, `SetValue`), never
    selection-only edits, compositions in progress or app-set text; `on_change` reports
    the formatted text. `FilteringFormatter` (allow/deny/digits_only),
    `LengthLimitingFormatter`, and `MaskFormatter` (`#` digit, `A` letter, `*` either,
    `\` escape): input read by walking the text against the mask, literals emitted only
    before a filled slot, the caret kept after the same number of inputs, and a deletion
    of separators alone deleting the input before them; `unmask`, `is_complete` and a
    validator. Cut and paste now go through the same edit path as typing. Gallery: a
    masked Phone field in the Text field section's form and a "mask" kitchen-sink card
    (a date). No new crate or edge.
94. **Forms part 4a: date picker** (2026-10-16, spec `docs/specs/widgets/date-picker.md`;
    decided by the agent while the user was away, review). The date/time item is split
    (dates; times). An in-house `Date` (proleptic Gregorian, years 1–9999, Hinnant's
    civil-day arithmetic, `add_days`/`add_months`, ISO text) and `Weekday`, so no `chrono`
    or `time` dependency. `CalendarDatePicker`: 280 × 320 month grid (header with
    previous/next buttons, weekday row, six week rows of 40 px cells), Monday first by
    default, a selectable range, an app-supplied "today", a keyboard cursor (arrows,
    PageUp/Down, Shift for years, Home/End, Enter/Space), and `Grid`/`ColumnHeader`/`Cell`
    semantics with the cursor as active descendant. `DatePickerField`: a `####-##-##`
    masked field and a calendar button; typing a valid in-range date selects it, an
    invalid complete one shows the error outline; Alt+Down or the button opens the
    calendar popup while the focus stays in the field (WAI-ARIA combobox with a grid
    popup). Amendment found while implementing (review): the popup's target is the field
    and its button together (so the button toggles), and A11Y-TREE-13 now also accepts a
    popup whose target encloses the element. English month and weekday names until the
    i18n item. Gallery: a "Due date" field in Selection and a "date" kitchen-sink card.
    No new crate or edge.
95. **Forms part 4b: time picker** (2026-10-16, spec `docs/specs/widgets/time-picker.md`;
    decided by the agent while the user was away, review). `Time` (00:00–23:59, wrapping
    `add_minutes`, `HH:MM` text) and `TimePickerField`: a `##:##` masked spin field
    (24-hour); typing a valid time selects it; Up/Down step the hours (caret before the
    colon) or the minutes by `minute_step`, snapping to the step and wrapping at
    midnight; from no time they select 00:00 (no system clock). New `Role::SpinButton`
    (AccessKit `SpinButton`); Increment/Decrement on a spin button synthesize Up/Down
    (VIEW-SEM-05), and the field exposes both actions. No popup list (desktop spin
    convention; a list can come later). **The Forms item is complete.** Gallery: a
    "Start" field in Selection and a "time" kitchen-sink card. No new crate or edge.
96. **i18n part 1: RTL layout mirroring** (2026-10-16, spec
    `docs/specs/widgets/directionality.md`; decided by the agent while the user was away,
    review). The i18n item is split (RTL mirroring; Fluent localisation; locale formats).
    Flutter's model: `TextDirection`, `AlignmentDirectional` and `EdgeInsetsDirectional`
    in `tantu-layout`; `RenderFlex`/`RenderWrap` gain `text_direction` and, for `Rtl`,
    mirror each child's x within their own width after the left-to-right placement (which
    reproduces Flutter's results for every alignment). `Directionality` provides the
    direction (value, closure or signal, memoized) as an inherited value; `Row`/`Column`
    bind it; `Padding::directional`, `Align::directional` and `PositionedDirectional`
    resolve against it reactively (new `ElementMut::set_parent_data`, VIEW-FRAME-09). The
    prelude exports the direction types. Not yet mirrored: widgets' own painted geometry
    (switch thumbs, slider tracks, caret keys, chevrons, scrollbar side) and paragraph
    alignment. Gallery: an "RTL" header switch mirroring everything between the bars
    (every gallery golden regenerated for the header's new switch). No new crate or edge.
97. **`LayoutGrid`** (2026-10-16, spec `docs/specs/widgets/layout-grid.md`; decided by the
    agent while the user was away, review). The PLAN.md "`Grid` layout (possibly via
    taffy)" item, done in-house (no taffy, `tantu-layout` stays dependency-free) with
    `flutter_layout_grid`'s names, since `Grid*` names belong to the data grid:
    `RenderLayoutGrid` with `TrackSize::{Fixed, Flex, Auto}` columns and rows, gaps,
    explicit `GridPlacementData` (column, row, spans) and row-major auto placement,
    implicit auto rows, flexible tracks sized as auto when the axis is unbounded, items
    filling their cells (measured once in content-sized rows, then laid out tight;
    amendment found with the gallery, review), RTL mirroring and intrinsic sizes.
    Spanning items don't grow auto tracks (a documented simplification). Widgets
    `LayoutGrid` and `GridPlacement`, following `Directionality`; `TrackSize` is in the
    prelude. Gallery: a "dashboard" kitchen-sink card. No new crate or edge.
98. **i18n part 1b: RTL inside widgets** (2026-10-16, spec
    `docs/specs/widgets/directionality-widgets.md`; decided by the agent while the user
    was away, review). Flutter's per-widget mirroring under the nearest
    `Directionality`, followed reactively: the switch thumb; the slider's track, ticks,
    thumb, pointer mapping and Left-increases keys; the vertical scrollbar at the left
    edge (painted and dragged; `Scrollbar::directed`); the tree view's indentation from
    the right, mirrored expander and swapped Left/Right; submenus opening to the left
    with `CHEVRON_LEFT` and swapped keys, and the menu bar's swapped arrows; the combo
    box arrow at the end edge (`PositionedDirectional`); the calendar's swapped chevrons.
    Crate-private helpers `is_rtl` and `directional_key`. Not mirrored yet: caret keys in
    bidirectional text, paragraph alignment, the data grid, split view and dock.
99. **Drag and drop inside the app** (2026-10-16, spec
    `docs/specs/widgets/drag-and-drop.md`; decided by the agent while the user was away,
    review). The drag-and-drop item is split (inside the app; with the OS). Handlers can't
    touch the tree and a source's capture hides targets, so `tantu-view` gained drag
    sessions: `BuildCx::drag()` gives a `DragHandle` (start with an `Rc<dyn Any>` payload,
    reactive `is_active`, `outcome`, and `position`, which follows the pointer — found
    while implementing: a placeholder taking the pressed child offstage releases the
    source's capture, review); `BuildCx::on_drag` registers targets. The tree delivers
    Leave/Enter (accepting)/Over on moves to the innermost target under the pointer,
    Drop before the release's normal delivery (so the source sees the outcome), and
    Escape cancels. Flutter's `Draggable<T>` (4 px slop, feedback in a passthrough
    overlay at the press offset, `child_when_dragging` with the child kept offstage,
    `on_drag_started`/`on_drag_end(accepted)`) and `DragTarget<T>` (typed downcast,
    `on_will_accept`, `on_accept`, a `candidate` signal). Architecture doc's event
    section mentions drag sessions; no new crate or edge. Gallery: a "dnd" kitchen-sink
    card (chips into Warm/Any bins).
100. **Handler ownership** (2026-10-16, VIEW-EVENT-10 in `docs/specs/view/events.md`;
    decided by the agent while the user was away, review). Resolves the open question:
    every handler registered through `BuildCx` (pointer, key, IME, focus change/within,
    semantic actions, drag) carries an `Alive` flag cleared by `on_cleanup` in the scope
    current at registration, so a removed component's (or replaced `Dyn` version's)
    handlers on elements it doesn't own never run and don't count as having run; dead
    entries are purged when the next handler registers on the same element.
101. **Translations and locale formatting** (2026-10-16, specs
    `docs/specs/i18n/localization.md` and `docs/specs/i18n/formatting.md`, ADR 0015; the
    user asked to implement them; the proposals were taken and are marked review). New
    crate **`tantu-i18n`** (depends on `tantu-view`; `tantu-widgets` depends on it; AGENTS.md
    table, architecture doc and diagram updated) with `fluent-bundle` 0.16,
    `fluent-langneg` 0.13.1 (0.14 would pull a second, 1.x ICU), `fluent-syntax`,
    `intl-memoizer` and ICU4X 2.3 (`icu_locale_core`, `icu_decimal`, `icu_datetime`,
    `icu_calendar`, `icu_time`; the version parley already uses, compiled data). `Locale`
    (BCP 47, script direction), `Translations` (Fluent resources per locale, errors with
    offsets, later resources override, negotiation), `Localization` (a `Copy` handle: the
    locale as a signal, `text`/`text_with`/`message` with arguments and plurals, numbers in
    messages formatted by ICU through Fluent's formatter hook and memoizer, no bidi
    isolation marks, the lookup chain locale → parents → fallback), formatting of integers,
    decimals (half-even), dates (four lengths), times, date-times, month and weekday names,
    month-year and the first weekday, all tracked reads. `Date`/`Time`/`Weekday` moved to
    `tantu-i18n` (re-exported from `tantu-widgets`). `Localizations` provides the
    localization and a `Directionality` from the locale. Built-in widget strings (combo,
    date and time fields, calendar buttons, split and dock dividers, dock close buttons) are
    message ids with English defaults that follow a locale switch;
    `IconButton`/`Icon::semantics_label` became reactive props (backward compatible). The
    calendar uses the locale's names, formats and first weekday. Gallery: a Language combo
    box (English, Deutsch, Français, עברית) translating the title, sidebar, current section
    and status bar, Hebrew mirroring the window (the gallery embeds Noto Sans Hebrew, 27 KB,
    through `ensure_font`), and an "i18n" kitchen-sink card (plural counter, formats).
    Not done: localized typed input (fields keep ISO `YYYY-MM-DD`/`HH:MM`), currencies,
    units, non-Gregorian calendars, reading the OS locale, and right-aligning text fields'
    paragraphs under RTL (a combo box's text and its arrow overlap in Hebrew).
102. **Enterprise dashboard, the Phase 4 milestone** (2026-10-16, spec
    `docs/specs/examples/enterprise-dashboard.md`; decided by the agent while the user was
    away, review). `examples/enterprise-dashboard` (facade only): 10 000 generated orders
    (seeded generator) in a client-sorted, row-selecting `DataGrid` whose amounts, dates,
    regions and statuses are formatted by the `Localization`; a `Form` editing the
    selected order (required customer, positive amount with a digits-and-dot filter,
    `DatePickerField`, region `ComboBox`), edits stored as overrides that bump a revision;
    KPI tiles in a `LayoutGrid` and a custom-painted bar chart per region following the
    edits; an activity log; all in a `DockArea` (Orders + Activity | Details over Revenue)
    with a `MenuBar` (Reset layout; English/Deutsch; About), a `Toolbar` and a
    `StatusBar`. Found while implementing: the grid drops its selection when a save bumps
    the revision, so the selected order is an app signal the grid's selection sets (spec
    open question 4). The chart is part of the example, not a widget. Phase 4's remaining
    items (multi-window, rich/image clipboard, OS drag and drop, native menus/dialogs/tray)
    wait for the user.
103. **Multiple windows** (2026-10-16, spec `docs/specs/facade/windows.md`, ADR 0016; the
    user said "continue" on the draft's six proposals). One reactive runtime per app,
    shared by every window's tree (`ViewTree::with_runtime`; a tree's nodes live in its
    own scope, so dropping it never disposes the runtime). An app scope holds
    `App::provide`d state, inherited at every window's root. `Windows` (a `Copy` handle
    inherited at each window's root; `Windows::of` is `None` under `WidgetTester`) queues
    `open` requests the runner applies after the event, building the new window's content
    in its own root scope; `WindowHandle` has `close`, `is_open` (tracked) and
    `set_title`; `Window::on_close_request` vetoes the user's close; the last window
    closing ends the run. The runner ticks the runtime at most once between idles (at idle
    when due, else before the first redraw), and after a redraw asks for a frame only for
    that window, so a ticker in one window redraws only the windows that read it.
    Gallery: `gallery::app()` provides a `GalleryState`; View → New window. Architecture
    doc and diagram updated. Not done: owned/modal child windows, window positions,
    moving elements between windows (dock floating panels), a multi-window tester.
104. **Files dropped from the OS** (2026-10-16, spec `docs/specs/platform/file-drop.md`;
    the user said "continue" on the draft's five proposals). `WindowEvent::FilesHovered`,
    `FilesHoverCancelled` and `FilesDropped` carry every path of a gesture and an optional
    logical position; the winit shell batches winit 0.30's per-file events (a kind change,
    any other event or the end of the event batch ends a batch) and uses the window's last
    pointer position while the pointer is inside, else none. The view tree delivers to the
    innermost live target under the position, else the outermost onstage target in tree
    order; a hover gesture keeps its target (cancelling the old one on a change) and the
    drop goes to it. `BuildCx::on_file_drop`, `ViewTree::dispatch_file_drop`,
    `FileDropTarget` (paints nothing; `hovering` signal, `on_drop`),
    `WidgetTester::drop_files`, the runner forwarding, and a "files" kitchen-sink card
    (28 cards; the hover tint is primary at 16 % over the surface since the scheme has no
    `primary_container`, review). Not done: exact positions and moves (winit 0.31, still a
    beta), text/URL drops, dragging files out.
105. **Clipboard images, HTML and the primary selection** (2026-10-16, spec
    `docs/specs/platform/clipboard-rich.md`; the user said "continue" on the draft's six
    proposals). No new dependency: `image` 0.25 was already compiled through arboard's
    default `image-data` feature (HANDOFF had wrongly listed it as needing a decision).
    `tantu_platform::ClipboardImage` (the platform crate depends on core only) and
    `read_image`/`write_image`/`write_html`/`read_html`/`read_primary`/`write_primary` on
    both `Clipboard` traits, with defaults (none/false; `write_html` falls back to the
    text). The fake and memory clipboards keep the kinds side by side (HTML also sets the
    text); `FakeLog` reports the image, HTML and primary selection. The winit shell maps
    them to arboard, with the primary selection on Linux/BSD (`LinuxClipboardKind::Primary`)
    and failures logged. The runner converts `ImageData` ↔ `ClipboardImage`. `TextField`
    publishes user selections (keys with Shift, select-all, drag release, double-click)
    and pastes the primary selection on a middle click (one undo step). Tester:
    `clipboard_image`/`set_clipboard_image`/`primary_selection`/`set_primary_selection`.
    Gallery: a "clipboard" kitchen-sink card (29 cards). The real-window test
    (PLATFORM-WINIT-19, opt-in, not in CI) passed locally: image, HTML and primary
    selection round trips on Linux. Not done: encoded image bytes,
    file lists, change notifications, Wayland's native data-control protocol.
106. **Native file and message dialogs, notifications** (2026-10-16, spec
    `docs/specs/platform/native-dialogs.md`, ADR 0017; the user said "continue" on the
    ADR and the six proposals). Opt-in features `native-dialogs` and `notifications` on
    `tantu-platform-winit`, forwarded by the facade (not defaults): **`rfd` 0.17** (xdg
    portal on Linux, no GTK; message dialogs there need Zenity) and **`notify-rust` 4.17**
    (4.18 needs Rust 1.89). Plain request types and `PlatformContext::file_dialog`/
    `message_dialog`/`notify`/`native_capabilities` with "unsupported" defaults; results
    as `WindowEvent::FileDialogClosed`/`MessageDialogClosed`. The winit shell starts rfd's
    async dialogs on the main thread (parented to the window), awaits them on a worker
    thread with an in-house `block_on` and sends the result through the event-loop proxy
    (the user event became an enum), so the loop never blocks. The fake platform answers
    from a script after the next step and logs requests. The facade's `Desktop` (inherited
    like `Windows`) queues requests, maps results back to callbacks, drops them when the
    window closes, and answers like a cancel without support. Added while implementing
    (review): `native_capabilities` (for `has_native_dialogs` and `notify`'s answer).
    Gallery: a "desktop" card (30 cards), the gallery enabling both features. Not checked
    by clicking real OS dialogs (CI can't); `cargo run -p gallery` → Kitchen sink →
    Desktop to try them.
107. **Native menu bars** (2026-10-16, spec `docs/specs/platform/native-menus.md`, ADR 0017
    part 2; the user said "continue" on the six proposals, pinning `muda` 0.19.3 since 0.20+
    needs Rust 1.90). `NativeMenu`/`NativeMenuItem`, `PlatformContext::set_menu_bar`,
    `WindowEvent::MenuItemActivated`, `NativeCapabilities::menus`. `MenuBar::native(true)`
    hands its menus (tracked labels, enabled and checked states, shortcut text, actions) to
    an inherited `NativeMenus` host and then takes no space; the runner is the host where
    the platform supports menus, numbers the items per window, installs bars after the
    event, re-sends a window's bar when it gains focus (macOS has one bar for the app) and
    maps activations to `on_select`. The winit shell builds `muda` menus (macOS: the
    application menu first, Quit closing windows so vetoes apply), installs them with
    `init_for_nsapp`/`init_for_hwnd`, and forwards `muda`'s events through the proxy; the
    `native-menus` feature compiles `muda` only for macOS and Windows. The crate root went
    from `forbid` to `deny(unsafe_code)` with one allowed function (the Win32 install).
    The gallery's bar is native under the runner (GALLERY-53's test drives the drawn bar).
    Checked by `cargo check`/`clippy` for the Windows and macOS targets here and by CI;
    **not run on a real Mac or Windows machine yet**.
108. **The system tray** (2026-10-16, spec `docs/specs/platform/tray.md`, ADR 0017 part 3;
    the user said "continue" on the six proposals). `tray-icon` 0.24.2 (Rust 1.73, sharing
    the pinned `muda` 0.19; 0.25+ need Rust 1.90) behind the opt-in `tray` feature, macOS
    and Windows only. `Tray`/`TrayImage`, `PlatformContext::set_tray`,
    `NativeCapabilities::tray`, and app-level events through a new
    `PlatformHandler::app_event` (default: ignored) with `AppEvent::TrayMenuItemActivated`
    and `TrayClicked`; `FakeStep::App` and `FakeLog::trays`. The facade's `SystemTray`
    view (image, reactive tooltip, a menu of `MenuItem`s through the new public
    `native_menu_entries`, `on_click`) is the tray while it is built: the runner installs
    it after the event, re-sends on changes, removes it with the view, and the newest one
    replaces older ones. The winit shell builds the icon and its `muda` menu
    (`tantu:tray:<id>` ids), forwards left-click releases and menu items as app events.
    The gallery's main window shows a tray (Dark theme, New window, Close gallery) under
    the runner only. Checked by cross-target `cargo check`/`clippy` here and by CI; not on
    a real Mac or Windows machine. **Phase 4 is complete** with this item.
109. **Damage from Scene diffs and partial software repaint** (2026-10-16, spec
    `docs/specs/scene/damage.md`; the user said "continue" on the six proposals; two
    amendments found while writing the tests are marked review). `Scene::diff_damage`
    groups draws by element id, hashes each group's commands with their context
    (transform, clip, layer, z) using an in-house Fx-style hasher, and damages the union of
    a changed group's old and new window bounds. Unchanged groups whose predecessor among
    the unchanged ones moved are damaged too, so swaps repaint. Rects are coalesced; more than
    256 changed groups, more than 16 rects or more than 60 % of the frame give `Full`. Each
    Scene caches its own groups (by a generation bumped on `clear`), so the next frame's diff
    walks only the new Scene. `RenderReport::repainted_pixels` is a measurement that
    `is_clean` ignores. The software renderer keeps its pixmap, clears and repaints only the
    damaged device rects through a base mask, and skips draws whose bounds miss the damage.
    Full frames also draw through an all-open mask, because tiny-skia's masked pipeline
    differs by about 1 level on anti-aliased edges; this keeps partial and full repaints
    pixel-identical over every conformance Scene, one draw changed at a time. The headless
    renderer reports the damaged area. The runner keeps each window's previous Scene and
    repaints fully on the first frame, after a resize or scale change, and after a lost
    target. Measured with 10 000 elements: diff 0.47 ms, full software paint 16.3 ms,
    partial paint 0.58 ms. The wgpu renderer still repaints fully, which the contract
    allows (part 2). No new crate, edge or dependency.
110. **Performance budgets** (2026-12-14, PLAN.md "Performance budgets"; the user said "ok"
    after reviewing cpui's budget table). Going over a budget is a bug: find the cause or
    raise the budget with the reason in the commit message. Budgets are about twice the
    recorded measurement unless PLAN.md already set a target; measurements stay local on
    the reference laptop. Native-window rows (cold start, idle frames, cadence, idle memory,
    binary size) are not measured yet. Follow-ups: a bench target for the damage numbers,
    re-running the reactive baselines on Rust 1.88.
111. **zen-ui is the component reference** (2026-12-14; the user said its builder,
    https://algorisys-technologies.github.io/zen-ui/builder-solid/, is the full UI reference
    beyond PLAN.md, "the look and feel might change", and said "ok" to adding an item).
    A Phase 5 item "Widget set to zen-ui parity" lists the missing components in six parts,
    most useful first (feedback; surfaces and display; disclosure and navigation; inputs;
    data and app frame; specialist). Covered already: buttons, toggles, slider, tabs,
    tooltip, dialogs, menus, scroll, inputs with masks, combo box, data grid, splitter,
    tree, toolbar, status bar, forms, date and time pickers, virtual lists, theme, i18n, RTL.
112. **Partial repaint in the wgpu renderer** (2026-12-14, spec
    `docs/specs/render-wgpu/partial-repaint.md`; the user said "continue" on the six
    proposals). Window renderers keep a retained texture in the surface's format and copy
    all of it into the surface each frame (only when the surface allows `COPY_DST`, else full
    repaints as before). A partial frame closes the base ("full") mask everywhere but the
    damage and zeroes the damage in the target with `queue.write_texture` (a separate small
    submit closes the mask after a full frame), skips draws whose bounds miss the damage,
    and so blends through the same shaders as a full frame: partial equals full pixel for
    pixel over every conformance Scene. Amendments found while implementing (review): the
    shaders' anti-aliasing reaches √(stretch ratio) device pixels past a shape, so damage is
    widened by 2 device pixels and a draw stretched more than 4:1 in the damage forces a
    full repaint (RENDER-WGPU-26); custom commands in the damage do too (RENDER-WGPU-23).
    The CPU target became 75 % of a full frame (measured 69 % Intel, 54 % llvmpipe), since
    the plan still walks every entry; GPU work with readback fell from 21.0 to 13.6 ms
    (Intel) and 73.2 to 13.5 ms (llvmpipe). Compositor damage waits for wgpu (no API in
    30.0.1). No new crate, edge or dependency.
113. **Cheap clips** (2026-12-14, spec `docs/specs/scene/clips.md`; the user said "your pick"
    on splitting part 3, then "continue" on the five proposals). Measured first: on gallery
    frames the view side takes under 0.4 ms, and render time grew with the clip count
    (about 0.5 ms per clip in software, 0.25 ms of CPU in wgpu), because every clip copied a
    window-sized mask and wgpu began a render pass per op. So part 3 was split: 3a cheap
    clips, then 3b layer caching. A rectangle clip on whole device pixels (no rotation or
    skew, edges within 1/1000 px) needs no mask: a scissor in wgpu, a box copy of the parent
    mask in software. Other clips build their mask only inside their device box (wgpu: a
    partial texture copy and a scissored clip pass, the box widened by 2 px for
    anti-aliasing, the whole target past a 4:1 stretch; software: a reused scratch mask
    multiplied in over the box). Draws are scissored to the open clip and culled against
    it; consecutive draws on one target share a render pass. Every reference Scene renders
    pixel-identically to the old path at scales 1, 1.5 and 2 (hidden
    `set_clip_fast_paths`), with a new `clips` reference Scene whose golden came from the
    old renderer. Hidden `FrameStats` in `tantu-scene` (masks built, mask pixels, paths,
    passes). Data grid frame: software 44.2 → 5.5 ms, wgpu CPU 16.7 → 1.8 ms, 289 → 5
    passes. No new crate, edge or dependency.

114. **Bounded layers** (2026-12-14, spec `docs/specs/scene/layers.md`; the user said
    "continue" on the four proposals). Measured first: both renderers cleared and composited
    a target-sized offscreen per layer, so a 100 × 100 fade cost 8–9 ms a software frame even
    with partial repaint. "Layer caching" was split: 3b bounded layers (this), 3c retained
    layer textures (waits for a use case; it needs content hashing, memory and eviction for
    fades that last 150–300 ms). Layer offscreens are kept transparent between uses; while a
    layer is open the renderer records the union of its draws' device bounds (the damage
    bounds, clipped to the open clip and the target; custom commands, unknown bounds and, in
    wgpu, draws stretched more than 4:1 dirty the whole target), and the pop tints, composites
    and clears only that box. A nested composite counts as a draw into its parent. Software:
    the composite is the same pattern `fill_rect` that `draw_pixmap` does, over the box.
    wgpu: scissored overlay/composite passes and a scissored non-blending clear pass; after
    the old path or a failed frame the next frame clears layers whole. A `layer_reuse`
    reference Scene (golden from the old renderer), pixel identity at scales 1, 1.5 and 2 on
    Intel Vulkan, lavapipe, GL and soft, hidden `set_layer_fast_paths` and two `FrameStats`
    fields. Small layer: 9.6 → 2.0 ms software (Buttons), fade frame 8–9 → 0.8–1.1 ms;
    whole-page layers unchanged. No new crate, edge or dependency.
115. **Software glyph compositing** (2026-12-14, spec `docs/specs/render-soft/glyphs.md`;
    the user chose "glyph and texture atlas tuning", then said "continue" on the three
    proposals). Measured first: the wgpu glyph atlas held about 190 masks over a 400-step
    grid scroll and its planning takes 0.34 ms; no measured frame draws images; a cold wgpu
    frame takes 34–49 ms without text (first use of pipelines, noted under the cold-start
    budget). Zooming text rasterizes every glyph each frame (17–20 ms a frame) and refills
    the atlas, which only size snapping or scaled masks would fix. So the item was split:
    software glyph compositing (this), text whose size changes every frame, and an image
    texture atlas (both waiting for a use case). The software renderer drew each glyph as a
    new pixmap through `draw_pixmap`; it now blends coverage into the surface through the
    clip mask with tiny-skia's float pipeline arithmetic (found while implementing:
    `Gather` has no 8-bit stage), rounding half to even with `(v + 2^23) − 2^23`, and a
    per-color table of 256 source values kept between runs. Pixel-identical over every
    reference Scene at scales 1, 1.5 and 2 and a stress Scene (alpha, non-finite channels,
    edges, overlap, rounded clip, layer with overlay, rotation, fractional scale); hidden
    `set_glyph_fast_path`. Glyph runs: Data grid 2.1 → 0.44–0.61 ms, Buttons 0.84 → 0.25
    ms, Kitchen sink 1.13 → 0.27–0.36 ms. No new crate, edge or dependency.
116. **Progress indicators** (2026-12-14, spec `docs/specs/widgets/progress.md`; the user
    said "your pick" on the next item, then "continue" on the five proposals). The zen-ui
    feedback part is split in five (progress, `Skeleton`, `Toast`, `Alert`/`Banner`,
    `EmptyState`). Flutter's names and its pre-2024 Material 3 look. `value` takes an
    `Option<f64>` (`None` animates), so `tantu-view` gained `IntoProp<Option<f64>>` for
    `f64` and `Option<f64>`. The linear one fills a bounded width (200 px in an unbounded
    one) and grows from the end edge under RTL; its indeterminate bars follow Flutter's
    1800 ms timeline. The circular one is at least 36 × 36; with no Scene arc command,
    arcs are ring strokes inside two rotated half-plane clips, at most 90° per piece, each
    overlapping the next by 1.5 px to hide the anti-aliased joint (found while
    implementing, review). The animation is a ticker started only while indeterminate.
    `Role::ProgressIndicator` maps to AccessKit's, with value, range and a "NN %" text.
    Gallery: a "progress" kitchen-sink card. Only the kitchen-sink goldens were
    regenerated (their scrollbar moved); the other gallery goldens differ from a fresh
    render by at most 2 levels in the header, within the tolerance, and were kept.
117. **Skeleton** (2026-12-14, spec `docs/specs/widgets/skeleton.md`; decided by the agent
    while the user was away, review). zen-ui's `Skeleton` (Flutter has none built in): a
    rectangle (fills a bounded width, 200 px in an unbounded one, 16 px tall, 4 px corners)
    or `Skeleton::circle(d)`, in `surface_container_highest`. It pulses rather than
    shimmers (the Scene has no gradients): the fill's alpha follows shadcn's
    `animate-pulse`, 2 000 ms, `Cubic(0.4, 0, 0.6, 1)`, down to half. One ticker per
    skeleton while `animate` is true (a reactive prop; no platform reduced-motion setting
    yet). No accessibility node unless labeled; a labeled one is a busy
    `ProgressIndicator`. Gallery: a "skeleton" kitchen-sink card with a "Loaded" switch.
118. **Toast** (2026-12-14, spec `docs/specs/widgets/toast.md`; decided by the agent
    while the user was away, review). zen-ui's `Toast` as Flutter's `SnackBar` model:
    `Toaster` (Flutter's `ScaffoldMessenger`) wraps an area and shows the toasts of a
    `Copy` `ToastController` (a current toast and a queue, both signals), which it provides
    to its descendants. One toast at a time at the toaster's bottom centre (16 px
    margins), Material 3's floating snack bar look on `inverse_surface`, an optional
    action (a crate-private text variant of `Button`, in the new `inverse_primary` token,
    THEME-04) and close icon (`tantu-toast-close`; `IconButton` gained a crate-private
    icon color). Auto-dismissal after 4 s, paused while hovered and restarted on leave
    (beyond Flutter, for desktop reading); `persistent()` toasts stay. 150 ms fades through
    an `AnimatedSwitcher`; the fading-out toast drops its `Status` node at once and its
    buttons do nothing (WIDGETS-TOAST-06 amended). Found while implementing: the box
    shrink-wraps its content through a private `RenderToastBox` (intrinsic width clamped
    to 288..560, then the row laid out at that width) so the action sits at the end.
    Gallery: the content area is a `Toaster`; a "toast" kitchen-sink card.
119. **Alert and Banner** (2026-12-14, spec `docs/specs/widgets/alert.md`; decided by the
    agent while the user was away, review). `Alert` (zen-ui's): a box tinted with its
    severity color at 12 % over `surface`, a 1 px border at 50 %, 12 px corners, the
    severity's Material icon, an optional title (`label` style), the message, flat action
    buttons in the severity color and an optional close button (`tantu-alert-close`).
    Severities Info (`primary`), Success, Warning, Error (`error`); the scheme gained
    `success` and `warning` (tone 40 light, 80 dark of a green and an amber, THEME-05).
    Warnings and errors are `Role::Alert` (new, AccessKit's assertive `Alert`), the others
    `Status`; titled alerts are named by the title and described by the message. `Banner`
    (Flutter's `MaterialBanner`): a full-width strip on `surface` with a leading icon, the
    message, `primary` text-button actions and a bottom divider; placed by the app (no
    messenger). Both fill a bounded width, 480 px in an unbounded one. Gallery: an
    "alerts" kitchen-sink card.
120. **EmptyState** (2026-12-14, spec `docs/specs/widgets/empty-state.md`; decided by the
    agent while the user was away, review). zen-ui's `EmptyState`: a column with the icon
    (48 px, `on_surface_variant`) in an 80 px `surface_container_highest` circle, the title
    (`title` style), the description (`body`, `on_surface_variant`) and actions (any views,
    usually a filled `Button`), 16/8/24 px apart, at most 360 px wide inside 24 px padding;
    it shrinks to its content and the parent centres it. Paragraph alignment is missing,
    so wrapped descriptions keep their lines at the start (open question). Gallery: an
    "empty" kitchen-sink card.
121. **Card** (2026-12-14, spec `docs/specs/widgets/card.md`; decided by the agent while
    the user was away, review). Flutter's `Card` with Material 3's three styles, 12 px
    corners, a 4 px margin, no padding, the child's size, no clipping: `Card::new()`
    (elevated: `surface` and a level-1 shadow), `filled()` (`surface_container_highest`),
    `outlined()` (`surface`, 1 px `outline_variant`). `on_press` makes it a button (Tab
    focus, `on_surface` state layer at 8 %/10 %, a button's focus outline, click, Space,
    Enter); a static card has no node unless labelled (then a `Group`). The surfaces part
    of the zen-ui item is split: `Card`; `Badge` and `Avatar`; `StatCard` and `Tile`;
    `Link`, `Label`, `Kbd`. README screenshots gained the card goldens.

## Commit log

| Commit | Summary |
|---|---|
| `e2f3e82` | Initial AGENTS.md, CLAUDE.md, PLAN.md |
| `c3e477d` | Plan → Spec → Unit tests → Implementation workflow |
| `08261d1` | README + dual MIT/Apache-2.0 license |
| `584bb1d` | Adopted Clay ideas (incl. sizing vocabulary) |
| `c02ae26` | Reverted to Flutter structure as the layout API; Clay for internals only |
| `34c12e3` | Added HANDOFF.md and the rule to keep it updated |
| `594513f` | Set copyright holder to Rajesh Pillai - Algorisys Technologies |
| `a2c71a4` | Architecture doc + diagram (`docs/architecture.md`, `docs/architecture/`), rule to keep them current (AGENTS.md, CLAUDE.md); renamed project dkui → Tantu across all docs, README tagline; moved to new public repo `algorisys-oss/tantu-rs` |
| `9703361` | Removed references to the old repo from HANDOFF.md |
| `f3b4adb` | Phase 0: Cargo workspace skeleton (16 crates), `rust-toolchain.toml` (1.85), shared lints, CI workflow |
| `6d7c732` | Merged the workspace skeleton into `main`; no-PR workflow noted |
| `6084f23` | CI green on Linux/Windows/macOS; ticked the workspace/CI item in PLAN.md |
| `e21e4b3` | Spec template and README (`docs/specs/`), ADRs 0001–0006 (`docs/adr/`), ADR links in `docs/architecture.md` |
| `c3aa616` | docs: one-commit-per-step rule (AGENTS.md, CLAUDE.md, specs README) |
| `0678f59` | spec: spec-coverage check (XTASK-COV-01..18), PLAN.md item |
| `ba79621` | test: spec-coverage check, 20 failing tests |
| `8f51517` | impl: `xtask` spec-coverage check, CI job, AGENTS.md row/commands |
| `19cd9ed` | spec: tantu-core geometry (CORE-GEOM-01..29); PLAN.md tantu-core item split into geometry, color, id + arena |
| `bdeb293` | spec: realistic accuracy promise for `Affine::inverse` (CORE-GEOM-28) |
| `3e43794` | test: tantu-core geometry, stubs + 31 tests (30 failing on `todo!()`) |
| `67c8680` | impl: tantu-core geometry; spec Implemented, PLAN.md ticked |
| `7c8006e` | spec: tantu-core `Color` (CORE-COLOR-01..15) |
| `5ca4f17` | test: tantu-core `Color`, stubs + 16 tests (15 failing on `todo!()`) |
| `7ffce33` | spec: exact 0/1 endpoints for `Color::from_linear` (CORE-COLOR-14) |
| `712a1cb` | impl: tantu-core `Color`; spec Implemented, PLAN.md ticked |
| `eade771` | impl: named, documented constants for the sRGB transfer function and 8-bit scale in `color.rs` (no behavior change) |
| `2d8ebb2` | spec: tantu-core `Id` and generational arena (CORE-ARENA-01..17); `tantu-core` unsafe exception dropped from AGENTS.md |
| `1b92306` | test: tantu-core arena, stubs + 20 tests + doctest (19 tests and the doctest failing on `todo!()`) |
| `ce0ee6e` | impl: tantu-core `Id` and `Arena`; spec Implemented, PLAN.md `tantu-core` ticked |
| `03fff8e` | spec: tantu-reactive (REACTIVE-SIG-01..23); ADR 0007 on disposed handles |
| `f58406a` | test: tantu-reactive, stubs + 43 tests (42 failing on `todo!()`) + doctest |
| `91ecb7c` | impl: tantu-reactive runtime, signals, memos, effects, scopes; spec Implemented, PLAN.md ticked |
| `c72e6ac` | spec: reactive micro-benchmarks (REACTIVE-BENCH-01..08) |
| `fac7685` | test: benchmark scenarios, `todo!()` stubs + 8 failing tests |
| `cc475c1` | spec: deep-chain floor lowered to 500 levels in debug (1 000 overflowed the test stack) |
| `b68482b` | test: deep-chain test at 500 levels |
| `13565b5` | test: reordered/repeated dependency reads and subscriber-list growth (pass on the old tracking) |
| `1c2f2f7` | impl: dependency tracking without re-subscribing on every re-run (fixes quadratic fan-out/fan-in) |
| `c1e019a` | impl: benchmark scenarios + criterion harness, baselines in the spec; Phase 0 ticked in PLAN.md |
| `9aeba65` | docs: HANDOFF.md refreshed for the next session |
| `6fd29d1` | spec: tantu-scene Scene and builder (SCENE-SCENE-01..24); PLAN.md tantu-scene item split in two |
| `f01c8a3` | spec: `Entry` size budget of 96 bytes |
| `5fa2047` | test: tantu-scene Scene and builder, stubs + 24 tests (23 failing on `todo!()`) + alloc test + doctest |
| `c6a6f7e` | spec: `Scene::glyphs`/`custom_data` doc matches SCENE-SCENE-11 |
| `8d204be` | impl: tantu-scene Scene and builder; spec Implemented |
| `eca7815` | spec: tantu-scene Renderer trait and resources (SCENE-RES-01..10, SCENE-RENDER-01..03) |
| `ab6e0a0` | test: Renderer trait and resources, stubs + 13 failing tests |
| `24f49df` | impl: Renderer trait and resources; spec Implemented, PLAN.md tantu-scene ticked |
| `6d6e608` | docs: HANDOFF.md for the end of the tantu-scene item |
| `ae77083` | spec: shared `RenderReport` counting (SCENE-RENDER-04..08); PLAN.md render item split in three |
| `4202f9e` | test: shared counting, 5 failing tests |
| `686f7b5` | impl: `RenderReport::for_scene` |
| `da5b5a5` | spec: tantu-render-headless (RENDER-HEADLESS-01..10) |
| `1fdb904` | test: headless renderer, 10 failing tests + doctest |
| `b6e4c08` | test: compare a NaN-holding Scene by Debug output |
| `10bdd22` | impl: tantu-render-headless |
| `52782bf` | spec: tantu-render-soft (RENDER-SOFT-01..26), tiny-skia + png |
| `191e5c9` | test: render-soft, 31 failing tests + doctest |
| `123b868` | spec: device-space coordinate clamping (RENDER-SOFT-24) |
| `33024eb` | impl: tantu-render-soft, five goldens; PLAN.md render item ticked |
| `6e65b53` | chore: code-to-docs skill, .gitignore entries |
| `973ad62` | docs: HANDOFF.md for the end of the render item |
| `181c490` | spec: tantu-platform trait and winit shell; PLAN.md platform item split in two |
| `2ce952b` | test: tantu-platform, 16 failing tests + doctest |
| `f049a73` | impl: tantu-platform types and `FakePlatform` |
| `f025907` | test: tantu-platform-winit, 8 failing conversion tests + opt-in window test |
| `754fd93` | impl: tantu-platform-winit shell; PLAN.md platform item ticked |
| `89f6cba` | docs: HANDOFF.md for the end of the platform item |
| `b5d8997` | chore: MSRV and toolchain 1.87 (for wgpu 30) |
| `adee517` | spec: tantu-render-wgpu (RENDER-WGPU-01..17); PLAN.md demo item |
| `76ddc5c` | test: wgpu renderer, 17 failing tests |
| `af293d6` | spec: wgpu anti-aliasing width and backend selection notes |
| `26c2176` | impl: tantu-render-wgpu |
| `09ad152` | chore: lavapipe and `TANTU_REQUIRE_GPU=1` in Linux CI |
| `d774f96` | spec: scene-window demo (SCENE-WINDOW-01..03) |
| `caa9a2c` | test: scene-window, 3 failing tests |
| `18b09b0` | impl: scene-window demo |
| `0383fe6` | docs: HANDOFF.md for the wgpu renderer and the demo |
| `cbd2141` | docs: HANDOFF.md, paused for the day (CI green, wgpu tests ran on all runners) |
| `00b228b` | chore: `rust-analyzer` in the pinned toolchain's components; HANDOFF.md |
| `776dfd7` | spec: renderer conformance crate and the Phase 1 milestone (RENDER-CONF-01..13); ADR 0008, AGENTS.md row, architecture doc + diagram |
| `49c885b` | spec: RENDER-CONF-01 without 0 × 0 images, RENDER-CONF-09 with fresh image handles |
| `e0e0e9b` | test: renderer conformance, 13 failing tests; goldens moved into the new crate |
| `46dec03` | test: wgpu corner radius over half a side (RENDER-WGPU-08), failing |
| `758c3b3` | fix: wgpu rounded corners with a radius over half a side |
| `2f4bb8d` | impl: renderer conformance crate; Phase 1 milestone met, PLAN.md ticked |
| `dc6302f` | docs: HANDOFF.md for the end of Phase 1 |
| `d73c3ec` | spec: BoxConstraints (LAYOUT-CONS-01..17); ADR 0009, PLAN.md tantu-layout split |
| `c0ef913` | test: BoxConstraints, 17 failing tests + doctest |
| `6085d2d` | impl: BoxConstraints |
| `fbdeebb` | spec: layout tree and protocol (LAYOUT-TREE-01..18) |
| `8d70132` | spec: LAYOUT-TREE-02 follows CORE-ARENA-07 for foreign ids |
| `340b794` | test: layout tree, 19 failing tests |
| `0d499cb` | impl: layout tree and protocol; `tracing` dependency |
| `53854ea` | docs: HANDOFF.md for the layout tree |
| `93d801b` | spec: single-child layouts (LAYOUT-SINGLE-01..15) |
| `986552c` | test: single-child layouts, 15 failing tests |
| `ce5265e` | impl: single-child layouts |
| `5b2922d` | spec: flex layout (LAYOUT-FLEX-01..14) |
| `258497f` | test: flex layout, 14 failing tests |
| `7bb5430` | spec: `LayoutChildren::size` (LAYOUT-TREE-19) |
| `3ddccd9` | test: `LayoutChildren::size`, 1 failing test |
| `28df04f` | impl: `LayoutChildren::size` |
| `0dd3cbf` | test: LAYOUT-FLEX-11 expectation follows LAYOUT-FLEX-06 |
| `8f3b15f` | impl: flex layout; Row-with-Expanded doctest |
| `e6d1616` | spec: stack layout (LAYOUT-STACK-01..08) |
| `dd91212` | test: stack layout, 8 failing tests |
| `512954e` | impl: stack layout |
| `b3d7e28` | spec: wrap layout (LAYOUT-WRAP-01..09) |
| `e5a528d` | test: wrap layout, 9 failing tests |
| `7cdbc63` | impl: wrap layout; PLAN.md `tantu-layout` item ticked |
| `7d2a9c0` | docs: HANDOFF.md for the end of the `tantu-layout` item |
| `201c12b` | spec: TextMeasure, MeasureCache and RenderParagraph (LAYOUT-TEXT-01..10); ADR 0010 |
| `ebde600` | test: text measurement, 10 failing tests |
| `818b633` | impl: TextMeasure, MeasureCache and RenderParagraph |
| `0f6eb86` | spec: layout benchmarks (LAYOUT-BENCH-01..05) |
| `37e8e3a` | test: layout benchmarks, 5 failing tests |
| `94839cb` | impl: layout benchmarks; 10k-node full layout in 635 µs |
| `2a9c3a4` | docs: AGENTS.md (every crate may depend on tantu-core); HANDOFF.md |
| `64cd972` | spec: view tree (VIEW-TREE-01..11); ADR 0011, PLAN.md tantu-view split |
| `63e8e09` | test: view tree, 11 failing tests |
| `db138c8` | impl: view tree |
| `314cb27` | docs: HANDOFF.md for the view tree |
| `45f8950` | spec: view paint (VIEW-PAINT-01..06) |
| `e13d9f7` | test: view paint, 6 failing tests |
| `76666ea` | test: VIEW-PAINT-02 offsets follow the column's centered cross alignment |
| `109e2ed` | impl: view paint |
| `b9cf9ef` | docs: HANDOFF.md for view paint |
| `829fbc2` | spec: reactive props and frames (VIEW-FRAME-01..08) |
| `df47794` | test: reactive props and frames, 8 failing tests |
| `27d89ed` | spec: `Paint` is `Any` (for `ElementMut` paint downcasts) |
| `dcc0ef5` | impl: reactive props and frames |
| `d23eade` | docs: HANDOFF.md for reactive props and frames |
| `d19a126` | spec: dynamic content (VIEW-DYN-01..07) |
| `6d4f357` | test: dynamic content, 7 failing tests |
| `c732122` | impl: dynamic content |
| `0c06a4b` | docs: HANDOFF.md for dynamic content |
| `57f183e` | spec: LayoutBuilder (VIEW-LB-01..06) |
| `f818a3c` | test: LayoutBuilder, 7 failing tests |
| `fcd06c4` | test: VIEW-LB-05 round limit with 20 nested builders |
| `291923e` | impl: LayoutBuilder; PLAN.md `tantu-view` item ticked |
| `c7a43dd` | docs: HANDOFF.md for the end of the `tantu-view` item |
| `533335a` | chore: MSRV and toolchain 1.88 (for parley) |
| `5e54abb` | spec: text system (TEXT-SYS-01..09); AGENTS.md `tantu-text` may use `layout` |
| `b35330c` | test: text system, 9 failing tests; Liberation Sans test font |
| `dd60c6d` | impl: text system over parley |
| `ab86cee` | docs: HANDOFF.md for the text system (CI red on Linux: fontconfig) |
| `73999ee` | spec: text in views (VIEW-TEXT-01..05); paint and frame take a text context |
| `cd9d06b` | spec: `PaintCx::paint_text` |
| `c5d5a13` | test: text in views, 5 failing tests |
| `a19b609` | fix: load fontconfig at run time on Linux (fontique `fontconfig-dlopen`) |
| `50a80c8` | impl: text in views |
| `af91790` | docs: HANDOFF.md for text in views and the fontconfig fix |
| `88afc14` | spec: glyph rasterizer (TEXT-RASTER-01..04); PLAN.md glyph item split |
| `6582f9c` | test: glyph rasterizer, 4 failing tests; swash dependency |
| `74ac56f` | impl: glyph rasterizer |
| `1612df7` | docs: HANDOFF.md for the glyph rasterizer |
| `ce8eaa6` | spec: glyph runs in tantu-render-soft (RENDER-SOFT-27, -28); TEXT-RASTER-05 |
| `f1e73ed` | test: glyph runs in render-soft, readable fonts; 3 failing tests |
| `fc17fee` | impl: glyph runs in tantu-render-soft; `GlyphRasterizer::readable` |
| `d8de131` | docs: HANDOFF.md for text in the software renderer |
| `c478d34` | spec: glyph runs in tantu-render-wgpu (RENDER-WGPU-18, -19) |
| `b95b516` | test: glyph runs in render-wgpu, 2 failing tests |
| `49ebfa7` | impl: glyph runs in tantu-render-wgpu with a glyph atlas |
| `d5d987d` | docs: HANDOFF.md for text in the wgpu renderer |
| `aaf28fe` | spec: a text reference Scene (RENDER-CONF-14); CONF-09 allows fresh font handles |
| `9ef307a` | test: text reference Scene, 2 failing tests |
| `a0afa0c` | test: RENDER-CONF-08's unknown-name examples no longer include `text` |
| `c6d7a2f` | impl: text reference Scene and golden; PLAN.md glyph item ticked |
| `b2cf088` | docs: HANDOFF.md for the text reference Scene |
| `f387d8b` | docs: draft event-dispatch spec for review |
| `58dd2b1` | docs: HANDOFF.md, waiting on the event-dispatch review |
| `19b77d9` | spec: event dispatch (VIEW-EVENT-01..06) |
| `1ad5e1b` | test: event dispatch, stubs + 7 failing tests |
| `d1b19b7` | impl: event dispatch in tantu-view |
| `038eec0` | docs: HANDOFF.md for event dispatch |
| `42db279` | docs: draft facade specs for review; PLAN.md facade item split in five |
| `e45d8a9` | docs: HANDOFF.md, waiting on the facade spec review |
| `63a53a5` | spec: shared text styles (TEXT-STYLES-01..04, VIEW-STYLES-01) |
| `72d703b` | test: shared text styles, stubs + 5 failing tests |
| `5c773c7` | impl: shared text styles |
| `b08c85e` | spec: layout widgets (WIDGETS-LAYOUT-01..06) |
| `678ad21` | test: layout widgets, stubs + 7 failing tests |
| `dcdcb3f` | impl: layout widgets |
| `d109e27` | spec: Text and Button (WIDGETS-TEXT, WIDGETS-BUTTON, VIEW-EVENT-07) |
| `36c5397` | test: Text and Button, stubs + 7 failing tests |
| `58edd71` | impl: Text and Button |
| `e6354c5` | docs: HANDOFF.md for the widgets |
| `8e78e6b` | spec: the tantu facade and app runner (FACADE-APP-01..09) |
| `8936752` | test: the tantu facade, stubs + 9 failing tests |
| `3dca84a` | test: FACADE-APP-03 finds the button with a transform stack |
| `59303ae` | impl: the tantu facade and app runner |
| `af04a04` | chore: CI tests the facade without default features |
| `a999bf2` | spec: examples/counter (COUNTER-01..02) |
| `b0d9eb4` | test: examples/counter, stub + 2 failing tests |
| `e0eea67` | impl: examples/counter is the AGENTS.md snippet |
| `5a6052b` | docs: HANDOFF.md for the facade and the counter |
| `1f1ac46` | docs: draft WidgetTester spec for review |
| `3bcfa50` | docs: HANDOFF.md, waiting on the WidgetTester review |
| `cf760f3` | spec: WidgetTester (TEST-WT-01..06, VIEW-KEY-01) |
| `e6ce21e` | test: WidgetTester and Keyed, stubs + 8 failing tests |
| `a90a104` | test: TEST-WT-06 stops after writing the golden in update mode |
| `869a795` | impl: WidgetTester and Keyed |
| `43a00ab` | docs: HANDOFF.md for WidgetTester |
| `c4aad84` | docs: draft layout-demo spec for review |
| `69fa90d` | spec: layout demo (LAYOUT-DEMO-01..04) |
| `148c374` | test: layout demo, stub + 4 failing tests |
| `0dd28f5` | impl: layout demo |
| `2f8e370` | spec: windows paint a background color (FACADE-APP-10) |
| `d8da396` | test: windows paint a background, failing |
| `6a3e5b0` | fix: windows paint their background color |
| `548dc60` | docs: HANDOFF.md for the layout demo and the background fix |
| `af7b73c` | docs: Phase 2 milestone ticked (user checked Windows and macOS) |
| `893bfae` | docs: draft bidi and font fallback spec for review; PLAN.md sub-item |
| `6247bd6` | spec: bidi and font fallback (TEXT-SCRIPT-01..04) |
| `c3e4fb5` | test: bidi and font fallback, 1 failing test |
| `aa4809b` | fix: per-character font fallback through every registered family; Phase 2 done |
| `0fe42c8` | docs: HANDOFF.md for the end of Phase 2 |
| `6c0f861` | docs: draft focus spec for review; PLAN.md Phase 3 focus item split in three |
| `40c84a8` | spec: keyboard events and focus (VIEW-FOCUS-01..07, FACADE-APP-11, TEST-WT-07) |
| `245319a` | test: keyboard events and focus, stubs + 9 failing tests |
| `ea9f69a` | test: VIEW-FOCUS-07 expects the root's handlers to remain |
| `d384d4a` | test: focus fixture registers root key handlers from the top view |
| `3cd7918` | impl: keyboard events and focus |
| `16dd666` | docs: HANDOFF.md for keyboard events and focus |
| `98d74db` | docs: draft shortcuts spec for review |
| `89f861e` | spec: shortcuts and commands (VIEW-SHORT-01..06) |
| `6f2fa3e` | test: shortcuts and commands, stubs + 6 failing tests |
| `55560ee` | test: shortcuts fixture keeps the field's own key |
| `c349569` | impl: shortcuts and commands |
| `e27fbea` | docs: HANDOFF.md for shortcuts and commands |
| `6a0018b` | docs: draft Button keyboard spec for review |
| `b91b405` | spec: Button keyboard activation and focus indicator (WIDGETS-BUTTON-05..07, VIEW-FOCUS-08) |
| `a883753` | test: Button keyboard activation and focus indicator, 4 failing tests |
| `f54d9a7` | test: WIDGETS-BUTTON-06 counts the ignored repeat that bubbles on |
| `a9094bf` | impl: Button keyboard activation and focus indicator |
| `d410de0` | docs: HANDOFF.md for Button keyboard activation |
| `2f04b5e` | docs: draft overlay spec for review |
| `bf722ec` | spec: overlay and anchored positioning (VIEW-OVERLAY-01..07) |
| `c8e8cdf` | test: overlay and anchored positioning, stubs + 7 failing tests |
| `e58b3d5` | impl: overlay and anchored positioning |
| `f883007` | docs: HANDOFF.md for the overlay |
| `f0c975e` | docs: PLAN.md widget item split; draft Tooltip spec for review |
| `29487fd` | spec: Tooltip (WIDGETS-TOOLTIP-01..06, VIEW-FOCUS-09) |
| `341acce` | test: Tooltip and focus within, stubs + 7 failing tests |
| `ed76c10` | impl: Tooltip and focus within |
| `3aa5372` | docs: HANDOFF.md, paused (Tooltip done) |
| `f90a4ed` | docs: draft Divider and Slider specs for review; PLAN.md item split in two |
| `14163c2` | spec: Divider and VerticalDivider (WIDGETS-DIVIDER-01..04); RenderLimitedBox (LAYOUT-SINGLE-16), LimitedBox (WIDGETS-LAYOUT-07) |
| `2bd1ad8` | test: Divider, VerticalDivider, RenderLimitedBox and LimitedBox, stubs + 6 failing tests |
| `fece7dc` | spec: LAYOUT-TREE-13 holds for a boundary cleaned by an ancestor's pass |
| `3e63827` | test: a boundary cleaned by an ancestor's pass is queued again, failing |
| `96a932b` | fix: dirty boundaries leave the queue when a pass handles them |
| `6dfb402` | impl: Divider and VerticalDivider, RenderLimitedBox and LimitedBox; divider golden |
| `8b879cb` | docs: HANDOFF.md for the Divider |
| `5ace032` | spec: Slider (WIDGETS-SLIDER-01..08) and WidgetTester::drag (TEST-WT-08) |
| `aa62f9a` | test: Slider and WidgetTester::drag, stubs + 9 failing tests |
| `54428be` | spec: the Slider's outer element holds its handlers, focus and paint |
| `377570f` | test: TEST-WT-08's recorder ignores the hover enter after the release |
| `b04a955` | impl: Slider and WidgetTester::drag; slider golden |
| `50f567f` | docs: HANDOFF.md for the Slider |
| `ddf600a` | spec: Checkbox, Radio and Switch (WIDGETS-TOGGLE-01..09) |
| `c78fb2d` | test: Checkbox, Radio and Switch, stubs + 9 failing tests |
| `2001951` | test: toggle tests read the toggle's own entries and compare sizes (the column centers it) |
| `b63ed0e` | impl: Checkbox, Radio and Switch; three goldens |
| `fa91fb4` | docs: HANDOFF.md for the toggles |
| `916fd49` | spec: Icon and IconButton (WIDGETS-ICON-01..04); TextStyles::ensure_font (TEXT-STYLES-05, VIEW-STYLES-02) |
| `a554d35` | test: Icon, IconButton and the font queue, stubs + 5 failing tests; Material Icons font and Icons table |
| `501226d` | spec: an Icon's family and font come from its first value (WIDGETS-ICON-03) |
| `ce84ffa` | impl: Icon and IconButton, the font queue in TextStyles; icon goldens |
| `ae06e43` | docs: HANDOFF.md for Icon and IconButton |
| `630f3ae` | spec: Image (WIDGETS-IMAGE-01..05), RenderImage (LAYOUT-IMAGE-01..02, LAYOUT-CONS-18), Resources::intern_image (SCENE-RES-11), PaintCx::image_id (VIEW-TEXT-06) |
| `f0fba6a` | test: Image, RenderImage, intern_image and image_id, stubs + 11 failing tests |
| `83fd47b` | impl: Image and decode_png, RenderImage, Resources::intern_image, PaintCx::image_id; image golden |
| `f951983` | docs: HANDOFF.md for Image |
| `61304f7` | spec: RichText and TextSpan (WIDGETS-RICHTEXT-01..03); style spans in measuring and painting (LAYOUT-TEXT-11..12, TEXT-SYS-10..11, VIEW-TEXT-07) |
| `e61beb3` | test: RichText, TextSpan and style spans, stubs + 8 failing tests |
| `503f051` | spec: BuildCx::text_styles (VIEW-STYLES-03), for reactive spans |
| `7b27a42` | test: BuildCx::text_styles, stub + 1 failing test |
| `8330414` | test: WIDGETS-RICHTEXT-02 expects the bigger span as its own run |
| `97502d4` | impl: RichText and TextSpan; style spans through measuring, the text system (parley ranges and brushes) and painting; rich-text golden |
| `5a266d2` | docs: HANDOFF.md for RichText |
| `83e9521` | spec: text editing model (WIDGETS-EDIT-01..08); PLAN.md TextField item split in three |
| `1c0bcf7` | spec: WIDGETS-EDIT-07, a whitespace grapheme joins the coalescing group and ends it |
| `4d2ee26` | test: text editing model, stubs + 8 failing tests |
| `661ba04` | test: WIDGETS-EDIT-08 expects redo to restore the moved caret |
| `0b04547` | impl: text editing model (EditingValue, TextEditingController with undo and coalescing) |
| `fe9f690` | docs: HANDOFF.md for the text editing model |
| `441bec9` | spec: TextField widget (WIDGETS-TEXTFIELD-01..06), TextGeometry (LAYOUT-TEXT-13, TEXT-SYS-12, VIEW-TEXT-08), WidgetTester::enter_text (TEST-WT-09) |
| `4d3e95c` | test: TextField, TextGeometry, geometry queries and enter_text, stubs + 9 failing tests |
| `6e0d221` | test: TextField tests compare paint in the editor's coordinates and give Tab a next element |
| `3fe08e2` | spec: the TextField's outer element holds its focus, handlers and outline |
| `f1664ce` | impl: TextField widget, TextGeometry and its queries, TextSystem::geometry, PaintCx::text_geometry, WidgetTester::enter_text; text-field golden |
| `219157b` | docs: HANDOFF.md for the TextField widget |
| `a7f25e6` | docs: draft TextField IME spec for review |
| `c925aff` | docs: HANDOFF.md, paused at the IME draft |
| `a7f25e6` | docs: draft TextField IME spec for review |
| `c925aff` | docs: HANDOFF.md, paused at the IME draft |
| `55cb337` | spec: TextField IME composition (PLATFORM-IME-01, PLATFORM-FAKE-11, PLATFORM-WINIT-13, VIEW-IME-01..02, FACADE-APP-12, WIDGETS-EDIT-09, WIDGETS-TEXTFIELD-07..08, TEST-WT-10) |
| `421af9f` | spec: VIEW-IME-02 uses an IME area provider registered at build time |
| `23ee41d` | test: TextField IME composition, stubs + 11 failing tests |
| `a0668cc` | impl: TextField IME composition: platform IME events and context calls, winit conversion, view dispatch and IME area, runner sync, compose/commit edits, composing underline, WidgetTester::ime |
| `981277b` | docs: README, how to use Tantu in an app (git dependency, a hello app, what works today) |
| `a06a919` | docs: HANDOFF.md for IME and the README |
| `9b28f44` | spec: RenderViewport (LAYOUT-VIEWPORT-01..02) and ScrollView (WIDGETS-SCROLL-01..05, TEST-WT-11); PLAN.md scroll item split |
| `48a56f4` | test: RenderViewport, ScrollView and WidgetTester::scroll, stubs + 8 failing tests |
| `62fe08e` | spec: paint runs with the runtime current (VIEW-PAINT-07) |
| `1c0d25a` | test: a Paint reads and writes signals (VIEW-PAINT-07), failing |
| `6c3c1a4` | test: WIDGETS-SCROLL-05 content tall enough for the 400 px offset |
| `fa0f963` | impl: RenderViewport, ScrollView with wheel scrolling and a draggable scrollbar, WidgetTester::scroll; paint runs with the runtime current |
| `518e412` | docs: HANDOFF.md for ScrollView |
| `03d30b0` | spec: RenderListContent (LAYOUT-LIST-01..02) and ListView::builder (WIDGETS-LIST-01..03); PLAN.md item split |
| `54a96b2` | spec: WIDGETS-LIST-02 example count at offset 0 is 6 |
| `0f41423` | test: RenderListContent and ListView, stubs + 5 failing tests |
| `ff0f989` | impl: RenderListContent and ListView::builder (fixed-extent virtualization over the viewport) |
| `5929626` | docs: HANDOFF.md for ListView |
| `5e946cd` | spec: the widget gallery example (GALLERY-01..04) |
| `c29c985` | test: the gallery example, stub + 4 failing tests |
| `9100315` | impl: the widget gallery example with two goldens; README points at it |
| `437cd8f` | docs: HANDOFF.md for the gallery |
| `fa0cff3` | spec: single-line TextField caret following (WIDGETS-TEXTFIELD-09) |
| `39c612a` | test: TextField caret following (WIDGETS-TEXTFIELD-09), failing |
| `8af9726` | test: WIDGETS-TEXTFIELD-09 checks the wrapped text in the multi-line case |
| `fcd37bf` | impl: single-line TextField caret following (content shift in a transform scope) |
| `22d919b` | docs: HANDOFF.md for caret following |
| `6e6c652` | spec: inherited values (VIEW-INHERIT-01..03), the groundwork for themes |
| `12d8165` | test: inherited values, stubs + 3 failing tests |
| `e568355` | test: VIEW-INHERIT-02's leaf provides on its parent |
| `f138bbd` | impl: inherited values (BuildCx::provide/inherit, Provide, ViewTree::inherited_on) |
| `5791724` | docs: HANDOFF.md for inherited values |
| `563b0f7` | docs: draft theme spec for review (proposes a dependency-table change) |
| `ddd4190` | spec: ScrollView keyboard scrolling (WIDGETS-SCROLL-06) |
| `6f35fe5` | test: ScrollView keyboard scrolling (WIDGETS-SCROLL-06), failing |
| `6eb1958` | impl: ScrollView keyboard scrolling (arrows, PageUp/Down, Home/End on a focused view) |
| `cfb3d60` | docs: HANDOFF.md for keyboard scrolling and the theme draft |
| `afa673e` | spec: theme (THEME-01..03, WIDGETS-THEME-01..04, FACADE-APP-13, TEST-WT-12, VIEW-TREE-12, GALLERY-05); ADR 0012, AGENTS.md table, architecture doc and diagram |
| `8d3c0f1` | test: theme, stubs + 11 failing tests |
| `09863bf` | spec: WIDGETS-THEME-03 allows content taller than the minimum; goldens render over the theme's surface |
| `121f8ff` | impl: theme: tokens and default themes, Builder, widgets reading the theme, runner and tester providing it, goldens over the surface, the gallery's dark-mode switch; PLAN.md ticked |
| `1769a69` | docs: general-purpose framing (README, AGENTS.md, architecture), CLAUDE.md skill note, HANDOFF.md cleanup |
| `4e58571` | docs: draft timers and tickers spec for review; PLAN.md animation item split in three |
| `a44d2de` | spec: timers and tickers (REACTIVE-TIME-01..05, PLATFORM-TIME-01, PLATFORM-FAKE-12, PLATFORM-WINIT-14, VIEW-TIME-01, FACADE-APP-14, TEST-WT-13, WIDGETS-TOOLTIP-07) |
| `ebbc95d` | test: timers and tickers, stubs + 11 failing tests |
| `62af943` | impl: timers and tickers: the runtime's clock, platform now/wake_at, tree and tester forwarding, the runner's scheduling, the tooltip's show delay |
| `53cdbed` | docs: HANDOFF.md for timers and tickers |
| `612d9dd` | docs: draft animation spec for review |
| `e29b27a` | spec: animation (VIEW-ANIM-01..07, GALLERY-06) |
| `3de03ba` | test: animation, stubs + 8 failing tests |
| `5bd2f91` | spec: VIEW-ANIM-08, control methods never subscribe their caller |
| `3423d11` | test: VIEW-ANIM-08, a controller inside a Dyn builds once |
| `f3911fd` | spec: VIEW-ANIM-08 covers animated()'s first read |
| `bb26bce` | test: VIEW-ANIM-08, an animated prop inside a Dyn doesn't rebuild it |
| `633c536` | impl: animation: curves, Lerp/Tween, AnimationController, Animation and animated(); the gallery's Animation section |
| `742be89` | docs: HANDOFF.md for the animation controller |
| `9b10155` | docs: draft transitions spec for review |
| `b84aa22` | spec: transitions (WIDGETS-OPACITY-01..02, WIDGETS-SWITCHER-01..03, WIDGETS-TEXTFIELD-10..11, WIDGETS-SCROLL-07..08, GALLERY-07) |
| `a2b5398` | test: transitions, stubs + 11 failing tests |
| `872b5d7` | impl: transitions: Opacity, AnimatedSwitcher, caret blink, double-click, smooth wheel, animate_to; the gallery's switcher |
| `6c82565` | docs: HANDOFF.md for the transitions |
| `7065d41` | docs: draft ListView extents, separators and keys spec for review |
| `604e01d` | spec: ListView variable extents, separators and keyboard navigation (LAYOUT-LIST-03, WIDGETS-LIST-04..06, GALLERY-08) |
| `c79b3cc` | test: ListView variable extents, separators and keys, stubs + 5 failing tests |
| `cf8d447` | impl: ListView extent table, separators, selection and keys; the gallery's contacts list |
| `196781e` | docs: HANDOFF.md for the ListView leftovers |
| `9cf4076` | docs: draft accessibility specs and ADR 0013 for review; PLAN.md a11y item split in two |
| `71102b7` | spec: semantics and the AccessKit tree (VIEW-SEM-01..03, A11Y-TREE-01..04, WIDGETS-SEM-01..02, TEST-WT-14, GALLERY-09); ADR 0013 accepted, AGENTS.md rows and dependency rule, architecture doc and diagram |
| `c11b5ee` | spec: VIEW-SEM-03 routes SetValue and ScrollIntoView to bubbling on_action handlers |
| `86eff45` | test: semantics and the AccessKit tree, stubs + 12 failing tests |
| `ade8e36` | spec: on_action handlers take an ActionCx |
| `6d8d2f5` | test: VIEW-SEM-03 handlers take an ActionCx (still failing) |
| `69713ca` | spec: VIEW-SEM-03 accepts ScrollIntoView on any semantic element |
| `1f441bd` | impl: semantics on elements, the AccessKit tree in tantu-a11y, WidgetTester::a11y_tree and perform_action, every widget annotated |
| `1c7a8ab` | spec: accessibility through the platform (PLATFORM-A11Y-01, PLATFORM-FAKE-13, PLATFORM-WINIT-15, FACADE-APP-15) |
| `1d4ded5` | test: accessibility through the platform, stubs + 3 failing tests |
| `798032d` | impl: accessibility through the platform: FakePlatform recording, the accesskit_winit adapter per window, the runner sending trees and routing actions; PLAN.md tantu-a11y ticked |
| `3e0b2ed` | docs: HANDOFF.md for accessibility |
| `9f8111f` | spec: focus scopes and scrolling into view (VIEW-REVEAL-01..03, VIEW-SCOPE-01..04, WIDGETS-SCROLL-09, WIDGETS-FOCUSSCOPE-01, TEST-WT-15); VIEW-SEM-03 amended |
| `aa5bf32` | test: focus scopes and scrolling into view, stubs + 13 failing tests |
| `709425d` | spec: WIDGETS-SCROLL-09 takes the extents from the last layout (a culled view still reveals) |
| `9f451a4` | test: focus-scope fixture and expectations follow VIEW-SCOPE-02/03 and VIEW-REVEAL-03 |
| `202a8d4` | impl: ensure_visible, scoped traversal, focus_into, the ScrollView's reveal, FocusScope, WidgetTester::ensure_visible; Phase 3 ticked |
| `3faa2c5` | docs: HANDOFF.md for focus scopes; Phase 3 done |
| `80b650f` | test: WIDGETS-TEXTFIELD-05 presses the platform's primary modifier (fixes CI on macOS) |
| `e81504e` | docs: HANDOFF.md, the macOS CI fix |
| `94c2b74` | chore: rust-analyzer builds in its own target directory (`rust-analyzer.toml`) |
| `be5605a` | docs: draft DataGrid part 1 specs for review; PLAN.md DataGrid item split in seven |
| `557c9fc` | spec: DataGrid part 1: grid body layout (LAYOUT-GRID-01..04) and the widget (WIDGETS-GRID-01..08, GALLERY-10); roles Grid, ColumnHeader and Cell |
| `4b056e1` | test: DataGrid part 1, stubs + 13 failing tests |
| `0524bce` | test: grid tests pump a second frame after construction |
| `b0270d5` | test: GALLERY-10 lets the wheel animation finish |
| `3103820` | test: LAYOUT-GRID-03 checks the moved cell's offset |
| `c5c7b25` | test: WIDGETS-GRID-03 and -04 read cells that exist |
| `903f3cf` | test: WIDGETS-GRID-03's builder asks for one unwrapped line |
| `b73b950` | test: WIDGETS-GRID-03 checks the clip, not the paragraph's constrained rect |
| `074ff46` | test: the GridScroll step dispatches the wheel at a cached position (the tester's lookup hid the frame's cost) |
| `ae4575f` | impl: DataGrid part 1: RenderGridBody, CellValue/DataSource/FnSource/GridColumn/DataGrid, roles, the gallery section, the benchmark at 1.30 ms per step |
| `935cf25` | chore: drop rust-analyzer from the pinned toolchain's components |
| `7db8aac` | docs: HANDOFF.md for DataGrid part 1; rust-analyzer removed |
| `90eea5c` | spec: DataGrid part 2, frozen columns (WIDGETS-GRID-09; GALLERY-10 amended) |
| `875ffe4` | test: DataGrid frozen columns and the gallery's frozen Id column, 2 failing tests |
| `2d9d899` | test: WIDGETS-GRID-09 counts painted frozen rows; GALLERY-10 checks Name moved left |
| `9b9bb52` | impl: DataGrid frozen columns; the gallery freezes its Id column; PLAN.md part 2 ticked |
| `cb28bed` | docs: HANDOFF.md for DataGrid part 2 |
| `0da4197` | docs: draft DataGrid part 3 (sorting and filtering) for review |
| `99bfded` | docs: the part 3 draft as its own Draft spec (the coverage check reads a file's status) |
| `634165e` | spec: DataGrid part 3, sorting and filtering (WIDGETS-GRID-10..12, GALLERY-11) |
| `fdd69aa` | test: DataGrid sorting and filtering, stubs + 4 failing tests |
| `bec8fdb` | spec: GALLERY-11's example taps the City header |
| `6d40e59` | test: WIDGETS-GRID-11 names its columns Key and Value; GALLERY-11 taps City |
| `82cb7e3` | impl: DataGrid sorting and filtering: sort state and header presses, the chevron, client_sort over a row map, RowFilter, source rows for builders; the gallery's sortable headers; PLAN.md part 3 ticked |
| `f54a5cf` | docs: HANDOFF.md for DataGrid part 3 |
| `8ac3175` | docs: draft kitchen-sink spec for review; PLAN.md item |
| `d14fd15` | spec: kitchen sink (GALLERY-12..14) |
| `f107208` | spec: GALLERY-14's end golden is reached with the End key |
| `616a2fa` | test: kitchen sink, the SINK_CARDS inventory + 3 failing tests |
| `4bdfda5` | spec: GALLERY-13 focuses the focus card's button with WidgetTester::focus |
| `eadfdfa` | test: GALLERY-13 focuses the focus card's button with the tester |
| `aa98d04` | spec: kitchen-sink card keys never equal a sample key |
| `f971964` | test: kitchen-sink inventory key sliders |
| `b647d47` | impl: the gallery's Kitchen sink section: twelve cards, SINK_CARDS, two goldens; PLAN.md ticked |
| `37be05d` | test: GALLERY-14 taps the typography card |
| `3cab8f5` | test: GALLERY-14 checks the page reached its end |
| `f44b178` | test: GALLERY-14 taps the Toggles title near the top; end golden regenerated |
| `495bf94` | docs: HANDOFF.md for the kitchen sink |
| `452f0f7` | docs: draft DataGrid part 4 (column resize and reorder) for review |
| `066d5e6` | spec: DataGrid part 4, column resize and reorder (WIDGETS-GRID-13..15, GALLERY-15); WIDGETS-GRID-10 sorts on the click |
| `56286c9` | spec: WIDGETS-GRID-13's handle lies inside the column it resizes; GALLERY-15 drags City 200 px |
| `9c0a401` | spec: WIDGETS-GRID-14's held header uses surface_container_highest |
| `93e7eb3` | test: DataGrid column resize and reorder, stubs + 4 failing tests |
| `2966a07` | test: WIDGETS-GRID-14's main grid gets a 600 px window |
| `4ef964f` | impl: DataGrid column resize and reorder; the gallery's echoes; PLAN.md part 4 ticked |
| `8c9c477` | docs: HANDOFF.md for DataGrid part 4 (decision 74) |
| `579e046` | docs: draft DataGrid part 5 selection and keyboard navigation spec for review; PLAN.md link and HANDOFF.md resume point |
| `56456fa` | spec: DataGrid selection, navigation, table semantics and pointer modifiers |
| `e81f109` | test: selection/input/a11y/gallery tests with compiling stubs; the missing behaviors fail |
| `41c3cd3` | spec: selection paint uses existing surface and primary tokens |
| `bcfdfd0` | test: selection tint is absent from the scene |
| `8559080` | spec: buffered-cell reveal accepts descendants |
| `d6e998d` | test: mapped sorting/filtering, controller disposal, header sorting and failing descendant reveal |
| `583b5ed` | spec: selection controller Default signature |
| `8de5d10` | impl: DataGrid part 5 selection/navigation/reveal, pointer modifiers and table semantics; gallery controls and goldens; checks pass, PLAN.md ticked and HANDOFF.md current |
| `1a833eb` | spec: DataGrid part 6 cell editors agreed; PLAN.md spec link and HANDOFF.md resume point |
| `cfcc8aa` | test: cell-editor API stubs, 12 failing widget tests and failing GALLERY-17; missing editors/default setter/status UI confirmed |
| `a3205fb` | spec: BuildCx::focus integration amendment, VIEW-FOCUS-10 (review); required for agreed editor entry/restoration |
| `d080eff` | test: BuildCx::focus stub fails the registered focusable target assertion; invalid-target and handler checks compile |
| `ca36dc8` | test: editor blur fixture explicitly moves focus (Button clicks do not request focus); Tab and pointer entry remain separately exercised |
| `d0f1332` | test: inclusive 500 ms double-click boundary and unchanged-value builder revision fail; additional frozen/nonfinite/stale-submit regressions |
| `aa2574f` | impl: typed cell editors, BuildCx::focus, local refresh, cancellation and errors; sparse editable gallery and goldens; all checks pass, PLAN.md ticked and HANDOFF.md current |
| `2649063` | spec: DataGrid part 7 stress example agreed; kitchen-sink GALLERY-18 composition amendment, PLAN.md and HANDOFF.md |
| `46b7c41` | test: seven stress tests and two kitchen-sink GALLERY-18 tests with compiling stubs; missing source/workload/cadence/status behavior confirmed |
| `2900d3c` | test: measure header/body cell centers correctly (text is centered in 36/32 px cells) |
| `9d78f30` | impl: bounded stress app/cadence stats, kitchen-sink grid refresh, goldens, README and architecture diagram; all checks pass, PLAN.md ticked and HANDOFF.md current |
| `3c7da2f` | docs: record the user's local-only performance testing preference; GitHub CI has no benchmark or native stress-app run |
| `714e70d` | spec: overlay portal inheritance agreed, ADR 0014, tooltip target-theme and GALLERY-19 amendments; architecture and PLAN.md current |
| `2592da3` | test: VIEW-OVERLAY-08..10, tooltip target-theme and GALLERY-19; all five new tests compile and fail for missing context/demo behavior |
| `e6244e8` | spec: place the kitchen-sink popup beside compact controls so feedback stays readable |
| `0cb8cff` | test: popup-demo placement assertion fails for the old below-target placement |
| `c37b814` | impl: overlay inheritance, tooltip context lookup and local-theme popup demo; goldens/docs/PLAN.md/HANDOFF.md current; all checks pass |

| `2657047` | docs: draft TreeView source/state/navigation/virtualization/semantics/demo proposals for review; split PLAN.md enterprise widget items and update HANDOFF.md |

| `dce57a4` | spec: agree TreeView on the user's implementation request, including the kitchen-sink example |

| `61e7587` | test: TreeView API/semantic stubs and failing widget/a11y/gallery regressions; no implementation yet |
| `2c77f10` | spec: modified scrolling keys pass through to app shortcuts (WIDGETS-SCROLL amendment) |
| `f27437b` | test: modified scrolling keys leave the offset unchanged, failing |
| `09b3dca` | test: settle tree viewport layout and release secondary pointer capture |
| `9c1939a` | test: allow both partially visible tree rows in the viewport bound |
| `d6fe934` | test: collapsing Workspace preserves its descendant expansion state |
| `3c05408` | test: tree hover paint follows pointer and theme changes |
| `5a49e27` | test: unchanged tree model notifications do not enumerate |
| `6f54435` | docs: gallery, kitchen-sink and a11y specs point at TreeView's GALLERY-20/21, VIEW-SEM-04, A11Y-TREE-05 |
| `255b203` | impl: TreeView (source, expanded preorder index, virtualized rows, selection/expansion/activation, keys, tree semantics with Expand/Collapse), ScrollView ignores modified keys; gallery section, kitchen-sink card, goldens; PLAN.md ticked |
| `92abf26` | docs: draft Offstage and TabView specs for review; PLAN.md TabView item split in two |
| `8cab82e` | spec: Offstage, retained but hidden subtrees (VIEW-OFFSTAGE-01..06, A11Y-TREE-06, WIDGETS-OFFSTAGE-01) |
| `d909ae9` | test: Offstage, stubs + 8 failing tests |
| `698f747` | test: VIEW-OFFSTAGE-02 counts the column's layout children |
| `7685e63` | impl: Offstage flag through layout, paint, hit-test, focus, actions, overlays and a11y; `Offstage` widget; PLAN.md ticked |
| `bd1169d` | spec: TabBar, TabBarView and TabView agreed (WIDGETS-TAB-01..10, A11Y-TREE-07, GALLERY-22..23) |
| `cba4a13` | test: TabBar, TabBarView and TabView, stubs + 14 failing tests |
| `e3b02dd` | test: TabView tests copy the Copy text controller (clippy) |
| `0e17195` | impl: TabBar, TabBarView and TabView (fixed/scrollable bars, lazy kept pages, keys, tab semantics); gallery Tabs section and kitchen-sink card, goldens; PLAN.md TabView ticked |
| `555dc75` | docs: draft SplitView specs for review (cursor icons through the platform; RenderSplit and SplitView); PLAN.md item split in two |
| `c23ac3f` | spec: cursor icons through the platform agreed (PLATFORM-CURSOR-01, PLATFORM-FAKE-14, PLATFORM-WINIT-16, VIEW-EVENT-09, FACADE-APP-17, TEST-WT-17) |
| `bedc652` | test: cursor icons through the platform, stubs + 8 failing tests |
| `9ce777b` | impl: cursor icons through the platform (set_cursor, fake/winit shells, capture keeps the cursor, runner sync, WidgetTester::cursor); PLAN.md part 1 ticked |
| `fa12617` | spec: RenderSplit and SplitView agreed (LAYOUT-SPLIT-01..05, WIDGETS-SPLIT-01..08, A11Y-TREE-08, GALLERY-24..25); grid resize-handle cursor (WIDGETS-GRID-29) |
| `4e1d07b` | spec: RenderSplit keeps its pane count (panes()) and defines odd gap and handle values |
| `2526038` | spec: Finder::semantics_label (TEST-WT-18); GALLERY-22/23 counts follow GALLERY-24/25 |
| `47965ac` | spec: TEST-WT-18 matches Semantics::name |
| `42772c5` | test: RenderSplit, SplitView, splitter role, grid handle cursor and semantics-label finder, stubs + 21 failing tests |
| `7e02088` | spec: GALLERY-24's Folders minimum is 160 px; GALLERY-25's labels and echo |
| `fda6c46` | impl: RenderSplit and SplitView (fractions, minimums, collapsing, drag and keys, splitter semantics), grid handle cursor, Finder::semantics_label; gallery Split view section and kitchen-sink card, goldens; README; PLAN.md SplitView ticked |
| `2be1a53` | docs: draft the dock layout model spec (docking part 1) for review; PLAN.md docking item split in three |
| `de7b6d0` | spec: dock layout model agreed (WIDGETS-DOCK-01..12) |
| `9312ac6` | spec: dock layout equality compares fractions within 1e-5; exact load error strings; save's line ending |
| `a855c96` | test: dock layout model, stubs + 12 failing tests |
| `95fb454` | impl: dock layout model (normalized tree, ids, operations, text format); PLAN.md part 1 ticked |
| `ac9ecd7` | docs: draft the DockArea spec (docking part 2) for review |
| `402dcce` | spec: DockArea agreed (LAYOUT-DOCK-01..05, WIDGETS-DOCKAREA-01..09, GALLERY-26..27) |
| `1992215` | spec: DockSlot names stable group, panel and split keys, and a Placeholder slot |
| `41c2f2a` | spec: GALLERY-26's editor group has a Readme tab; section and card counts follow GALLERY-26/27 |
| `eb6c6a3` | test: RenderDock and DockArea, stubs + 16 failing tests |
| `263bcd9` | test: dock tests find tabs by their Tab node (a panel and its label share the tab's title) |
| `c398d94` | impl: RenderDock and DockArea (plan, keyed strips/panels/dividers, tabs, active group, keys, focus, semantics); gallery Docking section and kitchen-sink card, goldens; README; PLAN.md part 2 ticked |
| `4fb7e9e` | docs: draft the drag-to-dock spec (docking part 3) for review |
| `8682d37` | spec: drag-to-dock agreed (WIDGETS-DOCKDRAG-01..07, GALLERY-28) |
| `1a6b5ad` | test: drag-to-dock, 7 failing tests |
| `ac4513b` | impl: drag-to-dock (targets, indicators, drop/cancel, keyboard reorder); gallery hint and mid-drag golden; PLAN.md docking ticked |
| `49b048c` | spec: popup menus and context menus (VIEW-OVERLAY-11, WIDGETS-MENU-01..09, A11Y-TREE-09, GALLERY-29..30); PLAN.md menus item split in three |
| `8235da1` | test: popup menus and context menus, stubs + 15 failing tests |
| `9efe6b8` | spec: VIEW-OVERLAY-12, a press inside a nested overlay is inside its outer overlay |
| `0a0d516` | test: VIEW-OVERLAY-12, failing |
| `a7d2086` | test: VIEW-OVERLAY-12 presses a second box of the outer popup |
| `7465b40` | test: WIDGETS-MENU-04 takes one Down from a.txt to c.txt |
| `f32753e` | test: nested overlays placed against their popup's final position (failing); context-menu fixture in the runtime |
| `a30d178` | fix: nested overlays follow their popup in the same frame |
| `5841349` | spec: WIDGETS-MENU-06 states the upward flip near the window's bottom |
| `6b7d2a8` | test: menu fixtures start-align the anchor; the second right-click lands clear of the menu; the submenu flips upward |
| `f43c464` | impl: reactive overlay anchors, nested-overlay presses, popup and context menus with submenus, keys and semantics; gallery samples and kitchen-sink card; PLAN.md part 1 ticked |
| `2406f28` | spec: menu bar, toolbars and status bar (WIDGETS-MENUBAR-01..04, WIDGETS-TOOLBAR-01..03, WIDGETS-STATUSBAR-01..02, A11Y-TREE-10, GALLERY-31..32) |
| `5373111` | test: menu bar, toolbars and status bar, stubs + 12 failing tests; gallery tests open sections through `go` |
| `62300c4` | spec: GALLERY-26's dock is 340 px tall |
| `71e41b4` | impl: MenuBar, Toolbar, StatusBar, sticky keyboard flag for menus; gallery menu bar, status bar, scrolling sidebar, bars card, goldens; PLAN.md part 2 ticked |
| `aaac859` | spec: modal dialogs (VIEW-OVERLAY-13, WIDGETS-DIALOG-01..05, A11Y-TREE-11, GALLERY-33..34); PLAN.md dialogs item split |
| `be47e82` | test: modal dialogs, stubs + 13 failing tests |
| `52ae1dc` | impl: window-covering overlays, Dialog/DialogController/AlertDialog, modal semantics; gallery dialog sample and card, goldens; PLAN.md part 1 ticked |
| `e2572e5` | spec: plain-text clipboard and TextField copy/paste; PLAN.md item split |
| `6c9c648` | spec: VIEW-CLIP-01 handles follow the tree's current clipboard |
| `fd6f049` | test: plain-text clipboard and TextField copy/paste, stubs + 8 failing tests |
| `1387a19` | impl: platform/fake/winit (arboard)/view/runner/tester clipboards, TextField copy/cut/paste; PLAN.md part 1 ticked |
| `b98401f` | spec: forms part 1, validation and field binding; PLAN.md forms item split |
| `e34bb13` | test: forms part 1, stubs + 10 failing tests |
| `8736b4c` | impl: Form, FormController, TextFormField, validators, error semantics; gallery form and card, goldens; PLAN.md part 1 ticked |
| `a91010d` | spec: forms part 2, combo box with search (WIDGETS-COMBO-01..07, A11Y-TREE-13, GALLERY-38..39) |
| `6c8d4f0` | spec: GALLERY-38's example matches the highlight rule |
| `2dd3ae5` | test: forms part 2, combo box with search, stubs + 10 failing tests |
| `ff64fdf` | spec: active descendants inside an owned popup (A11Y-TREE-13 amendment), `ViewTree::popup_owner` (VIEW-OVERLAY-14) |
| `37af9b0` | test: `ViewTree::popup_owner`, stub + 1 failing test |
| `7cb8f37` | test: gallery `type_into` also finds combo boxes |
| `bddbb44` | spec: WIDGETS-COMBO-03, opening by a press selects the field's text |
| `4508c40` | impl: ComboBox, popup_owner, popup-owned active descendants; gallery combo sample and card, goldens; PLAN.md part 2 ticked (CI green, run 38807476870) |
| `64b668c` | spec: forms part 3, input formatters and masked input (WIDGETS-MASK-01..06, GALLERY-40..41) |
| `3edd991` | test: forms part 3, stubs + 8 failing tests |
| `c275e7d` | test: WIDGETS-MASK-01 finds the Code field by its TextInput role |
| `34cade0` | test: GALLERY-40..41 type further keys without a second click; Phone by its role |
| `a9cb7ab` | impl: formatters (filtering, length, mask) on TextField/TextFormField; gallery Phone field and mask card, goldens; PLAN.md part 3 ticked (CI green, run 38808826969) |
| `1490433` | spec: forms part 4a, date picker (WIDGETS-DATE-01..08, GALLERY-42..43); PLAN.md part 4 split |
| `16b138b` | test: forms part 4a, stubs + 10 failing tests |
| `944e500` | spec: A11Y-TREE-13 accepts a popup whose target encloses the element; WIDGETS-DATE-09 |
| `b9a47db` | test: A11Y-TREE-13 enclosing target, failing; WIDGETS-DATE-09 button toggle |
| `07f024c` | test: WIDGETS-DATE-03 out-of-range days in a range starting mid-month |
| `e566ba7` | impl: Date, Weekday, CalendarDatePicker, DatePickerField, enclosing popup targets in tantu-a11y; gallery date field and card, goldens; PLAN.md part 4a ticked (CI green, run 38810835706) |
| `29b9261` | spec: forms part 4b, time picker (WIDGETS-TIME-01..04, VIEW-SEM-05, A11Y-TREE-14, GALLERY-44..45) |
| `7069fb9` | test: forms part 4b, stubs + 9 failing tests |
| `210393d` | test: WIDGETS-TIME-04 acts on the spin button by its name |
| `91e321d` | test: GALLERY-45 focuses the Reminder spin button by its name |
| `3b9da1f` | impl: Time, TimePickerField, Role::SpinButton (Increment as Up, AccessKit mapping); gallery Start field and time card, goldens; PLAN.md Forms ticked (CI green, run 38811817902) |
| `d0dffdd` | spec: i18n part 1, RTL layout mirroring (LAYOUT-DIR-01, LAYOUT-FLEX-15, LAYOUT-WRAP-10, VIEW-FRAME-09, WIDGETS-DIR-01..03, GALLERY-46); PLAN.md i18n split |
| `e2b0d07` | test: i18n part 1, stubs + 8 failing tests |
| `d008147` | impl: TextDirection and directional types, mirrored flex/wrap, ElementMut::set_parent_data, Directionality, directional Padding/Align/Positioned, prelude exports; gallery RTL switch, goldens; PLAN.md part 1 ticked (CI green, run 38813219329) |
| `4e34bba` | spec: LayoutGrid (LAYOUT-LGRID-01..06, WIDGETS-LGRID-01, GALLERY-47) |
| `d1825ef` | test: LayoutGrid, stubs + 8 failing tests |
| `4783573` | spec: LAYOUT-LGRID-04, items in content-sized rows fill their rows |
| `d4b4fdf` | test: LAYOUT-LGRID-04 expects the spanning item to fill its rows, failing |
| `37e079a` | impl: RenderLayoutGrid (placement, track sizing, stretch, RTL, intrinsics), LayoutGrid and GridPlacement; gallery dashboard card, goldens; PLAN.md ticked (CI green, run 38814550121) |
| `6a90f3a` | spec: i18n part 1b, RTL inside widgets (WIDGETS-RTL-01..06, GALLERY-48) |
| `85f0364` | test: RTL inside widgets, 6 failing tests |
| `b591ea6` | test: WIDGETS-RTL-06 measures the combo field again after flipping |
| `a7dc32b` | test: GALLERY-48, the RTL switch's thumb mirrored, failing |
| `4347a69` | impl: RTL in Switch, Slider, ScrollView, TreeView, menus, ComboBox and the calendar; gallery RTL golden; PLAN.md part 1b ticked (CI green, run 38815982321) |
| `123e58f` | spec: drag and drop inside the app (VIEW-DRAG-01..04, WIDGETS-DND-01..02, GALLERY-49) |
| `319bb46` | test: drag and drop, stubs + 7 failing tests |
| `f14fef2` | test: WIDGETS-DND-01, the ghost takes the chip's place |
| `6b1e7a7` | spec: VIEW-DRAG-05, `DragHandle::position` |
| `0e80fb2` | test: VIEW-DRAG-05, stub + 1 failing test |
| `10a3a7d` | impl: drag sessions in tantu-view, Draggable and DragTarget; gallery dnd card, goldens; architecture doc; PLAN.md ticked (CI green, run 38817343457) |
| `2531b76` | spec: VIEW-EVENT-10, handlers are dropped with the scope that registered them |
| `aed20a6` | test: VIEW-EVENT-10, a removed component's handlers on the root still run, failing |
| `7586a4b` | fix: handlers carry their registering scope's alive flag; dispatch skips dead ones |
| `beba483` | docs: HANDOFF.md resume point for the morning |
| `ae2f21f` | docs: HANDOFF.md commit log rows |
| `59542eb` | spec: i18n parts 2 and 3 (I18N-LOCALE-01, I18N-MSG-01..05, I18N-FMT-01..06, WIDGETS-I18N-01..03, GALLERY-50..52); ADR 0015, AGENTS.md table, architecture doc and diagram |
| `1e85b76` | spec: `Localization::message` (I18N-MSG-06); public `Date`/`Time`/`Weekday` helpers |
| `f887831` | spec: I18N-FMT-03/04 and GALLERY-52 follow ICU4X's data |
| `f64ef7a` | test: i18n, new crate with stubs + 21 failing tests; `Date`/`Time`/`Weekday` moved |
| `8be31c9` | test: format-only French and Hindi fixture resources |
| `8c1d379` | test: a real Fluent syntax error; Japanese first in the negotiation example |
| `f2b2252` | spec: widget strings follow a locale switch; reactive icon semantics labels |
| `e1a8602` | test: GALLERY-50 accepts the section name in the sidebar and the header |
| `f685b7b` | test: GALLERY-38 reads the Fruit combo box by name |
| `d25f7f3` | impl: tantu-i18n (locales, Fluent messages, ICU4X formatting), Localizations, translated widget strings, localized calendar; gallery languages and i18n card, goldens; PLAN.md i18n ticked |
| `c3b34a3` | spec: enterprise dashboard example, the Phase 4 milestone (DASH-01..06) |
| `078b9a5` | test: enterprise dashboard, stubs + 6 failing tests |
| `116f82f` | spec: the dashboard keeps the last selected order in an app signal; Implemented |
| `5874871` | impl: enterprise dashboard (orders grid, details form, KPI tiles and chart, activity log, dock, menus, English/German), golden; README, architecture doc and diagram; PLAN.md milestone ticked |
| `54d452f` | docs: draft multi-window spec and ADR 0016 (one runtime per app) for review; PLAN.md link |
| `22b9505` | spec: multiple windows agreed (FACADE-WIN-01..07, VIEW-TREE-13, GALLERY-53); ADR 0016 accepted; architecture doc and diagram |
| `2af7349` | test: multiple windows, stubs + 9 failing tests |
| `7beb32d` | test: FACADE-WIN-04's window sees itself open on every run of its effect |
| `79e5b4a` | spec: multiple windows Implemented; notes found while implementing |
| `5130762` | impl: one runtime per app, App::provide, Windows/WindowHandle, close veto, one tick per round; gallery New window; README; PLAN.md multi-window ticked |
| `9e20811` | docs: draft OS file-drop spec for review; PLAN.md link |
| `d53ddd0` | spec: files dropped from the OS agreed |
| `1254fd9` | spec: GALLERY-54's card follows i18n and makes 28 kitchen-sink cards |
| `fecdeb1` | test: files dropped from the OS, stubs + 9 tests (7 failing) |
| `0f7e45a` | spec: GALLERY-54's hover color is primary at 16 % over the surface |
| `66ae5d6` | impl: OS file drops (platform events, winit batching, view delivery, FileDropTarget, tester, runner); gallery files card, kitchen-sink goldens (scrollbar only); PLAN.md ticked |
| `6f27c81` | docs: draft rich clipboard spec (images, HTML, primary selection) for review; PLAN.md link |
| `2a3f9df` | spec: rich clipboard agreed |
| `40e0ae6` | test: rich clipboard, stubs + 8 failing tests |
| `de5ea06` | spec: GALLERY-55 names its sample keys and first echo |
| `2ccc2da` | impl: clipboard images, HTML and the primary selection (platform, fake, winit/arboard, view, runner, tester, TextField); gallery clipboard card, kitchen-sink goldens (scrollbar only); PLAN.md ticked |
| `f8d7be9` | docs: draft ADR 0017 (native desktop integration) and the native dialogs/notifications spec for review; PLAN.md items split |
| `6de87f7` | spec: native file and message dialogs and notifications agreed; ADR 0017 accepted; architecture doc and diagram |
| `35b84e2` | spec: PLATFORM-FAKE-18 delivers dialog results after the next step's event |
| `b672dcc` | spec: GALLERY-56 names its sample keys |
| `126fbb3` | test: native dialogs and notifications, stubs + 7 tests (6 failing); rfd and notify-rust as opt-in dependencies |
| `db0d230` | spec: PlatformContext::native_capabilities |
| `7cfc985` | test: FACADE-DESK-01's close case closes right after the press |
| `24c726a` | impl: native file and message dialogs (rfd) and notifications (notify-rust), Desktop, fake answers; gallery desktop card, kitchen-sink goldens (scrollbar only); PLAN.md ticked |
| `4ecb78f` | docs: draft native menu bars spec (ADR 0017 part 2) for review |
| `841c95f` | spec: native menu bars agreed; muda pinned to 0.19.3 |
| `f0e3de5` | test: native menu bars, stubs + 6 failing tests; muda as an opt-in dependency |
| `64414c8` | test: WIDGETS-MENUBAR-05's declining case puts the bar in a column |
| `184f6f8` | test: GALLERY-53 drives the drawn menu bar |
| `ef98c77` | spec: native menu bars Implemented; notes |
| `bf0d58a` | impl: native menu bars (MenuBar::native, the runner's host, muda on macOS/Windows with the application menu); gallery native bar; PLAN.md Menus ticked |
| `a7c64fe` | docs: draft system tray spec (ADR 0017 part 3) for review |
| `1a635ca` | spec: the system tray agreed |
| `b10560a` | test: the system tray, stubs + 8 tests (7 failing); tray-icon as an opt-in dependency |
| `a4523a0` | impl: the system tray (SystemTray, app events, tray-icon on macOS/Windows); gallery tray; PLAN.md Phase 4 done |
| `7744b2b` | docs: draft damage tracking and partial repaint spec (Phase 5, item 1 part 1) for review; PLAN.md item split |
| `bc37fb1` | spec: damage from Scene diffs and partial repaint in the software renderer agreed |
| `8f02f9d` | spec: SCENE-RENDER-09, is_clean ignores repainted_pixels |
| `a722f9c` | spec: SCENE-DAMAGE-02 damages unchanged groups whose relative paint order changed |
| `682f3dd` | test: damage and partial repaint, stubs + 11 failing tests |
| `6078dec` | test: RENDER-HEADLESS-04 compares the shared counts |
| `2feec19` | test: RENDER-SOFT-30 recolors one draw command at a time |
| `39a008a` | test: damage tests pass clippy |
| `9aff071` | impl: Scene::diff_damage, repainted_pixels, partial repaint in the software renderer, headless damage area, the runner's previous Scene; PLAN.md part 1 ticked |
| `3e5facb` | docs: performance budgets table in PLAN.md (frame work, reactive core, native window), modelled on cpui's |
| `f9b6820` | docs: draft wgpu partial repaint spec for review; PLAN.md zen-ui parity item; HANDOFF.md |
| `48aa904` | chore: pin the Linux test job to ubuntu-24.04 (lavapipe on 26.04 crashes the wgpu rule tests) |
| `70181e5` | chore: CI sets WGPU_DEBUG=0 on Linux (a Vulkan loader race in debug labels) and unpins ubuntu-latest |
| `3e47c6e` | spec: partial repaint in the wgpu renderer agreed (RENDER-WGPU-03 amended, RENDER-WGPU-20..25) |
| `2a365c4` | test: partial repaint in the wgpu renderer, 5 failing tests + 1 stub |
| `a3f82d5` | spec: damage widened by 2 device pixels; RENDER-WGPU-26, strongly stretched draws repaint fully |
| `83bc309` | test: the 2-pixel widening; RENDER-WGPU-26, failing |
| `40276a8` | test: RENDER-WGPU-04 compares the shared counts, not the repainted-pixel measurement |
| `1cf3519` | spec: CPU target 75 % of a full frame, with measurements |
| `4be2f27` | impl: wgpu partial repaint (retained target, damage mask, culling, fallbacks, copy to the surface); PLAN.md part 2 ticked, budgets row |
| `bf0537f` | spec: cheap clips in the renderers agreed (RENDER-CONF-15, RENDER-SOFT-31..32, RENDER-WGPU-27..29); PLAN.md part 3 split |
| `48d76b1` | spec: RENDER-CONF-08 lists the clips Scene; FrameStats in tantu-scene with paths_rasterized |
| `dfc1604` | test: cheap clips, the clips reference Scene and golden + 5 failing tests |
| `20e8ebb` | spec: RENDER-WGPU-28's mask box is widened by 2 device pixels for anti-aliasing |
| `89ecbbd` | test: RENDER-WGPU-28 bounds the mask by the widened box |
| `6e8e922` | impl: cheap clips (scissors, bounded masks, merged render passes); PLAN.md part 3a ticked, budgets rows |
| `2ac5ab4` | spec: bounded layers in the renderers agreed (RENDER-CONF-16, RENDER-SOFT-33..34, RENDER-WGPU-30..31); PLAN.md part 3b split |
| `cf8682d` | test: bounded layers, the layer_reuse reference Scene and golden + 4 failing tests |
| `268cba1` | impl: bounded layers (dirty boxes, bounded tint/composite/clear in both renderers); PLAN.md part 3b ticked, budgets row |
| `7c5a6e6` | spec: software glyph compositing agreed (RENDER-SOFT-35..36); PLAN.md atlas item split |
| `5d552e8` | test: software glyph compositing, 2 failing tests |
| `d053d0a` | impl: software glyph compositing (direct float blend, per-color source table); PLAN.md ticked, budgets row |
| `23060b1` | spec: progress indicators agreed (WIDGETS-PROGRESS-01..07, A11Y-TREE-15, GALLERY-59); PLAN.md feedback part split |
| `65db935` | spec: progress value accepts f64 and Option<f64> (IntoProp<Option<f64>>) |
| `2dd4e0e` | test: progress indicators, stubs + 26 failing tests |
| `fe74a98` | test: WIDGETS-PROGRESS-06 writes its signals inside the tester's runtime |
| `c40f620` | impl: progress indicators (linear and circular, determinate and indeterminate, semantics); gallery progress card, goldens; PLAN.md ticked |
| `35a8223` | spec: Skeleton agreed (WIDGETS-SKELETON-01..05, GALLERY-60), decided by the agent while the user was away |
| `e6e4a44` | test: Skeleton, stubs + 25 failing tests |
| `a565ab1` | test: WIDGETS-SKELETON-02's golden scene shrinks its row and column to their content |
| `3d6ab0c` | impl: Skeleton (pulse, sizes, circle, optional label); gallery skeleton card, goldens; PLAN.md ticked |
| `bef1667` | spec: Toast agreed (WIDGETS-TOAST-01..07, THEME-04 inverse_primary, GALLERY-61, tantu-toast-close) |
| `28543b8` | test: Toast, stubs + failing tests |
| `571c2f4` | spec: WIDGETS-TOAST-06, a fading-out toast loses its Status node and its buttons do nothing |
| `703a787` | test: toast tests find nodes by role and advance the clock past the fade's first frame |
| `cb77051` | test: GALLERY-61 presses the Undo button node (its label shares the name) |
| `415d203` | impl: Toast (Toaster, ToastController, queue, hover pause, fades, Status semantics), Button text variant, inverse_primary; gallery toaster and toast card, goldens; PLAN.md ticked |
| `b702996` | spec: Alert and Banner agreed (WIDGETS-ALERT-01..04, WIDGETS-BANNER-01..02, THEME-05, A11Y-TREE-16, GALLERY-62) |
| `f83b468` | test: Alert and Banner, stubs + failing tests |
| `adee310` | impl: Alert (severities, title, actions, close, Alert/Status roles) and Banner; success/warning tokens, Role::Alert; gallery alerts card, goldens; PLAN.md ticked |
| `e70e61f` | spec: EmptyState agreed (WIDGETS-EMPTY-01..03, GALLERY-63) |
| `a18df65` | test: EmptyState, stubs + failing tests |
| `70e9fcc` | impl: EmptyState; gallery empty card, goldens; PLAN.md feedback part ticked |
| `dc214af` | docs: README status and Screenshots section (goldens linked directly) |
| `a81b8aa` | spec: Card agreed (WIDGETS-CARD-01..04, GALLERY-64); PLAN.md surfaces part split |
| `a68f8bc` | test: Card, stubs + failing tests |
| _this commit_ | impl: Card (three variants, pressable cards); gallery cards card, goldens; README screenshots; PLAN.md ticked |

A commit can't contain its own hash, so the newest row says _this commit_ (or _uncommitted_ for work not yet committed). The next update replaces
that with the real hash from `git log`.

## Next steps

Phase 4's milestone is done (`examples/enterprise-dashboard`), and so are multi-window
and OS file drops. The rich clipboard, native dialogs/notifications, native menu bars and the tray are done:
**Phase 4 is complete** (2026-10-16). **Phase 5 has started**: the first item is split in
four (PLAN.md), and part 1 is done: damage from Scene diffs plus partial repaint in the
software renderer (decision 109), and part 2, partial repaint in the wgpu renderer
(decision 112), part 3a, cheap clips (decision 113), part 3b, bounded layers
(decision 114), and software glyph compositing (decision 115). Item 1's open parts all
wait for a use case (retained layer textures, zooming text, an image atlas). The zen-ui
parity item has started: progress indicators, `Skeleton`, `Toast`, `Alert` and `Banner`
and `EmptyState` are done (decisions 116–120): the feedback part is complete. `Card` is
done (decision 121). **Next:** `Badge` and `Avatar`, then `StatCard`/`Tile`, then
`Link`/`Label`/`Kbd`; paragraph alignment as a follow-up. RTL caret movement in
bidirectional text, the data grid, split view and dock under RTL are follow-ups. Native OS
menus and native file dialogs/notifications/tray wait for the user.
Overlay inheritance is ready for menus/dialogs; FocusScope already supplies modal focus scopes.
Benchmarks and native 60 fps validation stay **local only** on recorded mid-range hardware.

## Open questions

- **Report the Vulkan loader race upstream** (found 2026-12-14). On ubuntu-26.04 (Vulkan
  loader 1.4.341, Mesa 26.2.4) creating wgpu devices on several threads segfaults inside
  `vkSetDebugUtilsObjectNameEXT` (from `request_device`, debug builds only): `tests/rules.rs`
  in parallel crashed 6 times in 8, and passed 8 in 8 with `WGPU_DEBUG=0` or one test at a
  time. CI's Linux step sets `WGPU_DEBUG=0` and runs on `ubuntu-latest` again. Worth an
  issue in Vulkan-Loader (or Mesa) with that backtrace.
- **DataGrid native 60 fps remains unverified.** Part 7 implements repeatable scrolling
  and redraw-tick cadence statistics, with GPU/compositor delivery checked on recorded hardware.
  Headless CPU timing is separate evidence. The example is complete; native presentation remains a manual check.
- **Accessibility is unchecked with a real screen reader.** The tree and the adapter are
  tested through `FakePlatform` and the opt-in window test only. The user should run the
  gallery under Orca (Linux), Narrator (Windows) and VoiceOver (macOS) and note what each
  reads and what it misses; text-editing semantics (caret and selection as AccessKit text
  ranges) are a known gap (ADR 0013).
- **`WidgetTester` finders walk every element on every call** (found with the grid
  benchmark): `find`/`find_all` evaluate the finder against each element, and `Finder::key`
  took about 30 ms on a tree of about 1 500 elements, which dwarfs a 1.4 ms frame. Harmless
  for tests, misleading for benchmarks. Proposal: a key index on `ViewTree` (`find_key` is
  already a lookup) and `Finder::key` using it, as a `test/widget-tester.md` amendment.
- **Nested focus scopes trap Tab** (decision 69, VIEW-SCOPE-02): Tab enters a nested
  `FocusScope` from its parent scope and then cycles inside it; leaving needs `focus_into`
  or `focus` from the app (Flutter behaves the same, and dialogs want exactly that). If a
  grouping that Tab can leave is wanted, add Flutter's `FocusTraversalGroup` as a separate
  concept rather than changing scopes.
- **`FocusScope` has no gallery entry or golden** (decision 69): it paints nothing. Decide
  whether AGENTS.md's "golden and gallery entry" rule should say "visible widgets".
- **Reactive text presets:** a theme's `text` is read at build time; changing font sizes live
  would need paragraphs re-keyed (decision 62). Revisit with the theme's second user (Fluent)
  or an accessibility font-scale setting.
- **Autopilot decisions to review:** decisions 20/21 and ADR 0007 (reactive shape, disposed
  handles panic), 26 (render-soft), 28 (platform), 29 (wgpu), 33 (flex/stack/wrap), 35 and
  ADR 0011 (view layer), 36 (text system, the `tantu-text` → `layout` edge, MSRV 1.88), ADR
  0008 (renderer conformance), 49 to 69 (the Phase 3 widgets, the theme, animation,
  lists, accessibility and focus scopes), 70 to 72 (DataGrid parts 1 to 3), 73 (the
  kitchen sink) 74 (column resize and reorder) and 75 (selection and keyboard navigation); decision 76's BuildCx::focus, decision 77's kitchen-sink composition, decision 78's overlay representation/demo details, and decision 83's additions (divider Tab order, `Finder::semantics_label`, the grid's handle strip) are also marked for review.
- **Paragraph alignment** (decision 120): `Text` has no `text_align`, so multi-line
  centred text (empty states) and right-aligned RTL text fields aren't possible yet. It
  touches the text system, the measure cache key and `Text`; propose it as its own item.
- **Draw-command validity is checked in three places** (`RenderReport::for_scene` and private
  copies in the soft and wgpu renderers). A public helper in `tantu-scene` (e.g.
  `Command::is_drawable`) would remove the copies; it is an API addition, so it needs a spec
  change.
- **Shadows with a radius over half a side** still use the quadrant approximation in the wgpu
  blur shader (Evan Wallace's closed form supports one radius per quadrant). Not covered by a
  reference Scene yet; check when shadows get a closer look.
- **A debug build printed an ICU4X "No segmentation model" message** to stderr for Japanese
  text (decision 43); find where it comes from with Phase 4 i18n.
- **Native file dialogs, notifications and the tray** (dialogs part 2, decision 89):
  platform crates (`rfd`, `notify-rust`, `tray-icon` or similar) behind `Platform` trait
  additions; an ADR for the user.
- **Native OS menus** (menus part 3, decision 87): a macOS app menu and native menu bars
  and context menus need a platform-crate dependency (e.g. `muda`, which winit-based
  toolkits use) and `Platform` trait additions; that wants an ADR the user should agree.
- **`.agents/` is untracked** in the working tree (a `skills` folder, not project code); decide
  whether to gitignore or commit it.
- Is `tantu` (and `tantu-*`) available on crates.io? Check, and consider reserving it, before the
  first publish. Same for a domain / GitHub org name if wanted.
