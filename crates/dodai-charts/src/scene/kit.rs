//! A small drawing kit for chart scenes: shapes, text, axes and legends in a plot's pixel space.
//!
//! Every chart of the Charts page is built with it, so every toolkit that fills, strokes and
//! writes a [`Plot`] shows the same axes, labels and legends as the gpui charts.

use std::f32::consts::TAU;

use dodai_core::math::nice_ticks;
use dodai_core::{Color, Theme};

use super::{Anchor, Label, Line, Plot, Poly};

/// A plot being drawn.
pub struct Canvas<'a> {
    /// The theme the colours come from.
    pub t: &'a Theme,
    /// Width px.
    pub w: f32,
    /// Height px.
    pub h: f32,
    fills: Vec<Poly>,
    lines: Vec<Line>,
    texts: Vec<Label>,
}

/// The inner box of a chart: the room left for axes is outside it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    /// Left px.
    pub x: f32,
    /// Top px.
    pub y: f32,
    /// Width px.
    pub w: f32,
    /// Height px.
    pub h: f32,
}

impl Area {
    /// A box.
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    /// Right edge.
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    /// Bottom edge.
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    /// The x of fraction `f` (`0..=1`) across the box.
    pub fn fx(&self, f: f32) -> f32 {
        self.x + self.w * f
    }
    /// The y of value `v` in `lo..=hi`, `hi` at the top.
    pub fn vy(&self, v: f32, lo: f32, hi: f32) -> f32 {
        self.bottom() - (v - lo) / (hi - lo).max(f32::EPSILON) * self.h
    }
    /// The centre of slot `i` of `n` equal slots across the box.
    pub fn slot(&self, i: usize, n: usize) -> f32 {
        self.x + self.w * (i as f32 + 0.5) / n.max(1) as f32
    }
}

/// Points of an arc around `c`.
pub fn arc(c: (f32, f32), r: f32, a0: f32, a1: f32) -> Vec<(f32, f32)> {
    let n = ((a1 - a0).abs() / TAU * 96.0).ceil().max(2.0) as usize;
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            (c.0 + r * a.cos(), c.1 + r * a.sin())
        })
        .collect()
}

/// A smooth curve through `pts`, as gpui's smooth lines.
pub fn smooth(pts: &[(f32, f32)]) -> Vec<(f32, f32)> {
    dodai_core::math::smooth_points(pts, 10)
}

/// The colour at `f` (`0..=1`) of a gradient; the theme's own runs from its surface to its
/// primary colour.
pub fn ramp(t: &Theme, g: crate::gradient::Gradient, f: f32) -> Color {
    match g.sample(f) {
        Some([r, gr, b]) => Color::rgba(r, gr, b, 255),
        None => t.palette.surface.mix(t.palette.primary, f.clamp(0.0, 1.0)),
    }
}

/// A deterministic wobble in `-1..=1` for demo data: `k` picks the curve, `i` the step.
pub fn wave(k: usize, i: usize) -> f32 {
    let (k, i) = (k as f32, i as f32);
    ((i * 0.21 + k * 1.7).sin() + 0.5 * (i * 0.057 + k).cos() + 0.3 * (i * 0.6 + k * 3.1).sin())
        / 1.8
}

impl<'a> Canvas<'a> {
    /// An empty `w`×`h` plot.
    pub fn new(t: &'a Theme, w: f32, h: f32) -> Self {
        Self {
            t,
            w,
            h,
            fills: Vec::new(),
            lines: Vec::new(),
            texts: Vec::new(),
        }
    }

    /// The plot.
    pub fn finish(self) -> Plot {
        Plot {
            w: self.w,
            h: self.h,
            fills: self.fills,
            lines: self.lines,
            texts: self.texts,
        }
    }

    /// Axis and legend text size px.
    pub fn fs(&self) -> f32 {
        self.t.typography.size_xs
    }

    /// The `i`-th series colour.
    pub fn series(&self, i: usize) -> Color {
        self.t.palette.series_at(i)
    }

    /// Text colour for axes and captions.
    pub fn muted(&self) -> Color {
        self.t.palette.text_muted
    }

    /// Gridline colour.
    pub fn grid_color(&self) -> Color {
        self.t.chart_style().grid_color.with_alpha(0.45)
    }

    /// Fills a polygon.
    pub fn fill(&mut self, color: Color, points: Vec<(f32, f32)>) {
        if points.len() >= 3 {
            self.fills.push(Poly { color, points });
        }
    }

