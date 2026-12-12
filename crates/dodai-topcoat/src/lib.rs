//! # dodai-topcoat
//!
//! Generates the Dodai UI **stylesheet** for server-rendered web UIs
//! (built for [Topcoat](https://crates.io/crates/topcoat), works with any
//! framework): CSS custom properties for every token, a themed component layer
//! (`.dodai-btn`, `.dodai-panel`, `.dodai-input`, `.dodai-tag`, `.dodai-tabs`, `.dodai-table`, …
//! with chamfered cut-corners via `clip-path`) and a tiny client-side switcher.
//!
//! ```
//! use dodai_core::themes;
//! let css = dodai_topcoat::multi_theme_stylesheet(&themes::all());
//! assert!(css.contains("[data-theme=\"cyberpunk-cyan\"]"));
//! ```
//!
//! In a Topcoat page, inline it (it never contains `</style`):
//! `<style>(css)</style>` and call `<script>(dodai_topcoat::switcher_script(..))</script>`.

pub mod charts;
pub mod components;
pub mod html;
pub mod props;
pub mod runtime;

use dodai_core::{Kit, Shape, ShapeKind, Theme};
use std::fmt::Write;

/// Component layer; only references `var(--dodai-*)`.
pub const COMPONENTS_CSS: &str = include_str!("components.css");

/// Google Fonts stylesheet URL for the fallback display face (Rajdhani) and mono.
pub const GOOGLE_FONTS_URL: &str =
    "https://fonts.googleapis.com/css2?family=Rajdhani:wght@400;500;600;700&family=JetBrains+Mono:wght@400;600&display=swap";

const PROBE: f32 = 4096.0;

/// `v` px, rounded to hundredths so scooped arcs stay short in the stylesheet.
/// The `--dodai-panel-*` variables (without the prefix) that frame a panel like `frame`: set them
/// on an element to give the panels inside their own border.
///
/// The hard shadow is the panel's `.dodai-panel__shade` child: the panel's own shape, offset
/// and filled (a CSS shadow would follow the content or ignore cut corners).
pub fn panel_frame_vars(t: &Theme, frame: &dodai_core::PanelFrame) -> [(&'static str, String); 6] {
    let chamfered = t.shape.kind() == ShapeKind::Chamfered;
    let (bd, bw) = frame
        .outline
        .map_or(("transparent".to_string(), 0.0), |(c, w)| (c.to_css(), w));
    let (sc, (sx, sy)) = frame
        .shadow
        .map_or(("transparent".to_string(), (0.0, 0.0)), |(c, o)| {
            (c.to_css(), o)
        });
    [
        ("panel-bd", bd),
        ("panel-bw", format!("{bw}px")),
        (
            "panel-ring",
            format!("{}px", if chamfered { 0.0 } else { bw }),
        ),
        ("panel-sc", sc),
        ("panel-sx", format!("{sx}px")),
        ("panel-sy", format!("{sy}px")),
    ]
}

fn px(v: f32) -> String {
    format!("{}px", (v * 100.0).round() / 100.0)
}

/// Symbolic CSS coordinate for a value measured on a `PROBE`-sized box: the box edges, else a
/// distance from the nearer one (so straight cuts and scooped arcs both scale with the box).
fn coord(v: f32) -> String {
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    if near(v, 0.0) {
        "0".into()
    } else if near(v, PROBE) {
        "100%".into()
    } else if v < PROBE / 2.0 {
        px(v)
    } else {
        format!("calc(100% - {})", px(PROBE - v))
    }
}

/// Points of `shape`'s outline as CSS `x y` pairs (percent + px).
fn clip_points(shape: &Shape) -> Vec<String> {
    shape
        .outline(PROBE, PROBE)
        .into_iter()
        .map(|(x, y)| format!("{} {}", coord(x), coord(y)))
        .collect()
}

/// `clip-path` value for `shape`: `polygon(...)` generated from
/// [`Shape::outline`] when chamfered, `none` for rounded/square shapes.
pub fn clip_path(shape: &Shape) -> String {
    if shape.kind() == ShapeKind::Chamfered {
        format!("polygon({})", clip_points(shape).join(","))
    } else {
        "none".into()
    }
}

fn with_chamfer(shape: &Shape, chamfer: f32) -> Shape {
    Shape {
        chamfer: chamfer.max(0.0),
        ..shape.clone()
    }
}

/// Clip for the inner (fill) layer inset by the border width.
fn clip_inner(shape: &Shape) -> String {
    let k = 2.0 - std::f32::consts::SQRT_2;
    clip_path(&with_chamfer(shape, shape.chamfer - k * shape.border_width))
}

/// Hollow border ring: the outer outline plus the inset outline (`evenodd`).
/// Only chamfered themes need it (others draw the ring with an inset shadow);
/// otherwise a degenerate polygon that paints nothing.
fn clip_ring(shape: &Shape) -> String {
    if shape.kind() != ShapeKind::Chamfered {
        return "polygon(0 0,0 0,0 0)".into();
    }
    let bw = shape.border_width;
    let k = 2.0 - std::f32::consts::SQRT_2;
    let inner = with_chamfer(shape, shape.chamfer - k * bw);
    let pts = inner.outline(PROBE, PROBE).into_iter().map(|(x, y)| {
        // The inner outline sits `bw` inside the box on every side.
        let f = |v: f32| {
            let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
            if near(v, 0.0) {
                px(bw)
            } else if near(v, PROBE) {
                format!("calc(100% - {})", px(bw))
            } else if v < PROBE / 2.0 {
                px(v + bw)
            } else {
                format!("calc(100% - {})", px(PROBE - v + bw))
            }
        };
        format!("{} {}", f(x), f(y))
    });
    let mut all = clip_points(shape);
    all.extend(pts);
    format!("polygon(evenodd,{})", all.join(","))
}

/// Custom properties (an inline `style`) that crop a `.dodai-btn` the way `t`'s design crops
/// buttons: cut corners and ticket stubs through the clip paths, tight corners through the
/// radii. Empty for a crop that only draws a tick or a slot.
pub fn crop_style(t: &Theme, crop: dodai_core::ButtonCrop) -> String {
    use dodai_core::ButtonCrop as B;
    let sh = &t.shape;
    let cut = |shape: Shape| {
        format!(
            "--dodai-clip:{};--dodai-clip-ring:{};--dodai-clip-inner:{};--dodai-ring-inset:0px;--dodai-radius:0;--dodai-inner-radius:0;",
            clip_path(&shape),
            clip_ring(&shape),
            clip_inner(&shape)
        )
    };
    match crop {
        B::CutTicked { corners, .. } => cut(Shape {
            corners,
            // Steep 45° cut: the largest a control of the design's height allows (a third of it,
            // as `Shape::outline` clamps).
            chamfer: sh.chamfer.max(sh.control_height / 3.0),
            scoop: false,
            ..sh.clone()
        }),
        B::Scooped { corners, size } => cut(Shape {
            corners,
            chamfer: size,
            scoop: true,
            ..sh.clone()
        }),
        B::Squared {
            corners,
            radius,
            rest,
        } => {
            let pick = |on: bool, inset: f32| px((if on { radius } else { rest } - inset).max(0.0));
            let radii = |inset: f32| {
                format!(
                    "{} {} {} {}",
                    pick(corners.top_left, inset),
                    pick(corners.top_right, inset),
                    pick(corners.bottom_right, inset),
                    pick(corners.bottom_left, inset)
                )
            };
            format!(
                "--dodai-radius:{};--dodai-inner-radius:{};",
                radii(0.0),
                radii(sh.border_width)
            )
        }
        B::Slot { .. } => String::new(),
    }
}

/// `svg` as a CSS `url(...)` value (a percent-encoded `data:` URI), for `background-image`.
pub fn svg_url(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len() + 32);
    out.push_str("url(\"data:image/svg+xml,");
    for b in svg.bytes() {
        match b {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'~'
            | b'/'
            | b':'
            | b'='
            | b','
            | b'\''
            | b'('
            | b')'
            | b'!'
            | b'*' => out.push(b as char),
            _ => {
                let _ = write!(out, "%{b:02X}");
            }
        }
    }
    out.push_str("\")");
    out
}

/// The surface `fx` for a `class` surface of `size` px as a CSS `background-image` value (a
/// data-URI SVG drawn by the same `dodai-fx` geometry as every native toolkit): textures,
/// lit lines, wash, brackets and the rest, frozen at one moment. `None` when the theme draws
/// nothing of it. Put it on an element of exactly that size, over the element's own fill.
pub fn surface_background(
    theme: &Theme,
    fx: dodai_core::ResolvedSurface,
    class: dodai_core::SurfaceClass,
    size: (f32, f32),
) -> Option<String> {
    let seed = (size.0 as i32).wrapping_mul(31) ^ size.1 as i32;
    dodai_core::surface_svg(
        theme,
        class,
        &dodai_core::Surface::INHERIT,
        fx,
        size,
        (seed, 0.0),
    )
    .map(|(svg, _)| svg_url(&svg))
}

/// Stylesheet for one theme (alias of [`stylesheet`]).
pub fn css(t: &Theme) -> String {
    stylesheet(t)
}

