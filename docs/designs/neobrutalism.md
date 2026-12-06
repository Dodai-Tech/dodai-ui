# Neo-Brutalism

2 px black outlines, hard offset shadows, flat colour blocks, buttons that sink into their shadow.

![Neo-Brutalism in gpui: actions](../../assets/screenshots/neobrutalism-actions.webp)
![Neo-Brutalism in gpui: charts](../../assets/screenshots/neobrutalism-charts.webp)

## Look

Thick outlines, hard offset shadows, flat fills; a pressed button moves into its shadow.

| | |
|---|---|
| Shape | 2 px border, 5 px radius, no chamfer, 40 px controls |
| Themes | Seven accents (blue, green, paper, pink, red, violet, yellow), each light and dark |
| Cargo feature | `neobrutalism` on `dodai-core` |
| Default theme id | `neobrutalism` |

## Use it

```toml
[dependencies]
dodai-core = { version = "0.2", features = ["neobrutalism"] }
dodai-gpui = "0.2"   # or dodai-bevy / dodai-topcoat
```

Run it in the gpui showcase:

```sh
DODAI_THEME=neobrutalism cargo run -p dodai-showcase --bin gpui_showcase
```

## Files

- Tokens (DTCG JSON, one per theme): [`dist/design/neobrutalism/`](../../dist/design/neobrutalism)
- Component spec for this design: [`dist/design/spec/neobrutalism.md`](../../dist/design/spec/neobrutalism.md)
- Design file (OpenPencil/Figma): `just design` builds `dist/design/dodai.fig` with a page for this design.
- Shared component catalog: [`dist/design/components.json`](../../dist/design/components.json)

[Back to all designs](../../README.md#the-four-designs)
