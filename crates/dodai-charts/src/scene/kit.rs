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

/// Half the gap, in px, that a slice of `theta` radians sets in from each of its edges: none for a
/// whole turn, which has no neighbour to gap from.
fn half_gap(theta: f32, gap: f32) -> f32 {
    if theta >= TAU - 1e-4 {
        0.0
    } else {
        gap.max(0.0) / 2.0
    }
}

/// The outer span of a slice from `a0` to `a1` (radians) at radius `r`, with both edges set in by
/// `gap / 2` as gpui trims them. `None` when the gap takes the slice (narrower than the gap at the
/// rim, or no radius to hold it). Pure.
pub fn gap_span(r: f32, a0: f32, a1: f32, gap: f32) -> Option<(f32, f32)> {
    let theta = a1 - a0;
    if !(theta > 0.0 && r > 0.0) {
        return None;
    }
    let half = half_gap(theta, gap);
    if half >= r {
        return None;
    }
    let (ao, zo) = (a0 + (half / r).asin(), a1 - (half / r).asin());
    (zo > ao).then_some((ao, zo))
}

/// A pie slice (or a ring segment when `r_in > 0`) from `a0` to `a1` (radians, as `arc`), with a
/// straight gap of `gap` px to its neighbours, drawn as gpui's `PieChart` does: every edge is set
/// in by `gap / 2` from its radial line, so the gap has parallel sides and the same width at every
/// radius. A slice narrower than its gap at the rim returns `None`. A reflex slice whose neighbours
/// are all narrower than the gap at the rim has no apex inside the circle: its gap closes, as those
/// neighbours do. Pure.
pub fn gap_slice(
    c: (f32, f32),
    r_in: f32,
    r: f32,
    a0: f32,
    a1: f32,
    gap: f32,
) -> Option<Vec<(f32, f32)>> {
    let theta = a1 - a0;
    let (ao, zo) = gap_span(r, a0, a1, gap)?;
    let half = half_gap(theta, gap);
    let mid = (a0 + a1) / 2.0;
    // The offset edges meet on the bisector, `half / sin(θ/2)` from the centre.
    let apex = if half > 0.0 {
        half / (theta / 2.0).sin()
    } else {
        0.0
    };
    if theta > std::f32::consts::PI && apex >= r {
        // The neighbours are gone, so there is no gap: a plain sector.
        let mut p = arc(c, r, a0, a1);
        if r_in > 0.0 {
            let mut inner = arc(c, r_in, a0, a1);
            inner.reverse();
            p.extend(inner);
        } else {
            p.push(c);
        }
        return Some(p);
    }
    let mut p = arc(c, r, ao, zo);
    if r_in > half {
        // Only a hole wider than the gap's offset is cut; the edges then end on the inner circle.
        let (ai, zi) = (a0 + (half / r_in).asin(), a1 - (half / r_in).asin());
        if zi > ai {
            let mut inner = arc(c, r_in, ai, zi);
            inner.reverse();
            p.extend(inner);
            return Some(p);
        }
    }
    // No hole to cut: the edges meet at the apex (inside the circle, outside any hole).
    p.push((c.0 + apex * mid.cos(), c.1 + apex * mid.sin()));
    Some(p)
}