/// `--dodai-*` custom property declarations (no selector) for one theme.
pub fn theme_vars(t: &Theme) -> String {
    let p = &t.palette;
    let ty = &t.typography;
    let mut s = String::new();
    let mut v = |k: &str, val: String| {
        let _ = write!(s, "--dodai-{k}:{val};");
    };
    for (k, c) in [
        ("background", p.background),
        ("surface", p.surface),
        ("surface-raised", p.surface_raised),
        ("overlay", p.overlay),
        ("border", p.border),
        ("border-strong", p.border_strong),
        ("text", p.text),
        ("text-muted", p.text_muted),
        ("text-disabled", p.text_disabled),
        ("primary", p.primary),
        ("primary-hover", p.primary_hover),
        ("primary-active", p.primary_active),
        ("on-primary", p.on_primary),
        ("secondary", p.secondary),
        ("secondary-hover", p.secondary_hover),
        ("on-secondary", p.on_secondary),
        ("accent", p.accent),
        ("info", p.info),
        ("success", p.success),
        ("warning", p.warning),
        ("danger", p.danger),
        ("on-danger", t.on(p.danger)),
        ("selection", p.selection),
        ("focus-ring", p.focus_ring),
        ("link", p.link),
        ("glow", t.effects.glow_color()),
        ("highlight", t.effects.highlight),
    ] {
        v(k, c.to_css());
    }
    for (k, c) in p.roles.list() {
        v(k, c.to_css());
    }
    for (i, c) in p.series.iter().enumerate() {
        v(&format!("series-{i}"), c.to_css());
    }
    v("font-display", ty.display.to_string());
    v("font-body", ty.body.to_string());
    v("font-mono", ty.mono.to_string());
    for (k, px) in [
        ("size-xs", ty.size_xs),
        ("size-sm", ty.size_sm),
        ("size-md", ty.size_md),
        ("size-lg", ty.size_lg),
        ("size-xl", ty.size_xl),
        ("size-xxl", ty.size_xxl),
        ("space-xs", t.spacing.xs),
        ("tick-gap", t.tick_gap()),
        ("space-sm", t.spacing.sm),
        ("space-md", t.spacing.md),
        ("space-lg", t.spacing.lg),
        ("space-xl", t.spacing.xl),
        ("radius", t.shape.radius),
        ("chamfer", t.shape.chamfer),
        ("border-width", t.shape.border_width),
        ("control-height", t.shape.control_height),
        ("glow-blur", t.effects.glow_radius()),
    ] {
        v(k, format!("{px}px"));
    }
    for (k, px) in dodai_core::size_entries(&t.sizes()) {
        v(&format!("sz-{k}"), format!("{px}px"));
    }
    let nav = t.navigation();
    for (k, px) in dodai_core::nav_entries(&nav) {
        v(&format!("nav-{k}"), format!("{px}px"));
    }
    v("nav-pill", if nav.pill { "1" } else { "0" }.to_string());
    // A segmented gauge (a HUD design): thin gaps in the track colour cut a bar into segments.
    let pk = t.progress(None);
    v(
        "seg-gaps",
        if pk.segments > 1 {
            let (n, c) = (pk.segments, pk.track.to_css());
            format!(
                "repeating-linear-gradient(to right,transparent 0,transparent calc(100% / {n} - 3px),{c} calc(100% / {n} - 3px),{c} calc(100% / {n}))"
            )
        } else {
            "linear-gradient(transparent,transparent)".to_string()
        },
    );
    let look = t.look();
    for (k, on) in [
        ("tonal", look.tonal),
        ("soft-elevation", look.soft_elevation),
        ("floating-label", look.floating_label),
        ("sink", look.sink),
        ("luminous", look.luminous),
        ("cut-corners", look.cut_corners),
        ("accent-border", look.accent_border),
        ("segmented-tabs", look.segmented_tabs),
    ] {
        v(&format!("look-{k}"), if on { "1" } else { "0" }.to_string());
    }
    // Tabs: a design with `segmented_tabs` draws the strip as a bordered capsule holding pills,
    // the others as a ruled strip with square-topped tabs (the gpui `Tabs` does the same).
    let seg = look.segmented_tabs;
    let r = t.shape.radius;
    // The underline of the chosen tab: a tonal design's 3 px bar, else the border width.
    let band = if look.tonal {
        t.shape.border_width.max(3.0)
    } else {
        t.shape.border_width
    };
    // gpui: a secondary tab only differs when the design's selected tab has no fill.
    let filled = t.tab(dodai_core::ItemState::SELECTED).background.is_some();
    for (k, val) in [
        (
            "tabs-width",
            if seg { "fit-content" } else { "auto" }.to_string(),
        ),
        (
            "tabs-side-bw",
            if seg {
                "var(--dodai-border-width)"
            } else {
                "0px"
            }
            .to_string(),
        ),
        (
            "tabs-frame",
            if seg {
                "var(--dodai-border-strong)"
            } else {
                "var(--dodai-border)"
            }
            .to_string(),
        ),
        (
            "tabs-radius",
            if seg {
                format!("{}px", r + 3.0)
            } else {
                "0px".into()
            },
        ),
        ("tabs-pad", if seg { "3px" } else { "0px" }.to_string()),
        (
            "tab-radius",
            if seg {
                format!("{r}px")
            } else {
                format!("{r}px {r}px 0 0")
            },
        ),
        (
            "tab-radius-bottom",
            if seg {
                format!("{r}px")
            } else {
                format!("0 0 {r}px {r}px")
            },
        ),
        (
            "tab-radius-start",
            if seg {
                format!("{r}px")
            } else {
                format!("{r}px 0 0 {r}px")
            },
        ),
        (
            "tab-radius-end",
            if seg {
                format!("{r}px")
            } else {
                format!("0 {r}px {r}px 0")
            },
        ),
        (
            "tab-mb",
            if seg {
                "0px".to_string()
            } else {
                format!("-{band}px")
            },
        ),
        (
            "tab-bb",
            if seg {
                "0px".to_string()
            } else {
                format!("{band}px")
            },
        ),
        (
            "tab-minh",
            if seg {
                format!("{}px", t.shape.control_height - 6.0)
            } else {
                "0px".into()
            },
        ),
        (
            "tab-on-bg",
            if filled {
                "var(--dodai-primary)"
            } else {
                "none"
            }
            .to_string(),
        ),
        (
            "tab-on-fg",
            if filled {
                "var(--dodai-on-primary)"
            } else {
                "var(--dodai-primary)"
            }
            .to_string(),
        ),
        (
            "tab-sec-ul",
            if filled {
                "0 0 0 0 transparent"
            } else {
                "inset 0 -2px var(--dodai-primary)"
            }
            .to_string(),
        ),
    ] {
        v(k, val);
    }
    for (k, edge) in [
        ("tab-sec-ul-bottom", "0 2px"),
        ("tab-sec-ul-start", "-2px 0"),
        ("tab-sec-ul-end", "2px 0"),
    ] {
        v(
            k,
            if filled {
                "0 0 0 0 transparent".to_string()
            } else {
                format!("inset {edge} var(--dodai-primary)")
            },
        );
    }
    v(
        "label-case",
        if ty.uppercase_labels {
            "uppercase"
        } else {
            "none"
        }
        .to_string(),
    );
    v("tracking", format!("{}em", ty.label_tracking));
    // How a value travels to a new state, the way the other toolkits' glide does: eased over the
    // duration, or the personality's spring. `--dodai-motion` is the pair a `transition` takes.
    let (secs, ease) = t.motion.css_transition();
    v("motion-duration", format!("{}ms", (secs * 1000.0).round()));
    v("motion-delay", format!("{}ms", t.motion.delay.as_millis()));
    v("motion-easing", ease.clone());
    v("motion", format!("{}ms {ease}", (secs * 1000.0).round()));
    v(
        "scanlines",
        if t.effects.scanlines { "1" } else { "0" }.to_string(),
    );
    let chamfered = t.shape.kind() == ShapeKind::Chamfered;
    let glow_on = t.effects.glow_enabled();
    let (gc, gr) = (t.effects.glow_color().to_css(), t.effects.glow_radius());
    v(
        "glow-shadow",
        if glow_on && !chamfered {
            format!("0 0 {gr}px {gc}")
        } else {
            "0 0 0 0 transparent".into()
        },
    );
    v(
        "glow-filter",
        if glow_on && chamfered {
            format!("drop-shadow(0 0 {gr}px {gc})")
        } else {
            "none".into()
        },
    );
    v(
        "ring-inset",
        if chamfered {
            "0px".into()
        } else {
            format!("{}px", t.shape.border_width)
        },
    );
    v("clip", clip_path(&t.shape));
    // A floating panel (menu, dropdown, picker) is opaque until the app's surface mix gives it
    // glass ([`popup_css`]).
    v("popup-blur", "none".into());
    v(
        "popup-bg",
        t.popup().background.unwrap_or(p.surface_raised).to_css(),
    );
    v(
        "clip-sm",
        clip_path(&with_chamfer(&t.shape, t.shape.chamfer.min(6.0))),
    );
    v(
        "clip-ring-sm",
        clip_ring(&with_chamfer(&t.shape, t.shape.chamfer.min(6.0))),
    );
    v("clip-inner", clip_inner(&t.shape));
    v("clip-ring", clip_ring(&t.shape));
    v(
        "inner-radius",
        format!("{}px", (t.shape.radius - t.shape.border_width).max(0.0)),
    );
    v("hard-shadow", format!("{}px", t.effects.hard_shadow));
    // The tune's shadow direction.
    let (hx, hy) = t.hard_offset().unwrap_or((0.0, 0.0));
    // A design whose buttons sink into a hard shadow gives filled buttons one (and sinks them into it on hover).
    let hard = t.look().sink && t.hard_offset().is_some();
    v(
        "btn-hard-filter",
        if hard {
            format!(
                "drop-shadow({hx}px {hy}px 0 {})",
                t.hard_shadow_color().to_css()
            )
        } else {
            "none".into()
        },
    );
    v(
        "btn-sink-x",
        if hard {
            format!("{hx}px")
        } else {
            "0px".into()
        },
    );
    // Designs that sink into a hard shadow move that way; every other design lifts on hover by
    // the personality's HoverLift pose, as the gpui buttons do.
    v(
        "btn-sink-y",
        if hard {
            format!("{hy}px")
        } else {
            let lift = dodai_core::motion::Reactive::HoverLift.target(t.motion.personality);
            format!("{}px", lift.dy)
        },
    );
    v("hard-x", format!("{hx}px"));
    v("hard-y", format!("{hy}px"));
    // Panels: the frame's contour and the hard shadow on its accent corner.
    for (k, val) in panel_frame_vars(t, &t.panel_frame(false)) {
        v(k, val);
    }
    v("scheme", if t.is_dark() { "dark" } else { "light" }.into());
    // Every button variant: what the design's own `Theme::button` returns, so a design that outlines
    // its secondary button (Dodai) does so here too. A missing border repeats the fill.
    for (name, variant) in [
        ("primary", dodai_core::ButtonVariant::Primary),
        ("secondary", dodai_core::ButtonVariant::Secondary),
        ("danger", dodai_core::ButtonVariant::Danger),
        ("outline", dodai_core::ButtonVariant::Outline),
        (
            "outline-secondary",
            dodai_core::ButtonVariant::OutlineSecondary,
        ),
        ("scrim", dodai_core::ButtonVariant::Scrim),
        ("ghost", dodai_core::ButtonVariant::Ghost),
    ] {
        for (state, st) in [
            ("idle", dodai_core::ControlState::Idle),
            ("hover", dodai_core::ControlState::Hovered),
            ("active", dodai_core::ControlState::Pressed),
        ] {
            let b = t.button(variant, st);
            let bg = b
                .background
                .map_or("transparent".to_string(), |c| c.to_css());
            let bd = b.border.map_or_else(|| bg.clone(), |c| c.to_css());
            v(&format!("btn-{name}-{state}-bg"), bg);
            v(&format!("btn-{name}-{state}-bd"), bd);
            v(&format!("btn-{name}-{state}-fg"), b.foreground.to_css());
        }
    }
    v("on-secondary-hover", t.on(p.secondary_hover).to_css());
    v("danger-hover", p.danger.lighten(0.15).to_css());
    v("danger-active", p.danger.darken(0.2).to_css());
    v("secondary-active", p.secondary.darken(0.2).to_css());
    for (k, c) in [
        ("primary", p.primary),
        ("secondary", p.secondary),
        ("info", p.info),
        ("success", p.success),
        ("warning", p.warning),
        ("danger", p.danger),
    ] {
        v(&format!("on-{k}-solid"), t.on(c).to_css());
        v(&format!("{k}-soft"), c.with_alpha(0.12).to_css());
    }
    s.push_str(&kit_vars(t));
    s
}

/// Whether a [`Kit`] reacts to the pointer (and so has hover variables).
fn kit_hovers(kit: Kit) -> bool {
    matches!(
        kit,
        Kit::Chip { .. } | Kit::Row { .. } | Kit::Page { .. } | Kit::Segment { .. } | Kit::Select
    )
}

