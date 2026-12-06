# Material 3

The M3 specs: tonal containers, state layers, pill buttons, 28 px dialogs, soft elevation, 80 px navigation.

![Material 3 in gpui: actions](../../assets/screenshots/material-actions.webp)
![Material 3 in gpui: charts](../../assets/screenshots/material-charts.webp)

## Look

Tonal colour roles, state layers on hover and press, pill buttons, soft elevation.

| | |
|---|---|
| Shape | 1 px border, 12 px radius, no chamfer, 40 px controls |
| Themes | Material and Material Dark, plus Amber, Forest, Ocean, Rose and five pastels, each light and dark |
| Cargo feature | `material` on `dodai-core` |
| Default theme id | `material-dark` |

## Use it

```toml
[dependencies]
dodai-core = { version = "0.2", features = ["material"] }
dodai-gpui = "0.2"   # or dodai-bevy / dodai-topcoat
```

Run it in the gpui showcase:

```sh
DODAI_THEME=material-dark cargo run -p dodai-showcase --bin gpui_showcase
```

## Files

- Tokens (DTCG JSON, one per theme): [`dist/design/material/`](../../dist/design/material)
- Component spec for this design: [`dist/design/spec/material.md`](../../dist/design/spec/material.md)
- Design file (OpenPencil/Figma): `just design` builds `dist/design/dodai.fig` with a page for this design.
- Shared component catalog: [`dist/design/components.json`](../../dist/design/components.json)

[Back to all designs](../../README.md#the-four-designs)
