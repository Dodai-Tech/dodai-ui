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

/// Horizontal spans `(x0, x1, y)` that fill the polygon `pts` (even-odd rule), one every `step` px
/// down. Bevy UI has no polygon primitive: a filled shape is a stack of thin rows. Pure.
pub fn fill_spans(pts: &[(f32, f32)], step: f32) -> Vec<(f32, f32, f32)> {
    if pts.len() < 3 || step <= 0.0 {
        return Vec::new();
    }
    let (lo, hi) = pts
        .iter()
        .fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.1), h.max(p.1)));
    let mut out = Vec::new();
    let mut y = lo + step / 2.0;
    while y < hi {
        let mut xs: Vec<f32> = pts
            .iter()
            .zip(pts.iter().cycle().skip(1))
            .filter(|(a, b)| (a.1 <= y) != (b.1 <= y))
            .map(|(a, b)| a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0))
            .collect();
        xs.sort_by(f32::total_cmp);
        for pair in xs.as_chunks::<2>().0 {
            if pair[1] > pair[0] {
                out.push((pair[0], pair[1], y - step / 2.0));
            }
        }
        y += step;
    }
    out
}

/// The rows `(x0, x1, y)` that fill one polygon, in its colour.
type FillRows = (Color, Vec<(f32, f32, f32)>);

/// A chart scene (filled polygons, then strokes) as a box of rows and thin rotated nodes.
pub fn scene(p: &dodai_charts::scene::Plot) -> impl Bundle {
    let step = (p.h / 90.0).max(2.0);
    let fills: Vec<FillRows> = p
        .fills
        .iter()
        .map(|f| (to_color(f.color), fill_spans(&f.points, step)))
        .collect();
    let lines = p
        .lines
        .iter()
        .map(|l| PlotLine {
            color: to_color(l.color),
            width: l.width,
            points: l.points.iter().map(|&(x, y)| Vec2::new(x, y)).collect(),
        })
        .collect();
    (
        Node {
            width: Val::Px(p.w),
            height: Val::Px(p.h),
            flex_shrink: 0.0,
            overflow: Overflow::clip(),
            ..default()
        },
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            for (color, spans) in fills {
                for (x0, x1, y) in spans {
                    parent.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x0),
                            top: Val::Px(y),
                            width: Val::Px(x1 - x0),
                            height: Val::Px(step + 0.5),
                            ..default()
                        },
                        BackgroundColor(color),
                    ));
                }
            }
            parent.spawn(plot_lines_layer(lines));
        })),
    )
}

fn to_color(c: dodai_core::Color) -> Color {
    crate::theme::color(c)
}

/// The strokes of a scene, as an absolutely positioned layer over the fills.
fn plot_lines_layer(lines: Vec<PlotLine>) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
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

#[cfg(test)]
mod tests {
    #[test]
    fn a_square_fills_with_full_width_rows() {
        let sq = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let rows = super::fill_spans(&sq, 2.0);
        assert_eq!(rows.len(), 5);
        assert!(rows.iter().all(|r| r.0 == 0.0 && r.1 == 10.0));
    }

    #[test]
    fn a_triangle_narrows_towards_its_tip() {
        let tri = [(0.0, 0.0), (10.0, 0.0), (5.0, 10.0)];
        let rows = super::fill_spans(&tri, 2.0);
        let widths: Vec<f32> = rows.iter().map(|r| r.1 - r.0).collect();
        assert!(widths.windows(2).all(|w| w[1] < w[0]));
    }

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
}