/// `--dodai-kit-<name>-*` declarations for every [`Kit`] of `t`: `bg`, `bd`, `fg`, `px`, `py`,
/// `glow`, and `hover-bg`, `hover-bd`, `hover-fg` for the clickable ones. A component picks one
/// with [`kit_style`].
pub fn kit_vars(t: &Theme) -> String {
    let mut s = String::new();
    let paint = |c: Option<dodai_core::Color>| c.map_or("transparent".to_string(), |c| c.to_css());
    let glow = |on: bool| {
        if on && t.effects.glow_enabled() {
            format!(
                "0 0 {}px {}",
                t.effects.glow_radius(),
                t.effects.glow_color().to_css()
            )
        } else {
            "0 0 0 0 transparent".to_string()
        }
    };
    let soft = "0 1px 3px rgba(0,0,0,.3),0 4px 8px 3px rgba(0,0,0,.15)".to_string();
    let lift = if let Some((hx, hy)) = t.hard_offset() {
        format!("{hx}px {hy}px 0 {}", t.hard_shadow_color().to_css())
    } else {
        soft.clone()
    };
    for kit in Kit::all() {
        let n = kit.name();
        let st = t.kit(kit, false);
        // Buttons wear the hard shadow only on designs that sink into it.
        let button_like = matches!(kit, Kit::Fab { .. } | Kit::Elevated);
        let shadow = if st.lift {
            if button_like && !t.look().sink {
                soft.as_str()
            } else {
                lift.as_str()
            }
        } else {
            "0 0 0 0 transparent"
        };
        let _ = write!(s, "--dodai-kit-{n}-lift:{shadow};");
        let _ = write!(
            s,
            "--dodai-kit-{n}-bg:{};--dodai-kit-{n}-bd:{};--dodai-kit-{n}-fg:{};\
--dodai-kit-{n}-px:{}px;--dodai-kit-{n}-py:{}px;--dodai-kit-{n}-glow:{};--dodai-kit-{n}-r:{};",
            paint(st.fill),
            paint(t.outline(st.border, st.fill.is_some()).map(|o| o.0)),
            st.fg.to_css(),
            st.padding.0,
            st.padding.1,
            glow(st.glow),
            if let Some(role) = match kit {
                Kit::Fab { .. } => Some(dodai_core::ShapeRole::Fab),
                Kit::Elevated => Some(dodai_core::ShapeRole::Button),
                _ => None,
            } {
                // These wear their own role's corners, as the buttons do.
                format!("{}px", t.role_shape(role).radius.min(9999.0))
            } else if st.pill && t.shape.kind() == ShapeKind::Rounded {
                "9999px".to_string()
            } else {
                "var(--dodai-radius)".to_string()
            },
        );
        if kit_hovers(kit) {
            let h = t.kit(kit, true);
            let _ = write!(
                s,
                "--dodai-kit-{n}-hover-bg:{};--dodai-kit-{n}-hover-bd:{};--dodai-kit-{n}-hover-fg:{};",
                paint(h.fill),
                paint(h.border),
                h.fg.to_css(),
            );
        }
    }
    s
}

/// The inline `style` value that makes an element of `.dodai-kit` look like `kit`: it points
/// the generic variables of the stylesheet at the variables [`kit_vars`] declared for it.
pub fn kit_style(kit: Kit) -> String {
    let n = kit.name();
    let mut s = format!(
        "--kb:var(--dodai-kit-{n}-bg);--kd:var(--dodai-kit-{n}-bd);--kf:var(--dodai-kit-{n}-fg);\
--kx:var(--dodai-kit-{n}-px);--ky:var(--dodai-kit-{n}-py);--kg:var(--dodai-kit-{n}-glow);--kr:var(--dodai-kit-{n}-r);\
--kl:var(--dodai-kit-{n}-lift);"
    );
    if kit_hovers(kit) {
        let _ = write!(
            s,
            "--kbh:var(--dodai-kit-{n}-hover-bg);--kdh:var(--dodai-kit-{n}-hover-bd);--kfh:var(--dodai-kit-{n}-hover-fg);"
        );
    }
    s
}

/// Full stylesheet for a single theme (`:root` vars + components).
pub fn stylesheet(t: &Theme) -> String {
    format!(":root{{{}}}\n{}", theme_vars(t), COMPONENTS_CSS)
}

/// Stylesheet for runtime switching. The first theme is the `:root` default;
/// every theme (including the first) is addressable as
/// `:root[data-theme="<id>"]`.
pub fn multi_theme_stylesheet(themes: &[Theme]) -> String {
    let mut s = String::new();
    if let Some(first) = themes.first() {
        let _ = writeln!(s, ":root{{{}}}", theme_vars(first));
    }
    for t in themes {
        let _ = writeln!(s, ":root[data-theme=\"{}\"]{{{}}}", t.id(), theme_vars(t));
    }
    s.push_str(COMPONENTS_CSS);
    s
}

/// Inline script: roving focus for every `.dodai-tabs` strip. The arrows, Home and End move to
/// the next tab that is not `.dodai-tab--disabled` (the rule of `dodai_core::roving`, mirrored
/// for right-to-left), focus it and click it so the tab's own attributes select it. Load once
/// per page; it listens on the document.
pub const TABS_SCRIPT: &str = "(function(){document.addEventListener('keydown',function(e){\
var s=e.target.closest&&e.target.closest('.dodai-tabs');if(!s||e.target.closest('.dodai-tab__close'))return;\
var t=[].slice.call(s.querySelectorAll('.dodai-tab:not(.dodai-tab--add)')),\
on=function(i){return !t[i].classList.contains('dodai-tab--disabled')},\
at=t.indexOf(e.target.closest('.dodai-tab')),rtl=getComputedStyle(s).direction==='rtl',k=e.key,\
p=s.getAttribute('data-position'),v=p==='start'||p==='end';\
if(at<0)return;if(v)k=k==='ArrowDown'?'ArrowRight':k==='ArrowUp'?'ArrowLeft':k==='ArrowLeft'||k==='ArrowRight'?'':k;\
else if(rtl&&(k==='ArrowLeft'||k==='ArrowRight'))k=k==='ArrowLeft'?'ArrowRight':'ArrowLeft';\
var to=-1,i;if(k==='ArrowRight'){for(i=at+1;i<t.length;i++)if(on(i)){to=i;break}}\
else if(k==='ArrowLeft'){for(i=at-1;i>=0;i--)if(on(i)){to=i;break}}\
else if(k==='Home'){for(i=0;i<t.length;i++)if(on(i)){to=i;break}}\
else if(k==='End'){for(i=t.length-1;i>=0;i--)if(on(i)){to=i;break}}\
if(to<0||to===at)return;e.preventDefault();t[to].focus();t[to].click()})})();";

/// Inline script: keyboard for every `.dodai-menu`. Up and Down move to the next row that is not
/// `.dodai-menu__item--disabled` (wrapping), Home and End jump to the ends, Enter and Space press
/// the row. Load once per page; it listens on the document.
pub const MENU_SCRIPT: &str = "(function(){document.addEventListener('keydown',function(e){\
var m=e.target.closest&&e.target.closest('.dodai-menu');if(!m)return;\
var r=[].slice.call(m.querySelectorAll('.dodai-menu__item')),\
on=function(i){return !r[i].classList.contains('dodai-menu__item--disabled')},\
at=r.indexOf(e.target.closest('.dodai-menu__item')),k=e.key,n=r.length,to=-1,i;\
if(k==='Enter'||k===' '){if(at>=0&&on(at)){e.preventDefault();r[at].click()}return}\
if(k==='ArrowDown'){for(i=1;i<=n;i++)if(on((at+i)%n)){to=(at+i)%n;break}}\
else if(k==='ArrowUp'){for(i=1;i<=n;i++){var j=((at<0?0:at)-i+n*2)%n;if(on(j)){to=j;break}}}\
else if(k==='Home'){for(i=0;i<n;i++)if(on(i)){to=i;break}}\
else if(k==='End'){for(i=n-1;i>=0;i--)if(on(i)){to=i;break}}\
if(to<0)return;e.preventDefault();r[to].focus()})})();";

/// Inline script: keyboard for every `.dodai-list` and `[role=listbox]`. Up and Down move to the next row that is not
/// `:disabled`, Home and End jump to the ends; the row is focused and clicked so its own
/// attributes select it (as the gpui `List` does). Load once per page.
pub const LIST_SCRIPT: &str = "(function(){document.addEventListener('keydown',function(e){\
var l=e.target.closest&&e.target.closest('.dodai-list,[role=listbox]');if(!l)return;\
var r=[].slice.call(l.querySelectorAll('button.dodai-kit--press')),\
on=function(i){return !r[i].disabled},at=r.indexOf(e.target.closest('button.dodai-kit--press')),\
k=e.key,n=r.length,to=-1,i;if(at<0)return;\
if(k==='ArrowDown'){for(i=at+1;i<n;i++)if(on(i)){to=i;break}}\
else if(k==='ArrowUp'){for(i=at-1;i>=0;i--)if(on(i)){to=i;break}}\
else if(k==='Home'){for(i=0;i<n;i++)if(on(i)){to=i;break}}\
else if(k==='End'){for(i=n-1;i>=0;i--)if(on(i)){to=i;break}}\
if(to<0||to===at)return;e.preventDefault();r[to].focus();r[to].click()})})();";

/// Inline script: keyboard for every `.dodai-pager`. Left and Right turn to the previous and next
/// page (mirrored for right-to-left), Home and End go to the first and last page, by clicking
/// the matching button. Load once per page.
pub const PAGER_SCRIPT: &str = "(function(){document.addEventListener('keydown',function(e){\
var p=e.target.closest&&e.target.closest('.dodai-pager');if(!p)return;\
var b=[].slice.call(p.querySelectorAll('button')),k=e.key,\
rtl=getComputedStyle(p).direction==='rtl',t=null;\
if(rtl&&(k==='ArrowLeft'||k==='ArrowRight'))k=k==='ArrowLeft'?'ArrowRight':'ArrowLeft';\
if(k==='ArrowLeft')t=b[0];else if(k==='ArrowRight')t=b[b.length-1];\
else if(k==='Home')t=b[1];else if(k==='End')t=b[b.length-2];\
if(!t||t.disabled||b.length<3)return;e.preventDefault();t.click();t.focus()})})();";

/// Inline script: keyboard for every `.dodai-tree`. Up and Down move to the next visible row that
/// is not disabled, Home and End jump to the ends, Right opens a closed branch and Left closes an
/// open one (mirrored for right-to-left). Load once per page.
pub const TREE_SCRIPT: &str = "(function(){document.addEventListener('keydown',function(e){\
var t=e.target.closest&&e.target.closest('.dodai-tree');if(!t)return;\
var q='summary,.dodai-kit[tabindex]',\
r=[].slice.call(t.querySelectorAll(q)).filter(function(b){return b.offsetParent!==null&&b.getAttribute('aria-disabled')!=='true'}),\
at=r.indexOf(e.target.closest(q)),k=e.key,rtl=getComputedStyle(t).direction==='rtl',to=-1;if(at<0)return;\
if(rtl&&(k==='ArrowLeft'||k==='ArrowRight'))k=k==='ArrowLeft'?'ArrowRight':'ArrowLeft';\
var d=r[at].tagName==='SUMMARY'?r[at].parentNode:null;\
if(k==='Enter'||k===' '){if(!d){e.preventDefault();r[at].click()}return}\
if(k==='ArrowDown')to=Math.min(at+1,r.length-1);else if(k==='ArrowUp')to=Math.max(at-1,0);\
else if(k==='Home')to=0;else if(k==='End')to=r.length-1;\
else if(k==='ArrowRight'&&d&&!d.open){e.preventDefault();d.open=true;return}\
else if(k==='ArrowLeft'&&d&&d.open){e.preventDefault();d.open=false;return}\
if(to<0||to===at)return;e.preventDefault();r[to].focus()})})();";

