# Changelog

All notable changes to this project will be documented in this file.

## [0.2.9] - 2026-12-13
### 🐛 Fixes
- docs: bevy rustdoc no longer links to a private item or an out-of-scope path (the docs job failed on 0.2.8)
### 🧪 Tests
- status bar, property grid, menu bar overflow and vertical toolbar in topcoat; status bar rules in gpui

## [0.2.8] - 2026-12-13
### ✨ Features
- `StatusBar` and `PropertyGrid` (spec `Kit`s; gpui, topcoat, bevy and the showcase model)
- `MenuBar` that folds the titles that do not fit into one overflow menu (`dodai_core::menubar::fit`; gpui, topcoat, bevy); bevy `MenuUpdate` rebuilds an open menu in place and keeps the highlighted item
- vertical `Toolbar` (gpui, topcoat, bevy), bevy `Toolbar::selected_id` and `UiToolbarSelected` move the active tool without rebuilding the rail
- command palette: stable command ids (`Command::id`, `on_run_id` in gpui, `UiCommandId` in bevy) and app-ranked results (`ranked`, bevy `CommandResults`)
### 🐛 Fixes
- bevy charts: translucent fills no longer come out too bright (compensated for the GPU's linear-light blend)
### 🔄 CI
- the Codeberg mirror forces tags so a moved tag no longer fails the mirror

## [0.2.7] - 2026-12-13
### 🔧 Changes
- gpui 0.3 (platform backend chosen per target), wgpu 31, compatible dependency updates

## [0.2.6] - 2026-12-12
### ✨ Features
- tab position (top, bottom, start, end): `Look::tab_position`, `Tabs::position`, in gpui, bevy and topcoat
- tab icon placement (top, bottom, start, end): `Look::tab_icon`, `Tabs::icon_placement`, in gpui, bevy and topcoat
- `TabItem` (label, icon, disabled) replaces the parallel labels, icons and disabled lists on `Tabs` (breaking)

## [0.2.5] - 2026-12-12
### ✨ Features
- ToolbarItem::id and UiToolbarId, so a click handler can tell which toolbar action was pressed
### 📚 Documentation
- record the decided motion gaps
- chart look rules in the design spec, gaps, README; skill updated
- chart parity status
### 🔄 CI
- tell the website to rebuild its showcase on every push that touches the crates
- nushell tests install rustfmt (dodai-gen --check needs it on the Gitea runner); dioxus scopes the reduced-motion rule
**Full Changelog**: https://github.com/Dodai-Tech/dodai-ui/compare/v0.2.4...v0.2.5
## [0.2.4] - 2026-12-09
### ♻️  Refactor
- radiance and maths come from the pixshade crates shared with Fusuma
- dodai-shaders is pixshade plus the Dodai side (themes, playback, toolkit views) **[BREAKING]**
### 🔄 CI
- drop the kernels job and workflow (kernels live in pixshade); fix dodai-shaders doc link
### 🔧 Chores
- use pixshade 0.3.0 from crates.io
**Full Changelog**: https://github.com/Dodai-Tech/dodai-ui/compare/v0.2.3...v0.2.4
## [0.2.3] - 2026-12-09
### ✨ Features
- Toolbar items with tooltips, toggles and rules (bevy ToolbarItem/docked, topcoat ToolbarItem/divider, gpui IconButton::tooltip); spec and catalog updated
**Full Changelog**: https://github.com/Dodai-Tech/dodai-ui/compare/v0.2.2...v0.2.3
## [0.2.2] - 2026-12-08
### ✨ Features
- every gpui chart section as a scene with axes, labels and legends; bevy, topcoat, iced, egui, dioxus and the design file draw them
- half pie, three-quarter and monochrome donut, as in gpui
- Material 3 references, spec snapshots and a weekly drift check (scripts/m3.nu)
- linear progress follows the spec (gap, stop dot, 40 dp wave) in gpui and topcoat; shared measures in core
- morphing loading indicator in topcoat and bevy (shared outline in core), stop dot on the wavy bar, M3 pill bar in bevy
- Swiss Technical design (hairline rules, square corners, tracked caps, mono); fix raw colour literals in m3 bars
- M3 linear progress weight (default 4 dp / thick 8 dp) in core, gpui, bevy, topcoat
- thick M3 progress row in the Loading section (gpui, bevy, topcoat)
- dropdown_items (selected entry, DropdownItem::keep_open, KeepOpen) so an entry can show as chosen or leave the list open
- M3 progress stop dot at the end of the track
- complete dropdown - selected row, keep_open and disabled entries in bevy, gpui and topcoat; spec and catalog regenerated
### 🐛 Bug Fixes
- dist in sync, Combobox doc link
- charts drawn as one anti-aliased image each (no row-stack fills), live charts keep their image and height so they no longer flicker or jump
- network overview spacing; bevy canvas text test
- serde_json 1.0.157 (RUSTSEC-2026-0649, -0650)
- keep the lock's syn pairing, bump only serde_json
- a disabled select entry cannot be chosen; tests for dropdown selected, disabled and gpui checked row
- arrow keys in a select list skip disabled entries; dropdown tests: bevy arrows, topcoat menu script and close handler run in node
- a rebuilt live section is laid out hidden beside the one on show and swapped in, so the timer no longer flickers
- live_refresh takes its queries as one tuple (clippy too_many_arguments)
### 📚 Documentation
- own extras are deliberate, only the M3 types follow the spec
### 🧪 Testing
- the collapse-handle test reads the toggle message from both frames (it was sent in either, so the test was flaky)
**Full Changelog**: https://github.com/Dodai-Tech/dodai-ui/compare/v0.2.1...v0.2.2
## [0.2.1] - 2026-12-07
### ♻️  Refactor
- drop setters the spec names differently (Knob/NumberStepper min,max; Image width,height; RangeSlider.vertical)
- MenuItem.disabled, Column.numeric, TreeItem.expanded replace enabled/right/open; conform --extra passes with a documented toolkit-only list
### ✨ Features
- progress bars in the design file use each design's track, fill and outline
- Neo-Brutalism IconButton frame is the outlined button, 80% to 14% off
- Neo-Brutalism Segmented and NumberStepper frames follow gpui (66.7% to 28.1%, 60.0% to 18.3%)
- Neo-Brutalism Tag text is the ink colour, as in gpui
- the chart gallery lives in dodai-charts (scene + GALLERY, 92 charts) and topcoat draws it as a Chart component
- a builder per spec chart over shared scene options (height, size, glow, color, variants, title, legend)
- Sparkline and PieChart take every spec property
- Sparkline, PieChart and every chart builder in bevy and topcoat take the spec's properties; shared enums and column maths live in dodai-core
- every spec property of every component (768/768 by name): shared Extras for events, motion, playback, corners; real markup for the rest
- every spec property of every component in bevy (839/839) and topcoat (768/768), incl. Follow, Live, ScrollSpy, FrostedScene, icon weight and pack, copy button; catalog ignores generated chart builders
- the 24 behaviour and state components of the spec (AxisGizmo, Follow, Live, ResponsiveShell, …); catalog sees macro-made components with fields
- Toggle.icons
- LIST_SCRIPT and PAGER_SCRIPT, arrow/Home/End keys for lists and pagination like gpui
- TREE_SCRIPT, CAROUSEL_SCRIPT, STEPPER_SCRIPT; tree leaves and carousel take focus
- phone layout - sidebar drawer with a menu button, one-row control bar, shrinkable page grid, scrolling tabs
- phones keep a 56px icon rail; the menu button expands it
- wasm build loads the keyboard and overlay scripts (keyboard_scripts, one list for server and wasm)
- custom Select dropdown, interactive Rating, date calendar popup, data-table select-all/sort/resize (SELECT/RATING/DATE/TABLE scripts)
- every button variant reads Theme::button; hard-shadow designs shadow and sink filled buttons
- Combobox filtering and keyboard, time picker popup
### 🐛 Bug Fixes
- a lifted Segmented segment is outlined and casts the hard shadow, no gap in the strip
- Pagination frame is page 2 of 10 like gpui, so the compare grid no longer overlaps Breadcrumb
- CircularProgress frame shows 60% with the Neo-Brutalism light track, as in gpui
- Fab and CircularProgress frames use gpui's sizes (Fab 42% to 8%, CircularProgress 44% to 14% on Neo-Brutalism)
- Menu and Stepper frames show gpui's items (Menu 33% to 10%, Stepper 35% to 31% on Neo-Brutalism)
- Stepper frame uses gpui's labels (Cart, Ship, Pay); widths now match
- Tag frame padding gives gpui's tag size
- compare-frames converts the screenshot to sRGB so colours equal the tokens
- Segmented frame for Dodai, Material 3 and Cyberpunk shows gpui's first chosen segment with a check and dividers
- Cyberpunk Pagination frame as wide as gpui's (no overlap with Breadcrumb), outlined SearchBar, segmented ProgressBar via look/progress-segments
- Cyberpunk Pagination frame as wide as gpui's (no overlap with Breadcrumb), outlined SearchBar, segmented ProgressBar via look/progress-segments
- pagination matches gpui (outlined prev/next; bevy windows long ranges with gaps)
- tabs draw as a capsule of pills for designs with segmented_tabs, as gpui does
- solid buttons take the design's own Theme::button, so Dodai's outlined secondary matches gpui
- table columns share the full width like gpui
- phone-nav classes no longer reuse dodai-menu and dodai-scrim (they hid Menu and broke Dialog/Sheet scrims)
- doc links in bevy/topcoat/core, dodai-charts in publish-order; feat(topcoat): OVERLAY_SCRIPT (Escape, focus trap, focus return) + class-clash test
- Elevated and FAB wear their role's corners; hard button shadow only on sink designs
- UiTooltip flips and stays inside the window and draws above every overlay (TOOLTIP_Z 1100); dodai_core::tooltip_origin; TooltipPopup public
### 📚 Documentation
- rewrite the README around the four designs, with screenshots
- README screenshots as WebP in Git LFS, Dodai first
- note Fusuma as the planned toolkit for the Hibari OS Linux desktop
- add a Hibari OS section
- Hibari OS desktop offers the Dodai designs as additional design systems
- plan a dodai-fusuma crate
- list dodai-fusuma in the toolkits table
- a page for each design, linked from the README
- regenerate
### 🔄 CI
- mirror the default branch and tags to Codeberg
- skip the Git LFS pre-push check when mirroring to Codeberg
### 🔧 Chores
- regenerate the design specs (CI check was stale)
- conform holds every toolkit to every gpui chart, not only the ones it defines
- conform --extra lists public setters a toolkit has that the spec does not
- codeberg remote is Dodai-Tech/dodai-ui
- regenerate theme.slint
**Full Changelog**: https://github.com/Dodai-Tech/dodai-ui/compare/v0.2.0...v0.2.1
## [0.2.0] - 2026-12-04
### ♻️  Refactor
- move dodai-instruments to its own private repository
- rename dodai-ratatui to dodai-tui (facade feature and module tui)
- dodai-tui crate name, facade feature and module tui, CI and docs
- component glyphs (tab close/add, breadcrumb, checks, sort arrows, rating, glow buttons) use dodai-icons instead of text characters
- name ControlKind after the spec events (Click, Toggle, Select, Close, Add, Change) **[BREAKING]**
- Follow setters use spec names (animate, interactive, self_moving, focus, id, response); getters are is_interactive and focus_fn **[BREAKING]**
### ✨ Features
- dodai-showcase-web, the topcoat showcase as a WebAssembly module
- Charts category from plain shapes (filled polygons in Plot), shown live in the web showcase
- every chart of the gpui showcase in the web Charts category (73 charts in 11 sections, from dodai-charts layouts)
- status, KPI and dashboard charts; stepped horizon strips; heavy sections redraw slower
- badge, alert, chip, card, snackbar and dialog from the shared component recipes (iced 22 -> 28 of 128)
- banner, toast, popover, rich tooltip, kbd and breadcrumb (iced 28 -> 34 of 128)
- radiance cascades solver for 2D light with shadows
- dodai-ui facade crate, designs, building blocks and toolkits behind features
- themes example, feature-gated toolkit adapters
- radiance cascades demo in the showcase (Light group, movable lamp)
- named boxes - card, alert, banner, snackbar, toast, chip, badge, avatar, code block, tooltips, popover, dialog, kbd, skeleton, fab, toolbar, segmented, breadcrumb, pagination, stepper
- gizmo plus/minus zoom buttons, whole-gizmo and backdrop opacity, tests
- gizmo home, plus and minus are dodai-icons (drawn bars only without the icons feature)
- every gpui component (126/126): nav, data, form, overlay, time, theme pickers, effects; overscroll physics moves to dodai-core
- Motion and Behaviour pages, a frame for every catalog component (axis gizmo, dialogs, trees...), icons from the dodai-icons pack, coverage enforced by the build, catalog summaries
- shaders in each design's own palette, glass baked so it shows in every export; document the format limits
- toggles, slider ticks, icons and navigation read the design's Sizes and navigation tokens (tree indent was overridden by the kit style)
- arrow, Home and End keys rove choice groups, ratings and steppers by the shared dodai-core rule
- surfaces glide to new colours over the theme's motion (hover, press, theme change) instead of snapping
- menu dropdown keys (shared dodai-core rule), slider and carousel keys
- dodai-diff compares two renderings by pixels and by layout cells, per file or per directory
- scripts/compare.nu and the way to use it
- capture-gpui.nu screenshots each gpui showcase section for the comparison
- frame grid example and compare-frames.nu compare gpui components with the design frames by numbers
- 16 more components in the frame grid; names with a slash compare
- frame grid gains Switch, Checkbox, Stepper, Skeleton, IndeterminateBar, CircularProgress, NumberStepper, CodeBlock
- frame grid gains Segmented, Accordion, Menu, ListItem, SearchBar
- Voronoi diagram - pure cells, nearest site and Delaunay links; gpui VoronoiChart; showcase and model plot (bevy, design spec); capture-gpui by window id
- Voronoi variants - heatmap, territories, metrics, power diagram, relax, k-NN, probe, pie and mosaic; pure raster layer; showcase demos
- Voronoi axes and hover neighbour links
- Voronoi bounds and square
- Voronoi model plot merges same-region cells into territories
- model plots for Voronoi heatmap, territories, power diagram, pie and mosaic
- combobox arrows and Enter, tree Left/Right, switch and slider thumb and sheet handle from the design tokens
- glow intensity 0.15 (was 1.0 / 0.4 on light) in the theme, tokens, spec, design file and showcase
- code block, fab, progress bar, pagination, rating, stepper, search bar, accordion, toolbar, app bar, navigation bar, tree row
- spec options include chart height/title/format and attributed fns
- spec is toolkit-agnostic - properties, events and content per component; gpui sources move to an appendix
- conform report - canonical spec names vs each toolkit; spec text free of gpui wording
- spec-named builders (Badge, Avatar, Breadcrumb, Accordion, Alert)
- spec-named Button, Divider, Heading, Text, Tag, Spinner, Chip builders
- Toggle, Checkbox, Radio, Slider, ProgressBar builders; spec and catalog include macro-made gpui components
- spec-named Card, Banner, Snackbar, Dialog, Segmented, Pagination, Stepper, Rating, ListItem, Tabs, TextInput builders
- spec-named builders for the remaining components (overlays, menus, nav, pickers, data, forms, time)
- builders with real properties: orientation, length, style, wavy, dot, banner, level, size, width, headline
- builders take content in the constructor and the rest as properties, as the spec lists them
- Tabs closable and add; conform counts bevy ControlKind variants as the spec events
- UiDisabled state; disabled on Chip, IconButton, Segmented, Tabs, Slider, RangeSlider, Knob; conform expands bevy choice macro
- Avatar tone and solid via UiTint
- ControlKind::Remove (tag chips) and Dismiss (Escape on sheets, dialogs, palette, drawer)
- Banner dismissible with a close button that sends Dismiss
- ControlKind::Sort sent when a data table header sorts
- DataTable filter and height
- DataTable selectable checkbox column with select-all and Change
- playback and motion, toggle variant/icons/animation/indeterminate, loading container, circular progress tone/thickness/label, skeleton circle/sweep; Playback and CheckboxVariant move to core
- tabs extras, clock face/seconds/digital/offset, stopwatch laps, timer finish, tap tempo beats, count up affixes; ClockFace moves to core
- Button elevated/corners/radii/cut_gap/shimmer, Card and Panel accent/corners/border/scope, Kbd corners, deferred builder changes
- carousel layout/select, snap stack pages/dots/arrows/autoplay, accordion and segmented motion
- navigation, sheets, bars, banner/snackbar actions, dialog card; placement enums move to core
- slider step/ticks/centered/icon/label/bubble/format, avatar status, chip leading/filter/elevated/remove, list item, fab/icon button, command palette run, combobox options
- Select, menu items, popover placement/width/bare/close_on_click, hover card, split button
- text input value/label/filled/bare/corners/disabled/submit, form field states, OTP rules and complete, date/time/search/tag/colour/drop/input box properties
- pickers (selected, range, month, time, twelve hour, minute step), table weights/selected/sorted, column width/numeric, tree item disabled/icon/expanded and selected path
- split pane, page grid, image, select option swatches, code block, search view, dialog surface, fab variant, icon badge count, timeline time, feed push_all, live push; ImageFit to core
- icon, entry scope key/delay, scroll area horizontal, responsive shell rail, theme selector popup surface; docs: names bevy does not carry
- axis gizmo axes, lazy margin, code block language; fix clear_fields queue conflict; guard test for double message-queue parameters
- half-star Rating (f32 value), ThemeSelector system entry following the OS mode; banner close button no longer stretches the banner
- responsive shell menu button, drawer and collapse handle; cascading menus (MenuItem::submenu, ControlKind::SelectSub)
- spec-named HTML builders (Tag, Badge, Avatar, Divider, Heading, Toggle, Checkbox, Radio, Skeleton, Breadcrumb, Rating)
- Button, Tabs, Segmented, Select, TextInput, Slider, ProgressBar, Pagination, CircularProgress builders
- Knob, RangeSlider, Menu builders
- Icon, Panel, Stepper, NumberStepper, Timeline, TreeView builders
- Alert, Banner, Snackbar, Card, Kbd, Chip, Fab builders
- Toolbar, Navigation{Item,Bar,Rail}, TopAppBar, SearchBar, Accordion builders
- Dialog, BottomSheet, SideSheet, Popover, Toast, Text builders
- List, Table, CodeBlock, Label, Image, OtpInput builders
- DatePicker, TimePicker, Combobox, Stat, Link builders
- IconButton, IconBadge, SplitButton, FormField, menus, HoverCard, BottomAppBar, ScrollArea builders
- NavigationDrawer, SplitPane, SearchView, Carousel, CountUp builders
- Scanlines, GlowLayer, FrostLayer builders
- Markdown, Clock, Timer, Stopwatch, TapTempo builders
- DateInput, TimeInput, TagField, FileDropZone, DataTable builders
- ColorPicker, Command, CommandPalette builders
- FullScreenDialog, DialogCard, ModalDrawer, FabMenu builders
- PageGrid, SnapStack, TreeNavigation builders
- DateTimePicker builder
- syntax colours in CodeBlock
- builders_page example to check the builders in a browser
- cut corners in the design file from per-role shape tokens (Tag, Fab)
- uppercase labels and scanline bars on cut shapes in the design file
- SearchBar cut corners
- per-corner shape tokens per role; design file draws round, cut and scoop corners and no pills where a design has none
- Sparkline labels(): hover shows the point's label, value and change from the point before
- Sparkline and KpiTile with hover details; shared spark_tip in core
- Needles sparkline style; Sparkline in topcoat and bevy
- Button variants draw the button role's corners (cut, round, square) and scanlines
- bar bubble lists series and total; selection outlines the column and keeps its bubble open; shared selected/on_select
- Focus::pinned keeps the selected item's bubble open; waterfall and treemap use it
- pie shows a bubble for the hovered or selected slice
- popup(bool) switches the item popup off on bar, waterfall, treemap and pie
- popup_title, popup_with, popup_placement and popup_pinned
- popup defaults to the right of the item and flips left at the window edge
- linked Usage card - bars per day and a donut, selecting one filters the other
- PieChart with donut, legend, slice popups and app-owned selection
- PieChart with donut, legend, slice popups and select; shared pie_tip and pie_turns in core
- KpiTile; shared kpi_change and kpi_chip in core
- PieChart gap/explode/colors/arc/selected_color/center, Sparkline color/smooth/area/marker/all_points, KpiTile format
### 🐛 Bug Fixes
- the nightly holds libc, mio and xattr back (libc 0.2.190+ drops ENOATTR)
- cargo-deny chrono advisory (jiff for the UTC offset, slint's chrono ignored)
- pin slint 1.18.1 (1.19 pulls fontique 0.12, which fails on linux-gnu)
- cargo-deny chrono advisory (jiff for the UTC offset, slint's chrono ignored), clippy + fmt on the web showcase
- escape | inside the wire table's code spans
- refresh the dodai-freya lockfile (stale after the 0.1.6 bump; bump_version now does it)
- themes example uses TuiTheme
- tab style test no longer assumes every design underlines the active tab
- rustdoc links in dodai-bevy and dodai-ui, sorted source scan so the catalog is the same on every OS
- design.nu scans gpui sources in nu, no rg needed on the runner
- progress bar thickness from the bar-thickness token; Tag frame from tokens; frame diff captures the window by id and reports content boxes
- frame grid packs cells at the design frame sizes, no overlap; opens on the biggest display; scale from the screenshot
- content box tolerance 6, a faint track was missed
- frame grid builds Banner, IconButton, text frames the way the design frame does
- grid cells have room so nothing is cut; Banner and Toast frames follow the gpui tonal banner and toast
- Breadcrumb frame from gap, size and colour tokens
- Banner and Fab frames use the design's kit tokens; diff prints middle colours and bg
- Fab frame radius from the shape token
- sample the flatten colour in each cell's own free corner
- spec chart summary takes the first doc line; VoronoiChart summary
- Voronoi axis labels legible and inside the plot; feat(design): spec lists every component and chart option; refresh catalog for iced
- checkbox box and mark use the Checkbox shape role, not the card radius; builders demo example
- rustdoc links in core and bevy; parity doc scan accepts unit structs
- checkbox draws a tick (or dash when mixed) instead of a filled square; demo shows code block and select
- dismissible banner uses a small close button
- dismissible banner no longer doubles in height
- dropdown chevron points down/up; theme selector lists only the active design's variants (as gpui)
- copy confirmation and shell menu use drawn icons, not text glyphs
- follow_system_appearance observes every window, not only the first
- copy confirmation gap from theme spacing
- Toggle, Checkbox and Radio list only the properties they use; parity counts macro-made components
- property values use spec words (motion, selection animation, icon), not Rust type names
- clippy clone_on_copy
- DialogCard footer wraps; builders_page picks a design family and shows the overlays
- window-id.js never matched the frames window; compare-frames polls for it
- list-selected token per design; Switch frame renamed Toggle; gpui ListItem frame matches the design
- CodeBlock frame uses the same fill and code as gpui
- SearchBar is control height
- live preview cards share a top edge
- topcoat menu divider and sub-menu opener no longer add extra space
- depend on dodai-topcoat through the workspace so it carries a version
### 💄 Style
- cargo fmt
- cargo fmt (egui glow buttons)
### 📚 Documentation
- mention xilem (masonry, vello) as a planned toolkit
- generated toolkit glue (TokenSpec + dodai-gen)
- DESIGN.md for the OpenPencil spec, linked from the README
- regenerate PARITY.md (gpui sizes/look counts)
- naming conventions shared by the spec and every toolkit
- value types instead of parameter names, full descriptions, no Rust paths or gpui plumbing; rename show_value/show_rate/show_sites to value_label/rate_label/site_dots
- regenerate PARITY.md
- drop a redundant intra-doc link target
- bar demos use popup_placement, popup_title and popup_pinned
- changelog for 0.2.0
### 🔄 CI
- bump softprops/action-gh-release from 2 to 3 (#4)
- bump actions/upload-artifact from 4 to 7 (#3)
- bump actions/checkout from 4 to 7 (#1)
- machete ignores deps used via #[path] in dodai-showcase-web
- publish only frost, fx, spec, core, icons, gpui, shaders, topcoat and bevy
### 🔧 Chores
- Gitea repo lives in the Dodai-Tech org
- regenerate spec and parity
- regenerate topcoat css export
- conform also holds a toolkit to the charts it defines
### 🧪 Testing
- smoke-render every fourth theme in CI (DODAI_ALL_THEMES=1 for all)
- otp and form field
- tab extras and dropdown chevron; fix a stray doc line on DataTable::corners
- carousel, clock, shell and motion behaviour; test app runs deferred builders and settings
**Full Changelog**: https://github.com/Dodai-Tech/dodai-ui/compare/v0.1.6...v0.2.0
## [0.1.6] - 2026-11-16
### 🐛 Bug Fixes
- pin xattr 1.6.1 (1.7.0 fails on linux-gnu), regenerate dist
- hold libc at 0.2.189 and mio at 1.2.4 (libc 0.2.190+ drops ENOATTR, xattr 0.2.3 needs it on linux-gnu)
- inputs no longer take the app-wide frost (overlays only)
### 🔧 Chores
- freya lockfile for 0.1.5
- move the repository to Dodai-Tech/dodai-ui
**Full Changelog**: https://github.com/Dodai-Tech/dodai-ui/compare/v0.1.5...v0.1.6
## [0.1.5] - 2026-11-15
### ✨ Features
- a frosted design sits on its own picture so the blur shows (dodai_core::design_picture; gpui draws it unless the app set a wallpaper)
- live window blur (set_window_blur): the OS blurs the desktop behind a see-through canvas
- each frosted design sits on its own faint picture so the blur shows; brighter, more saturated Dodai glass
- canvas keeps the smooth gradient; glass blurs a hidden design picture; containers keep their wash, controls are frost only
- cards and bars are the layout (gradient only); panels, popups, fields, buttons and tags take the frost
- the layout keeps the gradient everywhere; the app-wide frost applies to overlays only
- no design is frosted by default; Dodai keeps its gradient everywhere and suggests frost
### 🐛 Bug Fixes
- keep the design's gradient canvas; the design picture is opt-in; window blur keeps the gradient
- a frosted surface drops its gradient wash; it shows the blurred backdrop only
### 🔄 CI
- check dodai-fx without the frost features (dodai-frost needs rustc 1.87)
- freya formatting, broken intra-doc links to Surface
- nightly upgrades compatible requirements and releases a patch (like gitkraft's auto-release); majors by hand
### 🔧 Chores
- freya lockfile for 0.1.4
**Full Changelog**: https://github.com/Dodai-Tech/dodai-ui/compare/v0.1.4...v0.1.5
## [0.1.4] - 2026-11-15
### ♻️  Refactor
- one surface-mix API in every toolkit (SurfaceMix, set_surface_mix, surface_fx_for); Dodai frosted by default **[BREAKING]**
- Surface is the one API for every surface effect, app-wide (set_surface) and per component; the flat resolved struct is ResolvedSurface (Theme::resolve_surface, resolved_surface) **[BREAKING]**
### ✨ Features
- Dodai is frosted by default in every toolkit; other designs have the same options, off (Theme::default_surface, surface_fx_for)
- re-export dodai-frost as dodai_fx::frost (features frost, frost-gpu); dodai_frost::Glass is now FrostParams **[BREAKING]**
- SurfaceMode (Off, Design, Frosted, Signature, Custom) in every showcase; showcases start on the design's own surface; README surface section; publish order frost before fx
### 🐛 Bug Fixes
- an explicit Frosted reads as Frosted on designs frosted by default
### 🔄 CI
- ignore phi_NNNN_ numbering when checking kernels.wgsl
### 🧪 Testing
- Surface presets, and(), apply() and round trip; egui set_surface round trip
**Full Changelog**: https://github.com/Dodai-Tech/dodai-ui/compare/v0.1.3...v0.1.4
## [0.1.3] - 2026-11-15
### ✨ Features
- glass on every container and input field in every toolkit (gpui panes, popups, pickers, toasts; iced fields; bevy inputs; web fields/lists; yew, leptos, egui, freya)
- alerts and tooltips take the glass; floating surfaces keep a minimum opacity where content behind cannot be blurred
### 🐛 Bug Fixes
- opaque floating popups in dark Dodai, Select::popup_surface frost/opacity
- frosted glass on popover, command palette, autocomplete menu, date/time/color pickers and toasts
### 📚 Documentation
- don't intra-doc-link the feature-gated schema()
**Full Changelog**: https://github.com/Dodai-Tech/dodai-ui/compare/v0.1.1...v0.1.3
## [0.1.1] - 2026-11-15
### ✨ Features
- per-design spinner sets (Dodai quad/grid/orbit/courses, Cyberpunk glitch/scanner/data/bars, Neo-Brutalism shuffle/hop/pillars/steps, Material 3 ring/petals/bounce); gpui Spinner .style()/.size(); showcase shows them
- shared base set plus per-design custom ones; Material 3 arc and loading indicators under Spinners; cyberpunk reticle
- Material 2 classic arc, Dodai sweep ring
- per-design progress bars (hud, stripes, stones), M3 wavy indeterminate; smoother arc spinners
- iced draws Classic/Sweep as real arcs; web Courses stays in its box
- group shared vs per-design spinners and progress; squircle Sweep; circular progress only in Material
- skeleton placeholders live in the shared card
- shared/per-design Loading page in every toolkit (model, web, dioxus, iced, bevy); styled progress bars; squircle Sweep
- Material wavy/circular progress in every model toolkit; spinners for egui, slint, freya, yew, leptos
### 🐛 Bug Fixes
- real stroked arcs for Classic and Sweep, Courses stays in its box, Quad squares no longer overlap
- bevy styled bars update in place (no flicker), web shuffle offset, iced DODAI_SIZE
### 🔄 CI
- msrv job retries the flaky toolchain install
### 🔧 Chores
- drop unused workspace dependencies (cargo warnings on every run)
- drop duplicate top spinner demo
- bump freya and shader-kernels literal versions to 0.1.1
### 🧪 Testing
- arc dot count
**Full Changelog**: https://github.com/Dodai-Tech/dodai-ui/compare/v0.1.0...v0.1.1
## [0.1.0] - 2026-11-12
### ♻️  Refactor
- drop sample themes, keep Spec builder ready for new themes
- split charts_extra into family modules (trend, flow, distribution, part_whole)
- responsive structured layout (min_w_0, max-width centered body, narrow sidebar, header chips row)
- merge design system and theme into one panel
- single dodai-shaders crate for CPU and GPU (gpu feature + rust-gpu build of the same crate); drop dodai-shaders-gpu and -kernels
### ⚡ Performance
- optimise deps in dev profile (6->55 fps), alloc-free entry ids, keep looping demos off All page; DODAI_AUTOSCROLL fps probe
- cached bind groups, lock-free pipeline cache with background prewarm; gpui opens the GPU off the UI thread (CPU until ready)
- cull off-screen sections and icon groups (lazy), pace shader renders, compile GPU pipelines on demand, redraw shaders at their fps
- pies with different looks no longer share state (tween never settled, redrew every frame); next_frame() tally for finding what keeps redrawing
### ✨ Features
- legendary themes design system with Cyberpunk theme for ratatui, iced, gpui and topcoat
- chamfered canvas button with hover/press/glow
- 3-row chamfered slab buttons
- configurable glow intensity; iced button glow no longer clipped
- shape kinds/corners, component tokens, Spec builder, 4 new themes
- complete themed component library with shaped widgets
- complete themed component library
- theme-driven component parity
- full component CSS, per-theme data-theme blocks
- themed components over topcoat CSS, SSR showcase
- themed components over topcoat CSS, SSR showcase
- themed components over topcoat CSS, SSR showcase
- themed component library and showcase
- generated .slint theme library and showcase
- themed components and showcase
- themed UI plugin, shader chamfers, showcase
- table, feedback, menu, nav, dialog, select, theme selector, text input
- Knob, vertical Slider direction; docs: component coverage
- per-component scanline texture toggle (core with_scanlines, gpui set_scanlines)
- Card, IconButton, Fab, Navigation (bar/rail/drawer), TopAppBar, SearchBar
- design-system (family) selector; showcase uses dropdowns only
- sheets, full-screen dialog, snackbar, range slider, carousel
- DatePicker, TimePicker
- toolbar, empty state, rating, stepper, timeline, color picker, drop zone, tag field, sortable table
- TreeView, SplitPane
- CommandPalette, Combobox
- SearchView, RichTooltip, IconBadge
- charts (line, bar, pie/donut, sparkline, gauge, radar, scatter, heatmap), more showcase, docs
- merge new components and charts into main showcase
- slider ticks/readout/format, vertical range slider; showcase sidebar with categories + filter
- slider value bubble above/below thumb
- chart config (format, y-range, title, stepped, value labels), aligned line x-axis, sidebar up/down nav
- 9 new chart types (stacked area, histogram, waterfall, funnel, candlestick, box plot, radial bar, bubble, treemap) + showcase
- pie/donut slice gaps and hover pop-out; showcase DODAI_CAT/DODAI_ONLY dev env
- motion primitives (Easing, Motion, composable Curve), sparkline tip markers
- export Marker, pie_hit
- PieChart selection (click toggle, controlled .selected/.on_select) with outline
- entry fade for all charts, Tween, animated pie pop, configurable selected_color (default accent)
- entry fade on 44 non-chart components via shared motion::entry
- EntryKind (fade/rise/drop/slide/none), grow() value-in for progress, slider, range, knob, gauge, bar, line, pie, radial, histogram
- Animation showcase category (settings, easing curves, loading, docs), global + per-section entry dropdowns, clamp overshoot easing
- EntryScope — per-section entry style overrides every component inside
- composable EntrySet; per-section effect chips (add/remove to compose)
- per-section Animations chips in a right-hand column
- dodai-icons crate (framework-agnostic icon geometry) + gpui Icon, sidebar icons
- per-effect duration via hover popover on animation pills; section content no longer shrinks
- Panel::subheader; animation pills below each section title with per-effect duration hover popover
- glow slider + scanlines toggle in Design system panel
- per-section replay (no global reset) + play/loop/stop player; Repeat/Stop icons
- Panel::scope applies entry effects to inner components only; drop Global chip
- configurable fill/value-in duration (EntrySet::with_grow_ms) + Fill pill popover per section
- entry animation on Snackbar, Toast, DialogCard, Legend, Sparkline
- entry animation on text components; showcase Loading page (spinner, indeterminate, progress, skeleton)
- Spring easing, stagger delay (per-section Stagger pill), Spring panel on Animation page
- dense canvas Heatmap with hover readout; showcase heatmap 24x64; Loading panel has no animation pills
- Playback (Loop/Once/Stopped) for Spinner/IndeterminateBar/Skeleton; Loading player with duration
- value-in animation for funnel, waterfall, candlestick, box plot, bubble, treemap, stacked area, radar, scatter, dense heatmap; CountUp; gauge count-up label
- eased transitions for tabs, toggle, checkbox, radio, accordion, slider thumb
- button hover/press blend + press nudge; skeleton shimmer sweep
- Play button deselects when the run ends
- shape-adaptive shimmer via ShapeStyle::with_shimmer; Button::shimmer; skeleton uses it
- per-section animation controls only where they apply
- real single/multi-line text inputs, drop legacy dodai_input demo
- physics easings (bounce, elastic, back, anticipate, spring presets), spring toggle thumb; sidebar subsections (Animation: Entry/Physics)
- subsection headings in page body; category/subsection click scrolls to top
- ResponsiveShell (collapsing sidebar drawer) + DesignSystemTree (tree/dropdown); showcase uses both, glow+scanlines in one row
- DesignSystemTree::properties; glow/scanlines shown under Cyberpunk
- DesignSystemTree children collapsible by clicking the active system
- tree expansion is global; picking a section re-opens design systems
- per-button cut corners (Corners presets + set/get), showcase picker
- Panel/Card .corners(), theme-wide set_corners(), showcase controls
- .corners() on all shaped components (Tag, Select, Toast, Tabs, Menu, ...)
- ShapeSystem — corner primitives, scale, roles, presets, lerp, outline
- composable ShapeSystem (per-role kind, with_role/scale/style, Px size), Theme::with_shape_system/shape_for
- dodai-charts-core (pure chart logic) + gpui components/charts features; CI, publish order, dioxus+bevy jobs
- RenkoChart, DepthChart, Gantt, ChartStack, LineChart secondary y axis
- candlestick extras (Heikin-Ashi, OHLC, volume, overlays, RSI/MACD panes, markers) + heatmap gradients
- dodai-shaders crate (56 CPU shaders: cyberpunk, Material 3, Matrix, retro, pixel art, nature), gpui ShaderView + Shaders showcase category, standalone gallery
- 34 new shaders (90 total), Player (fps cap, adaptive resolution), faster scheduling/bloom/fireworks/pico16, half-block export, bench
- Ghostty family (17 Rust ports), 19 more retro terminal/monitor shaders, presets, gallery + showcase integration (126 shaders)
- dropdown selection, source/effect tags, chain chips in playground; gallery legend
- sharper default (pixel 2, up to 960x540, 10ms budget)
- GPU route - same Rust shaders compiled to WGSL via rust-gpu, wgpu host crate, ShaderView GPU path with CPU fallback
- Blade Runner-inspired scenes and effects, rebuilt rain city (137 shaders, GPU kernels regenerated)
- Ghibli family: 6 painted 2D scenes, 2 cel-shaded 3D scenes, 2 post effects, presets (147 shaders, GPU kernels regenerated)
- 8 more pixel-art scenes and 3 pixel post effects (158 shaders, GPU kernels regenerated)
- own showcase category; redo meadow/clouds/forest; 6 new scenes, 5 new effects, presets (169 shaders)
- DMT Hyperspace section (sacred geometry, visionary-style figure/eye, 7 effects, 8 presets) + Mandelbrot zoom in Cosmic; 187 shaders
- glow_waves generator, a palette variation of the Shadertoy wave shader
- top bar fills the width; Shaders sub-groups by kind (Playground, Sources, Effects, Presets)
- every shader shows on every design; Shaders sections named for what they look like
- shaders grouped by look (8 source groups, 6 effect groups) with the family as a chip; groups table in dodai-shaders
- featured shaders first in each group, the rest by name
- NavigationItem::expanded (tree branch chevron); showcase sidebar folds categories and shader groups
- playground above All with no count; shader entries count shaders and presets
- ShaderView::transparent (light on nothing, for overlays); Waves & flow cards use it; glow_waves loses its checkerboard; card pictures no longer collapse
- add the dodai-ui app icon (glass layers on a gradient foundation) with generated platform assets and a macOS Dock icon
- new dodai-ui logo - a UI (header, sidebar, cards) built on its dodai, the timber sill frame of a Japanese house on its foundation stone
- Dodai UI logo as window icon and beside the title
### 🐛 Bug Fixes
- match cyberpunk.net button shape (bottom-right chamfer only), rename examples
- solid slab buttons, headless HTML dump for screenshots
- outline button uses block-glyph frame with cut corner
- top-align panel children
- tab indicator follows cut corner
- pie slices tessellated as convex wedges, no gaps
- pie wedge deref compile fix
- donut drawn as filled annular sectors, no stroke artefacts
- pie/donut slice gaps are constant-width parallel straight
- pie wedges split only past half a turn, fewer AA seams
- key body by category so entry animations replay on every section click
- compact per-section animation chips
- entry wrapper is a flex row so children keep content width
- sections full width, animation chips overlay top-right
- section wrapper is flex column so sections fill width
- entry wrapper flex column keeps children stretching; ListItem icon; showcase category icons; full-width body
- entry wrapper flex column so panels stretch horizontally
- replay re-keys only inner components (Panel::scope_key) so the panel no longer flickers
- fill duration enables grow without entry effect; replay on fill/stagger change; Play shows selected
- loop/play length from entry+fill+stagger, no hardcoded gap
- pin libc 0.2.189 (0.2.190 removed ENOATTR; xattr 0.2.3 via gpui breaks on Linux)
- Fill/Stagger chips toggle on click
- update tests/examples for colour theme names
- no animation controls on shader sections
- rain/snow/matrix_depth moved up; blade rain head on leading end; flow regression test + example; kernels regenerated
- energy_rise bands are level and soft; README: no run-shaders recipe
- the section jump rows go under the chosen sub-group, not after the last one
- use PI in energy_rise (clippy approx_constant)
- searchlights never drew (beam got the horizon as its y); example listing shaders that do not move
### 📚 Documentation
- add changelog
- update component coverage
- readme motion section + push-all
- describe Cyberpunk as a cyberpunk-inspired theme
- fix unresolved GaugeStyle intra-doc link (rustdoc -D warnings)
- gpui features, motion; ci comment
- gpui gap analysis across the four designs
- gap status
- add the Audit and Fuzz badges
- this repo's agent rules as a project skill in .agents/skills
- the agent skill for this repo lives in the global skills repo again
- showcases in the other toolkits
- 0.1.0 changelog covers spinners, icon picker, menus, All sidebar
### 🔄 CI
- per-crate jobs (base core/icons first, dependents need base); fix rustdoc link errors
- drop needless drop(queue) (clippy drop_non_drop on Linux), run macOS jobs only on GitHub
- kernels entries sync job + manual/weekly full wgsl rebuild check
- harden cargo network retries on the flaky self-hosted runner
- retry the rust toolchain install once (static.rust-lang.org downloads flake on the runner)
- bump rustls-webpki, ignore slint-pinned quick-xml advisories
- merge pull requests when CI is green, leave Dependabot majors for review
- merge Dependabot major bumps too when CI is green
- nightly update also takes major bumps (merged only when green)
- move macOS jobs to their own job (matrix not allowed in job-level if)
- add Forgejo Actions workflows for Codeberg runners
- Forgejo release script, optional sudo on Codeberg runners
- rustfmt and clippy fixes for stable 1.100; msrv checks topcoat lib only
### 🔧 Chores
- rename project to legendary-ui
- scaffold egui/slint/dioxus/leptos/yew/bevy adapter crates
- move dioxus/leptos examples into their crates
- unused var
- multi-remote push/pull/release recipes (from tokenburn)
- force/per-remote variants, fast-fail ssh, gh check (from pi-tokenburn)
- sync Cargo.lock (dodai-charts-core dependency)
### 🧪 Testing
- fix per-effect duration expectation
- headless render smoke test (22 components x every built-in theme)
- publish-order test checks ordering, not a stale crate count
- shared tests check contracts, not design names; per-design assertions move into each design's own tests
- showcase category count allows Surface effects
