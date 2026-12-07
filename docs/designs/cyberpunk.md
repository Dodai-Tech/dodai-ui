# Cyberpunk

Black surfaces, neon accents, 45° chamfered corners, uppercase tracked labels, glow and optional CRT scanlines.

![Cyberpunk in gpui: actions](../../assets/screenshots/cyberpunk-actions.webp)
![Cyberpunk in gpui: charts](../../assets/screenshots/cyberpunk-charts.webp)

## Look

No round corners. Corners are cut at 45°, labels are uppercase and tracked, accents glow.

| | |
|---|---|
| Shape | 2 px border, 0 radius, 16 px chamfer, 48 px controls |
| Themes | Yellow, Cyan, Red, Acid, Ice, Magenta, Phantom, Sunset, Toxic, Violet, each dark and light |
| Cargo feature | `cyberpunk` on `dodai-core` |
| Default theme id | `cyberpunk` |

## Use it

```toml
[dependencies]
dodai-core = { version = "0.2", features = ["cyberpunk"] }
dodai-gpui = "0.2"   # or dodai-bevy / dodai-topcoat
```

Run it in the gpui showcase:

```sh
DODAI_THEME=cyberpunk cargo run -p dodai-showcase --bin gpui_showcase
```

## Files

- Tokens (DTCG JSON, one per theme): [`dist/design/cyberpunk/`](../../dist/design/cyberpunk)
- Component spec for this design: [`dist/design/spec/cyberpunk.md`](../../dist/design/spec/cyberpunk.md)
- Design file (OpenPencil/Figma): `just design` builds `dist/design/dodai.fig` with a page for this design.
- Shared component catalog: [`dist/design/components.json`](../../dist/design/components.json)

[Back to all designs](../../README.md#the-five-designs)
