//! [`Sparkline`].

use crate::gpui::common::*;
use dodai_core::Color;
use dodai_gpui::paint::scale_alpha;
use dodai_gpui::panel::DodaiTooltip;
use dodai_gpui::{hsla, theme_of};
use gpui::{
    canvas, div, px, relative, App, Bounds, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
};

// ─────────────────────────────── Sparkline ───────────────────────────────

/// Tiny inline line, no axes.
#[derive(IntoElement)]
pub struct Sparkline {
    live: Option<dodai_gpui::live::Live>,
    follow: dodai_gpui::follow::Follow,
    glow: ChartGlow,
    style: SparkStyle,
    guide: Option<SparkGuide>,
    values: Vec<f32>,
    labels: Vec<SharedString>,
    hover_id: SharedString,
    w: f32,
    fluid: bool,
    h: f32,
    color: Option<Color>,
    area: bool,
    marker: Marker,
    all_points: bool,
    smooth: usize,
}

/// How a [`Sparkline`] draws its values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SparkStyle {
    /// Polyline (default).
    #[default]
    Line,
    /// Staircase: the value holds until the next sample.
    Step,
    /// One column per value.
    Bars,
    /// Points only, no connecting line.
    Dots,
    /// Up / down ticks around the mean: above it wins, below it loses.
    WinLoss,
}

/// A faint dashed reference line across a [`Sparkline`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SparkGuide {
    /// At the mean of the values shown.
    Mean,
    /// At the highest value shown (a live peak).
    Peak,
    /// At a fixed value, e.g. a target or limit (kept inside the box).
    At(f32),
}

impl SparkGuide {
    /// The value the line marks for `vals`, if it can be placed.
    fn level(self, vals: &[f32]) -> Option<f32> {
        let v = match self {
            Self::Mean if !vals.is_empty() => vals.iter().sum::<f32>() / vals.len() as f32,
            Self::Peak => vals.iter().copied().fold(f32::NAN, f32::max),
            Self::At(v) => v,
            Self::Mean => return None,
        };
        v.is_finite().then_some(v)
    }
}

/// Height fraction (0 = bottom, 1 = top) of `v` in a [`SparkStyle::Bars`] column scaled over
/// `lo..hi`: every column keeps a sliver so the smallest still shows. Pure.
fn column_frac(v: f32, lo: f32, hi: f32) -> f32 {
    0.12 + 0.88 * norm(v, lo, hi)
}

/// Column rectangles `(x0, y0, x1, y1)` for [`SparkStyle::Bars`] /
/// [`SparkStyle::WinLoss`] in a `w`×`h` box (y down). Pure.
pub fn spark_columns(vals: &[f32], w: f32, h: f32, win_loss: bool) -> Vec<(f32, f32, f32, f32)> {
    let n = vals.len();
    if n == 0 {
        return Vec::new();
    }
    let gap = if n > 1 {
        (w / n as f32 * 0.25).min(3.0)
    } else {
        0.0
    };
    let bw = ((w - gap * (n - 1) as f32) / n as f32).max(1.0);
    let (lo, hi) = crate::extent(vals.iter().copied()).unwrap_or((0.0, 0.0));
    let mean = vals.iter().sum::<f32>() / n as f32;
    vals.iter()
        .enumerate()
        .map(|(i, v)| {
            let x0 = i as f32 * (bw + gap);
            if win_loss {
                let half = h / 2.0;
                if *v >= mean {
                    (x0, 1.0, x0 + bw, half - 0.5)
                } else {
                    (x0, half + 0.5, x0 + bw, h - 1.0)
                }
            } else {
                let frac = column_frac(*v, lo, hi);
                (x0, h - frac * h, x0 + bw, h)
            }
        })
        .collect()
}

