//! Swiss Technical surface styling: a drawing board. Fine rules and dot grids, registration
//! brackets at the corners; no gradients, glow, shadow or soft light.

use crate::{EffectSet, ResolvedSurface, SurfaceStyle, SurfaceTuning, Texture};

/// Textures this design owns: rules and dots only.
pub const TEXTURES: &[Texture] = &[
    Texture::None,
    Texture::Grid,
    Texture::DotGrid,
    Texture::Blueprint,
    Texture::Hatch,
    Texture::Barcode,
];

/// The effects this design owns: crop marks only.
pub const EFFECTS: EffectSet = EffectSet {
    brackets: true,
    ..EffectSet::NONE
};

/// The Swiss Technical surface style.
pub fn style(dark: bool) -> SurfaceStyle {
    let calm = if dark { 0.8 } else { 1.0 };
    SurfaceStyle {
        preset: ResolvedSurface {
            texture: Texture::Grid,
            strength: 0.12 * calm,
            container_texture: Texture::DotGrid,
            container_strength: 0.1 * calm,
            container_scale: 1.0,
            brackets: 0.0,
            clear: 0.6,
            ..ResolvedSurface::NONE
        },
        textures: TEXTURES,
        effects: EFFECTS,
        tuning: SurfaceTuning {
            halo: 0.0,
            ..SurfaceTuning::DEFAULT
        },
        ..SurfaceStyle::NONE
    }
}
