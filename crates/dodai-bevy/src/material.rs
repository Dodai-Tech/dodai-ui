//! `UiMaterial`s: chamfered surfaces and the scanline overlay.

use bevy::asset::{uuid_handle, Asset, Assets, Handle};
use bevy::color::LinearRgba;
use bevy::math::Vec4;
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::{Shader, ShaderRef};
use bevy::ui_render::prelude::UiMaterial;

pub(crate) const CHAMFER_SHADER: Handle<Shader> =
    uuid_handle!("6c1f6f0e-7d0b-4d5c-9a53-0b1c0d5e1a01");
pub(crate) const SCANLINE_SHADER: Handle<Shader> =
    uuid_handle!("6c1f6f0e-7d0b-4d5c-9a53-0b1c0d5e1a02");

pub(crate) fn load_shaders(app: &mut App) {
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    let _ = shaders.insert(
        CHAMFER_SHADER.id(),
        Shader::from_wesl(include_str!("shaders/chamfer.wesl"), "dodai/chamfer.wesl"),
    );
    let _ = shaders.insert(
        SCANLINE_SHADER.id(),
        Shader::from_wesl(
            include_str!("shaders/scanlines.wesl"),
            "dodai/scanlines.wesl",
        ),
    );
}

/// Cut-corner fill + border, evaluated per pixel from `Shape` tokens.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, PartialEq)]
pub struct ChamferMaterial {
    /// Fill colour (linear).
    #[uniform(0)]
    pub fill: LinearRgba,
    /// Border colour (linear).
    #[uniform(1)]
    pub border: LinearRgba,
    /// `x` border width px, `y` chamfer px, `z` 1 for concave bites, `w` physical px per
    /// logical px (0 = 1).
    #[uniform(2)]
    pub params: Vec4,
    /// Cut flags: top-left, top-right, bottom-right, bottom-left.
    #[uniform(3)]
    pub corners: Vec4,
    /// Hard shadow colour (linear; alpha 0 = none), drawn in the same outline.
    #[uniform(4)]
    pub shadow: LinearRgba,
    /// `xy` the hard shadow's offset px; `z` the busy shimmer band's left edge and `w` its
    /// width (fractions of the width, `w == 0` = no shimmer).
    #[uniform(5)]
    pub shade: Vec4,
    /// The busy shimmer's colour (linear).
    #[uniform(6)]
    pub sheen: LinearRgba,
    /// An open notch in one edge: `x` 1 left / 2 right (0 = none), `y` half its height px,
    /// `z` its depth px.
    #[uniform(7)]
    pub notch: Vec4,
    /// The glow halo's colour (linear; alpha 0 = none); its radius px rides in `notch.w`.
    #[uniform(8)]
    pub glow: LinearRgba,
}

impl UiMaterial for ChamferMaterial {
    fn vertex_shader() -> ShaderRef {
        CHAMFER_SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        CHAMFER_SHADER.into()
    }
}

/// Horizontal CRT lines.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, PartialEq)]
pub struct ScanlineMaterial {
    /// Line colour (linear, alpha = strength).
    #[uniform(0)]
    pub color: LinearRgba,
    /// `x` period px, `y` line coverage `0..1`.
    #[uniform(1)]
    pub params: Vec4,
}

impl UiMaterial for ScanlineMaterial {
    fn fragment_shader() -> ShaderRef {
        SCANLINE_SHADER.into()
    }
}
