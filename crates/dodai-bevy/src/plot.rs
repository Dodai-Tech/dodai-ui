//! Polylines in a fixed box, drawn as thin rotated nodes (bevy UI has no line primitive).

use bevy::ecs::spawn::SpawnWith;
use bevy::prelude::*;

/// One stroked polyline; points are px from the box's top-left.
#[derive(Debug, Clone, PartialEq)]
pub struct PlotLine {
    /// Stroke colour.
    pub color: Color,
    /// Stroke width px.
    pub width: f32,
    /// Points px.
    pub points: Vec<Vec2>,
}

/// Top-left corner, size and rotation (radians) of the node that draws the segment `a → b`
/// `width` px thick. The node is a hair longer than the segment so joints leave no gap.
pub fn segment_box(a: Vec2, b: Vec2, width: f32) -> (Vec2, Vec2, f32) {
    let d = b - a;
    let len = d.length() + width * 0.5;
    let mid = (a + b) / 2.0;
    let dims = Vec2::new(len, width);
    (mid - dims / 2.0, dims, d.y.atan2(d.x))
}

/// A `w`×`h` px box holding `lines`.
pub fn plot(w: f32, h: f32, lines: Vec<PlotLine>) -> impl Bundle {
    (
        Node {
            width: Val::Px(w),
            height: Val::Px(h),
            flex_shrink: 0.0,
            ..default()
        },
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            for l in &lines {
                for pair in l.points.windows(2) {
                    let (at, dims, rot) = segment_box(pair[0], pair[1], l.width);
                    parent.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(at.x),
                            top: Val::Px(at.y),
                            width: Val::Px(dims.x),
                            height: Val::Px(dims.y),
                            ..default()
                        },
                        UiTransform::from_rotation(Rot2::radians(rot)),
                        BackgroundColor(l.color),
                    ));
                }
            }
        })),
    )
}

/// A chart scene drawn once into pixels and shown as one image: anti-aliased fills (alpha
/// blends instead of stacking), round-capped strokes and dots, crisp at any display scale. The
/// image behind `key` is rewritten in place when the plot changes (the scene moves with the
/// clock), so a live chart never flashes or reflows. See [`paint_canvases`].
#[derive(Component, Clone, PartialEq)]
pub struct PlotCanvas {
    /// The scene.
    pub plot: dodai_charts::scene::Plot,
    /// Names the image: a chart rebuilt with the same key reuses (and rewrites) its image.
    pub key: u64,
}

/// The images behind [`PlotCanvas`] keys.
#[derive(Resource, Default)]
pub struct PlotImages(std::collections::HashMap<u64, Handle<Image>>);

/// Text of a chart: its font follows the theme's caption font ([`style_plot_text`]).
#[derive(Component)]
pub struct PlotText;

/// A line of chart text: a box wide enough to hold it, anchored by its `x` and centred on `y`.
fn plot_text(l: &dodai_charts::scene::Label) -> impl Bundle {
    use dodai_charts::scene::Anchor;
    const BOX: f32 = 640.0;
    let (left, justify) = match l.anchor {
        Anchor::Start => (l.x, JustifyContent::FlexStart),
        Anchor::Middle => (l.x - BOX / 2.0, JustifyContent::Center),
        Anchor::End => (l.x - BOX, JustifyContent::FlexEnd),
    };
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top: Val::Px(l.y - l.size * 0.75),
            width: Val::Px(BOX),
            height: Val::Px(l.size * 1.5),
            justify_content: justify,
            align_items: AlignItems::Center,
            ..default()
        },
        children![(
            Text::new(l.text.clone()),
            TextFont {
                font_size: bevy::text::FontSize::Px(l.size),
                ..default()
            },
            TextColor(Color::srgba_u8(l.color.r, l.color.g, l.color.b, l.color.a)),
            TextLayout::new(Justify::Left, LineBreak::NoWrap),
            PlotText,
        )],
    )
}

/// Gives chart text the theme's caption font.
pub fn style_plot_text(
    theme: Res<crate::DodaiTheme>,
    mut q: Query<&mut TextFont, (With<PlotText>, Added<PlotText>)>,
) {
    let fonts = crate::style::FontSources::of(&theme);
    if let Some(f) = fonts.for_role(crate::widgets::TextRole::Caption) {
        for mut font in &mut q {
            font.font = f.clone();
        }
    }
}

/// A [`PlotCanvas`] of `plot`, `key`ed (see there).
pub fn canvas(plot: &dodai_charts::scene::Plot, key: u64) -> impl Bundle {
    let texts = plot.texts.clone();
    (
        Node {
            width: Val::Px(plot.w),
            height: Val::Px(plot.h),
            flex_shrink: 0.0,
            ..default()
        },
        PlotCanvas {
            plot: plot.clone(),
            key,
        },
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            for l in &texts {
                parent.spawn(plot_text(l));
            }
        })),
    )
}

