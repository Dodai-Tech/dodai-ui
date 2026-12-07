//! **Swiss Technical**: a drawing-board look. Hairline rules on a flat near-black (or paper)
//! field, square corners, no shadows, small spaced-out capitals for labels and a mono voice for
//! numbers. The active item is a plain solid block; everything else is a line.
//!
//! Six themes: three accents ([`PRESETS`]), each light and dark. `Mono` is the default: ink on
//! paper, paper on ink.

use crate::themes::ThemeBuilder;
use crate::{Corners, Mode, Shape, Spacing, Theme, ThemeMeta, Typography};

mod spec;
pub mod surface;
pub use spec::{shape_presets, shape_system, Swiss, SHAPE_SCALE, SPEC};

/// Crisp and quick: no overshoot, no bounce.
fn motion() -> crate::Motion {
    crate::Motion::new(
        std::time::Duration::from_millis(140),
        crate::Easing::CubicBezier(0.2, 0.0, 0.0, 1.0),
    )
}

fn typography() -> Typography {
    Typography {
        display: "Syne, Space Grotesk, Inter, Helvetica Neue, sans-serif",
        body: "Inter, Helvetica Neue, Arial, sans-serif",
        mono: "Geist Mono, JetBrains Mono, Menlo, Consolas, monospace",
        size_xs: 11.0,
        size_sm: 13.0,
        size_md: 15.0,
        size_lg: 19.0,
        size_xl: 26.0,
        size_xxl: 40.0,
        uppercase_labels: true,
        label_tracking: 0.14,
    }
}

fn spacing() -> Spacing {
    Spacing {
        xs: 4.0,
        sm: 8.0,
        md: 16.0,
        lg: 24.0,
        xl: 40.0,
    }
}

fn shape() -> Shape {
    Shape {
        corners: Corners::NONE,
        radius: 0.0,
        chamfer: 0.0,
        scoop: false,
        border_width: 1.0,
        control_height: 40.0,
    }
}

/// One accent: the colour of the active block and the signals around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preset {
    /// Theme id suffix (`""` for the default).
    pub key: &'static str,
    /// Display name.
    pub name: &'static str,
    /// The active block, or `None` for ink on paper (light) and paper on ink (dark).
    pub main: Option<u32>,
    /// A second signal colour.
    pub second: u32,
    /// A third, for accents and charts.
    pub third: u32,
}

/// The three accents; the first is the default.
pub const PRESETS: [Preset; 3] = [
    Preset {
        key: "",
        name: "Mono",
        main: None,
        second: 0x8a8d96,
        third: 0xff5a1f,
    },
    Preset {
        key: "-signal",
        name: "Signal",
        main: Some(0xff5a1f),
        second: 0xf2f1ee,
        third: 0x4fd1c5,
    },
    Preset {
        key: "-cyan",
        name: "Cyan",
        main: Some(0x2fc4b2),
        second: 0xf2f1ee,
        third: 0xff5a1f,
    },
];

const INK: u32 = 0x121316;
const PAPER: u32 = 0xf2f1ee;

/// Build one accent in one mode.
pub fn build(p: &Preset, mode: Mode) -> Theme {
    let dark = mode == Mode::Dark;
    let id: &'static str =
        crate::intern(format!("swiss{}{}", p.key, if dark { "-dark" } else { "" }));
    let name: &'static str = crate::intern(format!(
        "Swiss Technical · {}{}",
        p.name,
        if dark { " · Dark" } else { "" }
    ));
    let (bg, surface, raised, line, strong, text, muted, disabled) = if dark {
        (
            INK, 0x16171b, 0x1e1f24, 0x33353c, 0x62656f, PAPER, 0xa3a5ac, 0x5d5f66,
        )
    } else {
        (
            PAPER, 0xf8f7f4, 0xe8e7e3, 0xcdcbc5, 0x8b8a86, INK, 0x4a4b50, 0x9a9994,
        )
    };
    let main = p.main.unwrap_or(if dark { PAPER } else { INK });
    let on_main = if p.main.is_none() {
        if dark {
            INK
        } else {
            PAPER
        }
    } else {
        INK
    };
    let mut t = ThemeBuilder {
        meta: ThemeMeta {
            id,
            name,
            family: "swiss",
            description: "Hairline rules, square corners, mono labels, no shadows",
            mode,
        },
        background: bg,
        surface,
        raised,
        border: line,
        border_strong: strong,
        text,
        muted,
        disabled,
        primary: main,
        primary_hover: main,
        on_primary: on_main,
        secondary: p.second,
        on_secondary: INK,
        accent: p.third,
        info: 0x5b8def,
        success: 0x3ecf8e,
        warning: 0xf5b73b,
        danger: 0xff4d4f,
        series: [
            0x5b8def, 0xff5a1f, 0x3ecf8e, 0xf5b73b, 0xa78bfa, 0x4fd1c5, 0xff7ab8, 0x8a8d96,
        ],
        typography: typography(),
        spacing: spacing(),
        shape: shape(),
        glow: 0.0,
        glow_blur: 0.0,
        scanlines: false,
        hard_shadow: 0.0,
    }
    .build();
    t.palette.roles.on_tertiary = t.on(t.palette.roles.tertiary);
    t.palette.roles.on_error = t.on(t.palette.danger);
    t.palette.link = t.palette.text;
    t.palette.primary_active = crate::Color::hex(main);
    t.motion = motion();
    t.surface_style = surface::style(dark);
    t.shape_system = Some(shape_system());
    t.spec = crate::SpecRef::new(&SPEC);
    t
}

/// The default theme: ink on paper.
pub fn light() -> Theme {
    build(&PRESETS[0], Mode::Light)
}

/// The default dark theme: paper on ink.
pub fn dark() -> Theme {
    build(&PRESETS[0], Mode::Dark)
}

/// Every theme: each accent light, then dark.
pub fn variants() -> Vec<Theme> {
    PRESETS
        .iter()
        .flat_map(|p| [build(p, Mode::Light), build(p, Mode::Dark)])
        .collect()
}
