<p align="center">
  <img src="assets/icons/dodai-256.png" width="128" alt="Dodai UI logo: a UI of header, sidebar and cards built on its dodai (土台), the timber sill frame of a Japanese house on its foundation stone">
</p>

<h1 align="center">Dodai UI</h1>

<p align="center">
  <b>One design system. Four complete designs. Every Rust UI toolkit.</b><br>
  Tokens, themes, 170+ components, 70+ charts, icons, shaders and motion, written once and drawn natively in gpui, Bevy and the web.
</p>

<p align="center">
  <a href="https://crates.io/crates/dodai-core"><img alt="crates.io" src="https://img.shields.io/crates/v/dodai-core.svg"></a>
  <a href="https://github.com/Dodai-Tech/dodai-ui/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Dodai-Tech/dodai-ui/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/Dodai-Tech/dodai-ui/actions/workflows/security.yml"><img alt="Audit" src="https://github.com/Dodai-Tech/dodai-ui/actions/workflows/security.yml/badge.svg"></a>
  <a href="https://github.com/Dodai-Tech/dodai-ui/actions/workflows/fuzz.yml"><img alt="Fuzz" src="https://github.com/Dodai-Tech/dodai-ui/actions/workflows/fuzz.yml/badge.svg"></a>
  <img alt="License" src="https://img.shields.io/badge/license-MIT-blue.svg">
</p>

<p align="center">
  <img src="assets/screenshots/dodai-actions.webp" alt="The Dodai design in gpui: frosted glass, rounded buttons, a violet-to-teal backdrop">
</p>

## The five designs

Each design is a full system with its own palette, type, shape language, effects, motion and component tokens. Pick one, ship several, or switch at runtime: shape, type and glow change with the theme, not only the colours.

| | Design | Character | Themes |
|---|---|---|---|
| 🪟 | **[Dodai](docs/designs/dodai.md)** | Frosted glass over a living backdrop. Rounded corners, soft depth, light and dark. | Dodai Dark, Dodai Light |
| 🌆 | **[Cyberpunk](docs/designs/cyberpunk.md)** | Black surfaces, neon accents, 45° chamfered corners, uppercase tracked labels, glow and optional CRT scanlines. No round corners. | Yellow, Cyan, Red, each dark and light |
| 🎨 | **[Material 3](docs/designs/material.md)** | The M3 specs: tonal containers, state layers, pill buttons, 28 px dialogs, soft elevation, 80 px navigation. | Material, Material Dark |
| 🧱 | **[Neo-Brutalism](docs/designs/neobrutalism.md)** | 2 px black outlines, hard offset shadows, flat colour blocks, buttons that sink into their shadow. | 14 themes: seven accents, light and dark |
| 📐 | **[Swiss Technical](docs/designs/swiss.md)** | Hairline rules, square corners, no shadows, tracked capitals and a mono voice. The active item is one solid block. | Mono, Signal, Cyan, each light and dark |

<table>
  <tr>
    <td width="50%"><img src="assets/screenshots/dodai-actions.webp" alt="Dodai design in gpui"><br><sub><b><a href="docs/designs/dodai.md">Dodai</a></b> · frosted glass</sub></td>
    <td width="50%"><img src="assets/screenshots/cyberpunk-actions.webp" alt="Cyberpunk design in gpui"><br><sub><b><a href="docs/designs/cyberpunk.md">Cyberpunk</a></b> · chamfered, neon, uppercase</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screenshots/material-actions.webp" alt="Material 3 design in gpui"><br><sub><b><a href="docs/designs/material.md">Material 3</a></b> · tonal, rounded, state layers</sub></td>
    <td width="50%"><img src="assets/screenshots/neobrutalism-actions.webp" alt="Neo-Brutalism design in gpui"><br><sub><b><a href="docs/designs/neobrutalism.md">Neo-Brutalism</a></b> · outlines and hard shadows</sub></td>
  </tr>
</table>

Corner kinds, shape presets, uppercase and scanlines apply to every component through the design's shape system, so a new component follows the active design without extra code. Every theme is contrast-tested (text at least 7:1, primary label at least 4.5:1).

### Charts follow the design too

The same 70+ charts (line, area, bar, pie, radar, sankey, treemap, gauges, KPI tiles, sparklines and more) take their colours, strokes and popups from the active design. Hover or select a point and a popup appears beside it, styled by the theme. Gridlines, cut corners, glow and hatching follow the design; a monochrome switch greys the series for print and colour-blind reading.

