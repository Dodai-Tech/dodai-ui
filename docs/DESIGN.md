# Design spec (OpenPencil)

Dodai ships its design as data, not as a hand-drawn file. Everything below is generated from the
same token sources the toolkits read. gpui is the reference implementation while visual recipes
are being aligned; each component row in the spec links its gpui source. Generated frames can still
differ from gpui and require visual comparison.

## What is in the repo

| path | what | tracked |
| --- | --- | --- |
| `dist/design/<system>/<theme>.tokens.json` | tokens per design system (a folder) and theme (a file), W3C design-token format | yes |
| `dist/design/components.json` | catalog: every gpui component, its summary, whether it draws anything, and the toolkits that also have it (from `docs/PARITY.md`) | yes |
| `dist/design/motion.json` | the motion data every toolkit animates from: duration scale, sampled easing curves, entry effects, overscroll feels (`dodai-showcase-model --example motion`) | yes |
| `dist/design/spec/<system>.md` | written spec per system: colour roles, typography, spacing, shape, effects, motion, surfaces, sizes, look switches, navigation, button looks, surface families, charts, components | yes |
| `dist/design/dodai.fig` | design file for [OpenPencil](https://github.com/open-pencil/open-pencil) (also opens in Figma-compatible tools) | no, build it |
| `scripts/design.nu`, `scripts/design/build.js` | the generator | yes |

The five systems are Cyberpunk, Material, Neo-Brutalism, Dodai and Swiss.

## The design file

One variable collection per system, one mode per theme (the design's own theme is the default
mode). Switching a mode in the editor recolours everything bound to variables. Pages per system:

| page | what it draws |
| --- | --- |
| Foundations | colour roles as swatches, type scale, spacing, radius, scalar tokens |
| Button | every variant and state |
| Surfaces | one component set per Kit family (the `kit/*` tokens gpui draws from) |
| Controls | Switch, Checkbox, Radio, Slider, Progress, Input, Tab (off/on) |
| Feedback | Badge, Alert, Chip, Card, Avatar, Snackbar, Dialog, with the recipes of `dodai-core/src/component.rs` |
| Components | a frame for every other component of the catalog (inputs, pickers, actions, navigation, data display, overlays, shells, effect layers, typography, the axis gizmo with its home, plus and minus buttons) and the hover, focus, error and disabled states of the interactive ones. Glyphs are icons of the design's own `dodai-icons` pack, not font characters |
| Charts | every chart of the showcase, drawn from the showcase model's plots (the same scene gpui, bevy and the web draw: the design's gridlines, cut corners, glow and hatching; the spec lists the rules) |
| Icons | all 1769 icons of the design's pack (Stroked for Cyberpunk, Bold for Neo-Brutalism, Material Symbols for Material and Dodai), vectors bound to the text colour |
| Symbols | the 264 dashboard symbols by group (vehicle, medical, military, industrial, aviation) |
| Surfaces & glass | the design's frosted glass (tint, blur, saturation, edge) over the showcase backdrop at three blur radii, the three translucency choices (Solid, Clear, Frosted) side by side, and every texture and effect the design owns, as the same vectors the web toolkits draw |
| Shaders | a thumbnail of all 199 shaders by family, rendered on the GPU by the code every toolkit runs, in the palette of the design's own theme (`shaders-<design>.json`) |
| Motion | the duration scale, all 18 easing curves, every entry effect at five points and the overscroll feels, drawn from `motion.json` |
| Behaviour | the components that draw nothing themselves (`EntryScope`, `Follow`, `Interact`, `Lazy`, `Live`, `PageGrid`, `Feed`, `DodaiTheme`), each with what it does |

Plus one **Catalog** page listing each component and the toolkits that have it. Fills, strokes,
radii and sizes are bound to variables. Shapes baked from code (chart plots, textures, effects,
shader thumbnails, the glass backdrop) carry the colours of the design's own theme, which is why
that theme is the default mode.

## Regenerate

Needs `nu`, `bun` (runs `@open-pencil/cli`), a Rust toolchain and a GPU (the shader thumbnails
render on it). The generated inputs are not tracked: `dist/plots/` (charts), `dist/icons-design/`
(`dodai-icons --example design_icons`), `dist/surfaces/` (`dodai-showcase-model --example surfaces`)
and `dist/shaders/` (`dodai-showcase-model --example shaders`); `just design` writes them first.
The script tests use Node.js (22 in CI) for the JavaScript fixture checks; Bun is not required by tests.

```sh
just design                  # tokens export, catalog, .fig, spec, verify
nu scripts/design.nu catalog # dist/design/components.json
nu scripts/design.nu build   # dist/design/dodai.fig
nu scripts/design.nu spec    # dist/design/spec/<system>.md
nu scripts/design.nu verify  # .fig carries exactly the token variables
nu scripts/design.nu check   # catalog and spec are up to date (what CI runs)
```

Run `just design` and commit the result after changing a token, a component, or a toolkit's
coverage. CI fails on a stale catalog or spec.

For font-specific comparisons, build an alternate file without replacing the default. The opt-in
font checker covers Kbd, Tag, the two typography fixtures, the primary-idle Button label and the
Components-page TextInput placeholder.

This selects the first family of each default-theme stack, as gpui does, and fails if OpenPencil
cannot load a face. It does not silently substitute another family. OpenPencil may load local or web
fonts; the file does not make the font available to another machine. Install the same faces for gpui
and OpenPencil before comparing (get approval before installing fonts): gpui can fall back when a
face is missing, and font versions and renderers can differ. The alternate build is not reproducible offline unless those faces are available
locally or cached. The checker covers the named fixtures, not the rest of the design file or other
modes. Material gpui Button and TextInput use the body family (first family `Roboto`) and 14 px at
their unspecified default sizes (`crates/dodai-gpui/src/button.rs:439–461`, `text_input.rs:843–876`,
`crates/dodai-core/src/material/mod.rs:24–34`). TextInput's placeholder uses the inherited font and
`round(size × 1.45)` line height (`text_input.rs:675–707,843–876`); the fixture applies those settings.
The font checker verifies the requested family and Regular style, not the actual installed font file,
gpui's inherited weight, glyph shaping, fallback in gpui, text metrics or visual parity.

### Material Button/TextInput comparison pilot

This pilot uses the default Material theme, an idle Primary Button and an empty, unfocused 200 px
TextInput. The placeholder binds `kit/input-placeholder`. The exact
`scripts/design/material-pilot-targets.json` mapping selects only these two cells in the gpui grid;
other explicit mappings filter the comparison but not the window layout. These are instructions for a
future capture, not a claim that one has passed.

First check free disk space, a macOS display, Screen Recording permission, ImageMagick, the Rust
and OpenPencil tools, and the two font faces. **Get approval before installing anything**; do not
silently substitute faces. The preflight requires exactly one enabled, valid Roboto Regular and Roboto
Mono Regular in macOS inventory, but does not prove which files gpui or OpenPencil actually render:

```sh
nu scripts/design/material-font-preflight.nu
```

Stop if it fails; establish matching installed font files, versions and inherited weight on both sides
before comparing. After approval to build and capture, run the following from the repo root. Keep the
pointer away from the Button and close other `frames` windows. The script requires a single visible
window with the expected owner name and checks that its owner PID matches the launched process,
including immediately before capture. The lookup and capture are not atomic.
**Each comparison invocation deletes `dist/compare/material`**, so save any prior evidence
elsewhere first. The `.fig` remains local and is not synced to Figma.

```sh
nu scripts/design.nu build --font-system material --out /tmp/dodai-material-fonts.fig
```

Stop if the build fails. Then run the probe:

```sh
# Preserve both the probe output and its log outside the next invocation's output directory.
probe_dir=$(mktemp -d /tmp/dodai-material-probe.XXXXXX)
nu scripts/compare-frames.nu --design material \
  --fig /tmp/dodai-material-fonts.fig \
  --targets-json scripts/design/material-pilot-targets.json --probe > "$probe_dir/probe.log" 2>&1
probe_status=$?
cat "$probe_dir/probe.log"
printf 'Probe exit: %s\n' "$probe_status"
cp -R dist/compare/material "$probe_dir/output"
printf 'Probe evidence: %s\n' "$probe_dir"
```

Proceed only if the probe exits successfully and reports both squares in place. A probe checks the
16-point magenta square origins and crop alignment on that display, not widget appearance. Preserve
its screenshot, manifests, sizes and log before the next command removes the output directory:

```sh
comparison_dir=$(mktemp -d /tmp/dodai-material-comparison.XXXXXX)
nu scripts/compare-frames.nu --design material \
  --fig /tmp/dodai-material-fonts.fig \
  --targets-json scripts/design/material-pilot-targets.json > "$comparison_dir/compare.log" 2>&1
comparison_status=$?
cat "$comparison_dir/compare.log"
printf 'Comparison exit: %s\n' "$comparison_status"
cp -R dist/compare/material "$comparison_dir/output"
printf 'Comparison evidence: %s\n' "$comparison_dir"
```

Save the alternate `.fig`, font identities/versions, theme, state, display scale and tool versions
with the logs and `output` directories. They include the screenshot, manifests, sizes and, for the
comparison, the exported design PNGs and diff images. Inspect them by eye. Reported pixel percentage
and 8×8 mean-colour block percentage describe differences in the design-sized crop; they do not prove
font fidelity or interaction parity. The printed gpui/design content bounds describe detected
non-background pixels, not necessarily widget bounds. `outside` counts non-background gpui pixels
right or below the crop within the cell, including shadows and glow; left/above and background-blending
content are missed, and a cell-edge warning indicates possible clipping. `--fail-overflow` makes any
reported outside pixel fail. The default 100% block threshold is exploratory, not a parity gate, and
neither a successful probe nor a successful comparison establishes visual parity.

To check the diff tool without a display or fonts, run this opt-in smoke test with a `dodai-diff`
binary built from the current revision. It uses ImageMagick to exercise 2× scaling, top inset,
clipping and overflow. It does not test capture.

