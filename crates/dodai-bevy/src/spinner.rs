//! Busy indicators: a spinning ring and an indeterminate bar. Both move on the app clock and
//! take their colours from the theme.

use bevy::prelude::*;

use dodai_core::busy::{cells, moves, pose, Cell};
use dodai_core::SpinnerStyle;

use crate::theme::{color, DodaiTheme};

/// A spinner, drawn in the shape the active design gives it: a ring, bars, orbiting dots or
/// stepping squares. `size` is its width and height in px.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiSpinner {
    /// Width and height px.
    pub size: f32,
    /// A style of its own; the design's spinner when `None`.
    pub style: Option<SpinnerStyle>,
}

/// The shape a spinner's children were last built for, so a theme change rebuilds them.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct SpinnerBuilt(Option<SpinnerStyle>);

/// One bar, dot or square of a spinner.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct SpinnerCell {
    style: SpinnerStyle,
    cell: Cell,
    size: f32,
}

/// An indeterminate bar: a track with a segment sliding along it.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiIndeterminate;

#[derive(Component)]
pub(crate) struct IndeterminateFill;

pub use dodai_core::busy::{slide_left, spin_angle, SEGMENT, SPIN_RATE};

/// A ring of `size` px.
pub fn spinner(size: f32) -> impl Bundle {
    spinner_with(size, None)
}

/// A spinner of `size` px in `style`.
pub fn spinner_of(size: f32, style: SpinnerStyle) -> impl Bundle {
    spinner_with(size, Some(style))
}

pub(crate) fn spinner_with(size: f32, style: Option<SpinnerStyle>) -> impl Bundle {
    (
        UiSpinner { size, style },
        SpinnerBuilt::default(),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            flex_shrink: 0.0,
            ..default()
        },
        BorderColor::default(),
    )
}

/// An indeterminate bar, full width.
pub fn indeterminate() -> impl Bundle {
    (
        UiIndeterminate,
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(4.0),
            overflow: Overflow::clip(),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor::default(),
        children![(
            IndeterminateFill,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(SEGMENT * 100.0),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor::default(),
        )],
    )
}

/// Makes a spinner's node and children match the design's spinner shape. Runs when the shape
/// changed since the spinner was built (a new spinner or a theme switch).
pub(crate) fn build_spinners(
    theme: Res<DodaiTheme>,
    mut commands: Commands,
    mut spinners: Query<(Entity, &UiSpinner, &mut SpinnerBuilt, &mut Node)>,
) {
    for (e, sp, mut built, mut node) in &mut spinners {
        let style = sp.style.unwrap_or(theme.look().spinner);
        if built.0 == Some(style) {
            continue;
        }
        built.0 = Some(style);
        let ring = style == SpinnerStyle::Ring;
        node.border = if ring {
            UiRect::all(Val::Px((sp.size / 8.0).max(2.0)))
        } else {
            UiRect::ZERO
        };
        node.border_radius = if ring {
            BorderRadius::MAX
        } else {
            BorderRadius::ZERO
        };
        let list = cells(style, sp.size);
        let size = sp.size;
        // The page may rebuild (and despawn this spinner) in the same frame: skip if it's gone.
        commands.queue(move |world: &mut World| {
            let Ok(mut spinner) = world.get_entity_mut(e) else {
                return;
            };
            spinner.despawn_related::<Children>();
            spinner.with_children(|p| {
                for c in list {
                    let (w, h) = (c.w, c.h);
                    p.spawn((
                        SpinnerCell {
                            style,
                            cell: c,
                            size,
                        },
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(c.x),
                            top: Val::Px(c.y),
                            width: Val::Px(w),
                            height: Val::Px(h),
                            border_radius: if c.round {
                                BorderRadius::MAX
                            } else {
                                BorderRadius::all(Val::Px(c.radius))
                            },
                            ..default()
                        },
                        BackgroundColor::default(),
                    ));
                }
            });
        });
    }
}

