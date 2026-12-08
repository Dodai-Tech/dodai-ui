# dodai-macroquad

[macroquad](https://github.com/not-fl3/macroquad) adapter for the Dodai UI design system.
Macroquad has no widgets, so this is a set of themed immediate-mode drawing functions:
`button`, `panel`, `label`, `progress`, plus `color`, `outline_points`, `fill_outline` and
`stroke_outline`. Shape (square, rounded, chamfered), border and colours come from the
`dodai_core::Theme` tokens; no theme-id branching.

**Status: scaffolding.** Four widgets exist; the rest of the component list is not drawn yet
(`docs/PARITY.md`).

```rust
if dodai_macroquad::button(&theme, vec2(40.0, 40.0), "Continue", ButtonVariant::Primary, true) {
    // pressed
}
```

Example: `cargo run -p dodai-macroquad --example macroquad_basics` (`T` switches the theme).
