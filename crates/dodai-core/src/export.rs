//! Importable design tokens.
//!
//! [`design_tokens_json`] writes the themes as a [W3C Design Tokens (DTCG)]
//! document (`$type` / `$value`). Tools that read it: Style Dictionary v4,
//! Tokens Studio / Figma Variables importers, Penpot, Specify, and anything
//! else that speaks DTCG. No dependencies; the JSON is built by hand.
//!
//! [W3C Design Tokens (DTCG)]: https://tr.designtokens.org/format/

use crate::{Color, Theme};
use std::fmt::Write as _;

/// JSON string literal with escaping.
fn js(s: &str) -> String {
    let mut o = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn num(v: f32) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn color(c: Color) -> String {
    // 8-digit hex keeps alpha for translucent tokens.
    if c.a == 255 {
        c.to_hex()
    } else {
        format!("{}{:02x}", c.to_hex(), c.a)
    }
}

fn tok(ty: &str, value: String) -> String {
    format!("{{\"$type\":{},\"$value\":{}}}", js(ty), value)
}

fn group(name: &str, members: &[(String, String)]) -> String {
    let body: Vec<String> = members
        .iter()
        .map(|(k, v)| format!("{}:{}", js(k), v))
        .collect();
    format!("{}:{{{}}}", js(name), body.join(","))
}

fn px(v: f32) -> String {
    tok("dimension", js(&format!("{}px", num(v))))
}

/// The `color` group: palette, roles and the numbered series.
fn colour_tokens(t: &Theme) -> Vec<(String, String)> {
    let p = &t.palette;
    let c = |name: &str, col: Color| (name.to_string(), tok("color", js(&color(col))));
    let mut colors = vec![
        c("background", p.background),
        c("surface", p.surface),
        c("surface-raised", p.surface_raised),
        c("overlay", p.overlay),
        c("border", p.border),
        c("border-strong", p.border_strong),
        c("text", p.text),
        c("text-muted", p.text_muted),
        c("text-disabled", p.text_disabled),
        c("primary", p.primary),
        c("primary-hover", p.primary_hover),
        c("primary-active", p.primary_active),
        c("on-primary", p.on_primary),
        c("secondary", p.secondary),
        c("secondary-hover", p.secondary_hover),
        c("on-secondary", p.on_secondary),
        c("accent", p.accent),
        c("info", p.info),
        c("success", p.success),
        c("warning", p.warning),
        c("danger", p.danger),
        // Solid status components use Theme::on, including its black/white contrast fallback.
        c("on-info-solid", t.on(p.info)),
        c("on-success-solid", t.on(p.success)),
        c("on-warning-solid", t.on(p.warning)),
        c("on-danger-solid", t.on(p.danger)),
        c("selection", p.selection),
        // the fill of a selected list row, which differs per design (the design file binds it)
        c(
            "list-selected",
            t.list_item(crate::ItemState::of(true, false))
                .background
                .unwrap_or(p.selection),
        ),
        c("focus-ring", p.focus_ring),
        c("link", p.link),
    ];
    for (name, col) in p.roles.list() {
        colors.push(c(name, col));
    }
    let series: Vec<(String, String)> = p
        .series
        .iter()
        .enumerate()
        .map(|(i, s)| ((i + 1).to_string(), tok("color", js(&color(*s)))))
        .collect();
    colors.push((
        "series".into(),
        format!("{{{}}}", {
            let b: Vec<String> = series
                .iter()
                .map(|(k, v)| format!("{}:{}", js(k), v))
                .collect();
            b.join(",")
        }),
    ));
    colors
}

/// The `font` group.
fn font_tokens(t: &Theme) -> Vec<(String, String)> {
    let ty = &t.typography;
    let font = vec![
        (
            "family".to_string(),
            format!(
                "{{{},{},{}}}",
                format_args!("\"display\":{}", tok("fontFamily", js(ty.display))),
                format_args!("\"body\":{}", tok("fontFamily", js(ty.body))),
                format_args!("\"mono\":{}", tok("fontFamily", js(ty.mono))),
            ),
        ),
        (
            "size".to_string(),
            format!(
                "{{{}}}",
                [
                    ("xs", ty.size_xs),
                    ("sm", ty.size_sm),
                    ("md", ty.size_md),
                    ("lg", ty.size_lg),
                    ("xl", ty.size_xl),
                    ("xxl", ty.size_xxl),
                ]
                .iter()
                .map(|(k, v)| format!("\"{k}\":{}", px(*v)))
                .collect::<Vec<_>>()
                .join(",")
            ),
        ),
        (
            "label-tracking".to_string(),
            tok("number", num(ty.label_tracking)),
        ),
        (
            "label-case".to_string(),
            format!(
                "{{\"$type\":\"string\",\"$value\":{}}}",
                js(if ty.uppercase_labels {
                    "uppercase"
                } else {
                    "none"
                })
            ),
        ),
    ];
    font
}

/// The `space` group.
fn space_tokens(t: &Theme) -> Vec<(String, String)> {
    let s = &t.spacing;
    let space: Vec<(String, String)> = [
        ("xs", s.xs),
        ("sm", s.sm),
        ("md", s.md),
        ("lg", s.lg),
        ("xl", s.xl),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), px(*v)))
    .collect();
    space
}