fn to_linear(c: u8) -> f32 {
    let c = f32::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn to_srgb(l: f32) -> u8 {
    let l = l.clamp(0.0, 1.0);
    let c = if l <= 0.003_130_8 {
        l * 12.92
    } else {
        1.055 * l.powf(1.0 / 2.4) - 0.055
    };
    (c * 255.0).round() as u8
}

/// A straight-alpha pixel `c` at alpha `a` that, blended by the GPU in linear light over `bg`,
/// lands where the same pixel blended in sRGB (as the other toolkits do) would. Without this a
/// translucent fill over a dark surface comes out far brighter than in gpui or the browser.
fn linear_blend_colour(c: u8, a: u8, bg: u8) -> u8 {
    let al = f32::from(a) / 255.0;
    let target = (f32::from(c) * al + f32::from(bg) * (1.0 - al)).round() as u8;
    let l = (to_linear(target) - to_linear(bg) * (1.0 - al)) / al;
    to_srgb(l)
}

/// The scene as straight-alpha RGBA8 pixels at `scale` device px per plot px: `(w, h, bytes)`.
/// `surface` is what the image is shown over (the translucent edges are compensated for the
/// GPU blending in linear light). `None` for an empty plot. Pure.
pub fn rasterize(
    p: &dodai_charts::scene::Plot,
    scale: f32,
    surface: dodai_core::Color,
) -> Option<(u32, u32, Vec<u8>)> {
    use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};
    let (w, h) = ((p.w * scale).ceil() as u32, (p.h * scale).ceil() as u32);
    let mut pm = Pixmap::new(w.max(1), h.max(1))?;
    let at = Transform::from_scale(scale, scale);
    let paint = |c: dodai_core::Color| {
        let mut q = Paint::default();
        q.set_color_rgba8(c.r, c.g, c.b, c.a);
        q.anti_alias = true;
        q
    };
    let path = |pts: &[(f32, f32)], close: bool| {
        // A flat or empty shape has no area to fill: tiny-skia refuses it (and warns).
        let (lo, hi) = pts
            .iter()
            .fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.1), h.max(p.1)));
        let (xl, xh) = pts
            .iter()
            .fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.0), h.max(p.0)));
        if close && (hi - lo < 1e-3 || xh - xl < 1e-3) {
            return None;
        }
        let mut b = PathBuilder::new();
        for (i, &(x, y)) in pts.iter().enumerate() {
            if i == 0 {
                b.move_to(x, y);
            } else {
                b.line_to(x, y);
            }
        }
        if close {
            b.close();
        }
        b.finish()
    };
    for f in p.fills.iter().filter(|f| f.points.len() >= 3) {
        if let Some(pa) = path(&f.points, true) {
            pm.fill_path(&pa, &paint(f.color), FillRule::EvenOdd, at, None);
        }
    }
    for l in &p.lines {
        let stroke = Stroke {
            width: l.width,
            line_cap: if l.dash > 0.0 {
                LineCap::Butt
            } else {
                LineCap::Round
            },
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        for run in dodai_charts::scene::dashes(&l.points, l.dash) {
            if let Some(pa) = path(&run, false) {
                pm.stroke_path(&pa, &paint(l.color), &stroke, at, None);
            }
        }
    }
    let mut data = pm.take();
    for px in data.as_chunks_mut::<4>().0 {
        let a = u32::from(px[3]);
        if a > 0 && a < 255 {
            let bg = [surface.r, surface.g, surface.b];
            for (c, bg) in px[..3].iter_mut().zip(bg) {
                let straight = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8;
                *c = linear_blend_colour(straight, a as u8, bg);
            }
        }
    }
    Some((w.max(1), h.max(1), data))
}

/// Paints every new or changed [`PlotCanvas`] into its image and shows it.
pub fn paint_canvases(
    mut commands: Commands,
    q: Query<(Entity, &PlotCanvas), Changed<PlotCanvas>>,
    windows: Query<&Window>,
    ui_scale: Res<bevy::ui::UiScale>,
    theme: Res<crate::theme::DodaiTheme>,
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<PlotImages>,
) {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let scale = windows.iter().next().map_or(1.0, Window::scale_factor) * ui_scale.0;
    for (e, c) in &q {
        let Some((w, h, data)) = rasterize(&c.plot, scale, theme.palette.surface) else {
            continue;
        };
        let size = Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        };
        let known = cache.0.get(&c.key).cloned();
        let same = known
            .as_ref()
            .and_then(|hd| images.get(hd))
            .is_some_and(|im| im.texture_descriptor.size == size);
        let handle = match known {
            Some(hd) if same => {
                if let Some(mut im) = images.get_mut(&hd) {
                    im.data = Some(data);
                }
                hd
            }
            _ => {
                let hd = images.add(Image::new(
                    size,
                    TextureDimension::D2,
                    data,
                    TextureFormat::Rgba8UnormSrgb,
                    RenderAssetUsages::default(),
                ));
                cache.0.insert(c.key, hd.clone());
                hd
            }
        };
        commands.entity(e).insert(ImageNode::new(handle));
    }
}