    /// Fills a rectangle.
    pub fn rect(&mut self, color: Color, x: f32, y: f32, w: f32, h: f32) {
        if w > 0.0 && h > 0.0 {
            self.fill(color, vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]);
        }
    }

    /// Hatches a polygon for series `i` (the first stays solid): background-coloured lines that
    /// cut the fill, like gpui's pattern mode.
    pub fn hatch(&mut self, poly: &[(f32, f32)], i: usize) {
        let Some(kind) = crate::hatch::hatch_of(i) else {
            return;
        };
        let ink = self.t.palette.background.with_alpha(0.6);
        for seg in crate::hatch::hatch_segments(poly, kind) {
            self.line(ink, 1.0, seg.to_vec());
        }
    }

    /// Fills a rectangle with the design's cut corner (bottom right) when it has one, else a
    /// plain one: a treemap cell, as gpui draws it.
    pub fn cut_rect(&mut self, color: Color, x: f32, y: f32, w: f32, h: f32) {
        let c = self.t.shape.chamfer.min(w / 2.0).min(h / 2.0);
        if c < 0.5 || w <= 0.0 || h <= 0.0 {
            return self.rect(color, x, y, w, h);
        }
        self.fill(
            color,
            vec![
                (x, y),
                (x + w, y),
                (x + w, y + h - c),
                (x + w - c, y + h),
                (x, y + h),
            ],
        );
    }

    /// Fills a bar: the design's cut corner, else a rectangle with rounded top corners (radius `r`).
    pub fn bar(&mut self, color: Color, x: f32, y: f32, w: f32, h: f32, r: f32) {
        if self.t.shape.chamfer >= 0.5 {
            // A chamfered design cuts its bars at the bottom right, as gpui does.
            return self.cut_rect(color, x, y, w, h);
        }
        let r = r.min(w / 2.0).min(h).max(0.0);
        if r < 0.5 {
            return self.rect(color, x, y, w, h);
        }
        let mut p = vec![(x, y + h), (x, y + r)];
        p.extend(arc((x + r, y + r), r, TAU / 2.0, TAU * 0.75));
        p.extend(arc((x + w - r, y + r), r, TAU * 0.75, TAU));
        p.push((x + w, y + h));
        self.fill(color, p);
    }

    /// Fills a rectangle with all four corners rounded by `r`, or the design's cut corner.
    pub fn rrect(&mut self, color: Color, x: f32, y: f32, w: f32, h: f32, r: f32) {
        if self.t.shape.chamfer >= 0.5 {
            return self.cut_rect(color, x, y, w, h);
        }
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        if r < 0.5 {
            return self.rect(color, x, y, w, h);
        }
        let mut p = arc((x + r, y + r), r, TAU / 2.0, TAU * 0.75);
        p.extend(arc((x + w - r, y + r), r, TAU * 0.75, TAU));
        p.extend(arc((x + w - r, y + h - r), r, 0.0, TAU * 0.25));
        p.extend(arc((x + r, y + h - r), r, TAU * 0.25, TAU / 2.0));
        self.fill(color, p);
    }

    /// Fills a circle.
    pub fn disc(&mut self, color: Color, c: (f32, f32), r: f32) {
        self.fill(color, arc(c, r, 0.0, TAU));
    }

    /// Fills a ring segment (`r0..r1`, angles in radians).
    pub fn wedge(&mut self, color: Color, c: (f32, f32), r0: f32, r1: f32, a0: f32, a1: f32) {
        let mut p = arc(c, r1, a0, a1);
        if r0 <= 0.5 {
            p.push(c);
        } else {
            let mut inner = arc(c, r0, a0, a1);
            inner.reverse();
            p.extend(inner);
        }
        self.fill(color, p);
    }

    /// Strokes a polyline.
    pub fn line(&mut self, color: Color, width: f32, points: Vec<(f32, f32)>) {
        if points.len() >= 2 {
            // A glowing design lights every mark stroke (not hairlines) with soft layers under
            // it, like the gpui charts.
            if width > 1.0 && self.t.effects.glow_enabled() {
                let r = self.t.effects.glow_radius();
                let n = (r / 2.0).ceil().clamp(2.0, 8.0) as usize;
                for k in (1..=n).rev() {
                    self.lines.push(Line {
                        color: color.with_alpha(f32::from(color.a) / 255.0 * 0.6 / n as f32),
                        width: width + 2.0 * r * k as f32 / n as f32,
                        points: points.clone(),
                        dash: 0.0,
                    });
                }
            }
            self.lines.push(Line {
                color,
                width,
                points,
                dash: 0.0,
            });
        }
    }

    /// Strokes a dashed polyline.
    pub fn dashed(&mut self, color: Color, width: f32, dash: f32, points: Vec<(f32, f32)>) {
        if points.len() >= 2 {
            if dash >= 4.0 && width > 1.0 {
                // The glow under a dashed mark is a solid soft stroke.
                let glow = self.lines.len();
                self.line(color, width, points.clone());
                let lit = self.lines.split_off(glow);
                let keep = lit.len().saturating_sub(1);
                self.lines.extend(lit.into_iter().take(keep));
            }
            self.lines.push(Line {
                color,
                width,
                points,
                dash,
            });
        }
    }

    /// A closed gridline loop (a radar ring), solid or dashed as the design's chart style says.
    pub fn grid_loop(&mut self, mut points: Vec<(f32, f32)>) {
        if let Some(&first) = points.first() {
            points.push(first);
        }
        let st = self.t.chart_style();
        let g = self.grid_color();
        if st.grid_dashed {
            self.dashed(g, st.grid_width, (st.grid_width * 4.0).max(4.0), points);
        } else {
            self.line(g, 1.0, points);
        }
    }

    /// Strokes a closed outline.
    pub fn outline(&mut self, color: Color, width: f32, mut points: Vec<(f32, f32)>) {
        if let Some(&first) = points.first() {
            points.push(first);
        }
        self.line(color, width, points);
    }

    /// A dot: a short fat round-capped stroke of diameter `d`.
    pub fn dot(&mut self, color: Color, (x, y): (f32, f32), d: f32) {
        self.lines.push(Line {
            color,
            width: d,
            points: vec![(x - 0.3, y), (x + 0.3, y)],
            dash: 0.0,
        });
    }

    /// Writes text.
    pub fn text(
        &mut self,
        s: impl Into<String>,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
        anchor: Anchor,
    ) {
        let text = s.into();
        if !text.is_empty() {
            self.texts.push(Label {
                text,
                x,
                y,
                size,
                color,
                anchor,
            });
        }
    }

    /// Small muted text.
    pub fn note(&mut self, s: impl Into<String>, x: f32, y: f32, anchor: Anchor) {
        let c = self.muted();
        let fs = self.fs();
        self.text(s, x, y, fs, c, anchor);
    }

    /// Horizontal gridlines at `ticks` over `lo..=hi`, with right-aligned value labels left of
    /// the area (the gpui y axis).
    pub fn y_axis(
        &mut self,
        a: Area,
        lo: f32,
        hi: f32,
        ticks: &[f32],
        fmt: &dyn Fn(f32) -> String,
    ) {
        let g = self.grid_color();
        for &v in ticks {
            let y = a.vy(v, lo, hi);
            let st = self.t.chart_style();
            let (gw, pts) = (st.grid_width, vec![(a.x, y), (a.right(), y)]);
            if st.grid_dashed {
                self.dashed(g, gw, (gw * 4.0).max(4.0), pts);
            } else {
                self.line(g, 1.0, pts);
            }
            self.note(fmt(v), a.x - 8.0, y, Anchor::End);
        }
    }

    /// [`Self::y_axis`] with nice ticks for `lo..=hi`; returns the rounded range.
    pub fn nice_y(&mut self, a: Area, lo: f32, hi: f32, fmt: &dyn Fn(f32) -> String) -> (f32, f32) {
        let ticks = nice_ticks(lo, hi, 4);
        let (l, h) = (ticks[0], ticks[ticks.len() - 1]);
        self.y_axis(a, l, h, &ticks, fmt);
        (l, h)
    }

    /// Category labels centred under `n` slots of the area.
    pub fn x_labels(&mut self, a: Area, labels: &[&str]) {
        for (i, l) in labels.iter().enumerate() {
            self.note(
                *l,
                a.slot(i, labels.len()),
                a.bottom() + 14.0,
                Anchor::Middle,
            );
        }
    }

    /// Labels under points spread edge to edge (first at the left edge, last at the right).
    pub fn x_ticks(&mut self, a: Area, labels: &[&str]) {
        let n = labels.len().max(2) - 1;
        for (i, l) in labels.iter().enumerate() {
            self.note(
                *l,
                a.fx(i as f32 / n as f32),
                a.bottom() + 14.0,
                Anchor::Middle,
            );
        }
    }

    /// A row of colour swatches and names starting at `x`, centred on `y`.
    pub fn legend(&mut self, items: &[(&str, Color)], x: f32, y: f32) {
        let mut x = x;
        for (name, c) in items {
            self.rect(*c, x, y - 4.5, 9.0, 9.0);
            self.note(*name, x + 15.0, y, Anchor::Start);
            x += 15.0 + name.chars().count() as f32 * 6.0 + 16.0;
        }
    }

    /// A small label chip: text on a filled rounded box (as gpui's annotations).
    pub fn chip(&mut self, s: &str, x: f32, y: f32) {
        self.chip_ink(s, x, y, self.t.palette.text);
    }

    /// [`Self::chip`] with the label in `ink`.
    pub fn chip_ink(&mut self, s: &str, x: f32, y: f32, ink: Color) {
        let w = s.chars().count() as f32 * 6.2 + 12.0;
        let bg = self.t.palette.surface_raised.with_alpha(0.9);
        self.rect(bg, x, y - 8.0, w, 16.0);
        let c = ink;
        let fs = self.fs();
        self.text(s, x + 6.0, y, fs, c, Anchor::Start);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooth_keeps_the_ends_and_adds_points() {
        let p = [(0.0, 0.0), (10.0, 5.0), (20.0, 0.0), (30.0, 8.0)];
        let s = smooth(&p);
        assert_eq!(s.first(), p.first());
        assert_eq!(s.last(), p.last());
        assert!(s.len() > p.len() * 4);
    }

    #[test]
    fn an_area_maps_values_top_down() {
        let a = Area::new(10.0, 10.0, 100.0, 50.0);
        assert_eq!(a.vy(0.0, 0.0, 10.0), 60.0);
        assert_eq!(a.vy(10.0, 0.0, 10.0), 10.0);
        assert_eq!(a.slot(0, 2), 35.0);
    }

    #[test]
    fn wave_stays_in_range() {
        for k in 0..6 {
            for i in 0..200 {
                assert!(wave(k, i).abs() <= 1.01);
            }
        }
    }
}