pub(crate) fn animate_spinners(
    theme: Res<DodaiTheme>,
    time: Res<Time>,
    mut rings: Query<(
        &UiSpinner,
        Option<&crate::pace::UiPace>,
        &mut UiTransform,
        &mut BorderColor,
    )>,
    mut parts: Query<(&ChildOf, &SpinnerCell, &mut Node, &mut BackgroundColor)>,
    paces: Query<&crate::pace::UiPace, With<UiSpinner>>,
) {
    use crate::pace::UiPace;
    let now = time.elapsed_secs();
    let base = 1.0 / SPIN_RATE;
    let lit = color(theme.palette.primary);
    let dim = color(theme.palette.border);
    for (sp, pace, mut tf, mut bc) in &mut rings {
        let t = UiPace::clock(pace, now, base);
        let ring = sp.style.unwrap_or(theme.look().spinner) == SpinnerStyle::Ring;
        let (rot, want) = if ring {
            (
                Rot2::radians(spin_angle(t)),
                BorderColor {
                    top: lit,
                    right: dim,
                    bottom: dim,
                    left: dim,
                },
            )
        } else {
            (Rot2::IDENTITY, BorderColor::all(Color::NONE))
        };
        if tf.rotation != rot {
            tf.rotation = rot;
        }
        if *bc != want {
            *bc = want;
        }
    }
    for (owner, p, mut n, mut bg) in &mut parts {
        let t = UiPace::clock(paces.get(owner.parent()).ok(), now, base);
        let (x, y, w, h, a) = pose(p.style, &p.cell, p.size, t);
        let want = lit.with_alpha(lit.alpha() * a);
        if bg.0 != want {
            bg.0 = want;
        }
        if moves(p.style) {
            let (left, top, width, height) = (Val::Px(x), Val::Px(y), Val::Px(w), Val::Px(h));
            if n.left != left || n.top != top || n.width != width || n.height != height {
                n.left = left;
                n.top = top;
                n.width = width;
                n.height = height;
            }
        }
    }
}

/// A progress bar in a design's own style, rebuilt every frame from
/// [`dodai_core::busy::bar_pieces`]. Bevy's UI has no polygons: slanted cells and stripes are
/// drawn upright.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiStyledBar {
    /// The style.
    pub style: dodai_core::ProgressStyle,
    /// Fraction 0..=1, or `None` for an indeterminate bar.
    pub value: Option<f32>,
}

/// A styled progress bar, full width.
pub fn styled_progress(style: dodai_core::ProgressStyle, value: Option<f32>) -> impl Bundle {
    (
        UiStyledBar { style, value },
        Node {
            width: Val::Percent(100.0),
            max_width: Val::Px(420.0),
            height: Val::Px(dodai_core::busy::bar_height(style)),
            ..default()
        },
    )
}

pub(crate) fn animate_styled_bars(
    theme: Res<DodaiTheme>,
    time: Res<Time>,
    mut commands: Commands,
    bars: Query<(Entity, &UiStyledBar, &ComputedNode, Option<&Children>)>,
    mut kids: Query<(&mut Node, &mut BackgroundColor), Without<UiStyledBar>>,
) {
    use dodai_core::busy::{bar_pieces, BarRole};
    let t = time.elapsed_secs();
    let k = theme.progress(None);
    let (track, fill, line) = (color(k.track), color(k.fill), color(k.border));
    for (e, bar, node, children) in &bars {
        let w = node.size().x * node.inverse_scale_factor();
        if w <= 0.0 {
            continue;
        }
        let pieces = bar_pieces(bar.style, bar.value, t, w);
        let have = children.map_or(0, |c| c.len());
        // The pieces are updated in place (no respawn, so no flicker); spare ones are hidden.
        for i in 0..have {
            let Some(&kid) = children.and_then(|c| c.get(i)) else {
                continue;
            };
            let Ok((mut n, mut bg)) = kids.get_mut(kid) else {
                continue;
            };
            let Some(pc) = pieces.get(i) else {
                n.display = Display::None;
                continue;
            };
            let xs = pc.pts.map(|q| q.0);
            let ys = pc.pts.map(|q| q.1);
            let (x0, x1) = (
                xs.iter().cloned().fold(f32::MAX, f32::min),
                xs.iter().cloned().fold(f32::MIN, f32::max),
            );
            let (y0, y1) = (
                ys.iter().cloned().fold(f32::MAX, f32::min),
                ys.iter().cloned().fold(f32::MIN, f32::max),
            );
            // A slanted piece is drawn upright, as wide as its top edge.
            let top = (pc.pts[1].0 - pc.pts[0].0).abs();
            let slanted = pc.pts[0].0 != pc.pts[3].0;
            let (x, width) = if slanted && top > 0.0 {
                ((x0 + x1) / 2.0 - top / 2.0, top)
            } else {
                (x0, x1 - x0)
            };
            let base = match pc.role {
                BarRole::Track => track,
                BarRole::Fill => fill,
                BarRole::Line => line,
            };
            n.display = Display::Flex;
            n.left = Val::Px(x);
            n.top = Val::Px(y0);
            n.width = Val::Px(width);
            n.height = Val::Px(y1 - y0);
            n.border_radius = BorderRadius::all(Val::Px(pc.radius));
            bg.0 = base.with_alpha(base.alpha() * pc.alpha);
        }
        if pieces.len() > have {
            let extra = pieces.len() - have;
            commands.entity(e).with_children(|p| {
                for _ in 0..extra {
                    p.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            display: Display::None,
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                    ));
                }
            });
        }
    }
}

