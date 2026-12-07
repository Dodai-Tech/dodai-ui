# Swiss Technical

Hairline rules, square corners, no shadows, small spaced-out capitals for labels and a mono voice for numbers. A drawing board: the active thing is one solid block, everything else is a line.

## Look

| | |
|---|---|
| Shape | 1 px hairline border, 0 px radius, no chamfer, 40 px controls |
| Type | wide grotesque display, neutral sans body, mono for figures; labels in tracked capitals |
| Surface | flat ink or paper; fine grid and dot-grid textures, registration brackets; no glow, no shadow |
| Motion | 140 ms, no overshoot |
| Themes | Three accents (Mono, Signal, Cyan), each light and dark. Mono is ink on paper, paper on ink |
| Icons | the stroked pack |
| Cargo feature | `swiss` on `dodai-core` |
| Default theme id | `swiss` (`swiss-dark` for dark) |

## Use it

```toml
[dependencies]
dodai-core = { version = "0.2", features = ["swiss"] }
dodai-gpui = "0.2"   # or dodai-bevy / dodai-topcoat
```

```sh
DODAI_THEME=swiss-dark cargo run -p dodai-showcase --bin gpui_showcase
```

## Files

- Tokens (DTCG JSON, one per theme): [`dist/design/swiss/`](../../dist/design/swiss)
- Component spec for this design: [`dist/design/spec/swiss.md`](../../dist/design/spec/swiss.md)

[Back to all designs](../../README.md#the-five-designs)