/// A chart scene as one image of its own (a [`canvas`] with a fresh key).
pub fn scene(p: &dodai_charts::scene::Plot) -> impl Bundle {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    canvas(
        p,
        (1 << 63) | NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_segment_box_is_centred_on_its_segment_and_turned_along_it() {
        let (a, b) = (Vec2::new(10.0, 10.0), Vec2::new(10.0, 50.0));
        let (at, dims, rot) = segment_box(a, b, 2.0);
        assert!((at + dims / 2.0 - Vec2::new(10.0, 30.0)).length() < 1e-4);
        assert!((rot - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        assert!(dims.x >= 40.0 && dims.y == 2.0);
    }

    #[test]
    fn a_polyline_of_n_points_spawns_n_minus_one_segments() {
        let mut app = App::new();
        let line = PlotLine {
            color: Color::WHITE,
            width: 1.0,
            points: vec![
                Vec2::ZERO,
                Vec2::X * 5.0,
                Vec2::new(5.0, 5.0),
                Vec2::Y * 9.0,
            ],
        };
        let e = app.world_mut().spawn(plot(20.0, 20.0, vec![line])).id();
        let kids = app.world().get::<Children>(e).unwrap().len();
        assert_eq!(kids, 3);
    }

    #[test]
    fn a_filled_square_rasterises_to_its_colour_and_a_stroke_adds_pixels() {
        use dodai_charts::scene::{Line, Plot, Poly};
        let c = dodai_core::Color::rgba(200, 40, 40, 255);
        let p = Plot {
            w: 10.0,
            h: 10.0,
            fills: vec![Poly {
                color: c,
                points: vec![(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)],
            }],
            lines: vec![Line {
                color: dodai_core::Color::rgba(0, 0, 255, 255),
                width: 2.0,
                points: vec![(0.0, 5.0), (10.0, 5.0)],
                dash: 0.0,
            }],
            texts: vec![],
        };
        let (w, h, d) = rasterize(&p, 2.0, dodai_core::Color::rgba(0, 0, 0, 255)).unwrap();
        assert_eq!((w, h, d.len()), (20, 20, 20 * 20 * 4));
        assert_eq!(&d[..4], &[200, 40, 40, 255]);
        let mid = (10 * 20 + 10) * 4;
        assert_eq!(&d[mid..mid + 3], &[0, 0, 255]);
    }

    #[test]
    fn a_canvas_spawns_one_text_node_per_label_and_dashes_split_a_line() {
        use dodai_charts::scene::{Anchor, Label, Plot};
        let label = |text: &str, anchor| Label {
            text: text.into(),
            x: 10.0,
            y: 8.0,
            size: 11.0,
            color: dodai_core::Color::rgba(255, 255, 255, 255),
            anchor,
        };
        let p = Plot {
            w: 40.0,
            h: 20.0,
            texts: vec![label("a", Anchor::Start), label("b", Anchor::End)],
            ..Plot::default()
        };
        let mut app = App::new();
        let e = app.world_mut().spawn(canvas(&p, 7)).id();
        assert_eq!(app.world().get::<Children>(e).unwrap().len(), 2);
        let runs = dodai_charts::scene::dashes(&[(0.0, 0.0), (20.0, 0.0)], 5.0);
        assert_eq!(runs.len(), 2);
        assert_eq!(
            dodai_charts::scene::dashes(&[(0.0, 0.0), (9.0, 0.0)], 0.0).len(),
            1
        );
    }

    #[test]
    fn a_translucent_fill_looks_the_same_blended_in_linear_light() {
        use dodai_charts::scene::{Plot, Poly};
        let p = Plot {
            w: 4.0,
            h: 4.0,
            fills: vec![Poly {
                color: dodai_core::Color::rgba(100, 150, 250, 128),
                points: vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)],
            }],
            lines: vec![],
            texts: vec![],
        };
        let (_, _, d) = rasterize(&p, 1.0, dodai_core::Color::rgba(0, 0, 0, 255)).unwrap();
        assert!((i32::from(d[3]) - 128).abs() <= 1);
        // Blended in linear light over black it must look like the sRGB blend: 50% of 100 is 50.
        let seen = |c: u8| to_srgb(to_linear(c) * f32::from(d[3]) / 255.0);
        assert!((i32::from(seen(d[0])) - 50).abs() <= 2, "{}", seen(d[0]));
        assert!((i32::from(seen(d[2])) - 125).abs() <= 2, "{}", seen(d[2]));
    }
}