/// A Material 3 wavy bar or circular progress indicator, drawn as a trail of dots along the path.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiWavy {
    /// Fraction 0..=1, or `None` for indeterminate.
    pub value: Option<f32>,
    /// A ring instead of a bar.
    pub ring: bool,
    /// Wavy rather than straight.
    pub wavy: bool,
    /// The tone of the fill; the primary colour when `None`.
    pub tone: Option<dodai_core::Tone>,
    /// Diameter of the trail's dots, px (its thickness).
    pub dot: f32,
}

/// A wavy linear progress bar.
pub fn wavy_progress(value: Option<f32>) -> impl Bundle {
    (
        UiWavy {
            value,
            ring: false,
            wavy: true,
            tone: None,
            dot: 4.0,
        },
        Node {
            width: Val::Percent(100.0),
            max_width: Val::Px(420.0),
            height: Val::Px(14.0),
            ..default()
        },
    )
}

/// A circular progress indicator, optionally wavy.
pub fn circular_progress(value: Option<f32>, wavy: bool) -> impl Bundle {
    (
        UiWavy {
            value,
            ring: true,
            wavy,
            tone: None,
            dot: 4.0,
        },
        Node {
            width: Val::Px(48.0),
            height: Val::Px(48.0),
            ..default()
        },
    )
}

type WavyRow = (
    Entity,
    &'static UiWavy,
    &'static ComputedNode,
    Option<&'static Children>,
    Option<&'static crate::pace::UiPace>,
);

pub(crate) fn animate_wavy(
    theme: Res<DodaiTheme>,
    time: Res<Time>,
    mut commands: Commands,
    bars: Query<WavyRow>,
    mut kids: Query<(&mut Node, &mut BackgroundColor), Without<UiWavy>>,
) {
    use dodai_core::busy::{progress_window, wave_line, wave_ring};
    let now = time.elapsed_secs();
    for (e, w, node, children, pace) in &bars {
        let t = crate::pace::UiPace::clock(pace, now, 1.0 / 0.7);
        let k = theme.progress(w.tone);
        let (track, fill) = (color(k.track), color(k.fill));
        let size = node.size() * node.inverse_scale_factor();
        if size.x <= 0.0 {
            continue;
        }
        let pts = if w.ring {
            let (amp, lobes) = if w.wavy {
                (
                    dodai_core::busy::m3::RING_AMPLITUDE,
                    dodai_core::busy::m3::RING_LOBES,
                )
            } else {
                (0.0, 1)
            };
            wave_ring(size.x.min(size.y), amp, lobes, 120)
        } else {
            let amp = if w.wavy {
                dodai_core::busy::m3::WAVE_AMPLITUDE
            } else {
                0.0
            };
            wave_line(size.x - 8.0, amp, dodai_core::busy::m3::WAVELENGTH, 3.0)
                .into_iter()
                .map(|(x, y)| (x + 4.0, y + size.y / 2.0))
                .collect()
        };
        let win = progress_window(w.value, t, w.ring);
        let have = children.map_or(0, |c| c.len());
        let n = pts.len();
        for (i, &(x, y)) in pts.iter().enumerate().take(have) {
            let Some(&kid) = children.and_then(|c| c.get(i)) else {
                continue;
            };
            let Ok((mut nd, mut bg)) = kids.get_mut(kid) else {
                continue;
            };
            let f = i as f32 / (n - 1) as f32;
            let lit = win.iter().any(|&(a, b)| b > a && f >= a && f <= b);
            let d = w.dot;
            nd.left = Val::Px(x - d / 2.0);
            nd.top = Val::Px(y - d / 2.0);
            nd.width = Val::Px(d);
            nd.height = Val::Px(d);
            bg.0 = if lit {
                fill
            } else {
                track.with_alpha(track.alpha() * 0.3)
            };
        }
        if n > have {
            commands.entity(e).with_children(|p| {
                for _ in have..n {
                    p.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Px(4.0),
                            height: Val::Px(4.0),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                    ));
                }
            });
        }
    }
}

type SegmentFilter = (With<IndeterminateFill>, Without<UiIndeterminate>);