impl Sparkline {
    /// The glow ("shadow") under the lines: the theme's own, none, or a radius.
    pub fn glow(mut self, g: ChartGlow) -> Self {
        self.glow = g;
        self
    }
    /// Drawing style (default [`SparkStyle::Line`]).
    pub fn style(mut self, s: SparkStyle) -> Self {
        self.style = s;
        self
    }
    /// Faint dashed reference line at the mean, the peak or a fixed value.
    pub fn guide(mut self, g: SparkGuide) -> Self {
        self.guide = Some(g);
        self
    }
    /// Stretch to the available width instead of the fixed `w`.
    pub fn fluid(mut self, f: bool) -> Self {
        self.fluid = f;
        self
    }
}

impl Sparkline {
    dodai_gpui::follow_api!();
    /// Draws a live window of samples instead of fixed values, sliding left between samples.
    pub fn live(mut self, window: &dodai_gpui::live::Live) -> Self {
        self.values = window.values();
        self.live = Some(window.clone());
        self
    }
    /// Create a new [`Sparkline`].
    #[track_caller]
    pub fn new(values: impl IntoIterator<Item = f32>) -> Self {
        Self {
            live: None,
            follow: dodai_gpui::follow::Follow::here(),
            glow: ChartGlow::Theme,
            style: SparkStyle::Line,
            guide: None,
            values: values.into_iter().collect(),
            labels: Vec::new(),
            hover_id: format!("spark:{}", std::panic::Location::caller()).into(),
            w: 96.0,
            fluid: false,
            h: 28.0,
            color: None,
            area: true,
            marker: Marker::Dot,
            all_points: false,
            smooth: 0,
        }
    }
    /// One label per value (a date, a time of day): hovering a point then shows its label, its
    /// value and the change from the point before it.
    pub fn labels(mut self, l: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.labels = l.into_iter().map(Into::into).collect();
        self
    }
    /// Identity of the hover areas, needed when several sparklines are built from one line of code.
    pub fn hover_id(mut self, id: impl Into<SharedString>) -> Self {
        self.hover_id = id.into();
        self
    }
    /// Shape at the line's tip (default `Dot`; `Marker::None` to hide).
    pub fn marker(mut self, m: Marker) -> Self {
        self.marker = m;
        self
    }
    /// Draw the marker on every point instead of only the last.
    pub fn all_points(mut self, a: bool) -> Self {
        self.all_points = a;
        self
    }
    /// Width and height in px.
    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.w = w;
        self.h = h;
        self
    }
    /// Colour (default: the theme's).
    pub fn color(mut self, c: Color) -> Self {
        self.color = Some(c);
        self
    }
    /// Round the line with `n` interpolated points per segment (0 = straight).
    pub fn smooth(mut self, n: usize) -> Self {
        self.smooth = n;
        self
    }
    /// Fill the area under the line.
    pub fn area(mut self, a: bool) -> Self {
        self.area = a;
        self
    }
}

impl RenderOnce for Sparkline {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(l) = &self.live {
            self.values = l.values();
            dodai_gpui::follow::next_frame(window);
        } else {
            self.values = dodai_gpui::follow::follow_all(window, cx, &self.follow, &self.values);
        }
        let motion = dodai_gpui::motion::current(cx);
        let scroll = self.live.as_ref().map(dodai_gpui::live::Live::scroll);
        dodai_gpui::motion::entry(self.build(cx, scroll), "Sparkline", motion)
    }
}

