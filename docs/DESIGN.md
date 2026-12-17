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

For font-specific comparison of a single design's **Kbd, Tag and two typography fixtures**, build
an alternate file and compare it without replacing the default:

```sh
nu scripts/design.nu build --font-system material --out /tmp/dodai-material-fonts.fig
nu scripts/compare-frames.nu --design material --fig /tmp/dodai-material-fonts.fig
```

This selects the first family of each default-theme stack, as gpui does, and fails if OpenPencil
cannot load a face. It does not silently substitute another family. OpenPencil may load local or web
fonts; the file does not make the font available to another machine. Install the same faces for gpui
and OpenPencil before comparing: gpui can fall back when a face is missing, and font versions and
renderers can differ. The alternate build is not reproducible offline unless those faces are available
locally or cached. It covers only the named fixtures, not the rest of the design file or other modes.

## Keeping it aligned

- **Tokens** are the contract: `verify` compares collection-qualified variable names in the `.fig`
  with the exported default-theme token files, using the same OpenPencil CLI as `build`. It detects
  missing, extra and duplicate names, but does not check values, types, modes or bindings. It cannot
  detect a core token omitted from the export.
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
  the toolkits run) into pictures, so it shows in every export. The small `FrostLayer` and
  `FrostedScene` frames on the Components page still use the native backdrop blur effect.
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
