# Dodai

Frosted glass over a living backdrop. Rounded corners, soft depth, light and dark.

![Dodai in gpui: actions](../../assets/screenshots/dodai-actions.webp)
![Dodai in gpui: charts](../../assets/screenshots/dodai-charts.webp)

## Look

Rounded corners everywhere, translucent frosted surfaces, soft shadows.

| | |
|---|---|
| Shape | 1 px border, 16 px radius, no chamfer, 48 px controls |
| Themes | Dodai Dark, Dodai Light and Forest, Ocean, Rose, Sunset in light and dark |
| Cargo feature | `dodai` on `dodai-core` |
| Default theme id | `dodai-dark` |

## Use it

```toml
[dependencies]
dodai-core = { version = "0.2", features = ["dodai"] }
dodai-gpui = "0.2"   # or dodai-bevy / dodai-topcoat
```

Run it in the gpui showcase:

```sh
DODAI_THEME=dodai-dark cargo run -p dodai-showcase --bin gpui_showcase
```

## Files

- Tokens (DTCG JSON, one per theme): [`dist/design/dodai/`](../../dist/design/dodai)
- Component spec for this design: [`dist/design/spec/dodai.md`](../../dist/design/spec/dodai.md)
- Design file (OpenPencil/Figma): `just design` builds `dist/design/dodai.fig` with a page for this design.
- Shared component catalog: [`dist/design/components.json`](../../dist/design/components.json)

[Back to all designs](../../README.md#the-five-designs)