/// The `shape` group.
fn shape_tokens(t: &Theme) -> Vec<(String, String)> {
    let sh = &t.shape;
    let corners = [
        sh.corners.top_left,
        sh.corners.top_right,
        sh.corners.bottom_right,
        sh.corners.bottom_left,
    ]
    .iter()
    .map(|b| if *b { "1" } else { "0" })
    .collect::<Vec<_>>()
    .join("");
    let mut shape = vec![
        ("radius".to_string(), px(sh.radius)),
        ("chamfer".to_string(), px(sh.chamfer)),
        ("border-width".to_string(), px(sh.border_width)),
        ("control-height".to_string(), px(sh.control_height)),
        (
            // clockwise from top-left, 1 = cut
            "chamfered-corners".to_string(),
            format!("{{\"$type\":\"string\",\"$value\":{}}}", js(&corners)),
        ),
    ];
    // Per role and corner (tl, tr, br, bl): `square`, `round:<px>`, `cut:<px>` or `scoop:<px>`,
    // so a design file draws every shape as the toolkits do, including mixed corners.
    for role in crate::ShapeRole::ALL {
        let spec = t.shape_for(role);
        let name = format!("{role:?}").to_lowercase();
        for (side, c) in [
            ("tl", spec.top_left),
            ("tr", spec.top_right),
            ("br", spec.bottom_right),
            ("bl", spec.bottom_left),
        ] {
            let v = match c {
                crate::shape_system::Corner::Square => "square".to_string(),
                crate::shape_system::Corner::Round(r) => format!("round:{r}"),
                crate::shape_system::Corner::Cut(r) => format!("cut:{r}"),
                crate::shape_system::Corner::Scoop(r) => format!("scoop:{r}"),
            };
            shape.push((
                format!("{name}-corner-{side}"),
                format!("{{\"$type\":\"string\",\"$value\":{}}}", js(&v)),
            ));
        }
    }
    shape
}

/// The `size` group: [`Sizes`](crate::Sizes) dimensions and resolved button metrics.
/// Pairs are written as `<name>-w` and `<name>-h`.
fn size_tokens(t: &Theme) -> Vec<(String, String)> {
    let mut values: Vec<_> = crate::size_entries(&t.sizes())
        .into_iter()
        .map(|(k, v)| (k.to_string(), px(v)))
        .collect();
    for (name, size) in [
        ("xs", crate::ControlSize::XSmall),
        ("sm", crate::ControlSize::Small),
        ("md", crate::ControlSize::Medium),
        ("lg", crate::ControlSize::Large),
        ("xl", crate::ControlSize::XLarge),
    ] {
        let metrics = t.control_metrics(size);
        for (field, value) in [
            ("height", metrics.height),
            ("padding", metrics.padding),
            ("text-size", metrics.text_size),
        ] {
            values.push((format!("control-{name}-{field}"), px(value)));
        }
    }
    values.push(("button-default-padding".into(), px(t.button_padding())));
    values.push(("menu-row-min-height".into(), px(t.menu_row_height())));
    values
}

