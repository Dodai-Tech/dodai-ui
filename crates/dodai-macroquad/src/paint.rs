//! Token → macroquad drawing primitives.

use dodai_core::{Color, Shape as ShapeTokens};
use macroquad::prelude::{draw_line, draw_triangle, vec2, Color as Mq, Vec2};

/// Token colour → macroquad colour.
pub fn color(c: Color) -> Mq {
    Mq::from_rgba(c.r, c.g, c.b, c.a)
}

/// The design's outline of a `w` x `h` box placed at `at`: square, rounded or chamfered
/// corners, from [`ShapeTokens::outline`].
pub fn outline_points(shape: &ShapeTokens, at: Vec2, w: f32, h: f32) -> Vec<Vec2> {
    shape
        .outline(w, h)
        .into_iter()
        .map(|(x, y)| vec2(at.x + x, at.y + y))
        .collect()
}

/// Fill a convex outline (every design's box is convex) as a triangle fan from its centre.
pub fn fill_outline(points: &[Vec2], fill: Mq) {
    if points.len() < 3 {
        return;
    }
    let c = points.iter().copied().sum::<Vec2>() / points.len() as f32;
    for i in 0..points.len() {
        let (a, b) = (points[i], points[(i + 1) % points.len()]);
        draw_triangle(c, a, b, fill);
    }
}

/// Stroke a closed outline `width` px wide.
pub fn stroke_outline(points: &[Vec2], width: f32, stroke: Mq) {
    for i in 0..points.len() {
        let (a, b) = (points[i], points[(i + 1) % points.len()]);
        draw_line(a.x, a.y, b.x, b.y, width, stroke);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dodai_core::Theme;

    #[test]
    fn a_token_colour_keeps_its_channels() {
        let m = color(Color::rgba(255, 0, 128, 51));
        assert_eq!(
            (m.r, m.g, m.b, m.a),
            (1.0, 0.0, 128.0 / 255.0, 51.0 / 255.0)
        );
    }

    #[test]
    fn every_design_outlines_a_box_inside_its_bounds() {
        for t in dodai_core::themes::all() {
            let pts = outline_points(&t.shape, vec2(10.0, 20.0), 100.0, 40.0);
            assert!(pts.len() >= 4, "{}", t.name());
            for p in pts {
                assert!((10.0..=110.0).contains(&p.x), "{}: x {}", t.name(), p.x);
                assert!((20.0..=60.0).contains(&p.y), "{}: y {}", t.name(), p.y);
            }
        }
        let _ = Theme::default();
    }
}