/// Inline script: keyboard for every `.dodai-carousel`. Left and Right bring the previous and next
/// item into view (mirrored for right-to-left), Home and End the first and last; the strip takes
/// focus with Tab. Load once per page.
pub const CAROUSEL_SCRIPT: &str = "(function(){document.addEventListener('keydown',function(e){\
var c=e.target.closest&&e.target.closest('.dodai-carousel');if(!c||c.getAttribute('aria-disabled')==='true')return;\
var r=[].slice.call(c.querySelectorAll('.dodai-carousel__item')),k=e.key,n=r.length,\
rtl=getComputedStyle(c).direction==='rtl',at=0,i;if(!n)return;\
if(rtl&&(k==='ArrowLeft'||k==='ArrowRight'))k=k==='ArrowLeft'?'ArrowRight':'ArrowLeft';\
for(i=0;i<n;i++)if(r[i].getBoundingClientRect().left<=c.getBoundingClientRect().left+4)at=i;\
var to=k==='ArrowRight'?Math.min(at+1,n-1):k==='ArrowLeft'?Math.max(at-1,0):k==='Home'?0:k==='End'?n-1:-1;\
if(to<0)return;e.preventDefault();r[to].scrollIntoView({behavior:'smooth',inline:'start',block:'nearest'})})})();";

/// Inline script: keyboard for every `.dodai-stepper` once a button has focus. Up and Right press
/// the plus button, Down and Left the minus button (mirrored for right-to-left). Load once per page.
pub const STEPPER_SCRIPT: &str = "(function(){document.addEventListener('keydown',function(e){\
var s=e.target.closest&&e.target.closest('.dodai-stepper');if(!s)return;\
var b=s.querySelectorAll('button'),k=e.key,rtl=getComputedStyle(s).direction==='rtl';\
if(rtl&&(k==='ArrowLeft'||k==='ArrowRight'))k=k==='ArrowLeft'?'ArrowRight':'ArrowLeft';\
var t=(k==='ArrowUp'||k==='ArrowRight')?b[1]:(k==='ArrowDown'||k==='ArrowLeft')?b[0]:null;\
if(!t||t.disabled)return;e.preventDefault();t.click()})})();";

/// Inline script: a month calendar for every `input.dodai-input[type=date]`, in place of the
/// browser's. A press on the field, Enter, Space or Alt+Arrow Down opens it under the field
/// (Monday first, as `dodai_core::calendar::month_grid`); arrows move a day or a week,
/// Page Up/Down a month, Home/End the week, Enter or a click picks (the input gets `YYYY-MM-DD`,
/// a bubbling `input` and `change`), Escape and Tab close. Typing into the field still works.
/// Load once per page.
pub const DATE_SCRIPT: &str = "(function(){\
var m=null,inp=null,cur=null,Mn=['January','February','March','April','May','June','July','August','September','October','November','December'];\
function pad(n){return (n<10?'0':'')+n}\
function iso(d){return d.getUTCFullYear()+'-'+pad(d.getUTCMonth()+1)+'-'+pad(d.getUTCDate())}\
function U(y,mo,d){return new Date(Date.UTC(y,mo,d))}\
function close(){if(m){m.remove();m=null;inp=null}}\
function pick(){var i=inp,v=iso(cur);close();i.value=v;\
i.dispatchEvent(new Event('input',{bubbles:true}));i.dispatchEvent(new Event('change',{bubbles:true}));i.focus()}\
function draw(){var y=cur.getUTCFullYear(),mo=cur.getUTCMonth(),sel=inp.value,lead=(U(y,mo,1).getUTCDay()+6)%7,\
n=U(y,mo+1,0).getUTCDate(),h='<div class=\"dodai-cal\"><div class=\"dodai-datepop__head\"><button type=\"button\" data-cal=\"-1\" aria-label=\"Previous month\">\\u2039</button><strong>'+Mn[mo]+' '+y+'</strong><button type=\"button\" data-cal=\"1\" aria-label=\"Next month\">\\u203a</button></div><div class=\"dodai-cal__grid\">';\
['Mo','Tu','We','Th','Fr','Sa','Su'].forEach(function(w){h+='<span class=\"dodai-caption\">'+w+'</span>'});\
for(var i=0;i<lead;i++)h+='<span></span>';\
for(var d=1;d<=n;d++){var s=y+'-'+pad(mo+1)+'-'+pad(d);\
h+='<button type=\"button\" data-day=\"'+d+'\"'+(s===sel?' aria-current=\"date\"':'')+(d===cur.getUTCDate()?' class=\"dodai-datepop__cur\"':'')+'>'+d+'</button>'}\
m.innerHTML=h+'</div></div>'}\
function move(f){cur=f(cur);draw()}\
function open(i){close();inp=i;var p=(i.value||'').split('-').map(Number);\
cur=p.length===3&&p[0]?U(p[0],p[1]-1,p[2]):U(new Date().getFullYear(),new Date().getMonth(),new Date().getDate());\
m=document.createElement('div');m.className='dodai-menu dodai-menu--select dodai-datepop';m.setAttribute('role','dialog');\
m.setAttribute('aria-label','Choose date');document.body.appendChild(m);draw();\
var r=i.getBoundingClientRect(),h=m.offsetHeight,below=innerHeight-r.bottom;\
m.style.left=Math.min(r.left,innerWidth-m.offsetWidth-8)+'px';m.style.top=(below<h+8&&r.top>below?r.top-h-4:r.bottom+4)+'px'}\
document.addEventListener('mousedown',function(e){var i=e.target.closest&&e.target.closest('input.dodai-input[type=date]');\
if(i&&!i.disabled){e.preventDefault();i.focus();m&&inp===i?close():open(i);return}\
if(m&&!m.contains(e.target))close();else if(m&&e.target.closest('button'))e.preventDefault()},true);\
document.addEventListener('click',function(e){if(!m||!m.contains(e.target))return;var b=e.target.closest('button');if(!b)return;\
if(b.dataset.cal){var y=cur.getUTCFullYear(),mo=cur.getUTCMonth()+ +b.dataset.cal,d=cur.getUTCDate();\
cur=U(y,mo,Math.min(d,U(y,mo+1,0).getUTCDate()));draw()}else if(b.dataset.day){cur=U(cur.getUTCFullYear(),cur.getUTCMonth(),+b.dataset.day);pick()}});\
document.addEventListener('keydown',function(e){var t=e.target,k=e.key;\
if(m){var D=function(n){return function(c){return U(c.getUTCFullYear(),c.getUTCMonth(),c.getUTCDate()+n)}},\
M=function(n){return function(c){var y=c.getUTCFullYear(),mo=c.getUTCMonth()+n;return U(y,mo,Math.min(c.getUTCDate(),U(y,mo+1,0).getUTCDate()))}};\
if(k==='ArrowLeft')move(D(-1));else if(k==='ArrowRight')move(D(1));else if(k==='ArrowUp')move(D(-7));else if(k==='ArrowDown')move(D(7));\
else if(k==='PageUp')move(M(-1));else if(k==='PageDown')move(M(1));\
else if(k==='Home')move(function(c){return D(-((c.getUTCDay()+6)%7))(c)});else if(k==='End')move(function(c){return D(6-(c.getUTCDay()+6)%7)(c)});\
else if(k==='Enter'||k===' ')pick();else if(k==='Escape')close();else if(k==='Tab'){close();return}else return;\
e.preventDefault();e.stopImmediatePropagation();return}\
if(t.matches&&t.matches('input.dodai-input[type=date]')&&(k==='Enter'||k===' '||(k==='ArrowDown'&&e.altKey))){e.preventDefault();open(t)}},true);\
window.addEventListener('resize',close);document.addEventListener('scroll',function(e){if(m&&!m.contains(e.target))close()},true)\
})();";

/// Inline script: filtering and keyboard for `input[role=combobox]` followed by a `[role=listbox]`
/// of `[role=option][data-opt]` rows (what `Combobox` renders). Focus or typing
/// opens the list and hides the rows that do not contain the text (case-insensitive); Arrow
/// Down/Up move the highlight, Enter or a click puts the option in the field (bubbling `input`
/// and `change`), Escape and leaving the field close it. Same rules as gpui's `Combobox`.
/// Load once per page.
pub const COMBOBOX_SCRIPT: &str = "(function(){\
function C(e){return e&&e.matches&&e.matches('input[role=combobox]')?e:null}\
function pop(i){return i.parentNode.querySelector('[role=listbox]')}\
function rows(p){return [].slice.call(p.querySelectorAll('[data-opt]'))}\
function vis(p){return rows(p).filter(function(r){return r.style.display!=='none'})}\
function hl(p,r){rows(p).forEach(function(x){x.removeAttribute('aria-selected');x.classList.remove('dodai-opt--on')});\
if(r){r.setAttribute('aria-selected','true');r.classList.add('dodai-opt--on');r.scrollIntoView({block:'nearest'})}}\
function show(i){var p=pop(i);if(!p)return;var n=i.value.toLowerCase();\
rows(p).forEach(function(r){r.style.display=r.dataset.opt.toLowerCase().indexOf(n)<0?'none':''});\
hl(p,null);p.style.display='flex';i.setAttribute('aria-expanded','true')}\
function hide(i){var p=pop(i);if(p){p.style.display='none';hl(p,null)}i.setAttribute('aria-expanded','false')}\
function pick(i,r){i.value=r.dataset.opt;\
i.dispatchEvent(new Event('input',{bubbles:true}));i.dispatchEvent(new Event('change',{bubbles:true}));hide(i)}\
document.addEventListener('focusin',function(e){var i=C(e.target);if(i)show(i)});\
document.addEventListener('input',function(e){var i=C(e.target);if(i)show(i)});\
document.addEventListener('focusout',function(e){var i=C(e.target);if(i)hide(i)});\
document.addEventListener('mousedown',function(e){if(e.target.closest&&e.target.closest('[role=listbox] [data-opt]'))e.preventDefault()});\
document.addEventListener('click',function(e){var r=e.target.closest&&e.target.closest('[role=listbox] [data-opt]');\
if(!r)return;var i=r.closest('[role=listbox]').parentNode.querySelector('input[role=combobox]');if(i)pick(i,r)});\
document.addEventListener('keydown',function(e){var i=C(e.target);if(!i)return;var p=pop(i),k=e.key;if(!p)return;\
var v=vis(p),c=v.indexOf(p.querySelector('.dodai-opt--on'));\
if(k==='ArrowDown'||k==='ArrowUp'){if(p.style.display!=='flex')show(i);v=vis(p);if(!v.length)return;\
c=k==='ArrowDown'?(c+1)%v.length:(c<=0?v.length-1:c-1);hl(p,v[c])}\
else if(k==='Enter'&&c>=0){pick(i,v[c])}else if(k==='Escape'&&p.style.display==='flex'){hide(i)}else return;\
e.preventDefault();e.stopPropagation()},true)\
})();";