/// The `nav` group: drawer, rail and bar geometry (numbers in px; `pill` is a flag).
fn nav_tokens(t: &Theme) -> Vec<(String, String)> {
    let n = t.navigation();
    let mut v: Vec<(String, String)> = crate::nav_entries(&n)
        .into_iter()
        .map(|(k, x)| (k.to_string(), px(x)))
        .collect();
    v.push(("pill".into(), tok("boolean", n.pill.to_string())));
    v
}

/// The `button` group: background, foreground and border of every variant in every state
/// (`<variant>-<state>-bg|fg|border`; `transparent` for none).
fn button_tokens(t: &Theme) -> Vec<(String, String)> {
    use crate::{ButtonVariant as V, ControlState as S};
    let mut v = Vec::new();
    let col = |c: Option<Color>| match c {
        Some(c) => tok("color", js(&color(c))),
        None => tok("color", js("#00000000")),
    };
    for variant in [
        V::Primary,
        V::Secondary,
        V::Outline,
        V::OutlineSecondary,
        V::Danger,
        V::Scrim,
        V::Ghost,
    ] {
        for state in [S::Idle, S::Hovered, S::Pressed, S::Focused, S::Disabled] {
            let k = format!("{variant:?}-{state:?}").to_lowercase();
            let b = t.button(variant, state);
            v.push((format!("{k}-bg"), col(b.background)));
            v.push((format!("{k}-fg"), col(Some(b.foreground))));
            v.push((format!("{k}-border"), col(b.border)));
        }
    }
    v
}

/// The `tab` group: resolved primary tab state paints and their presence flags.
fn tab_tokens(t: &Theme) -> Vec<(String, String)> {
    let col = |c: Option<Color>| match c {
        Some(c) => tok("color", js(&color(c))),
        None => tok("color", js("#00000000")),
    };
    let mut values = Vec::new();
    for (name, selected, hovered) in [
        ("idle", false, false),
        ("hovered", false, true),
        ("selected", true, false),
        ("selected-hovered", true, true),
    ] {
        let tab = t.tab(crate::ItemState::of(selected, hovered));
        values.push((format!("{name}-bg"), col(tab.background)));
        values.push((format!("{name}-fg"), col(Some(tab.foreground))));
        values.push((format!("{name}-indicator"), col(tab.indicator)));
        values.push((
            format!("{name}-has-bg"),
            tok("boolean", tab.background.is_some().to_string()),
        ));
        values.push((
            format!("{name}-has-indicator"),
            tok("boolean", tab.indicator.is_some().to_string()),
        ));
        values.push((
            format!("{name}-outline"),
            tok("boolean", tab.outline.to_string()),
        ));
    }
    values
}

/// The `kit` group: how every [`Kit`](crate::Kit) box (card, alert, chip, row, ...) looks, as
/// `<kit>-{bg,fg,border,pad-x,pad-y}`. The same data the toolkits draw from, so a design file
/// binds to it instead of copying values.
fn kit_tokens(t: &Theme) -> Vec<(String, String)> {
    let col = |c: Option<Color>| match c {
        Some(c) => tok("color", js(&color(c))),
        None => tok("color", js("#00000000")),
    };
    let mut v = Vec::new();
    for kit in crate::Kit::all() {
        let (k, s) = (kit.name(), t.kit(kit, false));
        v.push((format!("{k}-bg"), col(s.fill)));
        v.push((format!("{k}-fg"), col(Some(s.fg))));
        v.push((format!("{k}-border"), col(s.border)));
        v.push((format!("{k}-pad-x"), px(s.padding.0)));
        v.push((format!("{k}-pad-y"), px(s.padding.1)));
    }
    // TextInput's text element resolves the placeholder from the focused input hook.
    v.push((
        "input-placeholder".into(),
        col(Some(t.input(true).placeholder)),
    ));
    // The progress bar's track, fill and outline, which differ per design.
    let bar = t.progress(None);
    v.push(("progress-track".into(), col(Some(bar.track))));
    v.push(("progress-fill".into(), col(Some(bar.fill))));
    v.push(("progress-border".into(), col(Some(bar.border))));
    v
}