/// gpui's Segmented ring (`pie.rs`, `segmented_slice`): a slice's gapped outer span, cut into
/// cells, each set in by a gap of angle, so the cell gaps stay the same angle at every radius. A
/// hard look (`soft` false) has 36 cells to the turn with a 0.004-turn gap; a soft one (the look
/// with `soft_elevation`, as gpui reads it) has 16 with 0.012. Each cell is a ring piece from `r_in`
/// to `r`; `r_in` is expected to be above zero. Pure.
pub fn segment_cells(
    c: (f32, f32),
    r_in: f32,
    r: f32,
    a0: f32,
    a1: f32,
    gap: f32,
    soft: bool,
) -> Vec<Vec<(f32, f32)>> {
    let (cells_per_turn, cell_gap_turns) = if soft { (16.0, 0.012) } else { (36.0, 0.004) };
    let Some((ao, zo)) = gap_span(r, a0, a1, gap) else {
        return Vec::new();
    };
    let n = (((zo - ao) / TAU * cells_per_turn).ceil() as usize).max(1);
    let step = (zo - ao) / n as f32;
    let g = cell_gap_turns * TAU;
    (0..n)
        .filter_map(|k| {
            let c0 = ao + step * k as f32 + g / 2.0;
            let c1 = ao + step * (k + 1) as f32 - g / 2.0;
            (c1 > c0).then(|| {
                let mut p = arc(c, r, c0, c1);
                let mut inner = arc(c, r_in, c0, c1);
                inner.reverse();
                p.extend(inner);
                p
            })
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

    /// Fills a pie slice with a straight gap of `gap` px (see [`gap_slice`]). `radii` is the inner
    /// and outer radius (inner `0` for a pie), `span` the start and end angle.
    pub fn gap_wedge(
        &mut self,
        color: Color,
        c: (f32, f32),
        radii: (f32, f32),
        span: (f32, f32),
        gap: f32,
    ) {
        if let Some(p) = gap_slice(c, radii.0, radii.1, span.0, span.1, gap) {
            self.fill(color, p);
        }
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

    /// The points of `p` (an outline) contain `q`: ray casting, even-odd.
    fn outline_contains(p: &[(f32, f32)], q: (f32, f32)) -> bool {
        let mut inside = false;
        let mut j = p.len().saturating_sub(1);
        for i in 0..p.len() {
            let ((xi, yi), (xj, yj)) = (p[i], p[j]);
            if (yi > q.1) != (yj > q.1) && q.0 < (xj - xi) * (q.1 - yi) / (yj - yi) + xi {
                inside = !inside;
            }
            j = i;
        }
        inside
    }

    /// Whether `q` belongs to the slice as defined, not as built: inside the rings, and on the
    /// slice side of both edges, each set in by `gap / 2` (both sides for a slice up to half a
    /// turn, either side past it).
    fn in_slice(
        q: (f32, f32),
        c: (f32, f32),
        r_in: f32,
        r: f32,
        a0: f32,
        a1: f32,
        gap: f32,
    ) -> bool {
        let d = (q.0 - c.0, q.1 - c.1);
        let rho = d.0.hypot(d.1);
        if rho > r || rho < r_in {
            return false;
        }
        let cross = |u: (f32, f32), v: (f32, f32)| u.0 * v.1 - u.1 * v.0;
        let half = gap / 2.0;
        let on_a = cross((a0.cos(), a0.sin()), d) >= half;
        let on_z = cross(d, (a1.cos(), a1.sin())) >= half;
        if a1 - a0 <= std::f32::consts::PI {
            on_a && on_z
        } else {
            on_a || on_z
        }
    }

    /// Share of the grid points (0.75 px) inside the outer circle where the built outline and the
    /// definition disagree, and how many points the definition covers.
    fn disagreement(c: (f32, f32), r_in: f32, r: f32, a0: f32, a1: f32, gap: f32) -> (f32, usize) {
        let poly = gap_slice(c, r_in, r, a0, a1, gap).unwrap_or_default();
        let (mut bad, mut inside, mut total) = (0usize, 0usize, 0usize);
        let n = (2.0 * r / 0.75) as i32;
        for ix in 0..=n {
            for iy in 0..=n {
                let q = (c.0 - r + ix as f32 * 0.75, c.1 - r + iy as f32 * 0.75);
                let want = in_slice(q, c, r_in, r, a0, a1, gap);
                total += 1;
                inside += usize::from(want);
                if want != outline_contains(&poly, q) {
                    bad += 1;
                }
            }
        }
        (bad as f32 / total as f32, inside)
    }

    /// The built outline matches the definition of a gapped slice: convex and reflex, pie and
    /// ring, zero and narrow gaps. The comparison is on grid samples, so the tolerance covers the
    /// samples that fall within a chord of an arc.
    #[test]
    fn gapped_slices_match_their_definition() {
        let c = (100.0, 100.0);
        let pi = std::f32::consts::PI;
        // (inner radius, outer radius, start, end, gap px)
        let cases = [
            (0.0, 72.0, -pi / 2.0, -pi / 2.0 + 0.3 * TAU, 2.0),
            (0.0, 72.0, -pi / 2.0, -pi / 2.0 + 0.6 * TAU, 2.0),
            (45.0, 72.0, -pi / 2.0, -pi / 2.0 + 0.25 * TAU, 2.0),
            (45.0, 72.0, -pi / 2.0, -pi / 2.0 + 0.75 * TAU, 6.0),
            (0.0, 72.0, 0.1, 0.1 + 8f32.to_radians(), 6.0),
            (30.0, 72.0, 0.1, 0.1 + 4f32.to_radians(), 2.0),
            (0.0, 72.0, 0.0, 0.4 * TAU, 0.0),
            (30.0, 72.0, 0.0, 0.4 * TAU, 0.0),
        ];
        for (r_in, r, a0, a1, gap) in cases {
            let (bad, inside) = disagreement(c, r_in, r, a0, a1, gap);
            assert!(inside > 0, "the definition covers nothing for {a0}..{a1}");
            assert!(
                bad < 0.01,
                "{:.2}% of samples disagree for r_in {r_in}, angles {a0}..{a1}, gap {gap}",
                bad * 100.0
            );
        }
    }

    /// A slice narrower than its gap at the rim takes nothing; one a little wider shows.
    #[test]
    fn narrow_slices_vanish_only_when_the_gap_takes_them() {
        let c = (0.0, 0.0);
        let (r, gap) = (72.0_f32, 6.0_f32);
        // The offset at the rim, in radians, for each edge.
        let edge = (gap / 2.0 / r).asin();
        assert!(gap_slice(c, 0.0, r, 0.0, 1.8 * edge, gap).is_none());
        assert!(gap_slice(c, 0.0, r, 0.0, 2.5 * edge, gap).is_some());
        assert!(
            gap_slice(c, 0.0, r, 0.3, 0.3, gap).is_none(),
            "a zero slice"
        );
        assert!(
            gap_slice(c, 0.0, r, 0.3, 0.2, gap).is_none(),
            "a negative slice"
        );
    }

    /// A reflex slice whose neighbours are gone keeps inside its circle: no spike from the apex.
    #[test]
    fn a_reflex_slice_with_no_neighbours_stays_in_its_circle() {
        let c = (0.0, 0.0);
        let (r, gap) = (72.0_f32, 6.0_f32);
        let edge = (gap / 2.0 / r).asin();
        // The complement is narrower than the trimmed gap, so it vanishes.
        let whole = TAU - 0.5 * edge;
        let p = gap_slice(c, 0.0, r, 0.0, whole, gap).expect("a slice");
        for &(x, y) in &p {
            assert!(
                x.hypot(y) <= r + 1e-3,
                "a point {} out of the circle",
                x.hypot(y)
            );
        }
        let area: f32 = {
            let n = p.len();
            (0..n)
                .map(|i| {
                    let (a, b) = (p[i], p[(i + 1) % n]);
                    a.0 * b.1 - b.0 * a.1
                })
                .sum::<f32>()
                .abs()
                / 2.0
        };
        assert!(area > 0.99 * std::f32::consts::PI * r * r, "area {area}");
    }

    /// The angle of `p` seen from `c`, in radians.
    fn angle_of(c: (f32, f32), p: (f32, f32)) -> f32 {
        (p.1 - c.1).atan2(p.0 - c.0)
    }

    /// gpui's Segmented cell rules by look, as `(soft, cells to the turn, cell gap in turns)`:
    /// hard 36 and 0.004, soft (`soft_elevation`) 16 and 0.012.
    const LOOKS: [(bool, f32, f32); 2] = [(false, 36.0, 0.004), (true, 16.0, 0.012)];

    /// A Segmented ring's cells are gpui's for either look: `cells to the turn` equal steps of the
    /// span from `gap_span`, with a cell gap of `gap turns` between neighbours. Measured on the
    /// outlines, the first cell starts half a cell gap inside the span, and each cell ends where
    /// the next one starts less that gap.
    #[test]
    fn segment_cells_are_gpui_cells_with_angular_gaps() {
        let c = (100.0, 100.0);
        let (r_in, r, gap) = (40.0_f32, 72.0_f32, 2.0_f32);
        let (a0, a1) = (
            -std::f32::consts::FRAC_PI_2,
            -std::f32::consts::FRAC_PI_2 + 0.5 * TAU,
        );
        let (ao, zo) = gap_span(r, a0, a1, gap).expect("a slice");
        for (soft, per_turn, gap_turns) in LOOKS {
            let cells = segment_cells(c, r_in, r, a0, a1, gap, soft);
            let want = ((zo - ao) / TAU * per_turn).ceil() as usize;
            assert_eq!(cells.len(), want, "cells of the span (soft {soft})");
            let g = gap_turns * TAU;
            // The outer arc of each cell runs from its first to its middle point.
            let edges: Vec<(f32, f32)> = cells
                .iter()
                .map(|p| {
                    let outer = &p[..p.len() / 2];
                    (angle_of(c, outer[0]), angle_of(c, outer[outer.len() - 1]))
                })
                .collect();
            let eps = 1e-3;
            assert!(
                (edges[0].0 - (ao + g / 2.0)).abs() < eps,
                "first cell starts {} (soft {soft})",
                edges[0].0
            );
            for pair in edges.windows(2) {
                assert!(
                    (pair[1].0 - pair[0].1 - g).abs() < eps,
                    "cell gap {} rad, want {g} (soft {soft})",
                    pair[1].0 - pair[0].1
                );
            }
            let last = edges[edges.len() - 1].1;
            assert!(
                (last - (zo - g / 2.0)).abs() < eps,
                "last cell ends {last} (soft {soft})"
            );
        }
    }

    /// The soft look cuts the same span into fewer, wider cells than the hard one.
    #[test]
    fn soft_segments_are_fewer_and_wider() {
        let c = (0.0_f32, 0.0_f32);
        let (r_in, r, gap) = (40.0_f32, 72.0_f32, 2.0_f32);
        let hard = segment_cells(c, r_in, r, 0.0, 0.5 * TAU, gap, false);
        let soft = segment_cells(c, r_in, r, 0.0, 0.5 * TAU, gap, true);
        assert!(
            soft.len() < hard.len(),
            "soft {} vs hard {}",
            soft.len(),
            hard.len()
        );
        // Each cell's outer arc spans the cell's step less its gap.
        let width = |p: &Vec<(f32, f32)>| {
            let outer = &p[..p.len() / 2];
            (angle_of(c, outer[outer.len() - 1]) - angle_of(c, outer[0])).rem_euclid(TAU)
        };
        assert!(width(&soft[0]) > width(&hard[0]));
    }

    /// A segmented slice whose cells would be no wider than the cell gap has no cells.
    #[test]
    fn narrow_segmented_slices_vanish_only_when_the_gap_takes_them() {
        let c = (0.0_f32, 0.0_f32);
        let (r_in, r, gap) = (40.0_f32, 72.0_f32, 2.0_f32);
        let edge = (gap / 2.0 / r).asin();
        for (soft, _, gap_turns) in LOOKS {
            // A cell is drawn only where its step is wider than the cell gap, as gpui does.
            let cell_gap = gap_turns * TAU;
            let thin = 2.0 * edge + 0.5 * cell_gap;
            let wide = 2.0 * edge + 2.0 * cell_gap;
            assert!(segment_cells(c, r_in, r, 0.0, thin, gap, soft).is_empty());
            assert!(!segment_cells(c, r_in, r, 0.0, wide, gap, soft).is_empty());
        }
    }

    /// A partial arc's cells stay inside its gapped span, for either look: none reaches past the
    /// arc's ends.
    #[test]
    fn partial_arc_cells_stay_inside_the_arc() {
        let c = (0.0_f32, 0.0_f32);
        let (r_in, r, gap) = (40.0_f32, 72.0_f32, 2.0_f32);
        // Three-quarter of a turn from the lower left (turn 0.625), like the donut tile.
        let a0 = TAU * (0.625 - 0.25);
        let a1 = a0 + TAU * 0.75;
        let edge = (gap / 2.0 / r).asin();
        for (soft, _, _) in LOOKS {
            let cells = segment_cells(c, r_in, r, a0, a1, gap, soft);
            assert!(!cells.is_empty(), "soft {soft}");
            for p in &cells {
                for &q in p {
                    let rel = (angle_of(c, q) - a0).rem_euclid(TAU);
                    assert!(
                        rel >= edge - 1e-3 && rel <= TAU * 0.75 - edge + 1e-3,
                        "a point at {rel} rad past the arc's {} (soft {soft})",
                        TAU * 0.75
                    );
                }
            }
        }
    }
}