/// Inline script: a clock popup for every `input.dodai-input[type=time]`, in place of the
/// browser's: an hour column and a minute column (stepped by the input's `step`, 1 minute by
/// default). A click picks a value; Arrow Up/Down change the column in focus, Left/Right swap
/// columns, Enter or Escape close it. The input gets `HH:MM` and a bubbling `input` and `change`.
/// Load once per page.
pub const TIME_SCRIPT: &str = "(function(){\
var m=null,inp=null,col=0;\
function pad(n){return (n<10?'0':'')+n}\
function val(){var p=(inp.value||'').split(':').map(Number);return [p[0]||0,p[1]||0]}\
function stepm(){var s=Math.round((+inp.step||60)/60);return s>0?s:1}\
function close(){if(m){m.remove();m=null;inp=null}}\
function set(h,mi){inp.value=pad(h)+':'+pad(mi);\
inp.dispatchEvent(new Event('input',{bubbles:true}));inp.dispatchEvent(new Event('change',{bubbles:true}));draw()}\
function draw(){var v=val(),s=stepm(),h='';\
h+='<div class=\\'dodai-timepop__col\\' data-col=\\'0\\'>';for(var a=0;a<24;a++)h+='<button type=\\'button\\' data-h=\\''+a+'\\''+(a===v[0]?' aria-current=\\'true\\'':'')+'>'+pad(a)+'</button>';\
h+='</div><div class=\\'dodai-timepop__col\\' data-col=\\'1\\'>';for(var b=0;b<60;b+=s)h+='<button type=\\'button\\' data-m=\\''+b+'\\''+(b===v[1]-v[1]%s?' aria-current=\\'true\\'':'')+'>'+pad(b)+'</button>';\
m.innerHTML=h+'</div>';[].forEach.call(m.querySelectorAll('[aria-current]'),function(x){x.parentNode.scrollTop=x.offsetTop-x.parentNode.clientHeight/2+12})}\
function open(i){close();inp=i;col=0;m=document.createElement('div');m.className='dodai-menu dodai-menu--select dodai-timepop';\
m.setAttribute('role','dialog');m.setAttribute('aria-label','Choose time');document.body.appendChild(m);draw();\
var r=i.getBoundingClientRect(),h=m.offsetHeight,below=innerHeight-r.bottom;\
m.style.left=Math.min(r.left,innerWidth-m.offsetWidth-8)+'px';m.style.top=(below<h+8&&r.top>below?r.top-h-4:r.bottom+4)+'px'}\
document.addEventListener('mousedown',function(e){var i=e.target.closest&&e.target.closest('input.dodai-input[type=time]');\
if(i&&!i.disabled){e.preventDefault();i.focus();m&&inp===i?close():open(i);return}\
if(m&&!m.contains(e.target))close();else if(m&&e.target.closest('button'))e.preventDefault()},true);\
document.addEventListener('click',function(e){if(!m||!m.contains(e.target))return;var b=e.target.closest('button');if(!b)return;\
var v=val();if(b.dataset.h!==undefined)set(+b.dataset.h,v[1]);else set(v[0],+b.dataset.m)});\
document.addEventListener('keydown',function(e){var t=e.target,k=e.key;\
if(m){var v=val(),s=stepm();\
if(k==='ArrowUp'||k==='ArrowDown'){var d=k==='ArrowDown'?1:-1;if(col===0)set((v[0]+d+24)%24,v[1]);else set(v[0],(v[1]+d*s+60)%60)}\
else if(k==='ArrowLeft')col=0;else if(k==='ArrowRight')col=1;\
else if(k==='Enter'||k==='Escape'){close()}else if(k==='Tab'){close();return}else return;\
e.preventDefault();e.stopImmediatePropagation();return}\
if(t.matches&&t.matches('input.dodai-input[type=time]')&&(k==='Enter'||k===' '||(k==='ArrowDown'&&e.altKey))){e.preventDefault();open(t)}},true);\
window.addEventListener('resize',close);document.addEventListener('scroll',function(e){if(m&&!m.contains(e.target))close()},true)\
})();";

/// Inline script: the Material 3 clock dial of `TimePicker` (`.dodai-time__m3`). A click on a
/// number sets the hour, then the minute (the first click moves on to minutes, as the M3 picker
/// does); a click on the hour or minute read-out switches what the dial sets. The root's
/// `data-hour` and `data-minute` follow, its inputs get the values and a bubbling `change` fires.
/// Load once per page.
pub const DIAL_SCRIPT: &str = "(function(){\
function pad(n){return (n<10?'0':'')+n}\
function draw(r){var m=r.querySelector('.dodai-time__m3'),h=+r.dataset.hour,mi=+r.dataset.minute,hm=m.dataset.mode==='h';\
m.querySelector('.dodai-time__dial').style.setProperty('--dial',((hm?(h%12)/12:mi/60)*360)+'deg');\
m.querySelectorAll('.dodai-time__ring').forEach(function(g){g.hidden=g.dataset.ring!==m.dataset.mode});\
m.querySelectorAll('[data-dial]').forEach(function(b){var v=+b.dataset.dial;if(b.parentNode.dataset.ring===m.dataset.mode){\
if(hm&&h%12===v||!hm&&mi===v)b.setAttribute('aria-current','true');else b.removeAttribute('aria-current')}});\
var ro=m.querySelectorAll('[data-readout]');ro[0].textContent=pad(r.querySelector('input').max==='12'?(h%12||12):h);ro[1].textContent=pad(mi);\
ro[0].setAttribute('aria-pressed',hm);ro[1].setAttribute('aria-pressed',!hm)}\
document.addEventListener('click',function(e){var b=e.target.closest&&e.target.closest('.dodai-time__m3 button');if(!b)return;\
var r=b.closest('.dodai-time'),m=b.closest('.dodai-time__m3');if(r.dataset.hour===undefined)return;\
if(b.dataset.readout){m.dataset.mode=b.dataset.readout}else{var v=+b.dataset.dial;\
if(m.dataset.mode==='h'){r.dataset.hour=v%12+(+r.dataset.hour>=12?12:0);m.dataset.mode='m'}else r.dataset.minute=v;\
var ins=r.querySelectorAll('input'),h=+r.dataset.hour;ins[0].value=pad(ins[0].max==='12'?(h%12||12):h);ins[1].value=pad(+r.dataset.minute);\
r.dispatchEvent(new Event('change',{bubbles:true}))}\
draw(r)});\
document.querySelectorAll('.dodai-time').forEach(function(r){if(r.dataset.hour!==undefined&&r.querySelector('.dodai-time__m3'))draw(r)})\
})();";

/// Inline script: the data-table rules of gpui's `DataTable` for `.dodai-datatable` markup (a head
/// row first, rows marked `data-trow`, `--tracks` on the table, a select-all `input[data-selall]`
/// in the head). A click on a row selects it (`aria-selected`) and the select-all box follows
/// (mixed when some are); a click on a heading sorts by it (numbers as numbers, again to reverse,
/// `aria-sort` on the heading); a drag on the grip at a heading's right edge resizes that column.
/// Load once per page.
pub const TABLE_SCRIPT: &str = "(function(){\
function T(e){return e.closest&&e.closest('.dodai-datatable')}\
function rows(t){return [].slice.call(t.querySelectorAll('[data-trow]'))}\
function head(t){return t.firstElementChild}\
function sync(t){var rs=rows(t),n=rs.filter(function(r){return r.getAttribute('aria-selected')==='true'}).length,\
c=head(t).querySelector('[data-selall]');if(!c)return;c.checked=n>0&&n===rs.length;c.indeterminate=n>0&&n<rs.length}\
function grips(t){var h=head(t);if(h.querySelector('.dodai-datatable__grip'))return;\
[].slice.call(h.children).forEach(function(c,i){if(i===0)return;c.setAttribute('data-th',i);\
var g=document.createElement('i');g.className='dodai-datatable__grip';g.setAttribute('data-grip',i);c.appendChild(g)})}\
document.addEventListener('pointerover',function(e){var t=T(e.target);if(t)grips(t)});\
document.addEventListener('change',function(e){var c=e.target;if(!c.matches||!c.matches('[data-selall]'))return;\
var t=T(c);rows(t).forEach(function(r){r.setAttribute('aria-selected',String(c.checked))})});\
document.addEventListener('click',function(e){var t=T(e.target);if(!t||e.target.closest('input,label'))return;\
var g=e.target.closest('[data-grip]');if(g)return;\
var r=e.target.closest('[data-trow]');\
if(r){r.setAttribute('aria-selected',String(r.getAttribute('aria-selected')!=='true'));sync(t);return}\
var th=e.target.closest('[data-th]');if(!th)return;var i=+th.getAttribute('data-th'),\
asc=th.getAttribute('aria-sort')!=='ascending';[].forEach.call(head(t).children,function(c){c.removeAttribute('aria-sort')});\
th.setAttribute('aria-sort',asc?'ascending':'descending');\
var rs=rows(t),box=rs[0]&&rs[0].parentNode,num=rs.every(function(r){return r.children[i]&&!isNaN(parseFloat(r.children[i].textContent))});\
rs.sort(function(a,b){var x=a.children[i].textContent,y=b.children[i].textContent;\
var d=num?parseFloat(x)-parseFloat(y):x.localeCompare(y);return asc?d:-d});rs.forEach(function(r){box.appendChild(r)})});\
var drag=null;\
document.addEventListener('pointerdown',function(e){var g=e.target.closest&&e.target.closest('[data-grip]');if(!g)return;\
var t=T(g),cols=getComputedStyle(head(t)).gridTemplateColumns.split(' ').map(parseFloat);\
drag={t:t,i:+g.getAttribute('data-grip'),x:e.clientX,cols:cols};g.setPointerCapture(e.pointerId);e.preventDefault()});\
document.addEventListener('pointermove',function(e){if(!drag)return;var c=drag.cols.slice();\
c[drag.i]=Math.max(48,drag.cols[drag.i]+e.clientX-drag.x);\
drag.t.style.setProperty('--tracks',c.map(function(w){return w+'px'}).join(' '))});\
document.addEventListener('pointerup',function(){drag=null})\
})();";