```sh
nu scripts/tests/smoke_design_diff.nu ./target/debug/dodai-diff
```

### Material ProgressBar-only pilot

`scripts/design/material-progressbar-targets.json` maps `ProgressBar` to the drawable node under
`Material / Components`; the local default `dist/design/dodai.fig` resolved it uniquely at 220 × 4 px,
excluding the same-name text caption. `check-compact-aliases.js` checks its source-derived 140/220
fill, 4 px gap, stop dot, paint bindings, rounded ends, child order and transparent root. These are
structural checks, not a rendered comparison (`crates/dodai-gpui/src/controls/bars.rs:207–269`,
`scripts/design/build.js`).

The exact Material mapping selects `DODAI_FRAME_PILOT=material-progressbar`, which limits the gpui
window and manifest to the matching 220 px, 140/220 bar. Other arbitrary maps filter the comparison,
not the window layout. The Button/TextInput pilot is separate. Use the default `.fig`; the cropped bar
contains no text, so matching Roboto faces is not required for its pixels. This does not establish font
independence for document loading or the Button/TextInput pilot.

After checking the display, Screen Recording permission, tools and capture approval, probe first:

```sh
nu scripts/compare-frames.nu --design material --fig dist/design/dodai.fig \
  --targets-json scripts/design/material-progressbar-targets.json --probe
```

Save the screenshot, manifests, sizes and probe log outside `dist/compare/material` before comparing:
each invocation replaces that directory. If the probe passes, rerun without `--probe`. A probe
checks origin alignment, not the bar's thin geometry. Inspect the exported design, screenshot crop,
diff image and printed sampled `bg` before interpreting overflow: the bottom-right cell pixel supplies
the background, and contamination can distort both transparency flattening and the outside count.
Overflow only detects sufficiently different pixels right or below the crop within the cell.
`--fail-overflow` makes detected overflow fail; `--max-blocks 0` is still not pixel parity because
8 × 8 mean-colour blocks can hide individual changed pixels. Inspect the pixel percentage as well,
and account for scale, antialiasing and crop rounding.

**First capture baseline (`c6383a56`, OpenPencil CLI 0.19.0):** the default Material ProgressBar at
140/220 passed the macOS probe (1/1 marker) at 2×. Both crops measured 440 × 8 pixels on sampled
background `#fef7ff`; the comparison reported 0.00% changed pixels, 0.00% changed blocks and zero
outside pixels. This is a match **within the tool's default 24/255 per-channel tolerance**, not exact
pixel equality. Comparing the captured RGB crop to the design composited over that same background
found 66 of 3,520 pixels with a nonzero channel difference, with a maximum difference of 17/255.
ImageMagick warned while reading the capture's PNG color profile; the conversion succeeded and the
normalized output was tagged sRGB. This result covers only this widget, state, scale and capture;
it does not validate the Button/TextInput pilot or other themes.

### Material IconButton pilot

`scripts/design/material-iconbutton-targets.json` maps `IconButton` to the drawable node under
`Material / Components`; the local default `dist/design/dodai.fig` resolved it uniquely at 40 × 40 px,
excluding the same-name text caption. The exact map selects `DODAI_FRAME_PILOT=material-iconbutton`,
which limits the gpui window and manifest to one default idle Ghost icon button with the vector heart
(`crates/dodai-gpui/src/surfaces.rs:234,337–383`). The constructor's glyph text is the accessible
fallback; the vector icon replaces it, so no text is drawn. The legacy `IconButton` frame keeps its
documented Outline variant. The fixture's icon ink is `color/on-surface-variant` for Material, inferred
from the palette role because `Theme::icon_button` is unexported: the exported
`button/ghost-idle-fg` is the primary role, not this ink.

```sh
nu scripts/compare-frames.nu --design material --fig dist/design/dodai.fig \
  --targets-json scripts/design/material-iconbutton-targets.json --probe
```

Run `--probe` first, save its evidence, then rerun without it as for the ProgressBar. **First capture
baseline (local IconButton changes on `c6383a56`, OpenPencil CLI 0.19.0):** the probe found its marker.
Both crops measured
80 × 80 px at 2× with identical content bounds of 34 × 31 px at (23, 24), and the comparison reported
0.09% changed pixels, 0.00% changed blocks, zero outside pixels and sampled background `#fef7ff`.
Comparing the captured RGB crop to the design composited over that background found 216 of 6,400
pixels differing at all, 6 of them beyond the tool's 24/255 tolerance and at most 36/255 apart:
sub-pixel edge differences in the icon, not pixel parity. This covers only this widget, state, scale
and capture. Icon ink, shape and icon selection remain inferred from source, not verified against a
second renderer.

### Material Divider-only pilot

`scripts/design/material-divider-targets.json` selects one drawable Divider under
`Material / Components`, excluding the same-named text caption. The exact mapping enables
`DODAI_FRAME_PILOT=material-divider`, which reuses the legacy 200 px horizontal Divider in a
single-cell gpui window. The local `.fig` exported a 400 × 2 px image at 2×, uniformly opaque
`#cac4d0`. The fixture binds `color/border`, which matches the resolved Material divider paint;
this is not a cross-theme divider token contract.

```sh
nu scripts/compare-frames.nu --design material --fig dist/design/dodai.fig \
  --targets-json scripts/design/material-divider-targets.json --probe
```

Save the probe evidence outside `dist/compare/material` before rerunning without `--probe`.
Inspect the physical row count and pixel differences as well as overflow: a one-point line is
sensitive to backing scale and crop rounding, and a zero block score can hide changes.

**First capture baseline (local Divider changes on `7b2d866e`):** macOS gave the window a 288 × 90
point viewport instead of the requested 288 × 89. The initial probe failed by two physical pixels
at 2×. After the harness began reporting the actual viewport, the probe passed (1/1 marker), and
both 400 × 2 px crops matched exactly in decoded 8-bit RGB with zero overflow. The line measured
`#cac4d0` on both sides. This verifies only this Material state and capture setup.

## Keeping it aligned

- **Tokens** are the contract: `verify` compares collection-qualified variable names in the `.fig`
  with the exported default-theme token files, using the same OpenPencil CLI as `build`. It detects
  missing, extra and duplicate names, but does not check values, types, modes or bindings. It cannot
  detect a core token omitted from the export.
- **Component geometry/bindings** are checked per component by `scripts/design/check-*.js` (run by
  `design.nu build`, mutation-tested in `scripts/tests/test_design_verify.nu`). Aligned so far (source-derived,
  never visually measured): Badge, Alert, Chip, Avatar, Switch, Checkbox, Slider, Radio, Progress, Input,
  Select (closed trigger), Tab (partial), Card, Snackbar, Toast, Dialog, Menu/Tooltip, Button, Tag, List,
  Divider, ModalDrawer, Fab/ExtendedFab/Ghost IconButton, Combobox, OTP, SearchBar, Date/Time inputs,
  Breadcrumb and StatusBar (idle previews), NavigationBar/Rail/Drawer/Item (geometry only),
  ColorPicker (unselected), Toolbar (container only), Accordion (open), Timeline (default Info),
  Rating (whole stars, glyph approximate), FormField (default with help), Banner (default Info), RichTooltip (short idle example),
  Popover (open non-bare panel), HoverCard (open panel), Table/DataTable (idle geometry subset)
  TreeView (unselected geometry subset), Pagination (page 2 of 10), Stepper (settled three steps),
  DatePicker (March 2026 grid), TimePicker (24h stepper vs Material dial layout), RangeSlider,
  FileDropZone (idle content) and NumberStepper (static subset).
  DropdownMenu/ContextMenu (open panels), Spinner (Ring override), CircularProgress (60%),
  Skeleton, IndeterminateBar (stopped), PropertyGrid (static rows), CodeBlock (plain text),
  IconBadge (count), Stopwatch and Timer (freshly stopped readouts), Panel, SplitPane, ScrollArea,
  TagField, ThemeSelector, DesignSystemSelector and TapTempo (static subsets); DateTimePicker,
  DateTimeRangePicker, Carousel, Image, Markdown, MenuBar, SelectOption, SideSheet, BottomSheet,
  FullScreenDialog, TopAppBar, BottomAppBar, SplitButton, FabMenu, TabItem, Tabs and ThemeSwitcherBar
  (static subsets), plus ResponsiveShell, SnapStack, SelectionTrack/Marker, SelectionMarker,
  TreeItem / TreeRow, TreeNavigation, TimelineEvent, Stat (CountUp), LoadingIndicator, CommandPalette
  and SearchView. Clock, Knob, Icon, InputBox, ProgressBar and AxisGizmo now also have static subsets.
  Other `put(...)` rows in `build.js` may still be schematic.
  The exported variable identities are verified; token values and component coverage are not complete checks.
- **Components**: add the gpui widget first, then its recipe to `scripts/design/build.js` (read
  variables only, never literal values). Toolkit coverage shows in `docs/PARITY.md` and the spec.
- **New design system or token group**: add it to the `groups` list in `scripts/design.nu` and to
  `scripts/design/build.js`.

## Coverage is enforced

`just design` fails when a catalog component has neither a frame on the Components page nor a row on
the Behaviour page, and when a frame uses an icon the design's pack does not have. So adding a gpui
component without drawing it (or listing it as behaviour in `scripts/lib/parity.nu`) breaks the build.

## Limits of the format

- The default generated file uses Inter for component text, including Kbd and Mono labels. gpui uses
  each theme's font stacks, so text metrics and glyphs can differ. An opt-in alternate build uses
  theme fonts for four fixtures (above); the rest still use Inter. OpenPencil bundles Inter; other
  faces depend on installed or fetched fonts, and some first-choice fonts are proprietary.
- Motion is drawn as curves and keyframe poses. The OpenPencil engine has no prototype
  interactions (no `reactions`), so nothing in the file can play; `motion.json` is the playable source.