<table>
  <tr>
    <td width="50%"><img src="assets/screenshots/dodai-charts.webp" alt="Charts in the Dodai design"></td>
    <td width="50%"><img src="assets/screenshots/cyberpunk-charts.webp" alt="Charts in the Cyberpunk design"></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screenshots/material-charts.webp" alt="Charts in the Material 3 design"></td>
    <td width="50%"><img src="assets/screenshots/neobrutalism-charts.webp" alt="Charts in the Neo-Brutalism design"></td>
  </tr>
</table>

## Toolkits

Every toolkit uses the same component, property and event names. The names are fixed by one written spec ([docs/NAMING.md](docs/NAMING.md)) and the per-design pages in [`dist/design/spec/`](dist/design/spec). How far each toolkit follows the spec is measured, not claimed: see [docs/PARITY.md](docs/PARITY.md).

| Crate | Toolkit | Status |
|---|---|---|
| [`dodai-gpui`](crates/dodai-gpui) | [GPUI](https://www.gpui.rs) 0.2 | **Released.** The reference implementation: 170+ components. |
| [`dodai-bevy`](crates/dodai-bevy) | [Bevy](https://bevyengine.org) 0.20 | **Released.** `bevy_ui` components, chamfer material, hard shadows, glass, scanlines, charts. |
| [`dodai-topcoat`](crates/dodai-topcoat) | Web, server-rendered HTML | **Released.** CSS custom properties, `.dodai-*` classes, one stylesheet per design, typed builders. |
| [`dodai-iced`](crates/dodai-iced), [`dodai-dioxus`](crates/dodai-dioxus), [`dodai-leptos`](crates/dodai-leptos), [`dodai-yew`](crates/dodai-yew), [`dodai-egui`](crates/dodai-egui), [`dodai-slint`](crates/dodai-slint), [`dodai-tui`](crates/dodai-tui) | Iced, Dioxus, Leptos, Yew, egui, Slint, terminal | In development. |
| `dodai-fusuma` | [Fusuma](https://github.com/Dodai-Tech/fusuma), the Rust UI toolkit and rendering engine for Hibari OS (see below) | Planned. The crate follows once Fusuma is finished; it is not in the repo yet. |
| [`dodai-freya`](crates/dodai-freya), [`dodai-xilem`](crates/dodai-xilem) | Freya, xilem | In development, separate workspaces. |

### Building blocks

| Crate | What it holds |
|---|---|
| [`dodai-core`](crates/dodai-core) | The engine, with no UI dependency: `Theme`, `Palette`, tokens, shape system, `ThemeSwitcher`, WCAG contrast, DTCG export, `motion`, and the five designs behind features. |
| [`dodai-icons`](crates/dodai-icons) | One typed `IconId` over the Cyberpunk pack (378 straight-line icons), Material Symbols (3,900+) and Phosphor-derived sets. |
| [`dodai-shaders`](crates/dodai-shaders) | 190+ pixel shaders written in Rust: cityscapes, CRT and VHS monitors, Material 3 scenes, Matrix rain, sacred geometry, pixel art. They follow the theme palette. |
| [`dodai-fx`](crates/dodai-fx), [`dodai-frost`](crates/dodai-frost) | Surface textures and effects; frosted glass on RGBA pixels, GPU first with a CPU fallback. |
| [`dodai-spec`](crates/dodai-spec) | `#[derive(TokenSpec)]`, which describes a component's tokens once. |
| [`dodai-charts`](crates/dodai-charts), [`dodai-dash`](crates/dodai-dash) | Charts and a TOML/JSON dashboard engine. In development. |

## Quick start

```toml
[dependencies]
dodai-core = { version = "0.2", features = ["cyberpunk", "material", "neobrutalism", "dodai"] }
dodai-gpui = "0.2"          # or dodai-bevy / dodai-topcoat
```

```rust
let mut switcher = dodai_core::switcher();      // all built-in themes
let theme = switcher.current().clone();         // hand it to your toolkit's adapter
let next  = switcher.cycle_next().clone();      // runtime switch: shape, type and glow change too
```

Persist `theme.id()` (for example `"cyberpunk-cyan"`) and restore it with `switcher.select(id)`.

`dodai-core` ships no design by default. Enable the ones you want: `dodai`, `cyberpunk`, `material`, `neobrutalism`.

Try everything in the showcase:

```sh
just run-gpui          # native gallery of every component, chart, shader and animation
```

The `Design` and `Theme` pickers at the top switch designs live.

## Hibari OS

Hibari OS is in development. It is planned as an operating system for microcontrollers and as a Linux distribution for the desktop and for mobile devices.

- **Microcontrollers:** the OS for small boards, with UI drawn by [Fusuma](https://github.com/Dodai-Tech/fusuma).
- **Linux desktop and mobile:** a distribution that uses Fusuma as its rendering engine and UI toolkit.
- **Dodai UI:** the intended source of the designs, tokens and components. On the desktop, Dodai's designs (Dodai, Cyberpunk, Material 3, Neo-Brutalism) will be offered as additional design systems.
- **`dodai-fusuma`:** a Dodai crate for Fusuma is planned once Fusuma is finished. It does not exist yet.

Nothing of Hibari OS is released.

## Design spec (OpenPencil)

Tokens, a component catalog (129 components) and a written spec for each design are generated into [`dist/design/`](dist/design), together with an OpenPencil `.fig` file bound to the token variables. It draws the components, charts, icons, frosted glass, surface textures and shaders of each design. The gpui implementation is compared against it pixel by pixel. See [docs/DESIGN.md](docs/DESIGN.md); regenerate with `just design`.

Tokens also export to other tools:

| File | For |
|---|---|
| `dist/tokens/<theme>.tokens.json` | W3C Design Tokens: Style Dictionary, Tokens Studio, Figma Variables, Penpot |
| `dist/css/dodai.css`, `dist/css/dodai-<design>.css` | CSS custom properties (`--dodai-*`) and component CSS, for all designs or one |
| `dist/icons/svg/*.svg` | The icon pack as `currentColor` SVG, plus a `<symbol>` sprite |

## Surface effects

`dodai_core::Surface` sets every surface effect (frosted glass, textures, gloss, glitch, neon, ripple), app-wide with `set_surface` or per component with `.surface(..)`. Unset follows the design. A design draws only the effects it owns, so `glitch(0.6)` shows on Cyberpunk and does nothing on Material 3.

```rust
use dodai_core::Surface;
set_surface(cx, Surface::frosted());                         // every container and field
Button::new("Save").surface(Surface::new().glitch(0.6));     // one component
```

Frost: blurred backdrop in gpui and Bevy (`dodai-frost`), CSS `backdrop-filter` on the web.

## Motion

`dodai_core::motion` has no dependencies. You pass it the clock and apply what it returns.

- **Easing, curves, tweens**: cubic-bezier, spring, bounce, elastic, back, stagger.
- **Physics**, closed form at any frame rate: `Spring` (retargeting keeps velocity), `Decay`, `Bounce`, `rubber_band`, `Shake`.
- **Composition**: `Clip<T>` with `then`, `zip`, `delay`, `repeat`, `ping_pong`, `reverse`, `map`.
- **Mixins**: hover lift, press squash, focus glow, count up, shimmer, swipe release, pull to refresh. They return a `Pose` the adapter applies.
- **Per design**: each theme carries its own `Motion`. Cyberpunk adds glitch, flicker, decrypt and scan sweep; Material adds state layers, ripple, container transform and shared axis. `.reduced()` degrades any pose to fades.

## Adding a design

1. Copy `crates/dodai-core/src/material` to `crates/dodai-core/src/<name>` and add a feature. Provide themes through `ThemeBuilder`, a `DesignSpec` for the component tokens that differ (every hook is optional), and optionally a shape system and icons.
2. Register it in `dodai_core::themes::systems()`. The switcher, `themes::all()`, the `dist` export and every adapter pick it up.
3. Run `just test`. The shared contrast and uniqueness tests cover the new design; add its conformance tests next to its spec.

## Development

```sh
just check-all      # fmt + clippy -D warnings + cargo tests + nushell tests
just design         # regenerate catalog, design file, spec pages
nu scripts/parity.nu   # toolkit parity report (docs/PARITY.md)
just bump 0.3.0     # gate, bump versions, changelog, commit and tag
just release 0.3.0  # bump and push; CI publishes to crates.io in dependency order
```

All crates share one version. Releases run through CI only (`.github/workflows/release.yml`). Scripts are Nushell with logic in Rust; tests live in `scripts/tests/`. See the [changelog](CHANGELOG.md).

> GPUI needs the Xcode Metal toolchain on macOS. Linux needs the libraries listed in `ci.yml`.

## License

MIT

## Desktop-app chrome

`MenuBar` (titles that do not fit fold into one `⋯` menu), `StatusBar`, `PropertyGrid`, a vertical `Toolbar` rail and a `CommandPalette` with stable command ids and app-ranked results are in the spec, gpui, topcoat and bevy. What the menus, commands and status text say, and how results are ranked, stays in your app.