/// The `look` group: the structural flags of the design (which components take which form).
fn look_tokens(t: &Theme) -> Vec<(String, String)> {
    let l = t.look();
    let flag = |b: bool| tok("boolean", b.to_string());
    vec![
        ("tonal".into(), flag(l.tonal)),
        ("soft-elevation".into(), flag(l.soft_elevation)),
        ("floating-label".into(), flag(l.floating_label)),
        ("sink".into(), flag(l.sink)),
        ("luminous".into(), flag(l.luminous)),
        ("cut-corners".into(), flag(l.cut_corners)),
        ("accent-border".into(), flag(l.accent_border)),
        ("segmented-tabs".into(), flag(l.segmented_tabs)),
        (
            "tab-position".into(),
            tok("string", js(l.tab_position.name())),
        ),
        ("tab-icon".into(), tok("string", js(l.tab_icon.name()))),
        (
            "progress-segments".into(),
            tok("number", t.progress(None).segments.to_string()),
        ),
        (
            "icons".into(),
            tok("string", js(&format!("{:?}", l.icons).to_lowercase())),
        ),
    ]
}

/// The `effect` group.
fn effect_tokens(t: &Theme) -> Vec<(String, String)> {
    let e = &t.effects;
    let effect = vec![
        ("glow".to_string(), tok("color", js(&color(e.glow)))),
        ("glow-blur".to_string(), px(e.glow_blur)),
        (
            "glow-intensity".to_string(),
            tok("number", num(e.glow_intensity)),
        ),
        ("hard-shadow".to_string(), px(e.hard_shadow)),
        (
            "scanlines".to_string(),
            format!(
                "{{\"$type\":\"string\",\"$value\":{}}}",
                js(if e.scanlines { "on" } else { "off" })
            ),
        ),
    ];
    effect
}

/// The `motion` group.
fn motion_tokens(t: &Theme) -> Vec<(String, String)> {
    let m = &t.motion;
    let motion = vec![
        (
            "duration".to_string(),
            tok("duration", duration_value(m.duration)),
        ),
        (
            "delay".to_string(),
            tok("duration", duration_value(m.delay)),
        ),
        ("easing".to_string(), tok("string", js(&m.easing.to_css()))),
    ];
    motion
}

/// A DTCG duration value: `{"value": 160, "unit": "ms"}`, as the format's 2025 draft writes it.
fn duration_value(d: std::time::Duration) -> String {
    format!("{{\"value\":{},\"unit\":\"ms\"}}", d.as_millis())
}