- The Surfaces & glass page bakes the glass (blur, saturation and tint, by `dodai-frost`, the code
  the toolkits run) into pictures, so it shows in every export. On the Components page, `FrostLayer`
  remains a decorative preview; `FrostedScene` checks panel placement and padding, not backdrop blur.
- Translucency is one choice per surface: **Solid** (the fill as designed, no blur), **Clear**
  (the fill at an opacity, nothing blurred) or **Frosted** (see-through fill over a blurred
  backdrop). In code `dodai_fx::Translucency::{Solid, Clear(opacity), Frosted(amount)}`, set with
  `Surface::solid()`, `Surface::translucent(o)` or `Surface::frosted_by(a)`. Floating panels
  (menus, dropdowns, pickers) are opaque until the app-wide mix frosts them.

## Comparing a toolkit with the design

`dodai-diff` (`crates/dodai-diff`) compares two renderings of a component by numbers: the share
of pixels that differ and the share of 8x8 cells whose mean colour
differs (layout and colour, blind to font detail), and it fails on a wrong size.
`nu scripts/compare.nu <dir-a> <dir-b> --max-blocks 5` runs it over two directories of same-named
PNGs and paints the differences into `dist/compare/diff`.

`nu scripts/capture-gpui.nu` screenshots each gpui showcase section (macOS, needs Screen Recording permission).
needs a window and the OS screenshot (`DODAI_ONLY=<section> DODAI_SIZE=WxH` opens the showcase on
one section). Sections are not frames, so the pairs have to be cropped to match before a diff
means anything. `nu scripts/compare-frames.nu` compares selected component examples. Its score
uses the design-sized crop, while `outside` counts non-background gpui pixels to the right or below
it within the cell. This includes shadows and glow, not only layout overflow; a cell-edge warning
means the full extent might be larger. Content extending left or above, or blending into the sampled
background, is not detected. `--fail-overflow` makes any reported outside pixel fail the run.
State sheets may not match the gpui example, and these measurements are not proof of parity: inspect
the captures. Run `nu scripts/compare-frames.nu --design cyberpunk --probe` to check crop coordinates
on the current display. The default 100% threshold is exploratory, not a parity gate. The Skeleton and
IndeterminateBar fixtures use stopped playback; the design shows the static base of Skeleton,
not its shimmer. `build` checks their fixture geometry and the Cyberpunk/Material progress geometry
with `scripts/design/check-loading.js`, the classic Cyberpunk/Dodai/Swiss segmented states with
`check-segmented.js`, Kbd token geometry and colours with `check-kbd.js`, text/solid Tag
fixture structure with `check-text-tag.js`, the Feedback Badge with `check-badge.js` (gpui's `Badge`: label at `size/xs`; width hugging the label with a
`size/badge-min` minimum and `size/chip-pad` padding; height `size/badge-min`; fill, label ink and outline bound
to the exported `kit/count-<tone>-{bg,fg,border}`, which `Kit::Count` shares with gpui's `Theme::badge`; the outline
is `shape/border-width` wide, drawn inside, and absent unless some mode has an opaque exported outline; the shape of
`shape/radius` and `shape/chamfer`: a pill at half the height, square, or a chamfer cut of
`min(chamfer, min(w, h) / 3)` on `shape/chamfered-corners`), the Feedback Chip with `check-chip.js` (gpui's `Chip` at rest: fill, label ink and outline bound to
`kit/chip-{on,off}-{bg,fg,border}` (`Theme::chip` = `Kit::Chip{selected}`); the height `shape/control-height` × 0.7
(`Scale::Dense`), or 32 px in tonal designs (`look/tonal`); a width hugging the label with `space/md` on each side
and `space/sm` between parts; the label `font/size/sm` with the phi line height, or the tonal `LabelLarge` style (14 px,
20 px line, 0.1 px tracking); the shape from the flat tokens (a cut vector, a pill at half the height, or square), or
from the role table `shape/chip-corner-*` in tonal designs; the outline `shape/border-width` wide and inside, when some
mode has an opaque one), the Feedback Avatar with `check-avatar.js` (gpui's `Avatar::build`, default: the tile is
`color/primary` at 0.2 opacity, outlined in primary at `shape/border-width` inside, with primary initials at
`size × 0.38`, uppercased by `to_uppercase`; the shape is the flat one (a circle, square on Swiss, a cut on
Cyberpunk); the status dot is `size/status-dot`, filled `color/success`, outlined `color/surface` (not background),
and hangs `space/xs / 2` outside the tile; the tile does not clip it), and the Feedback Alert padding, gap, icon box, width,
height and type with `check-alert.js` (gpui's `Alert` recipe: `spacing.md` gap, `spacing.sm + 2` vertical padding,
`size/icon-sm` plus half `spacing.xs` icon box, `size/md` title, `size/sm` message at 0.85 opacity, both in the
tone's foreground `kit/alert-<tone>-fg` (`Theme::alert(..).foreground`, which Neobrutalism sets from `on(tone)`,
not `palette.text`), no fixed height);
these are not full visual or behaviour checks. Font metrics (line height, glyph ink) are left to the renderer.
Badge glow is not drawn: gpui's Cyberpunk badge glows (`Theme::badge` sets `glow`), and no token exports the glow
colour or radius, so the fixture draws none. This is a documented gap, not a guessed value. `Kit::Count` also exports
a padding of `xs + 2` (10 px in Dodai) for the other toolkits; gpui's Badge uses `size/chip-pad` (6 px), and the
fixture follows gpui.
Mode limits: the checkers read their colours and sizes through the collection's variables (so each mode resolves its own
colour), and the outline test reads every mode. Their numeric checks read the default mode. The token files agree
across modes for every value the checks read, except `shape/radius` in Neo-Brutalism's paper modes (0 px, where the
others have 5 px). gpui draws the badge and the chip square there (`round_shape` leaves a square shape alone), and the
Kbd, Badge and Chip fixtures are literal pills or radii computed at build time from the default mode, so they keep the default
shape in those modes. Making them mode-faithful needs a derived variable, which would add an identity that
`verify` does not expect; this is a documented gap.
Chip limits: the tonal label weight (500) is not drawn, since no medium face is loaded. gpui's `ShapeStyle` carries a
scanline texture over filled shapes when `effects.scanlines` is on (Cyberpunk turns it on in some modes, and not in
others); the fixtures draw no scanlines on chips or badges. The hover state is not drawn. The flat pill-or-square
choice reads the default mode (see Mode limits). The 0.7 density ratio, the tonal 32 px height and the 14 px tonal label
are literals from gpui's source (`Scale::Dense`, `Chip::build`, `material/spec.rs` `type_style`), since no export carries
them.
Avatar limits: the 0.2 tile alpha and the 0.38 initials ratio are literals from `Avatar::build` (`with_alpha(0.2)`,
`size * 0.38`). The initials use the default Inter, not gpui's display family. The solid and tone variants of
`Avatar` are not drawn (the fixture is the default). The scanline texture gpui draws over a filled tile when
`effects.scanlines` is on is not drawn. `kit/avatar-*` (`Kit::Avatar`: the series colour solid with its on-colour ink)
is another recipe, used by the other toolkits, and is not gpui's Avatar: the fixture does not use it.
Card (Feedback page): `check-card.js` checks Elevated, Filled and Outlined, without accent or corner
customisation. `Card::build` uses the flat `t.shape` directly (its radius, square, or chamfer; **not**
`round_shape`'s pill and not the role table), `space/lg` padding, `space/sm` gap and no fixed height.
The 160 px width is a fixture choice; height hugs the headline and supporting text. Headline and supporting
sizes are `font/size/lg` and `font/size/sm` with gpui's default phi line height; the headline follows
`font/label-case` and the supporting text binds `color/text-muted`. Background and outline bind to
`kit/card-<variant>-{bg,border}` (`Theme::card` via `Kit::Card`); an outline is drawn inside at
`shape/border-width` if any mode has one. The kit's exported padding is `space/md`, but gpui Card uses
`space/lg`; this fixture follows gpui. The headline colour is a `color/text` placeholder: gpui uses
`panel(false).title`, whose hook is not exported and differs for Cyberpunk. `kit/card-*-fg` is not a
substitute for that headline colour. The base bindings do not model surface glass opacity, frost, wash,
scanlines, glow, hard shadow or soft elevation (`card_style` and `with_surface`); cards can therefore look
substantially different, including when elevated. Content wrapping, layout-border effects on child bounds,
font family and metrics are unverified (Feedback text uses Inter). Geometry is source-derived, not
visually measured. Numeric checks use the default mode; Neo-Brutalism paper modes change `shape/radius`
to zero, but the fixture keeps its default-mode radius. Exported paint bindings resolve per mode.

Input (Controls page): `check-input.js` checks an unlabelled single-line `TextInput`, empty/unfocused and
filled/focused examples. The field uses `shape/control-height`, `shape/input-corner-*` in every design, and
`shape/border-width` in both states. gpui `role_shape` collapses round corners to their maximum (including
Material's square bottom corners) and `shaped` clamps cut corners. Width 200 px is a fixture choice, not a
component default. Text uses `font/size/md` and `round(size × 1.45)` line height, with `space/sm` horizontal
padding; inferred text positioning adds a layout-border width for rounded/square fields but not the canvas-painted
chamfer. `kit/select-bg`, `kit/select-border` and `kit/select-fg` are the exported `Theme::input(false)`
background, border and text (via `Kit::Select`): the fixture binds the background in both states, rest border,
and entered text. The focused border and placeholder ink are not exported; existing primary/text-muted placeholders
are retained and not checked for accuracy. Material's filled variant requires a label and `.filled(true)`; this
fixture has neither, so the tonal field is also outlined, not a 56 px filled field. Floating labels, disabled,
multiline, caret, selection, focus glow and surface/scanline effects are not drawn. The Controls-page text uses
Inter, not gpui's body family; opt-in font loading currently applies only to selected Components-page examples.
Geometry and flex centring are source-derived, not measured;
visual parity and font metrics are unverified. Geometry checks read default mode; Neo-Brutalism paper modes
change the Input role corners and do not change the baked shape.

Lists and related fixtures (Components page): `check-lists.js` checks the four **solid** `Tag` examples'
role shapes, paint, spacing and text. gpui clamps cut corners at one third of the smaller dimension;
Tag height hugs content, with `space/sm` horizontal and `space/xs / 2` vertical padding. The separate
`check-text-tag.js` also checks the typography and colours. The default outlined Tag and surface effects
are not drawn. `Divider` uses gpui's literal 1 px `HAIRLINE`; the 200 px width is an example and its
`color/border` is a placeholder for unexported `Theme::divider`. For the exported modes of these five
systems its value equals the relevant divider hook, but that is not an exported identity contract.

`List` and `ListItem` show label-only selected and unselected schematic rows, with `space/md` horizontal
padding, `space/xs / 2` vertical padding and list gap, `space/sm` row gap, flat shape, label typography,
and `kit/row-{on,off}-{bg,fg}` (`Theme::list_item`). The 280 × 56 rows are examples, not checked as gpui
row heights: `list_lines_height` is an unexported hook and may change with content. Selected marker and
outline hooks, elevation, interactions and wrapped text are omitted. `ModalDrawer` illustrates a 240 × 200
viewport, not gpui's default width: gpui fills the parent up to `nav/drawer-max-width` and full height.
Panel fill and end-corner geometry, plus navigation row height, padding and gap use exports. Navigation
row text/paint, selection, container surface override, scrim, surface effects, clipping and interactions are
schematic or omitted because their complete recipes are not exported. All positions are source-inferred,
not measured; font metrics and visual parity are unverified. Geometry checks read default-mode tokens;
Neo-Brutalism paper modes can change shapes after the fixture has baked them. Colour bindings resolve per mode.

Field-family fixtures (Components page): `check-fields.js` checks the closed `Combobox` with an entered
value, the unfocused partial four-cell `OtpInput`, empty unfocused `DateInput` and `TimeInput`, and the
idle placeholder `SearchBar`. The closed Combobox is its supplied `TextInput`, not a Select and has no
chevron. OTP uses the Input role, 1.05 × control-height cell width, 1.3 × height, `space/sm` gaps,
`font/size/xl` and exported rest input paints. Date and Time use a labelled TextInput at 5.5 × control
height width; at rest it displays the label, not the format placeholder, and its height is 56 when
`look/floating-label` is enabled. Resting label line height is rounded to whole pixels for the fixture
(the source uses 1.4 × font size). Search uses the flat shape and rest input paints, or a borderless tonal
pill on `color/surface-container-high`; its glyph size and gap follow the source, but a square icon substitutes
for gpui's text glyph, so the label's horizontal position is approximate. Input placeholder ink, including
the picker labels and SearchBar ink, is unexported:
`color/text-muted` is a placeholder, not a checked colour. Widths 200 and 280 are examples, not gpui
constraints. Text centring and layout-border offsets are inferred from source, not measured in a gpui
render. Text metrics, wrapping, entered picker values, errors, focus, hover, disabled states, popup rows,
masking, effects and interactions are not checked. `TagField` and `NumberStepper` have separate
static checks. Default-mode geometry is
baked; Neo-Brutalism paper-mode shapes may differ. No visual parity is claimed.

Select (Components page): `check-select.js` checks an unselected, closed, enabled trigger. It uses
`shape/input-corner-*`, `shape/control-height`, `shape/border-width`, `space/sm`, `font/size/md`
with gpui's default phi line height and a `size/icon-sm` chevron. Background and border bind to
`kit/select-bg` and `kit/select-border` (`Theme::input(false)`); placeholder and closed icon use
`color/text-disabled` and `color/text-muted` respectively. The 200 px width is an example, not a gpui
default: gpui uses `w_full`, `min_h` and a flexible, clipped label. Child offsets and centring are
inferred from source, including the layout border on rounded/square shapes but not on canvas-painted
chamfers; they have not been measured in a gpui render. Text metrics, clipping for long labels, fonts,
effects, selected, focused, hovered, disabled and open states are not verified. The separate
`SelectOption` fixture checks individual rows, not the popup built by `Select`. It uses the same
exported `size/menu-row-min-height` minimum. Numeric checks use default modes; Neo-Brutalism paper
modes change Input role corners but the shape remains baked from
the default. Bound colours resolve per mode.

Radio (Controls page): `check-radio.js` checks at-rest off and on Standard states. The non-tonal ring is
`size/selection-box` with a `shape/border-width` outline and a centred dot of `round(0.4 × side)`;
both use gpui `round_shape` (pill/circle, square or chamfer). Tonal Standard has a 20 px ring centred
in a 40 px target, 2 px outline, and a 10 px centred dot. Material Standard uses a transparent
`on-surface` track, an `on-surface-variant` off ring or `primary` on ring, and a `primary` dot, bound
to the exported colour roles. Other designs override `Theme::toggle` without exporting its paints, so
the fixture retains its prior colour placeholders and their accuracy is not checked. These dimensions
and inferred flex centring are source-derived, not measured against a render; visual parity is unverified.
Motion, hover, focus, disabled and non-default variants are not represented; gpui glow and scanline effects
are not drawn. Geometry assumes default shape tuning and reads default-mode tokens: Neo-Brutalism paper modes
change radius and the baked shape does not follow them.

Checkbox (Controls page): `check-checkbox.js` checks the Standard, at-rest unchecked, checked and indeterminate
fixtures against gpui `choice.rs`. Non-tonal designs use a `size/selection-box` square, with `scaled_shape` radius
capped at one quarter of the side (or the flat chamfer cut), and a `shape/border-width` outline. Tonal Standard
uses an 18 px role-shaped box centred in a 40 px target; its unchecked outline is 2 px and selected box has no
outline. The check or mixed-state minus is centred in a square of 0.72 × box size (0.78 × for tonal). Material
Standard uses exported primary/on-primary and on-surface-variant roles; its unchecked fill is transparent.
Other designs' `Theme::toggle` paint is not exported: existing palette-role placeholders are retained, not checked
for visual parity. Non-default Checkbox variants, motion, hover, focus and disabled are not represented in this Controls
fixture. Geometry is source-derived and structurally checked, not measured against a render; font/icon rasterization and centring have not
been visually verified. Geometry uses the default mode: Neo-Brutalism paper modes have a different flat radius, so the
baked non-tonal shape does not follow that mode switch.

Switch (Controls page): `check-switch.js` checks the at-rest off and on states against gpui's `Toggle` (`controls/choice.rs`).
Tonal designs (`look/tonal`, Material) take the M3 switch: the track is `switch-track-w` × `switch-track-h` with a 2 px
`OUTLINE` (a literal) drawn inside, and the thumb is `switch-handle-off|on` at `(h − d)/2` from either end, compensated
for the outline. The other designs take the non-M3 switch, after `if t.look().tonal`: the track is `selection-box + 2`
tall and 1.9 times that wide, outlined in `shape/border-width` (`toggle_style` is `from_tokens`, not `OUTLINE`); the thumb
is `round(h × 0.64)` wide, inset `(h − thumb)/2 − 1` from its start, or `w − thumb − inset − 1` from its end, and `inset`
from the top. Both branches shape the track and the thumb with the flat rule (a pill, square on Swiss, a cut corner on
Cyberpunk); the thumb has no outline. The thumb offset depends on how gpui paints the track's outline. A Rounded or
Square track puts its outline in the layout border (`shaped_base` sets `border_widths`), so an absolute thumb sits one
border width further in, which is why the M3 branch subtracts `OUTLINE`. A Chamfered track (Cyberpunk) paints its
outline over its content (`paint_polygon_over`) with no layout border, so its thumb is not offset. Measured: a 2x gpui
render of the Cyberpunk switch gives a track of 42 × 22, a 14 px thumb 3 px below the top edge, and an on-thumb start at
24.0 px, matching the fixture (3, and 23.8 px from the start). Not measured: the Rounded and Square offset (Dodai,
Neobrutalism, Swiss) is inferred from `shaped_base` and the M3 compensation, with no render of those designs yet. Limits: the track and thumb colours come from `Theme::toggle`, which the designs override and no export
carries, so the fixture keeps its own roles (`color/primary`, `color/surface-container-highest`, `color/outline`,
`color/on-primary`) and they can differ from gpui; the non-tonal glow on the on track (Cyberpunk) is not drawn, since
no glow token is exported; hover, focus and disabled are drawn on the Components page and are not checked here; the
pill-or-square choice reads the default mode (see Mode limits).

Slider (Controls page): `check-slider.js` checks two horizontal, enabled example values, 25% and 68.75%;
`State=off/on` are fixture names, not control states. gpui `Slider::build` uses a 4px track and 20px
thumb in tonal designs, otherwise a 6px track and `size/slider-thumb` (not `size/slider-track`); the
base is thumb height + 4px. `bar` uses `kit/progress-{track,fill,border}` (`Theme::progress(None)`),
the theme border width, and `look/progress-segments` for 3px separators. Track, fill and thumb use
`round_shape` of the flat shape; the rail positions the thumb at `(width - thumb) * fraction`, y=2.
The 160px width is the fixture example, not gpui's full-width default. No slider pixels were measured:
the fill width and separator positions use nominal outer-track fractions; gpui's layout border may affect
its child bounds, so compare a render before claiming pixel parity. The non-tonal thumb fill and outline
come from `Theme::toggle(true, Idle)`, which is not exported: the existing primary placeholder has no
outline and is not checked as gpui paint parity. Tonal thumb lift, glow, scanlines, motion, and other
variants, disabled, hover, keyboard and drag are not represented. Shape decisions read default-mode
values; Neo-Brutalism paper modes change radius to zero and do not follow the baked default geometry.

Progress (Controls page): `check-progress.js` checks two default horizontal, no-tone example values,
50/160 and 120/160; `State=off/on` are names rather than interaction states. 160px is the fixture width;
gpui fills the parent width. The non-tonal `bar` uses `size/bar-thickness`, flat `round_shape` for
both track and fill, `shape/border-width`, and `kit/progress-{track,fill,border}` (`Theme::progress(None)`).
It overlays 3px track-coloured separators at `look/progress-segments` divisions. The fill is a
separate shape, not clipped to the track shape. The tonal default is instead `m3_bar`: separate 4px
rounded fill and track, a 4px gap and a 4px stop dot in fill ink, with no border or segments. These
4px values are gpui M3 constants, not the general `size/bar-thickness` token. Bindings are checked by
identity across modes; numeric geometry reads default mode. No Progress pixels were measured:
non-tonal fill and separator positions use nominal outer-track fractions, but a gpui layout border
may change child bounds. Glow, scanlines, animation/grow, alternate tones, wavy, styled, thick and
other variants are not represented. Shape choice is baked from default-mode values, so Neo-Brutalism
paper modes with zero radius are not represented by the baked geometry.

Tab (Controls page): `check-tab.js` checks label-only primary, at-rest off/on examples, with a
fixture width of 120px. gpui `Tabs::tab` uses a minimum height of `shape/control-height`, or six
pixels less when `look/segmented-tabs` is true, and `space/md` horizontal padding; the fixed
fixture height suits this label but gpui grows for larger content (`tabs.rs:267–304`). Non-tonal
text uses `font/size/md`, while tonal TitleSmall uses 14px type on a 20px line; weight and font
metrics are not represented. Label case follows `font/label-case`. The off and on inks bind to
`tab/idle-fg` and `tab/selected-fg`, resolved by `Theme::tab` (`tabs.rs:17–30,213–257`).
The existing Material top-edge indicator binds `tab/selected-indicator`; the static marker is drawn
only when the default-mode selected background is absent, the indicator is present and the outline
is false (`tabs.rs:526–532,581–586`; `selection.rs:234–241,265–298`). Presence is checked as a
boolean, not inferred from alpha: Some(transparent) is not None. Switching modes recolours bound
paints, but cannot change the default-mode-baked scene structure. Selected fills, outlines, other
indicators and the segmented outer capsule are deliberately omitted, not asserted as gpui parity.
Hover, disabled, motion, effects, text rendering, focus, scrolling, icons, vertical position and
secondary tabs are not checked. No Tab render was measured.

Toast (Components page): `check-toast.js` checks the single success message. `Toast::build` uses
`shape/control-height`, content-sized width, `space/md + 4px` left padding, `space/md` right
padding, `space/sm` gap and `font/size/md` text. It draws a 4px absolute tone bar and a
`size/icon-sm` check glyph. The 4px values are gpui literals. The shape is flat `shaped(&t.shape)`,
not a role shape or pill. Its fill, border, message and success tone bind directly to
`color/surface-raised`, `color/border-strong`, `color/text`, and `color/success` respectively.
Rounded and square shapes include the layout border inset; chamfer outlines are canvas-painted.
The tone bar position and layout-border inset are inferred from gpui layout, not measured against
a render. The frame uses MIN alignment at content width, avoiding OpenPencil dropping a HUG row
gap with SPACE_BETWEEN. Icon and body font rendering, text metrics and wrapping are unverified;
Inter replaces gpui's body font by default. Floating-surface frost and opacity, textures, glow,
shadows, animation, other tones and corner overrides are not drawn or checked. Bindings are
identity-checked across modes; numeric geometry is checked in the default mode. Neo-Brutalism
paper modes have different flat radii, but geometry is baked from the default mode.

Snackbar (Feedback page): `check-snackbar.js` checks the single message-and-action example. gpui
`Snackbar::build` is content-sized (no 320 × 48 default): it uses the Snackbar role shape, a horizontal
row with `space/lg` side padding and gap, `space/sm` vertical padding, body `font/size/md`, default
line height and an action with `space/sm` horizontal padding. `Kit::Snackbar` exports the same
`Theme::snackbar` background, foreground and border, so these are bound; its exported padding is a
different recipe (`space/md` horizontally) and is not used by gpui. The action ink is returned
separately by `Theme::snackbar` and is not exported; the existing primary placeholder is not checked.
A gpui subtlety: the Snackbar border inherits the idle Secondary button style's stroke *width*, which
is zero when that button had no border even if the Snackbar supplies one. Thus Cyberpunk's Snackbar
outline has zero width. The fixture derives this from the exported Secondary and Snackbar border
alpha; an export cannot distinguish a missing colour from an explicit fully transparent colour, but
inspection of all five design hooks and token modes confirms this interpretation for the current designs.
For rounded/square outlines the layout-border inset is included in padding; chamfers are canvas-painted.
OpenPencil discards the gap when a HUG row uses `SPACE_BETWEEN`, so the fixture uses `MIN` alignment to
retain the gpui gap at this content-sized width; extra parent-allocated space is not represented.
The resulting position and dimensions are inferred from gpui layout, not measured against a render.
Text uses Inter rather than gpui's body font; wrapping, text metrics, actions without handlers, no-action
state, own-surface overrides, glow, hard shadow, soft elevation, frost, scanlines and appear motion are
not checked or drawn. Bindings are identity-checked across modes; numeric shape/spacing checks use default
mode. Neo-Brutalism paper modes change the Snackbar role corners, so the baked default shape does not follow
those modes. No visual parity is claimed.

Dialog (Feedback page): `check-dialog.js` checks a standalone, no-icon `DialogCard::new` example.
gpui defaults to a fixed 420 px width (not the separately exported showcase `size/dialog-width`),
content height, `space/lg` padding, `space/md` vertical gap, `space/sm` body and action gaps,
right-aligned actions, and the Dialog role shape. The title honours `font/label-case` and `color/text`;
the body uses `color/text-muted`, or `color/on-surface-variant` for tonal designs. Material applies
HeadlineSmall (24/32 px) and BodyMedium (14/20 px) from its type-style hook, which is not exported;
these source literals are used for the current tonal design. Non-tonal title and body use the exported
`font/size/lg` and `font/size/md`. Action children here are **schematic text**, not gpui Buttons;
only their placement and gap are checked. The exact action size, ink, and button treatments are not.

`Theme::dialog` fill/border and `Theme::scrim` are not exported and differ among designs; the existing
surface/strong-border paints are placeholders, not checked as gpui paints, and no scrim is drawn. Their
real layout-border width can affect content position and height for rounded/square shapes; the fixture
uses nominal padding and does not check this inset. Role corners, padding and font sizes are read in the
default mode: Neo-Brutalism paper modes change its role corners. The available text colour bindings are
identity-checked across modes. Inter replaces gpui's fonts; wrapping, text metrics and weight are unverified.
Icon headers, absent/custom actions and body children, overrides, modal interaction, scrim, glow, shadows,
elevation, frost, scanlines and motion are not modelled. Geometry and action alignment are source-derived,
not measured from a render; no visual parity is claimed.

Menu and plain Tooltip (Components page): `check-menu.js` checks an idle `Menu::new` with two rows,
a standalone `MenuItem` row preview with a shortcut, and `DodaiTooltip::view`. `MenuItem` itself is data,
not a standalone gpui renderer; the 200 px preview width is a fixture choice. `Menu::build` defaults to
220 px width, `space/xs + 2` padding and `space/xs / 2` row gap. Its idle rows use `space/md` horizontal
padding, `space/xs / 2` vertical padding, `space/sm` content gap, a blank check slot of
`(size/icon-sm + space/xs / 2) × 0.7`, and the resolved `size/menu-row-min-height` from
`Theme::menu_row_height()`. Rows grow if fixture content plus padding exceeds that minimum
(`crates/dodai-gpui/src/menu.rs`, `crates/dodai-core/src/component.rs`). Text heights are fixture metrics, not gpui measurements.
Menu uses the Menu role shape and `kit/popup-{bg,border}`; its row ink is `color/text`, not the
`kit/row-off-fg` value. Material labels use the 14 px / 20 px LabelLarge geometry; label weight is not
reproduced. The shortcut is `font/size/sm` and `color/text-muted`.

Plain Tooltip uses `kit/tooltip-{bg,fg}`, `space/sm` side padding and `font/size/sm`. Non-tonal designs
use the flat shape, `space/xs` vertical padding, and `color/border-strong` at `shape/border-width`;
the exported `kit/tooltip-border` is not that contract. Tonal uses the Tooltip role shape, no border,
and a `size/icon` minimum height. The checker validates paths, geometry, paint identities and row/slot
positions. Rounded or square borders are treated as layout insets, while chamfer outlines are painted
over content; these positions are source-derived, not measured in a gpui render. Values and paths use
the default mode; bindings follow all modes. Neo-Brutalism paper modes change shape. A popup border that
is absent in one mode but present in another stays bound as transparent, so the resulting layout inset
may differ; alpha alone cannot distinguish absent from a fully transparent present border. Hover, active,
disabled, danger, checked, icon and submenu rows, interaction, label weight, actual fonts, text metrics,
wrapping, shadows, glow, frost, scanlines and motion are unverified. No visual parity is claimed.

Button (Button page): `check-button.js` checks seven exported variants and their five exported states,
using a text-only, default-size `Button::new` as the fixture. The height is `shape/control-height`, the
label is `font/size/md` in the theme label case, and the Button role shape applies in every design.
The foreground, background and border each bind to the matching `button/<variant>-<state>-*` variable.
A rounded or square border is modelled as a layout inset; the chamfered outline is painted over content.
These positions are inferred from `shaped_base`, not measured. The checker reads numeric geometry and
corner paths in the default mode and checks variable identities for every mode. Neo-Brutalism paper
modes change the shape. A transparent border binding with zero stroke weight preserves token identity
when all modes export transparent borders. Where outline opacity changes across modes the fixture uses
an outline when any mode is opaque; exported alpha cannot distinguish `None` from `Some(transparent)`,
so stroke width and layout can differ in those modes.

The default Button uses `size/button-default-padding`, resolved separately through
`Theme::button_padding()`. Its border inset remains inferred. `check-button-sizes.js` covers
explicit XS–XL primary idle text buttons using `size/control-{xs,sm,md,lg,xl}-{height,padding,text-size}`
from `Theme::control_metrics`. Explicit Small is not the unspecified default: Swiss is 36 px vs.
40 px high, and Dodai uses 16 px vs. 24 px horizontal padding. Numeric geometry is baked from
the default mode. Explicit sizes do not cover crop, square overrides or other states. Icons, surface
effects, glow, shadow, motion and pressed offsets are not drawn. States represent exported endpoint
paints, not the animated transition. Font metrics and wrapping remain unverified. No visual parity is
claimed.

FAB and IconButton (Components page): `check-fabs.js` checks the idle, default regular primary
`Fab::new` and `Fab::extended("Create")`, plus an idle untoggled Ghost `IconButton`. FAB side is
56 for the tonal look and 1.2 times `shape/control-height` otherwise; its icon is 24 or 0.42 of that
side. Extended FAB uses `space/md` leading padding, `space/lg` trailing padding and `space/sm` gap,
with `font/size/md` in label case. Both use `shape/fab-corner-*` and exported `kit/fab[-extended]-*`
paints. The checker reads the default mode geometry and verifies bindings, icon dimensions and child
positions. Rounded/square border insets versus chamfer overlays are inferred from `shaped_base`, not
measured from a gpui render. Border presence is inferred from any mode having opaque exported alpha;
`None` and a transparent present border cannot be distinguished. Neo-Brutalism paper modes change
shape; the default shape is baked, while fills, ink and any represented borders are bound across modes.

IconButton defaults to Ghost, side `shape/control-height`, and icon side half that; it uses the
IconButton role shape. Non-tonal idle paint uses `button/ghost-idle-*`. Material's tonal Ghost hook
uses `color/on-surface-variant` for the icon and an absent background; the transparent ghost background
binding is a placeholder for that absence. Other icon states and variants are not represented. FAB
hovered, other variants and explicit sizes are not represented. **SplitButton and FabMenu remain
schematic and unchecked**: their secondary FAB paint is not exported, and SplitButton lead padding is
an unexported hook. Crop, surface textures, glow, shadows, text weight, installed fonts, actual text
metrics, focus, motion and interactions are not checked. Geometry is source-derived, not measured;
no visual parity is claimed.


### Breadcrumb and StatusBar

`check-toolbars.js` covers the idle Breadcrumb and a 420 px StatusBar preview across all five
designs. Breadcrumb follows `nav.rs` (sm gap and text size, body font, label case, link ink,
disabled slash ink and current-page text ink). StatusBar follows `chrome.rs` and the exported
`kit/status-bar-*` recipe: leading/trailing groups, md gaps, separators of border width by small
font size, horizontal/vertical kit padding and a top-only rule. Its width is a preview choice; gpui
fills available width. Top-rule layout inset is inferred from gpui border layout, not measured.

TabItem, Tabs, Toolbar, MenuBar, Pagination and Stepper have separate checks. Breadcrumb hover and click, StatusBar arbitrary children,
font metrics and all visual output remain unverified; no visual parity is claimed.

### Navigation geometry

The `check-navbars.js` checker covers NavigationBar, NavigationRail, NavigationDrawer and the
standalone selected NavigationItem in the default token mode. gpui `navigation.rs:172–179,217–251,
347–404,430–470` takes their dimensions from exported `nav/*`: bar height and padding, rail width
and padding, drawer maximum width and row spacing, row minimum height and padding, indicator size,
icon size, and indicator/label gap. Example bar width 360, drawer width 240 and item width 200 are
fixture choices. The checker validates positions as well as sizes. It uses `nav/pill` and flat shape
tokens for the selected indicator/row, including Cyberpunk cuts, with unexported outlines omitted.

These are source-derived, **not visually measured**. Navigation item paint and its state/outline,
container paint, text roles and weights are not exported; existing palette fills and 12/14 px labels
are schematic placeholders, not checked as gpui matches. Actual text metrics and icon paths are not
verified; Cyberpunk destination content can exceed the fixed bar height. The fixture shows only
unhovered example destinations, not nested rows, badges or interactions. Rounded/square shapes are
baked from default mode; later mode changes may differ. TopAppBar and BottomAppBar have separate
static layout checks; `Theme::app_bar(kind, scrolled)` height, paints and title metrics remain
unexported. No visual parity, effects or motion is claimed.

ColorPicker and Toolbar (Components page): `check-pickers.js` checks the unselected seven-swatch
example and a horizontal, non-floating Toolbar container. ColorPicker swatches use `0.8 ×`
`shape/control-height` (`Scale::Compact`), flat shape, `space/xs` row gap, `color/border` idle
outline and example `color/*` fills; the empty readout is an em dash in `font/size/sm`,
`color/text-muted`, separated by `space/sm`. The normal build uses Inter rather than gpui's mono
family; optional font selection and text metrics are unverified. Selected/hover states, hex conversion,
multiline grids, glow and scanlines are not checked. Toolbar uses the Toolbar role shape,
`kit/toolbar-{bg,border}`, `space/sm` horizontal padding and `space/xs` vertical padding and gap;
tonal height is `1.6 × shape/control-height` (`Scale::Wide`). Four 32 px action placeholders are
caller-supplied examples, not checked IconButton recipes. The hug width, rounded-outline layout inset
and child positions are inferred; gpui can also fill a parent. Vertical, floating and vibrant variants,
surface effects and interaction are not checked. Both examples are source-derived, never visually
measured; baked geometry uses default mode and can differ in other modes.


**Accordion and Timeline:** `check-data.js` checks one open, settled Accordion item and a three-event
Timeline. Accordion uses gpui flat shape and border, `space/md` header padding, `space/sm` gap,
control-height minimum, `space/lg + 4` body padding and exported text colours. The 280 px width is
a fixture choice; the inset for rounded/square outlines is inferred, and the chevron icon approximates
gpui’s text glyph. Only one open item is represented: closed, hovered and animated states and
separators are unchecked. Timeline uses 12 px default Info markers, 2 px rails, `space/md` gap and
bottom padding and body text with label casing; the last rail takes the background colour as gpui
does. The rail is sized from the laid-out body; its placement and rounding are inferred. Geometry is
source-derived, not visually measured; font metrics, effects, interactions, other tones and non-default
mode shape changes are unverified.

**Rating and FormField** (`scripts/design/check-widgets.js`) follow `extras.rs` Rating and
`forms.rs` FormField. Rating shows three of five whole stars with `font/size/xl`, `space/xs / 2`,
`color/primary` for lit stars and `color/border-strong` for unlit stars. The icon-pack SVG is only
an approximation: gpui selects filled versus outlined star variants, while this fixture uses one
pack glyph with different inks; the checker does not verify icon path fidelity. Half-star clipping,
interaction and other values are not covered. The default FormField shows a formatted `font/size/sm`
label, caller-supplied entered TextInput and `font/size/xs` help, with `space/xs` gaps and exported
text inks. The 220 px input width and example text are fixture choices. Required, error, warning,
success and animated states are not represented. Input shape/paint is the existing rest-state
`kit/select-*` recipe. Geometry is source-derived, with input border insets inferred; text metrics,
wrapping, effects and non-default-mode shapes are unverified. Neither fixture has been visually
measured. This checker covers only Rating and FormField; other fixtures may have separate checks.

`check-overlays.js` covers the default Info Banner and a short RichTooltip (`display.rs:286–337`,
`search.rs:402–470`). The Banner is a 360 px example of gpui full width: unlike Alert it has no
leading icon, has `space/md` horizontal and `space/sm` vertical padding, a flexing message and a
`size/icon-sm` dismiss glyph. Its background, foreground and optional border bind to exported
`kit/alert-info-banner-*`. RichTooltip uses `kit/tooltip-rich-bg`; Material uses its role shape,
16/12 padding, 4 gap and 8 top action margin, while the other designs use the flat shape,
`space/md` padding, `space/xs` gap and `color/border-strong` outline (not the kit tooltip border).
Title/body use `color/on-surface-variant` in tonal mode or `color/text`/`color/text-muted` otherwise;
the action uses `color/primary`. The short text stays below the gpui 280/320 px maximum, but wrapping
and max-width behavior are not checked. Sizes and layout are source-derived, not visually measured;
rounded-border layout insets are inferred. Close-icon fidelity, font metrics, surface effects, glow,
shadows, motion, action interactions, other tones and non-default-mode shapes are unverified.
Command remains schematic. Open menus, popup panels, sheets, loading previews, CommandPalette and
SearchView have separate static checks; animation is not checked.

### Open Popover and HoverCard panels

`check-popup-sheets.js` checks the open, non-bare Popover panel and the open HoverCard panel on
all five designs: the Menu role shape, `space/md` padding, `kit/popup-bg` and `kit/popup-border`
bindings, body-sized text and its `color/text` binding. Popover hugs the caller-provided example;
HoverCard uses gpui's default 260 px width. Both show a single caller-supplied line, not prescribed
widget contents. Source: `crates/dodai-gpui/src/popover.rs:70–77,169–186,241–249,305–314`,
`select.rs:52–54` and `crates/dodai-core/src/kit.rs:367–369`. Rounded/square border insets are
inferred; geometry is source-derived, not visually measured. Anchor placement, the 6 px bridge,
trigger, clipping, wrapping, hover/click dismissal, effects, text metrics and non-default-mode shapes
are not checked. Sheets have separate layout checks; `Theme::sheet` surface and modal scrim paints
are not exported.


**Table, DataTable and TreeView (partial):** `check-table-tree.js` checks the default
unsorted Table (two equal-weight columns), default selectable DataTable (three unselected rows,
40 px checkbox gutter, two 140 px default columns, 280 px viewport and footer), and four enabled,
unselected TreeView rows. The example widths (320/420/200 px) are fixture choices.
`data.rs:103–182`, `datatable.rs:99–116,155–166,254–269,348–571`, `layout.rs:246–315`
and `tokens.rs:104–119` give header height 0.85 × control height, row height control height,
TreeView minimum row height 0.8 × control height, `space/md` table inset, `space/xs` cell
inset, and TreeView left `space/sm + depth × 16`, chevron slot `size/icon-sm` and `space/xs` gap.
Header/footer use `color/surface-raised`, header ink `color/text-muted`, rows use
`kit/row-off-bg`, text `color/text`, and row rules use `color/border`. The checker reads
default-mode values and identity-checks bindings. These numbers and placements are source-derived,
not visually measured. Source min-height is represented as a fixed height only for this short-text
example. The parent container fill/outline/radius are schematic (surface effects and actual flat
shape/inside-border insets not reproduced); row cut shapes and selected/hover/disabled paints,
markers and outlines are not modeled. DataTable header checkbox is a placeholder, column resize
grips, scrolling, selection and clipping are not represented; cell widths are represented by text
positions, and DataTable final column stretches within the example. Tree chevrons are approximate
icons. Text metrics, wrapping, overflow, effects and non-default-mode geometry are unverified.

### Pagination, Stepper, DatePicker and TimePicker

`check-steps-pagination.js` checks Pagination (page 2 of 10) and a settled three-step Stepper.
Pagination uses the flat shape, `space/xs` row gap, `space/sm` button padding, control-height buttons and
the exported idle Outline, Primary and Ghost `button/*` paints. Stepper uses 26 px nodes, exported
`kit/step-{done,current,todo}-*` paints and source-derived connector spacing and colours. Sources:
`nav.rs:90–117,144–245,278–346`, `paging.rs:34–68`, `kit.rs:330–345`. The 420 px viewport is a fixture
choice; step label ink (`Theme::step(...).text`) is an unexported placeholder; border insets are inferred.

`check-date-time-pickers.js` checks a full six-week March 2026 DatePicker grid (Compact-scale cells, day 12
selected) and a 24h TimePicker: non-tonal designs show steppers, Material shows the dial layout (the dial
hand, selector and labels are omitted). Sources: `picker.rs:86–200,249–519`, `tokens.rs:61–119`,
`calendar.rs:76,102–124`. Panel and stepper-border paints are placeholders (`Theme::panel(false)` is
unexported); date-cell shape, stepper glyphs and other states are incomplete.

### RangeSlider, FileDropZone and NumberStepper

`check-range-drop-stepper.js` checks static subsets. RangeSlider uses `size/slider-track` and
`size/slider-thumb` (also for tonal designs) with progress kit paints and an inset rail; thumb paint is
unexported. FileDropZone shows the idle three-line content with `space/xl` padding, `space/xs` gaps and
exported text colours; its outline geometry stays schematic. NumberStepper uses separate control-height
buttons, an `xs` gap and a `1.6 × control-height` display; panel border and tonal button paints are
placeholders. Sources: `range.rs:101–177,225–308`, `extras.rs:490–526,806–849`, `surfaces.rs:299–374`,
`tokens.rs:108–119`.

All three sections are source-derived and not visually measured; text metrics, interaction, other states and
non-default-mode geometry are unverified. No visual parity is claimed.

### Overlay menus, loading and PropertyGrid

`check-overlay-menus.js`: open DropdownMenu and ContextMenu panels at gpui's 200 px default width,
plus a standalone submenu panel at 176 px for a 220 px parent. All use the Menu role shape, popup
paints and exported row minimum (`popover.rs:349–356,401–439,467–475,504–525`, `menu.rs:163–179`).
The DropdownMenu trigger and placement stay schematic; the submenu parent trigger and placement are omitted.
Command is gpui data, not a rendered widget. CommandPalette and SearchView have separate static
layout checks; unexported row states and paints are not covered.

`check-loading-static.js`: Spinner as an explicit Ring override at phase 0 (gpui draws eight bars; the
design-default spinner style is unexported), CircularProgress at 60% with progress kit paints and the tonal
track gap, flat-shape Skeleton and stopped IndeterminateBar (200 and 220 px widths, phase .35, are fixture
choices). Sources: `feedback.rs:201–419,469–591`, `display.rs:75–231`, `paint.rs:892–909`. Ellipse arcs,
animation and shimmer are not checked; the old `check-loading.js` still runs.

`check-widgets-static.js`: PropertyGrid with transparent container, 40% label column, `space/md` gap, kit
padding, row rules and exported text colours (`chrome.rs:247–309`, `kit.rs:414–425`; 320 px width is a fixture
choice).

Source-derived, not visually measured; text metrics, interaction and non-default modes are unverified.

### CodeBlock, IconBadge and stopped time readouts

`check-content-indicators.js` checks an example 320 px plain-language CodeBlock with the default
Copy header, three numbered lines, source-derived gutter and row spacing, and exported text and
surface paints (`crates/dodai-gpui/src/content.rs:144–155,190–415`). It also checks the danger count
IconBadge anchored 6 px above and beyond a caller-supplied 40 px child's right edge
(`crates/dodai-gpui/src/search.rs:474–518`). Border insets are inferred. Clipping, syntax highlighting,
selection, icon fidelity and copy interaction are unchecked.

`check-time-readouts.js` checks the freshly stopped Stopwatch (`00:00.00`) and Timer (`01:00`),
readout typography and paint, control labels and heights, and spacing. Timer uses a 160 px dial
with a 7 px ring and centred readout (`crates/dodai-gpui/src/time/stopwatch.rs:50–143` and
`crates/dodai-gpui/src/time/timer.rs:41–215`). Controls are schematic, not Button recipes. The full
ellipse approximates gpui's near-full arc, and its tone paint is a placeholder for the unexported
progress recipe. Knob and Clock have separate static coverage below.
Motion, lap lists, other states, font metrics and non-default-mode geometry are
unverified. Neither checker establishes visual parity.

### Layout containers, TagField, selectors and TapTempo

- `check-layout-containers.js` checks Panel padding, gap and typography, a 320 px SplitPane at a
  0.5 ratio with default 200 px height, and a 200 × 240 px non-overflowing ScrollArea. Panel surface,
  border and title inks are placeholders for the unexported panel recipe. SplitPane handle shape and
  dragging and ScrollArea overflow are unchecked. ScrollSpy is state logic, not a rendered widget.
  Sources: `crates/dodai-gpui/src/panel.rs:64–215`, `layout.rs:488–609`, `display.rs:351–599`,
  and `spy.rs:15–64`.
- `check-picker-composites.js` checks an idle TagField with two non-removable chips and no trailing
  input. The 260 px width is an example; padding, gap and minimum height are source-derived, and
  idle input and chip paints are exported. Chip paths, wrapping, removal and trailing input are
  unchecked. Sources:
  `crates/dodai-gpui/src/extras.rs:859–921`, `data.rs:387–550`, `crates/dodai-core/src/kit.rs:437–447`.
- `check-theme-selectors.js` checks closed selected ThemeSelector and DesignSystemSelector triggers,
  with input-role paints, label, four swatches and chevron. The 300 px width is an example, and
  DesignSystemSelector swatch colours are placeholders for the family's first registered theme.
  Swatch shapes and popup behaviour are unchecked. Sources:
  `crates/dodai-gpui/src/select.rs:52–65,240–310,455–575`, `paint.rs:903–908`.
- `check-carousel-dialog-tap.js` checks fresh TapTempo's empty readout, hint, four 22 px lights and
  control geometry (`crates/dodai-gpui/src/time/tap.rs:50–218`). Light and control paints are
  schematic.

These are static, source-derived checks. Text metrics, border insets, motion, interactions and
non-default-mode geometry are not visually verified.

### Composite calendars, Carousel, content fallbacks and menu headers

- `check-composed-calendars.js` checks DateTimePicker and DateTimeRangePicker spacing and composition:
  the shared calendar and time builders show an unselected March 2026 grid and default `00:00` time
  panels. The range is shown without wrapping. Outer panel paints are omitted because `Theme::panel(false)`
  is unexported; nested picker placeholders and omitted dial details still apply. Source:
  `crates/dodai-gpui/src/picker.rs:508–513,535–629,671–805`.
- `check-carousel-static.js` checks the initial uncontained window: three 160 px slots in a
  four-item example, source-derived gaps and two page indicators with exported paints. Slide content
  and 120 px height are example choices; arrows are schematic and paging, clipping and motion are
  unchecked. Sources: `crates/dodai-gpui/src/carousel.rs:116–151,208–337,477–524`, `surfaces.rs:299–342`.
- `check-image-markdown-static.js` checks the 240 × 150 failed-load Image fallback and a 320 px
  Markdown example with a plain paragraph and two nested list depths. The Image fallback font is
  a placeholder; image loading, clipping and shape fidelity are unchecked. Markdown headings are
  omitted because heading ink is unexported; wrapping and rich spans are unchecked. Sources:
  `crates/dodai-gpui/src/display.rs:623–720`, `markdown.rs:64–141`, `crates/dodai-core/src/markdown.rs:274–299`.
- `check-menubar-selectoption.js` checks idle MenuBar Ghost triggers and an idle two-row SelectOption
  preview. SelectOption is data, not a standalone widget. The 200 px preview width is an example;
  the row uses `size/menu-row-min-height`. MenuBar trigger padding is still a placeholder. Shapes,
  selected state and popup behaviour are unchecked here; the highlighted row has a separate check. Sources: `crates/dodai-gpui/src/chrome.rs:69–108`,
  `button.rs:440–470`, `select.rs:23–42,355–445`, `list.rs:14–32`, `crates/dodai-core/src/kit.rs:318–330`.

Geometry is source-derived, not visually measured. Text metrics, interactions, effects and
non-default-mode geometry remain unverified.

### Sheets, app bars, split controls and theme bar

- `check-sheet-layout.js` checks panel bounds and content placement in a 640 × 480 example viewport:
  default 320 px right SideSheet, default 280 px BottomSheet and a viewport-filling FullScreenDialog.
  The bottom handle uses the exported paint and size. Surface and scrim paints are omitted; close
  controls represent geometry only. Source: `crates/dodai-gpui/src/sheets.rs:27–58,80–169,192–276,420–465`.
- `check-appbar-layout.js` checks TopAppBar padding, gaps, leading touch target, title casing and
  action placement, and BottomAppBar spacing and trailing placement. The 360 px width and slot
  contents are examples. Heights, title metrics and paints are placeholders for the unexported recipe.
  Sources: `crates/dodai-gpui/src/surfaces.rs:681–799`, `extras.rs:153–208`,
  `crates/dodai-core/src/tokens.rs:136,195`.
- `check-split-fab-menu.js` checks the closed primary SplitButton's control heights, 48 px toggle,
  tonal/non-tonal gap and exported idle paints. Lead padding and shapes remain schematic. It checks
  the expanded two-action FabMenu's sizing, alignment, gaps and primary FAB paints; secondary paints
  and button shapes remain schematic. Sources: `crates/dodai-gpui/src/expressive.rs:127–224`,
  `surfaces.rs:455–657`, `button.rs:440–495`, `crates/dodai-core/src/placement.rs:65–90`.
- `check-tabs-theme-bar-layout.js` checks top-positioned, label-only TabItem and Tabs previews with
  example 120 px slots. TabItem is data, not a standalone widget; tab-state inks and indicator are
  not checked. ThemeSwitcherBar uses three example registry entries and exported idle Primary and
  Outline paints; button padding and shape are unchecked. Sources: `crates/dodai-gpui/src/tabs.rs:204–315,471–624`,
  `switcher.rs:21–43`, `crates/dodai-core/src/tokens.rs:36–40`.

Static structural checks only; shapes not covered above, interactions, motion, text metrics and
non-default-mode geometry remain unverified.

### Adaptive layout, selection, data previews, stats and search

- `check-adaptive-shell-snap.js` checks an 800 × 240 wide, uncollapsed ResponsiveShell with the
  default 220 px sidebar, and SnapStack's first page at the default 200 px height with two
  indicators. Empty slots are caller content; the 240 px stack width is an example. Narrow layout,
  resizing and snapping are unchecked. Sources: `crates/dodai-gpui/src/shell.rs:85–118,257–361`,
  `snap_stack.rs:98–120,175–199,326–355,411–423`.
- `check-selection-track.js` checks an explicit square Fill marker bound to `color/primary` on
  the second of three 80 × 40 items and separately previews that marker in one item. Sizes and
  shape are example choices; SelectionMarker is configuration, not a standalone widget.
  Underlines and arbitrary shapes are unchecked. Source: `crates/dodai-gpui/src/selection.rs:20–62,107–148,162–229,244–263`.
- `check-tree-event-previews.js` checks enabled, unselected TreeView rows for the TreeItem / TreeRow
  preview and TreeNavigation, and one default Info TimelineEvent without time or detail. TreeItem,
  TreeRow and TimelineEvent are data; chevrons are approximate, and row shapes and selection are
  unchecked. Sources: `crates/dodai-gpui/src/layout.rs:19–84,246–315,383–474`, `extras.rs:533–650`.
- `check-stat-loading-previews.js` checks a settled CountUp value of `12.5k` and a touch-target-sized
  LoadingIndicator with the 72-point phase-zero outline and exported primary paint. The default
  build does not verify gpui's mono font. Shimmer remains schematic: it is a moving paint effect,
  not a standalone widget. Sources: `crates/dodai-gpui/src/count.rs:15–80`, `expressive.rs:225–303`,
  `paint.rs:85–97`, `crates/dodai-core/src/math.rs:124–134,218–221`, `kit.rs:572–608`.
- `check-command-search-layout.js` checks CommandPalette's empty card width, padding, gap and
  message, plus a closed empty SearchView header (tonal 56 px header vs non-tonal icon spacing).
  Input slots are placeholders; panel and scrim paints, search icon fidelity and results are
  unchecked. Sources: `crates/dodai-gpui/src/command.rs:157–272`, `search.rs:121–258,261–350`.

These checks are source-derived, not visually measured. Motion, interactions, text metrics and
non-default-mode geometry remain unverified.

### Clock, knob, icons, controls and orientation

- `check-clock-knob-static.js` covers an explicit 180 px analog Clock preview frozen at `00:00:00`
  and a settled 72 px Knob at 50%. Clock ticks and hub, and the Knob body and tick, are omitted;
  the Knob toggle paints are unexported. Sources: `crates/dodai-gpui/src/time/clock.rs:31–155`,
  `knob.rs:43–214`; `crates/dodai-core/src/clock_math.rs:31–42`, `knob.rs:10–36`.
- `check-type-icon-previews.js` covers gpui's 16 px default Icon size and `color/text` binding for
  three example glyphs, not their path fidelity (`crates/dodai-gpui/src/icons.rs:49–105,130–139`).
  `check-text-tag.js` checks the Heading level-2 `font/size/xl` default and Label ink and casing
  (`text.rs:11–61,83–218`). Body text preserves case, but its size and line height are placeholders
  for the unexported `BodyMedium` role metrics. Mono/Muted and Tag retain their existing checks.
- `check-compact-aliases.js` covers an unfocused InputBox with caller-supplied text and an example
  ProgressBar at 140/220, including Material's gap and stop dot. Input border insets are inferred.
  Pagination (compact) remains schematic: gpui Pagination has no compact mode. Sources:
  `crates/dodai-gpui/src/panel.rs:243–319`, `controls/bars.rs:86–114,274–310`, `nav.rs:89–245`.
- `check-axis-effects-static.js` checks AxisGizmo at yaw 0, pitch 0: projected positions and depth
  order, ball and ring sizes, stems, home placement and exported paints. Axis label ink is a
  placeholder. This checker does not cover GPU effects. Sources:
  `crates/dodai-core/src/orientation.rs:25–66,137–148,161–258` and
  `crates/dodai-gpui/src/orientation.rs:47–53,68–87,117–216`.

These are static structural checks, not render comparisons. The build evaluates up to four read-only
fixture checks concurrently, reports failures in checker order, and copies the `.fig` only after
all checks succeed.

### Dialog card, column header, idle navigation and stopped effects

- `check-dialog-column-previews.js` checks the existing 420 px dialog-card recipe without a scrim and
  an unsorted, non-last DataTable header cell at the default 140 px width. Column is configuration,
  not a standalone widget. Dialog paints remain placeholders; sorting, clipping and resizing are
  unchecked (`crates/dodai-gpui/src/overlay.rs:42–153`, `datatable.rs:94–129,348–465`).
- `check-nav-item-idle.js` covers row, icon and label geometry for an idle unselected NavigationItem
  alongside the selected fixture. The 200 px width is an example; state paints and type roles are
  unexported placeholders (`crates/dodai-gpui/src/navigation.rs:19–45,104–108,220–294`).
- `check-stopped-variant-previews.js` checks three caller-sized Skeleton examples using exported
  flat shapes and paint; the 8 px group gap is an example choice. Shimmer and motion are unchecked
  (`crates/dodai-gpui/src/feedback.rs:507–583`, `paint.rs:903–908`).
- `check-effect-contract-previews.js` checks default-mode Scanlines enablement, 3 px stripe spacing
  and 1 px stripe height, and a caller-placed FrostedScene panel's bounds, `space/md` radius and
  padding. Scanline ink is a placeholder; mesh, crop, blur and tint are omitted. FrostLayer and
  GlowLayer remain schematic internal paint previews (`crates/dodai-gpui/src/scanlines.rs:6–70`,
  `frosted.rs:102–153,191–303`, `paint.rs:58–70,443–450`).

Activity feed remains a schematic example with no identified gpui counterpart. Explicit Button
sizes now have separate primary-idle checks; see the Button section above.

### Components TextInput and additional static states

- `check-components-text-input.js` covers the separate Components-page idle, empty TextInput.
  The 200 px width is an example, border insets are inferred, and `color/text-muted` substitutes
  for unexported placeholder ink. The Controls-page Input checker is unchanged
  (`crates/dodai-gpui/src/text_input.rs:843–960`).
- `check-select-option-states.js` covers a highlighted, unselected row preview with
  `kit/row-on-bg`, `color/text`, source-derived spacing and `size/menu-row-min-height`. Row width is
  an example; the selected marker and outline are unchecked (`crates/dodai-gpui/src/select.rs:369–415`,
  `list.rs:14–29`; `crates/dodai-core/src/kit.rs:318–330`).
- `check-adaptive-shell-narrow.js` covers closed and open layouts at an example 360 × 240 viewport,
  including the menu icon, full-width content and the open 220 px drawer. Header and resulting
  content heights are placeholders; the scrim, surface, menu label and close control are omitted
  (`crates/dodai-gpui/src/shell.rs:98–110,257–425`).
- `check-timeline-statuses.js` covers Success, Warning and Danger marker shapes and exported
  tone bindings, plus title typography, spacing and rails. Optional time and detail are unchecked
  (`crates/dodai-gpui/src/extras.rs:533–650`; `crates/dodai-core/src/palette.rs:14–20,206–213`).
- `check-file-drop-states.js` covers the hovered FileDropZone's `color/primary` outline and glyph
  bindings, title and hint, and spacing. Outline geometry and hover glow remain schematic;
  gpui exposes no disabled or active property (`crates/dodai-gpui/src/extras.rs:766–849`,
  `paint.rs:238–283`).

These are static previews, not interaction tests or visual comparisons.
