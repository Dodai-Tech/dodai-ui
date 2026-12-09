//! # dodai-shaders
//!
//! Pixel shaders for the Dodai design system. The shaders, their GPU and CPU runners, the
//! catalogue, groups, presets and the light solver are [pixshade](https://docs.rs/pixshade) (shared
//! with Fusuma, and usable alone); everything it exports is re-exported here. This crate adds
//! what belongs to Dodai:
//!
//! * colours from a Dodai theme ([`ThemePalette`]: `ShaderPalette::from_theme(&theme)`),
//! * [`player`]: playback for a view (opens the GPU off the UI thread, paces renders, never
//!   stalls a frame on a pipeline that is still compiling),
//! * a `ShaderView` for each toolkit: [`gpui`](crate::gpui), `iced`, `bevy`, `dioxus` (features).
//!
//! ```no_run
//! use dodai_shaders::{Chain, Renderer, ShaderPalette};
//!
//! // GPU when a real adapter exists, else the CPU: there is no choice to make
//! let mut renderer = Renderer::new();
//! // a generator first, then post effects; returns packed BGRA8
//! let chain = Chain::parse("neon_grid|crt").unwrap();
//! let bgra = renderer.render(&chain, 1280, 720, 1.5, 1.0, &ShaderPalette::cyberpunk());
//! assert_eq!(bgra.len(), 1280 * 720 * 4);
//! ```
//!
//! [`catalog`] lists every shader (id, name, family, kind) without a GPU.

/// `ShaderNode` for bevy.
#[cfg(feature = "bevy")]
pub mod bevy;
/// `ShaderView` for dioxus.
#[cfg(feature = "dioxus")]
pub mod dioxus;
/// `ShaderView` for gpui.
#[cfg(feature = "gpui")]
pub mod gpui;
/// `ShaderView` for iced.
#[cfg(feature = "iced")]
pub mod iced;
pub mod player;

pub use pixshade::{
    by_id, catalog, cpu, gpu, groups, math, of_family, presets, radiance, vec2, vec3, Chain,
    ChainError, Ctx, Family, Frame, GenFn, Info, Kind, PostFn, Preset, Renderer, ShaderPalette,
    Vec2, Vec3, CPU_MAX_PIXELS,
};

/// One catalogued shader: pixshade's [`Info`] under the name this crate has always used.
pub type ShaderInfo = Info;

/// Colours from a Dodai theme, so shaders follow the design system. In scope (it is in the
/// prelude of every adapter here), `ShaderPalette::from_theme(&theme)` reads as it always did.
pub trait ThemePalette {
    /// The palette of a Dodai theme: background, text, primary, secondary and accent.
    fn from_theme(theme: &dodai_core::Theme) -> Self;
}

impl ThemePalette for ShaderPalette {
    fn from_theme(t: &dodai_core::Theme) -> Self {
        let c = |c: dodai_core::Color| Vec3::from_u8(c.rgb());
        let p = &t.palette;
        Self {
            bg: c(p.background),
            fg: c(p.text),
            a: c(p.primary),
            b: c(p.secondary),
            c: c(p.accent),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_theme_gives_its_five_colours_in_the_palette_s_order() {
        let theme = dodai_core::themes::neutral();
        let pal = ShaderPalette::from_theme(&theme);
        let c = |c: dodai_core::Color| Vec3::from_u8(c.rgb());
        let p = &theme.palette;
        assert_eq!(pal.bg, c(p.background));
        assert_eq!(pal.fg, c(p.text));
        assert_eq!(pal.a, c(p.primary));
        assert_eq!(pal.b, c(p.secondary));
        assert_eq!(pal.c, c(p.accent));
    }

    #[test]
    fn the_catalogue_is_pixshade_s() {
        assert!(catalog().len() >= 200, "{}", catalog().len());
        assert_eq!(catalog().len(), pixshade::catalog().len());
        let s: &ShaderInfo = by_id("neon_grid").expect("a shader");
        assert_eq!(s.family, Family::Cyberpunk);
    }
}