/// Inline script: a custom dropdown for every `select.dodai-select`, in place of the browser's.
/// Press, Enter, Space or Arrow Down/Up open a `.dodai-menu` under the field; arrows (Home, End)
/// move the highlight, Enter or a click picks it (the select gets its value and a bubbling
/// `change`, so existing handlers run), Escape and Tab close it. Typing a letter jumps to the next
/// option that starts with it. Same rules as gpui's `Select`. Load once per page.
pub const SELECT_SCRIPT: &str = "(function(){\
var m=null,sel=null,hi=0;\
function items(){return [].filter.call(sel.options,function(o){return !o.disabled})}\
function paint(){[].forEach.call(m.children,function(c,i){c.classList.toggle('dodai-menu__item--active',i===hi);\
c.setAttribute('aria-selected',String(c.dataset.v===sel.value));\
if(i===hi)c.scrollIntoView({block:'nearest'})})}\
function close(){if(m){m.remove();m=null;sel=null}}\
function pick(i){var o=items()[i];if(!o)return;var s=sel;close();s.value=o.value;\
s.dispatchEvent(new Event('input',{bubbles:true}));s.dispatchEvent(new Event('change',{bubbles:true}));s.focus()}\
function open(s){close();sel=s;var os=items();m=document.createElement('div');\
m.className='dodai-menu dodai-menu--select';m.setAttribute('role','listbox');\
os.forEach(function(o,i){var d=document.createElement('div');d.className='dodai-menu__item';\
d.setAttribute('role','option');d.dataset.v=o.value;d.textContent=o.textContent;\
d.addEventListener('mousedown',function(e){e.preventDefault();pick(i)});\
d.addEventListener('mousemove',function(){hi=i;paint()});m.appendChild(d)});\
var r=s.getBoundingClientRect();m.style.minWidth=r.width+'px';document.body.appendChild(m);\
var h=m.offsetHeight,below=innerHeight-r.bottom;\
m.style.left=r.left+'px';m.style.top=(below<h+8&&r.top>below?r.top-h-4:r.bottom+4)+'px';\
hi=Math.max(0,os.findIndex(function(o){return o.value===s.value}));paint()}\
document.addEventListener('mousedown',function(e){var s=e.target.closest&&e.target.closest('select.dodai-select');\
if(s&&!s.disabled){e.preventDefault();s.focus();m&&sel===s?close():open(s)}else if(m&&!m.contains(e.target))close()},true);\
document.addEventListener('keydown',function(e){var t=e.target;\
if(m){var n=m.children.length,k=e.key;\
if(k==='ArrowDown')hi=(hi+1)%n;else if(k==='ArrowUp')hi=(hi+n-1)%n;else if(k==='Home')hi=0;else if(k==='End')hi=n-1;\
else if(k==='Enter'||k===' '){pick(hi)}\
else if(k==='Escape'){close()}\
else if(k==='Tab'){close();return}\
else if(k.length===1){var q=k.toLowerCase(),os=items();for(var j=1;j<=n;j++){var x=(hi+j)%n;\
if(os[x].textContent.toLowerCase().indexOf(q)===0){hi=x;break}}}else return;\
e.preventDefault();e.stopImmediatePropagation();paint();return}\
if(t.matches&&t.matches('select.dodai-select')&&['ArrowDown','ArrowUp','Enter',' '].indexOf(e.key)>=0){\
e.preventDefault();open(t)}},true);\
window.addEventListener('resize',close);document.addEventListener('scroll',function(e){if(m&&!m.contains(e.target))close()},true)\
})();";

/// Inline script: makes every `.dodai-rating[data-rate]` a slider. Arrows, Home and End change the
/// value, a click on a star sets it (clicking the current value clears it), and the stars refill.
/// Fires a bubbling `change` on the rating with `detail` unset; the value is its `aria-valuenow`.
pub const RATING_SCRIPT: &str = "(function(){\
function set(r,v){var max=+r.getAttribute('aria-valuemax');v=Math.max(0,Math.min(max,v));\
r.setAttribute('aria-valuenow',v);r.setAttribute('aria-valuetext',v+' of '+max);\
[].forEach.call(r.querySelectorAll('[data-star]'),function(s,i){s.classList.toggle('dodai-rating__star--on',i<v)});\
r.dispatchEvent(new Event('change',{bubbles:true}))}\
document.addEventListener('click',function(e){var s=e.target.closest&&e.target.closest('.dodai-rating[data-rate] [data-star]');\
if(!s)return;var r=s.parentNode,i=[].indexOf.call(r.querySelectorAll('[data-star]'),s)+1;\
set(r,i===+r.getAttribute('aria-valuenow')?0:i)});\
document.addEventListener('keydown',function(e){var r=e.target;\
if(!r.matches||!r.matches('.dodai-rating[data-rate]'))return;var v=+r.getAttribute('aria-valuenow'),max=+r.getAttribute('aria-valuemax'),k=e.key;\
if(k==='ArrowRight'||k==='ArrowUp')v++;else if(k==='ArrowLeft'||k==='ArrowDown')v--;else if(k==='Home')v=0;else if(k==='End')v=max;else return;\
e.preventDefault();set(r,v)})\
})();";

/// Inline script: the rules every overlay shares with the gpui and bevy ones. Escape closes the top
/// `.dodai-scrim` (it clicks it, so the `on_dismiss` handler runs) or else the open
/// `.dodai-popover` and puts focus back on its trigger. Tab stays inside an open
/// `[aria-modal=true]` box; focus moves into the box when it appears and returns to what had it
/// when the box goes away. Load once per page.
pub const OVERLAY_SCRIPT: &str = "(function(){\
var F=['a[href]','button:not([disabled])','input:not([disabled])','select:not([disabled])',\
'textarea:not([disabled])','[tabindex]:not([tabindex=\"-1\"])'].join(','),open=[];\
var top=function(){var a=document.querySelectorAll('.dodai-scrim');return a[a.length-1]};\
document.addEventListener('keydown',function(e){var s=top();\
if(e.key==='Escape'){if(s){e.preventDefault();s.click();return}\
var p=document.querySelector('details.dodai-popover[open]');\
if(p){e.preventDefault();p.removeAttribute('open');var m=p.querySelector('summary');if(m)m.focus()}return}\
if(e.key!=='Tab'||!s)return;var c=s.querySelector('[aria-modal=true]');if(!c)return;\
var f=[].slice.call(c.querySelectorAll(F)),n=f.length,a=document.activeElement;\
if(!n){e.preventDefault();return}\
if(!c.contains(a)||(e.shiftKey&&a===f[0])||(!e.shiftKey&&a===f[n-1])){e.preventDefault();\
(e.shiftKey&&c.contains(a)?f[n-1]:f[0]).focus()}});\
new MutationObserver(function(){\
[].slice.call(document.querySelectorAll('[aria-modal=true]')).forEach(function(c){\
if(open.some(function(o){return o.c===c}))return;\
open.push({c:c,r:document.activeElement});var f=c.querySelector(F);if(f)f.focus()});\
open=open.filter(function(o){if(o.c.isConnected)return true;\
if(o.r&&o.r.isConnected&&(!document.activeElement||document.activeElement===document.body))o.r.focus();\
return false})}).observe(document.body,{childList:true,subtree:true})})();";

/// Every keyboard and overlay script above in one string, to load once per page (a page that
/// wants them all, like the showcase, calls this instead of listing each one).
pub fn keyboard_scripts() -> String {
    [
        TABS_SCRIPT,
        MENU_SCRIPT,
        LIST_SCRIPT,
        PAGER_SCRIPT,
        TREE_SCRIPT,
        CAROUSEL_SCRIPT,
        STEPPER_SCRIPT,
        TABLE_SCRIPT,
        DATE_SCRIPT,
        SELECT_SCRIPT,
        COMBOBOX_SCRIPT,
        TIME_SCRIPT,
        DIAL_SCRIPT,
        RATING_SCRIPT,
        OVERLAY_SCRIPT,
    ]
    .concat()
}

/// Inline script: exposes `dodaiTheme.next()/prev()/set(id)`, persists the
/// choice in `localStorage` and applies `data-theme` on `<html>` before paint.
/// Wire buttons with `data-dodai-theme-next` / `data-dodai-theme-prev`.
pub fn switcher_script(themes: &[Theme]) -> String {
    let ids = themes
        .iter()
        .map(|t| format!("\"{}\"", t.id()))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "(function(){{var ids=[{ids}],k='dodai-theme',d=document.documentElement;\
var i=Math.max(0,ids.indexOf(localStorage.getItem(k)));\
function set(n){{i=((n%ids.length)+ids.length)%ids.length;d.setAttribute('data-theme',ids[i]);\
try{{localStorage.setItem(k,ids[i])}}catch(e){{}}}}\
window.dodaiTheme={{next:function(){{set(i+1)}},prev:function(){{set(i-1)}},\
set:function(id){{var n=ids.indexOf(id);if(n>=0)set(n)}},current:function(){{return ids[i]}}}};\
set(i);\
document.addEventListener('click',function(e){{var t=e.target.closest&&e.target.closest('[data-dodai-theme-next],[data-dodai-theme-prev]');\
if(!t)return;t.hasAttribute('data-dodai-theme-next')?set(i+1):set(i-1)}});}})();"
    )
}

/// Inline style that makes one surface see-through: frosted glass from the app-wide mix
/// `active` (with the component's own `over` on top) and the component's fill opacity, as the
/// `--g*` variables the `.dodai-glass` rules read. Put it with the class `dodai-glass` on a
/// `.dodai-btn`, `.dodai-panel` or `.dodai-kit` element. Empty when the fill stays as designed.
pub fn glass_style(
    theme: &Theme,
    class: dodai_core::SurfaceClass,
    over: &dodai_core::Surface,
    active: dodai_core::ResolvedSurface,
) -> String {
    glass_vars(&dodai_core::surface_glass(theme, class, over, active))
}

/// The `--g*` variables of one [`Glass`](dodai_core::Glass) (see [`glass_style`]).
pub fn glass_vars(g: &dodai_core::Glass) -> String {
    if g.is_solid() {
        return String::new();
    }
    let mut s = format!(
        "--ga:{};--gc:{};--gk:{};--go:{};",
        g.amount, g.clear, g.keep, g.opacity
    );
    if g.frosted() {
        s.push_str(&format!(
            "--gf:blur({}px) saturate({});",
            g.blur * g.amount,
            1.0 + (g.saturation - 1.0) * g.amount
        ));
    }
    s
}

/// Inline style that lights a page root with the theme's canvas mesh, fixed to the window;
/// empty for a design with a flat canvas. Every web toolkit's theme root uses it.
pub fn root_style(t: &Theme) -> String {
    backdrop_css(t).map_or(String::new(), |b| {
        format!("background-image:{b};background-attachment:fixed;background-size:100% 100%")
    })
}

/// The floating panels' glass under the app-wide mix `active`, as a `:root:root{..}` rule that
/// beats the theme's own variables: with frost the fill is the design's glass fill over a
/// blurred backdrop (`--dodai-popup-blur`, `--dodai-popup-bg`); without it the panel stays
/// opaque and unblurred. Put it after the theme stylesheet.
pub fn popup_css(t: &Theme, active: dodai_core::ResolvedSurface) -> String {
    let g = dodai_core::surface_glass(
        t,
        dodai_core::SurfaceClass::Panel,
        &dodai_core::Surface::INHERIT,
        active,
    );
    if g.is_solid() {
        return String::new();
    }
    let fill = t.popup().background.unwrap_or(t.palette.surface_raised);
    // Clear glass: see-through, nothing blurred.
    let blur = if g.frosted() {
        format!(
            "blur({}px) saturate({})",
            g.blur * g.amount,
            1.0 + (g.saturation - 1.0) * g.amount
        )
    } else {
        "none".to_string()
    };
    format!(
        ":root:root{{--dodai-popup-blur:{blur};--dodai-popup-bg:{}}}",
        g.color(fill).to_css()
    )
}