impl Sparkline {
    fn build(self, cx: &mut App, scroll: Option<f32>) -> impl IntoElement {
        let t = theme_of(cx);
        let c = hsla(self.color.unwrap_or(t.palette.primary));
        let glow = self.glow.resolve(&t).map(|r| r.min(4.0));
        let (vals, area, marker, all_points) =
            (self.values, self.area, self.marker, self.all_points);
        let (style, guide, smooth) = (self.style, self.guide, self.smooth);
        let up = hsla(t.palette.success);
        let down = hsla(t.palette.danger);
        let (lo, hi) = crate::extent(vals.iter().copied()).unwrap_or((0.0, 0.0));
        let fluid = self.fluid;
        let (labels, id) = (self.labels, self.hover_id);
        let hover = scroll.is_none() && labels.len() == vals.len() && vals.len() > 1;
        let tips: Vec<SharedString> = if hover {
            (0..vals.len())
                .map(|i| spark_tip(&vals, &labels, i).into())
                .collect()
        } else {
            Vec::new()
        };
        // A point sits on its own x for lines, in the middle of its column for bars.
        let on_columns = matches!(style, SparkStyle::Bars | SparkStyle::WinLoss);
        let base = div().relative();
        let base = if fluid {
            base.w_full()
        } else {
            base.w(px(self.w))
        };
        let mut root = base.h(px(self.h));
        if hover {
            let m = vals.len() as f32;
            let (left, width) = if on_columns {
                (0.0, 1.0)
            } else {
                (-0.5 / (m - 1.0), m / (m - 1.0))
            };
            let mut hit = div()
                .absolute()
                .top_0()
                .h_full()
                .left(relative(left))
                .w(relative(width))
                .flex();
            for (i, tip) in tips.into_iter().enumerate() {
                hit = hit.child(
                    div()
                        .id((id.clone(), i))
                        .flex_1()
                        .h_full()
                        .tooltip(DodaiTooltip::text(tip)),
                );
            }
            root = root.child(hit);
        }
        root.child(
            canvas(
                |_, _, _| (),
                move |b: Bounds<Pixels>, _, w, _| {
                    let (bw, bh): (f32, f32) = (b.size.width.into(), b.size.height.into());
                    let m = vals.len();
                    if m < 2 {
                        return;
                    }
                    let pad = 2.0;
                    let p: Vec<(f32, f32)> = vals
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            (
                                (i as f32 - scroll.unwrap_or(0.0)) / (m - 1) as f32 * bw,
                                pad + (1.0 - norm(*v, lo, hi)) * (bh - 2.0 * pad),
                            )
                        })
                        .collect();
                    let bars = matches!(style, SparkStyle::Bars | SparkStyle::WinLoss);
                    if let Some(v) = guide.and_then(|g| g.level(&vals)) {
                        let y = if bars {
                            bh - column_frac(v, lo, hi) * bh
                        } else {
                            pad + (1.0 - norm(v, lo, hi)) * (bh - 2.0 * pad)
                        }
                        .clamp(0.5, (bh - 0.5).max(0.5));
                        let mut x = 0.0;
                        while x < bw {
                            stroke(
                                w,
                                b.origin,
                                &[(x, y), ((x + 3.0).min(bw), y)],
                                1.0,
                                scale_alpha(c, 0.4),
                                false,
                            );
                            x += 6.0;
                        }
                    }
                    match style {
                        SparkStyle::Bars | SparkStyle::WinLoss => {
                            let win = style == SparkStyle::WinLoss;
                            let mean = vals.iter().sum::<f32>() / m as f32;
                            let cols = spark_columns(&vals, bw, bh, win);
                            // A live window slides left by a column pitch between samples.
                            let pitch = cols.get(1).map_or(0.0, |c| c.0 - cols[0].0);
                            let dx = -scroll.unwrap_or(0.0) * pitch;
                            for (i, (x0, y0, x1, y1)) in cols.into_iter().enumerate() {
                                let (x0, x1) = ((x0 + dx).max(0.0), x1 + dx);
                                if x1 <= x0 {
                                    continue;
                                }
                                let col = if win && vals[i] < mean {
                                    down
                                } else if win {
                                    up
                                } else {
                                    c
                                };
                                fill(w, b.origin, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], col);
                            }
                            return;
                        }
                        SparkStyle::Dots => {
                            for &(x, y) in &p {
                                let x = x.clamp(3.0, (bw - 3.0).max(3.0));
                                fill(w, b.origin, &marker_points(marker, x, y, 2.6), c);
                            }
                            return;
                        }
                        SparkStyle::Step => {
                            let sp = step_points(&p);
                            if area {
                                let mut poly = sp.clone();
                                poly.push((bw, bh));
                                poly.push((0.0, bh));
                                fill(w, b.origin, &poly, scale_alpha(c, 0.16));
                            }
                            glow_stroke(w, b.origin, &sp, 1.5, c, glow);
                            return;
                        }
                        SparkStyle::Line => {}
                    }
                    let curve = if smooth > 0 {
                        smooth_points(&p, smooth)
                    } else {
                        p.clone()
                    };
                    w.with_content_mask(Some(gpui::ContentMask { bounds: b }), |w| {
                        if area {
                            let mut poly = curve.clone();
                            poly.push((curve.last().map_or(bw, |q| q.0), bh));
                            poly.push((curve.first().map_or(0.0, |q| q.0), bh));
                            fill(w, b.origin, &poly, scale_alpha(c, 0.16));
                        }
                        glow_stroke(w, b.origin, &curve, 1.5, c, glow);
                    });
                    let tips = if all_points { &p[..] } else { &p[m - 1..] };
                    for &(x, y) in tips {
                        let x = x.clamp(3.0, (bw - 3.0).max(3.0));
                        fill(w, b.origin, &marker_points(marker, x, y, 2.6), c);
                    }
                },
            )
            .size_full(),
        )
    }
}