pub(crate) fn animate_bars(
    theme: Res<DodaiTheme>,
    time: Res<Time>,
    mut tracks: Query<
        (
            &mut BackgroundColor,
            &Children,
            Option<&crate::pace::UiPace>,
        ),
        With<UiIndeterminate>,
    >,
    mut fills: Query<(&mut Node, &mut BackgroundColor), SegmentFilter>,
) {
    let now = time.elapsed_secs();
    let track = color(theme.progress(None).track);
    let fill = color(theme.progress(None).fill);
    for (mut bg, kids, pace) in &mut tracks {
        let t = crate::pace::UiPace::clock(pace, now, 1.0 / 0.7);
        if bg.0 != track {
            bg.0 = track;
        }
        for k in kids.iter() {
            if let Ok((mut n, mut f)) = fills.get_mut(k) {
                n.left = Val::Percent(slide_left(t) * 100.0);
                if f.0 != fill {
                    f.0 = fill;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(t: dodai_core::Theme) -> App {
        let mut app = App::new();
        let mut theme = DodaiTheme::new();
        theme.set_theme(t);
        app.insert_resource(theme)
            .init_resource::<Time>()
            .add_systems(Update, (build_spinners, animate_spinners).chain());
        app
    }

    fn cell_count(app: &mut App) -> usize {
        let w = app.world_mut();
        w.query::<&SpinnerCell>().iter(w).count()
    }

    #[test]
    fn each_design_builds_its_own_cells() {
        for (t, n) in [
            (dodai_core::material::light(), 20),
            (dodai_core::cyberpunk::light(), 4),
            (dodai_core::dodai::light(), 4),
            (dodai_core::neobrutalism::light(), 3),
        ] {
            let id = t.id();
            let mut a = app(t);
            a.world_mut().spawn(spinner(32.0));
            a.update();
            a.update();
            assert_eq!(cell_count(&mut a), n, "{id}");
        }
    }

    #[test]
    fn a_theme_switch_rebuilds_the_cells_once() {
        let mut a = app(dodai_core::dodai::light());
        a.world_mut().spawn(spinner(32.0));
        a.update();
        a.update();
        assert_eq!(cell_count(&mut a), 4);
        a.world_mut()
            .resource_mut::<DodaiTheme>()
            .set_theme(dodai_core::neobrutalism::light());
        a.update();
        a.update();
        assert_eq!(cell_count(&mut a), 3);
    }

    #[test]
    fn a_spinner_despawned_in_the_frame_it_is_built_does_not_panic() {
        let mut a = app(dodai_core::dodai::light());
        let e = a.world_mut().spawn(spinner(32.0)).id();
        a.world_mut().commands().entity(e).despawn();
        a.world_mut().flush();
        a.update();
        a.update();
    }
}

/// The morphing Material 3 loading indicator: a filled shape redrawn every frame.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiMorph {
    /// Side of the drawing, px.
    pub size: f32,
    /// Uses the container's ink colour instead of the primary.
    pub contained: bool,
}

pub(crate) fn animate_morph(
    theme: Res<DodaiTheme>,
    time: Res<Time>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
    mut q: Query<(
        Entity,
        &UiMorph,
        Option<&crate::pace::UiPace>,
        Option<&mut ImageNode>,
    )>,
) {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    const PX: u32 = 96;
    for (e, m, pace, node) in &mut q {
        let phase = crate::pace::UiPace::clock(pace, time.elapsed_secs(), 4.2) / 4.2;
        let ink = if m.contained {
            theme.palette.roles.on_primary_container
        } else {
            theme.palette.primary
        };
        let pts = dodai_core::busy::loading_outline(phase, 72);
        let Some(mut pix) = tiny_skia::Pixmap::new(PX, PX) else {
            continue;
        };
        let mut pb = tiny_skia::PathBuilder::new();
        let r = PX as f32 / 2.0 / 1.25 / if m.contained { 1.5 } else { 1.0 };
        for (i, (x, y)) in pts.iter().enumerate() {
            let p = (PX as f32 / 2.0 + x * r, PX as f32 / 2.0 + y * r);
            if i == 0 {
                pb.move_to(p.0, p.1);
            } else {
                pb.line_to(p.0, p.1);
            }
        }
        pb.close();
        let Some(path) = pb.finish() else { continue };
        let mut paint = tiny_skia::Paint::default();
        let c = color(ink).to_srgba();
        paint.set_color_rgba8(
            (c.red * 255.0) as u8,
            (c.green * 255.0) as u8,
            (c.blue * 255.0) as u8,
            255,
        );
        paint.anti_alias = true;
        pix.fill_path(
            &path,
            &paint,
            tiny_skia::FillRule::Winding,
            tiny_skia::Transform::identity(),
            None,
        );
        let data = pix.take();
        if let Some(mut n) = node {
            if let Some(mut im) = images.get_mut(&n.image) {
                im.data = Some(data);
                continue;
            }
            let _ = &mut n;
        }
        let h = images.add(Image::new(
            Extent3d {
                width: PX,
                height: PX,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        ));
        commands.entity(e).insert(ImageNode::new(h));
    }
}

/// The morphing loading indicator of `size` px; `contained` sits on a round filled container
/// (add [`crate::kit::UiContainerFill`] and a `Surface` to the entity to fill it).
pub fn morph(size: f32, contained: bool) -> impl Bundle {
    let side = if contained { size * 1.5 } else { size };
    (
        UiMorph { size, contained },
        Node {
            width: Val::Px(side),
            height: Val::Px(side),
            flex_shrink: 0.0,
            ..default()
        },
    )
}