/// The theme's canvas mesh (see [`dodai_core::mesh_pixels`]) as a CSS `background-image` value of
/// radial gradients, stretched over the element like the picture the native toolkits stretch
/// over the window. `None` for a design with a flat canvas.
pub fn backdrop_css(t: &Theme) -> Option<String> {
    let style = &t.surface_style;
    if style.backdrop <= 0.0 {
        return None;
    }
    let (w, h) = dodai_core::MESH_SIZE;
    let aspect = h as f32 / w as f32;
    // Stops sampled along the radius; CSS draws the first image on top, so reverse the blobs.
    let layers: Vec<String> = dodai_core::mesh_blobs(style.wash, style.backdrop)
        .iter()
        .rev()
        .map(|b| {
            let stops: Vec<String> = (0..=8)
                .map(|i| {
                    let d = i as f32 / 8.0;
                    format!(
                        "{} {:.1}%",
                        b.color.with_alpha(b.alpha_at(d)).to_css(),
                        d * 100.0
                    )
                })
                .collect();
            format!(
                "radial-gradient({:.2}% {:.2}% at {:.1}% {:.1}%,{})",
                b.r * aspect * 100.0,
                b.r * 100.0,
                b.x * 100.0,
                b.y * 100.0,
                stops.join(",")
            )
        })
        .collect();
    Some(layers.join(","))
}

#[cfg(test)]
pub(crate) mod jsrun {
    use std::io::Write;
    use std::process::{Command, Stdio};