/// The `surface` group: textures and effect strengths.
fn surface_tokens(t: &Theme) -> Vec<(String, String)> {
    let s = &t.surface_style;
    let fx = &s.preset;
    let ef = &s.effects;
    let word = |v: String| tok("string", js(&v));
    let owned_effects: Vec<&str> = [
        (ef.glitch, "glitch"),
        (ef.sheen, "sheen"),
        (ef.flicker, "flicker"),
        (ef.bloom, "bloom"),
        (ef.pulse, "pulse"),
        (ef.chase, "chase"),
        (ef.edge, "edge"),
        (ef.brackets, "brackets"),
        (ef.depth, "depth"),
        (ef.neon, "neon"),
        (ef.ripple, "ripple"),
        (ef.tint, "tint"),
        (ef.pop, "pop"),
        (ef.tape, "tape"),
        (ef.gloss, "gloss"),
        (ef.strip, "strip"),
        (ef.wash, "wash"),
        (ef.rim, "rim"),
    ]
    .iter()
    .filter_map(|(on, n)| on.then_some(*n))
    .collect();
    let surface = vec![
        (
            "textures".to_string(),
            word(
                s.textures
                    .iter()
                    .filter(|x| **x != crate::Texture::None)
                    .map(|x| x.label())
                    .collect::<Vec<_>>()
                    .join(","),
            ),
        ),
        ("effects".to_string(), word(owned_effects.join(","))),
        ("texture".to_string(), word(fx.texture.label().to_string())),
        (
            "texture-strength".to_string(),
            tok("number", num(fx.strength)),
        ),
        (
            "container-texture".to_string(),
            word(fx.container_texture.label().to_string()),
        ),
        (
            "container-strength".to_string(),
            tok("number", num(fx.container_strength)),
        ),
        ("sheen".to_string(), tok("number", num(fx.sheen))),
        ("glitch".to_string(), tok("number", num(fx.glitch))),
        ("flicker".to_string(), tok("number", num(fx.flicker))),
        ("bloom".to_string(), tok("number", num(fx.bloom))),
        ("pulse".to_string(), tok("number", num(fx.pulse))),
        ("chase".to_string(), tok("number", num(fx.chase))),
        ("edge".to_string(), tok("number", num(fx.edge))),
        ("brackets".to_string(), tok("number", num(fx.brackets))),
        ("depth".to_string(), tok("number", num(fx.depth))),
        ("ripple".to_string(), tok("number", num(fx.ripple))),
        ("tint".to_string(), tok("number", num(fx.tint))),
        ("pop".to_string(), tok("number", num(fx.pop))),
        ("tape".to_string(), tok("number", num(fx.tape))),
        ("gloss".to_string(), tok("number", num(fx.gloss))),
        ("strip".to_string(), tok("number", num(fx.strip))),
        ("wash".to_string(), tok("number", num(fx.wash))),
        ("rim".to_string(), tok("number", num(fx.rim))),
        ("clear".to_string(), tok("number", num(fx.clear))),
        ("frost".to_string(), tok("number", num(fx.frost))),
    ];
    surface
}

/// The groups of one theme, without a wrapping name: the shape of a design-tool token file,
/// where the file (not a group) is the mode.
pub fn mode_tokens_json(t: &Theme) -> String {
    let (colors, font, space) = (colour_tokens(t), font_tokens(t), space_tokens(t));
    let (shape, effect) = (shape_tokens(t), effect_tokens(t));
    let (motion, surface) = (motion_tokens(t), surface_tokens(t));
    let (size, look, nav) = (size_tokens(t), look_tokens(t), nav_tokens(t));
    let (button, tab, kit) = (button_tokens(t), tab_tokens(t), kit_tokens(t));
    format!(
        "{{{},{},{},{},{},{},{},{},{},{},{},{},{}}}\n",
        group("color", &colors),
        group("font", &font),
        group("space", &space),
        group("shape", &shape),
        group("effect", &effect),
        group("motion", &motion),
        group("surface", &surface),
        group("size", &size),
        group("look", &look),
        group("nav", &nav),
        group("button", &button),
        group("tab", &tab),
        group("kit", &kit),
    )
}

/// One theme as a DTCG group (`color`, `font`, `space`, `shape`, `effect`).
pub fn theme_tokens_json(t: &Theme) -> String {
    let inner = mode_tokens_json(t);
    let inner = inner
        .trim_end()
        .strip_prefix('{')
        .and_then(|i| i.strip_suffix('}'))
        .unwrap_or_default();
    format!(
        "{}:{{\"$description\":{},\"$extensions\":{{\"dodai.mode\":{},\"dodai.family\":{}}},{inner}}}",
        js(t.id()),
        js(t.meta.description),
        js(if t.is_dark() { "dark" } else { "light" }),
        js(t.meta.family),
    )
}