/// The hover text of point `i`: its label, its value and the change from the point before it.
/// Pure.
pub fn spark_tip(vals: &[f32], labels: &[SharedString], i: usize) -> String {
    let label = labels.get(i).map_or("", |l| l.as_ref());
    let v = vals.get(i).copied().unwrap_or(0.0);
    let mut out = format!("{label}  {}", crate::fmt_num(v));
    if let Some(prev) = i.checked_sub(1).and_then(|p| vals.get(p)).copied() {
        let d = v - prev;
        let pct = if prev == 0.0 {
            String::new()
        } else {
            format!(" ({:+.1}%)", d / prev.abs() * 100.0)
        };
        let before = labels.get(i - 1).map_or("", |l| l.as_ref());
        out.push_str(&format!(
            "\nbefore  {}{}{}\nchange  {}{pct}",
            crate::fmt_num(prev),
            if before.is_empty() { "" } else { "  " },
            before,
            if d >= 0.0 {
                format!("+{}", crate::fmt_num(d))
            } else {
                crate::fmt_num(d)
            },
        ));
    }
    out
}

#[cfg(test)]
mod guide_tests {
    use super::*;

    #[test]
    fn a_guide_marks_the_mean_the_peak_or_a_value() {
        let v = [1.0, 5.0, 3.0];
        assert_eq!(SparkGuide::Mean.level(&v), Some(3.0));
        assert_eq!(SparkGuide::Peak.level(&v), Some(5.0));
        assert_eq!(SparkGuide::At(4.0).level(&v), Some(4.0));
        assert_eq!(SparkGuide::Mean.level(&[]), None);
        assert_eq!(SparkGuide::Peak.level(&[]), None);
        assert_eq!(SparkGuide::At(f32::NAN).level(&v), None);
    }

    #[test]
    fn a_tip_names_the_point_and_its_change() {
        let l: Vec<SharedString> = vec!["Mon".into(), "Tue".into()];
        let t = spark_tip(&[100.0, 110.0], &l, 1);
        assert!(t.starts_with("Tue"), "{t}");
        assert!(t.contains("before  100  Mon"), "{t}");
        assert!(t.contains("+10") && t.contains("+10.0%"), "{t}");
        assert_eq!(spark_tip(&[100.0, 110.0], &l, 0), "Mon  100");
    }

    #[test]
    fn the_peak_guide_sits_on_the_tallest_column() {
        let v = [1.0, 5.0, 3.0];
        let cols = spark_columns(&v, 90.0, 40.0, false);
        let top = cols.iter().map(|c| c.1).fold(f32::MAX, f32::min);
        let y = 40.0 - column_frac(5.0, 1.0, 5.0) * 40.0;
        assert!((top - y).abs() < 1e-4, "{top} vs {y}");
    }
}