    /// Run `js` in node and return what it printed; `None` when node is not installed, so
    /// the behaviour tests that need it skip instead of failing on a bare machine.
    pub(crate) fn node(js: &str) -> Option<String> {
        let mut child = Command::new("node")
            .arg("-")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .ok()?;
        child.stdin.take()?.write_all(js.as_bytes()).ok()?;
        let out = child.wait_with_output().ok()?;
        assert!(
            out.status.success(),
            "node failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dodai_core::themes;
    use dodai_core::themes::ThemeBuilder;

    /// Each design's crop turns into the custom properties its kind needs.
    #[test]
    fn crop_styles_follow_the_crop_kind() {
        use dodai_core::{ButtonCrop as B, Crop};
        let mut seen = 0;
        for t in themes::all() {
            for end in Crop::ALL {
                let Some(crop) = t.button_crop(end) else {
                    continue;
                };
                let style = crop_style(&t, crop);
                match crop {
                    B::CutTicked { .. } | B::Scooped { .. } => {
                        assert!(
                            style.contains("--dodai-clip-ring:polygon(evenodd"),
                            "{style}"
                        );
                        assert!(style.contains("--dodai-radius:0"), "{style}");
                    }
                    B::Squared { .. } => {
                        assert!(style.starts_with("--dodai-radius:"), "{style}");
                        assert!(!style.contains("polygon"), "{style}");
                    }
                    B::Slot { .. } => assert!(style.is_empty()),
                }
                seen += 1;
            }
        }
        assert!(seen > 0);
    }

    /// Every `var(--dodai-kit-…)` a kit's inline style points at is declared for the theme.
    #[test]
    fn kit_styles_only_reference_declared_variables() {
        for t in themes::all() {
            let vars = theme_vars(&t);
            for kit in Kit::all() {
                let style = kit_style(kit);
                for part in style.split("var(--").skip(1) {
                    let name = part.split(')').next().unwrap();
                    assert!(
                        vars.contains(&format!("--{name}:")),
                        "{} {}: --{name} is not declared",
                        t.id(),
                        kit.name()
                    );
                }
            }
        }
    }

    #[test]
    fn only_clickable_kits_get_hover_variables() {
        let t = themes::all().remove(0);
        let vars = theme_vars(&t);
        assert!(vars.contains("--dodai-kit-chip-on-hover-bg:"));
        assert!(vars.contains("--dodai-kit-select-hover-bd:"));
        assert!(!vars.contains("--dodai-kit-card-filled-hover-bg:"));
        assert!(kit_style(Kit::Chip { selected: false }).contains("--kbh:"));
        assert!(!kit_style(Kit::Code).contains("--kbh:"));
    }

    #[test]
    fn pills_round_fully_only_on_rounded_designs() {
        let pill = |t: &Theme| {
            let key = "--dodai-kit-avatar-r:";
            let v = theme_vars(t);
            let at = v.find(key).unwrap() + key.len();
            v[at..].split(';').next().unwrap().to_string()
        };
        for t in themes::all() {
            let want = if t.shape.kind() == ShapeKind::Rounded {
                "9999px"
            } else {
                "var(--dodai-radius)"
            };
            assert_eq!(pill(&t), want, "{}", t.id());
        }
    }

    #[test]
    fn glow_only_when_the_theme_glows() {
        for t in themes::all() {
            let v = theme_vars(&t);
            let key = "--dodai-kit-step-current-glow:";
            let at = v.find(key).unwrap() + key.len();
            let glow = v[at..].split(';').next().unwrap();
            if !t.effects.glow_enabled() {
                assert_eq!(glow, "0 0 0 0 transparent", "{}", t.id());
            }
        }
    }

    #[test]
    fn vars_contain_brand_yellow() {
        let v = theme_vars(&dodai_core::themes::cyberpunk::yellow());
        assert!(v.contains("--dodai-primary:#fcee0a;"));
        assert!(v.contains("--dodai-secondary:#00f0ff;"));
        assert!(v.contains("--dodai-chamfer:16px;"));
        assert!(v.contains("--dodai-label-case:uppercase;"));
    }

    #[test]
    fn multi_has_every_theme() {
        let all = themes::all();
        let css = multi_theme_stylesheet(&all);
        for t in &all {
            assert!(css.contains(&format!("[data-theme=\"{}\"]", t.id())));
        }
        assert!(css.starts_with(":root{"));
    }

    #[test]
    fn css_is_safe_for_inline_style() {
        let css = multi_theme_stylesheet(&themes::all());
        assert!(!css.to_ascii_lowercase().contains("</style"));
    }

    #[test]
    fn braces_balanced() {
        let css = multi_theme_stylesheet(&themes::all());
        assert_eq!(css.matches('{').count(), css.matches('}').count());
    }

    #[test]
    fn components_only_use_defined_vars() {
        let defined = theme_vars(&dodai_core::themes::cyberpunk::yellow());
        let mut missing = vec![];
        for part in COMPONENTS_CSS.split("var(--dodai-").skip(1) {
            let name: String = part
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                .collect();
            if !defined.contains(&format!("--dodai-{name}:")) {
                missing.push(name);
            }
        }
        assert!(missing.is_empty(), "undefined vars: {missing:?}");
    }

    #[test]
    fn buttons_lift_on_hover_by_the_personality_unless_the_design_sinks() {
        let get = |id: &str| {
            let t = dodai_core::themes::all()
                .into_iter()
                .find(|t| t.meta.id == id)
                .unwrap();
            let css = theme_vars(&t);
            css.split("--dodai-btn-sink-y:")
                .nth(1)
                .unwrap()
                .split(';')
                .next()
                .unwrap()
                .to_string()
        };
        assert_eq!(get("dodai-dark"), "-2px"); // smooth
        assert_eq!(get("cyberpunk"), "-1.6px"); // snappy: 0.8 of the lift
        assert!(get("neobrutalism").starts_with(|c: char| c.is_ascii_digit())); // sinks
    }

    #[test]
    fn hover_transitions_travel_the_way_the_design_moves() {
        // No component hardcodes how long a state change takes: it is the design's motion.
        for part in COMPONENTS_CSS.split("transition:").skip(1) {
            let decl = part.split([';', '}']).next().unwrap_or_default();
            for hard in [".08s", ".12s", ".15s"] {
                assert!(
                    !decl.contains(hard),
                    "hardcoded {hard} in transition:{decl}"
                );
            }
        }
        // And designs differ: Material eases 300 ms, Dodai springs.
        let pick = |id: &str| {
            let t = dodai_core::themes::all()
                .into_iter()
                .find(|t| t.meta.id == id)
                .unwrap();
            theme_vars(&t)
        };
        let (m, d) = (pick("material-dark"), pick("dodai-dark"));
        let var = |css: &str| {
            css.split("--dodai-motion:")
                .nth(1)
                .unwrap()
                .split(';')
                .next()
                .unwrap()
                .to_string()
        };
        assert!(var(&m).starts_with("300ms cubic-bezier("), "{}", var(&m));
        assert!(var(&d).contains("linear("), "{}", var(&d));
    }

    fn light(radius: f32) -> Theme {
        let mut t = sample_light();
        t.shape.radius = radius;
        t.meta.id = if radius > 0.0 {
            "test-light"
        } else {
            "test-square"
        };
        t
    }

    fn sample_light() -> Theme {
        use dodai_core::{Mode, ThemeMeta};
        ThemeBuilder::neutral(ThemeMeta {
            id: "test-light",
            name: "Test Light",
            family: "test",
            description: "",
            mode: Mode::Light,
        })
        .build()
    }

    /// Evaluate a symbolic clip polygon at `w`x`h`.
    fn eval_clip(poly: &str, w: f32, h: f32) -> Vec<(f32, f32)> {
        fn tok(t: &str, full: f32) -> f32 {
            let t = t.trim();
            if t == "0" {
                0.0
            } else if t == "100%" {
                full
            } else if let Some(r) = t.strip_prefix("calc(100% - ") {
                full - r
                    .trim_end_matches(")")
                    .trim_end_matches("px")
                    .parse::<f32>()
                    .unwrap()
            } else {
                t.trim_end_matches("px").parse().unwrap()
            }
        }
        let inner = poly
            .strip_prefix("polygon(")
            .unwrap()
            .strip_suffix(')')
            .unwrap();
        let (mut pts, mut depth, mut cur) = (vec![], 0, String::new());
        for ch in inner.chars() {
            match ch {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            if ch == ',' && depth == 0 {
                pts.push(std::mem::take(&mut cur));
            } else {
                cur.push(ch);
            }
        }
        pts.push(cur);
        pts.iter()
            .map(|p| {
                let p = p.trim();
                let split = if p.contains("calc(") && !p.starts_with("calc(") {
                    p.find(' ').unwrap()
                } else if p.starts_with("calc(") {
                    p.find(')').unwrap() + 1
                } else {
                    p.find(' ').unwrap()
                };
                (tok(&p[..split], w), tok(&p[split..], h))
            })
            .collect()
    }

    #[test]
    fn chamfered_clip_matches_outline() {
        for t in themes::all() {
            let c = theme_vars(&t);
            let want = t.shape.outline(240.0, 120.0);
            if t.shape.kind() == dodai_core::ShapeKind::Chamfered {
                let clip = clip_path(&t.shape);
                assert!(c.contains(&format!("--dodai-clip:{clip};")));
                assert_eq!(eval_clip(&clip, 240.0, 120.0), want, "{}", t.id());
            } else {
                assert!(c.contains("--dodai-clip:none;"));
            }
        }
    }

    #[test]
    fn a_tuned_theme_flows_into_the_stylesheet() {
        let t = dodai_core::themes::material::light();
        let square = t.tuned(&dodai_core::ShapeTune {
            roundness: 0.0,
            ..dodai_core::ShapeTune::DEFAULT
        });
        assert!(!theme_vars(&t).contains("--dodai-radius:0px;"));
        assert!(theme_vars(&square).contains("--dodai-radius:0px;"));
    }

    #[test]
    fn surface_background_is_a_css_url() {
        let t = dodai_core::themes::cyberpunk::yellow();
        let fx = dodai_core::ResolvedSurface {
            texture: t
                .surface_textures()
                .iter()
                .copied()
                .find(|x| *x != dodai_core::Texture::None)
                .unwrap(),
            strength: 0.8,
            targets: dodai_core::SurfaceTargets::ALL,
            ..dodai_core::ResolvedSurface::NONE
        };
        let css = surface_background(&t, fx, dodai_core::SurfaceClass::Button, (160.0, 80.0))
            .expect("the design's own texture");
        assert!(css.starts_with("url(\"data:image/svg+xml,%3Csvg"));
        assert!(css.ends_with("%3C/svg%3E\")") && !css.contains(' ') && !css.contains('#'));
        assert!(surface_background(
            &t,
            dodai_core::ResolvedSurface::NONE,
            dodai_core::SurfaceClass::Button,
            (160.0, 80.0)
        )
        .is_none());
    }

    #[test]
    fn scooped_clip_follows_the_arc_on_any_box() {
        let mut t = dodai_core::themes::cyberpunk::yellow();
        t.shape.scoop = true;
        let clip = clip_path(&t.shape);
        let pts = |w: f32, h: f32| eval_clip(&clip, w, h);
        for (w, h) in [(240.0, 120.0), (90.0, 60.0)] {
            let (got, want) = (pts(w, h), t.shape.outline(w, h));
            assert_eq!(got.len(), want.len());
            for (g, v) in got.iter().zip(&want) {
                assert!(
                    (g.0 - v.0).abs() < 0.05 && (g.1 - v.1).abs() < 0.05,
                    "{g:?} {v:?}"
                );
            }
        }
        assert!(
            clip.matches(',').count() > 8,
            "arc points are in the polygon"
        );
        let ring = clip_ring(&t.shape);
        assert!(ring.starts_with("polygon(evenodd,") && ring.matches(',').count() > 16);
    }

    #[test]
    fn cyberpunk_clip_is_bottom_right_only() {
        let t = dodai_core::themes::cyberpunk::yellow();
        assert_eq!(
            clip_path(&t.shape),
            "polygon(0 0,100% 0,100% calc(100% - 16px),calc(100% - 16px) 100%,0 100%)"
        );
    }

    #[test]
    fn rounded_and_square_have_no_clip() {
        for (t, r) in [(light(8.0), "8px"), (light(0.0), "0px")] {
            let v = theme_vars(&t);
            assert!(v.contains("--dodai-clip:none;") && v.contains("--dodai-clip-inner:none;"));
            assert!(v.contains(&format!("--dodai-radius:{r};")));
            assert!(v.contains("--dodai-glow-filter:none;"));
            assert!(v.contains("--dodai-scheme:light;"));
            assert!(v.contains("--dodai-clip-ring:polygon(0 0,0 0,0 0);"));
        }
    }

    #[test]
    fn components_defined_for_every_shape() {
        let mut themes = themes::all();
        themes.extend([light(8.0), light(0.0)]);
        for t in &themes {
            let defined = theme_vars(t);
            for part in COMPONENTS_CSS.split("var(--dodai-").skip(1) {
                let name: String = part
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                    .collect();
                assert!(
                    defined.contains(&format!("--dodai-{name}:")),
                    "{}: {name}",
                    t.id()
                );
            }
        }
        if let Ok(p) = std::env::var("DODAI_DUMP") {
            std::fs::write(p, multi_theme_stylesheet(&themes)).unwrap();
        }
    }

    #[test]
    fn glow_uses_filter_when_chamfered_shadow_otherwise() {
        let cp = theme_vars(&dodai_core::themes::cyberpunk::yellow());
        assert!(cp.contains("--dodai-glow-filter:drop-shadow("));
        assert!(cp.contains("--dodai-glow-shadow:0 0 0 0 transparent;"));
        let off = theme_vars(&dodai_core::themes::cyberpunk::yellow().with_glow_intensity(0.0));
        assert!(off.contains("--dodai-glow-filter:none;"));
    }

    /// Rows `[A, Off (disabled), C]` in a menu, the script loaded, `keys` pressed from `start`;
    /// prints which row has focus after each key and which rows were clicked.
    fn menu_run(start: usize, keys: &[&str]) -> Option<String> {
        let js = format!(
            r#"
const L = {{}};
global.document = {{ addEventListener: (t, f) => {{ L[t] = f; }} }};
const log = [];
const mk = (name, off) => {{
  const el = {{ name, classList: {{ contains: (c) => off && c === 'dodai-menu__item--disabled' }} }};
  el.closest = (s) => (s === '.dodai-menu__item' ? el : menu);
  el.focus = () => {{ log.push('focus ' + name); }};
  el.click = () => {{ log.push('click ' + name); }};
  return el;
}};
const rows = [mk('A', false), mk('Off', true), mk('C', false)];
const menu = {{ querySelectorAll: () => rows }};
{script}
for (const k of {keys:?}) L.keydown({{ key: k, target: rows[{start}], preventDefault() {{}} }});
console.log(log.join(','));
"#,
            script = MENU_SCRIPT,
            keys = keys,
            start = start,
        );
        jsrun::node(&js)
    }

    #[test]
    fn menu_keys_skip_a_disabled_row_wrap_and_press() {
        let Some(down) = menu_run(0, &["ArrowDown"]) else {
            return;
        };
        assert_eq!(down, "focus C", "down jumps over the disabled row");
        assert_eq!(menu_run(2, &["ArrowDown"]).unwrap(), "focus A", "wraps");
        assert_eq!(menu_run(0, &["ArrowUp"]).unwrap(), "focus C", "wraps up");
        assert_eq!(menu_run(2, &["ArrowUp"]).unwrap(), "focus A");
        assert_eq!(menu_run(1, &["End"]).unwrap(), "focus C");
        assert_eq!(menu_run(2, &["Home"]).unwrap(), "focus A");
        assert_eq!(menu_run(0, &["Enter"]).unwrap(), "click A");
        assert_eq!(menu_run(0, &[" "]).unwrap(), "click A");
        assert_eq!(
            menu_run(1, &["Enter"]).unwrap(),
            "",
            "a disabled row is not pressed"
        );
    }

    #[test]
    fn table_script_covers_select_sort_and_resize() {
        for k in [
            "data-selall",
            "aria-sort",
            "data-grip",
            "setPointerCapture",
            "indeterminate",
        ] {
            assert!(TABLE_SCRIPT.contains(k), "table misses {k}");
        }
    }

    #[test]
    fn date_script_covers_its_keys() {
        for k in [
            "PageUp",
            "PageDown",
            "ArrowLeft",
            "Escape",
            "Choose date",
            "'change'",
        ] {
            assert!(DATE_SCRIPT.contains(k), "date misses {k}");
        }
    }

    #[test]
    fn combobox_and_time_scripts_cover_their_keys() {
        for k in [
            "role=combobox",
            "ArrowDown",
            "Enter",
            "Escape",
            "'change'",
            "data-opt",
        ] {
            assert!(COMBOBOX_SCRIPT.contains(k), "combobox misses {k}");
        }
        for k in [
            "ArrowUp",
            "ArrowLeft",
            "Choose time",
            "'change'",
            "type=time",
        ] {
            assert!(TIME_SCRIPT.contains(k), "time misses {k}");
        }
    }

    #[test]
    fn select_and_rating_scripts_cover_their_keys() {
        for k in [
            "ArrowDown",
            "Home",
            "End",
            "Enter",
            "Escape",
            "Tab",
            "dispatchEvent(new Event('change'",
        ] {
            assert!(SELECT_SCRIPT.contains(k), "select misses {k}");
        }
        for k in ["ArrowRight", "ArrowLeft", "Home", "End", "aria-valuenow"] {
            assert!(RATING_SCRIPT.contains(k), "rating misses {k}");
        }
    }

    #[test]
    fn overlay_script_handles_escape_tab_and_focus_return() {
        for needle in [
            "Escape",
            "'Tab'",
            "aria-modal=true",
            ".dodai-scrim",
            "details.dodai-popover[open]",
            "MutationObserver",
            ".focus()",
        ] {
            assert!(OVERLAY_SCRIPT.contains(needle), "missing {needle}");
        }
    }

    /// The showcase's phone chrome (`dodai-navbtn`, `dodai-navscrim`) must not reuse a class a
    /// component draws with: `dodai-menu` and `dodai-scrim` once did, and hid every Menu and backdrop.
    #[test]
    fn page_chrome_classes_are_not_component_classes() {
        let components = [include_str!("components.rs"), include_str!("html.rs")];
        for chrome in ["dodai-navbtn", "dodai-navscrim"] {
            for src in components {
                assert!(!src.contains(chrome), "{chrome} is also a component class");
            }
        }
        let css = include_str!("components.css");
        for owned in ["dodai-menu", "dodai-scrim"] {
            let at_root = css
                .lines()
                .filter(|l| {
                    let sel = l.split('{').next().unwrap_or("");
                    sel.split(',').any(|x| x == format!(".{owned}")) && l.contains("display:none")
                })
                .count();
            assert_eq!(at_root, 0, ".{owned} must not be hidden at the root");
        }
    }

    #[test]
    fn script_lists_ids() {
        let js = switcher_script(&themes::all());
        assert!(js.contains("\"cyberpunk\",\"cyberpunk-cyan\",\"cyberpunk-red\""));
    }

    #[test]
    fn glass_is_empty_for_a_solid_fill_and_frost_adds_the_backdrop_filter() {
        use dodai_core::{ResolvedSurface, Surface, SurfaceClass};
        for t in themes::all() {
            let solid = glass_style(
                &t,
                SurfaceClass::Card,
                &Surface::INHERIT,
                ResolvedSurface::NONE,
            );
            assert!(solid.is_empty(), "{}", t.id());
            let clear = glass_style(
                &t,
                SurfaceClass::Button,
                &Surface::new().opacity(0.5),
                ResolvedSurface::NONE,
            );
            assert!(
                clear.contains("--go:0.5") && !clear.contains("--gf"),
                "{}",
                t.id()
            );
            let frost = glass_style(
                &t,
                SurfaceClass::Panel,
                &Surface::new().frost(1.0),
                ResolvedSurface::NONE,
            );
            assert!(
                frost.contains("--ga:1;") && frost.contains("--gf:blur("),
                "{}",
                t.id()
            );
        }
        assert!(COMPONENTS_CSS.contains(".dodai-glass{"));
    }

    #[test]
    fn floating_panels_are_opaque_until_the_mix_frosts_them() {
        let t = themes::all().into_iter().next().unwrap();
        assert!(theme_vars(&t).contains("--dodai-popup-blur:none;"));
        assert!(popup_css(&t, dodai_core::ResolvedSurface::NONE).is_empty());
        let frost = dodai_core::ResolvedSurface {
            frost: 1.0,
            ..dodai_core::ResolvedSurface::NONE
        };
        let css = popup_css(&t, frost);
        assert!(css.contains("--dodai-popup-blur:blur(") && css.contains("--dodai-popup-bg:"));
    }

    #[test]
    fn only_a_meshed_canvas_has_a_backdrop() {
        for t in themes::all() {
            let css = backdrop_css(&t);
            assert_eq!(css.is_some(), t.surface_style.backdrop > 0.0, "{}", t.id());
            if let Some(css) = css {
                assert_eq!(css.matches("radial-gradient(").count(), 4, "{}", t.id());
                assert!(root_style(&t).contains("background-attachment:fixed"));
            } else {
                assert!(root_style(&t).is_empty());
            }
        }
    }
}