/// All `themes` as one DTCG document, one top-level group per theme id.
pub fn design_tokens_json(themes: &[Theme]) -> String {
    let body: Vec<String> = themes.iter().map(theme_tokens_json).collect();
    format!("{{{}}}\n", body.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal structural JSON check: balanced, strings terminated, no trailing commas.
    fn well_formed(s: &str) -> bool {
        let (mut depth, mut in_str, mut esc) = (0i32, false, false);
        let mut prev = ' ';
        for ch in s.chars() {
            if in_str {
                if esc {
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == '"' {
                    in_str = false;
                }
            } else {
                match ch {
                    '"' => in_str = true,
                    '{' | '[' => depth += 1,
                    '}' | ']' => {
                        if prev == ',' {
                            return false;
                        }
                        depth -= 1;
                        if depth < 0 {
                            return false;
                        }
                    }
                    _ => {}
                }
                if !ch.is_whitespace() {
                    prev = ch;
                }
            }
        }
        depth == 0 && !in_str
    }

    #[test]
    fn every_builtin_theme_exports_well_formed_dtcg() {
        let themes = vec![crate::themes::neutral()];
        let j = design_tokens_json(&themes);
        assert!(well_formed(&j), "malformed JSON");
        for t in &themes {
            assert!(
                j.contains(&format!("\"{}\":{{", t.id())),
                "missing {}",
                t.id()
            );
        }
        for key in [
            "\"$type\":\"color\"",
            "\"$type\":\"fontFamily\"",
            "\"$type\":\"dimension\"",
            "\"series\"",
            "\"focus-ring\"",
        ] {
            assert!(j.contains(key), "missing {key}");
        }
    }

    #[test]
    fn values_match_the_theme() {
        let t = crate::themes::neutral();
        let j = theme_tokens_json(&t);
        assert!(j.contains(&format!("\"$value\":\"{}\"", t.palette.primary.to_hex())));
        assert!(j.contains(&format!("\"$value\":\"{}px\"", num(t.spacing.md))));
        assert!(j.contains(&format!(
            "\"dodai.mode\":\"{}\"",
            if t.is_dark() { "dark" } else { "light" }
        )));
    }

    #[test]
    fn exports_resolved_button_metrics_for_every_theme_and_density() {
        let sizes = [
            ("xs", crate::ControlSize::XSmall),
            ("sm", crate::ControlSize::Small),
            ("md", crate::ControlSize::Medium),
            ("lg", crate::ControlSize::Large),
            ("xl", crate::ControlSize::XLarge),
        ];
        for original in crate::themes::all() {
            for density in [1.0, 0.8, 1.25] {
                let theme = original.clone().with_density(density);
                let entries = size_tokens(&theme);
                let json = mode_tokens_json(&theme);
                let check = |name: &str, value: f32| {
                    let matches: Vec<_> = entries.iter().filter(|(key, _)| key == name).collect();
                    assert_eq!(matches.len(), 1, "{} {density}: {name}", theme.id());
                    let expected = format!(
                        "{{\"$type\":\"dimension\",\"$value\":\"{}px\"}}",
                        num(value)
                    );
                    assert_eq!(matches[0].1, expected, "{} {density}: {name}", theme.id());
                    assert!(
                        json.contains(&format!("\"{name}\":{expected}")),
                        "{} {density}: JSON {name}",
                        theme.id()
                    );
                };
                for (name, size) in sizes {
                    let metrics = theme.control_metrics(size);
                    check(&format!("control-{name}-height"), metrics.height);
                    check(&format!("control-{name}-padding"), metrics.padding);
                    check(&format!("control-{name}-text-size"), metrics.text_size);
                }
                check("button-default-padding", theme.button_padding());
            }
        }
    }

    #[test]
    fn explicit_small_button_is_not_the_unspecified_default() {
        for theme in crate::themes::all() {
            let small = theme.control_metrics(crate::ControlSize::Small);
            let values = size_tokens(&theme);
            let get = |name: &str| &values.iter().find(|(key, _)| key == name).unwrap().1;
            if theme.meta.family == "swiss" {
                assert_eq!(theme.shape.control_height, 40.0);
                assert_eq!(small.height, 36.0);
                assert_eq!(get("control-sm-height"), &px(36.0));
            }
            if theme.meta.family == "dodai" {
                assert_eq!(small.padding, 16.0);
                assert_eq!(theme.button_padding(), 24.0);
                assert_eq!(get("control-sm-padding"), &px(16.0));
                assert_eq!(get("button-default-padding"), &px(24.0));
            }
        }
    }

    #[test]
    fn exports_solid_tone_inks_resolved_by_the_theme() {
        for t in crate::themes::all() {
            let json = theme_tokens_json(&t);
            for (name, fill) in [
                ("on-info-solid", t.palette.info),
                ("on-success-solid", t.palette.success),
                ("on-warning-solid", t.palette.warning),
                ("on-danger-solid", t.palette.danger),
            ] {
                assert!(
                    json.contains(&format!(
                        "\"{name}\":{{\"$type\":\"color\",\"$value\":\"{}\"",
                        color(t.on(fill))
                    )),
                    "{}: missing or wrong {name}",
                    t.id()
                );
            }
        }
    }

    #[test]
    fn exports_the_progress_bar_colours_the_design_file_draws() {
        let t = crate::themes::neutral();
        let j = theme_tokens_json(&t);
        let bar = t.progress(None);
        for (k, c) in [
            ("progress-track", bar.track),
            ("progress-fill", bar.fill),
            ("progress-border", bar.border),
        ] {
            assert!(
                j.contains(&format!(
                    "\"{k}\":{{\"$type\":\"color\",\"$value\":\"{}\"",
                    c.to_hex()
                )),
                "missing or wrong {k}"
            );
        }
    }

    #[test]
    fn exports_sizes_look_nav_and_button_groups() {
        let t = crate::themes::neutral();
        let j = theme_tokens_json(&t);
        for g in ["\"size\":{", "\"look\":{", "\"nav\":{", "\"button\":{"] {
            assert!(j.contains(g), "missing group {g}");
        }
        // Every Sizes and navigation dimension is exported, none dropped by the list.
        for (k, _) in crate::size_entries(&t.sizes()) {
            assert!(j.contains(&format!("\"{k}\":")), "size {k}");
        }
        for (k, _) in crate::nav_entries(&t.navigation()) {
            assert!(j.contains(&format!("\"{k}\":")), "nav {k}");
        }
        assert!(j.contains("\"primary-idle-bg\""));
    }

    #[test]
    fn escaping_and_numbers() {
        assert_eq!(js("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
        assert_eq!(num(1.0), "1");
        assert_eq!(num(0.125), "0.125");
        assert_eq!(num(12.5), "12.5");
    }

    #[test]
    fn translucent_colours_keep_alpha() {
        let c = Color::rgba(255, 0, 0, 128);
        assert_eq!(color(c).len(), 9);
        assert_eq!(color(Color::rgba(255, 0, 0, 255)), "#ff0000");
    }

    #[test]
    fn list_selected_follows_the_design_spec() {
        let all = crate::themes::all();
        for t in &all {
            let want = t
                .list_item(crate::ItemState::of(true, false))
                .background
                .unwrap_or(t.palette.selection);
            let json = colour_tokens(t)
                .into_iter()
                .find(|(n, _)| n == "list-selected")
                .expect("list-selected token")
                .1;
            assert!(json.contains(&color(want)), "{}", t.id());
        }
    }

    #[test]
    fn role_corners_are_exported_per_corner() {
        let all = crate::themes::all();
        let tok = |fam: &str, n: &str| {
            let t = all.iter().find(|t| t.meta.family == fam).unwrap();
            shape_tokens(t)
                .into_iter()
                .find(|(k, _)| k == n)
                .unwrap_or_else(|| panic!("{n}"))
                .1
        };
        assert!(tok("cyberpunk", "tag-corner-br").contains("cut:"));
        assert!(tok("cyberpunk", "tag-corner-tl").contains("square"));
        assert!(tok("material", "tag-corner-tl").contains("round:"));
    }
}
