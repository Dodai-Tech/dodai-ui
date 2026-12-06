//! Chart builders (see `builders.rs` and `docs/NAMING.md`).

use crate::plot::{plot, PlotLine};
use crate::widgets::{
    text, ControlEvent, ControlKind, ControlPointer, Family, Ink, TextRole, UiText, UiTooltip,
};
use bevy::ecs::spawn::SpawnWith;
use bevy::prelude::*;

/// Point positions in px of a sparkline over `w`×`h` (y down). Lines run edge to edge; needles
/// sit in the middle of their column. Pure.
pub fn spark_points(vals: &[f32], w: f32, h: f32, needles: bool) -> Vec<Vec2> {
    let m = vals.len();
    if m == 0 {
        return Vec::new();
    }
    let pad = 2.0;
    let (lo, hi) = dodai_core::math::extent(vals.iter().copied()).unwrap_or((0.0, 0.0));
    vals.iter()
        .enumerate()
        .map(|(i, v)| {
            let x = if needles {
                (i as f32 + 0.5) * w / m as f32
            } else if m > 1 {
                i as f32 / (m - 1) as f32 * w
            } else {
                0.0
            };
            Vec2::new(
                x,
                pad + (1.0 - dodai_core::math::norm(*v, lo, hi)) * (h - 2.0 * pad),
            )
        })
        .collect()
}

/// The top edge `(x, y)` of each `step`-px column under the polyline `pts` (linear between
/// points), for an area fill. Pure.
pub fn area_columns(pts: &[Vec2], h: f32, step: f32) -> Vec<(f32, f32)> {
    let (Some(first), Some(last)) = (pts.first(), pts.last()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut x = first.x;
    while x < last.x {
        let k = pts.partition_point(|p| p.x <= x).clamp(1, pts.len() - 1);
        let (a, b) = (pts[k - 1], pts[k]);
        let t = if b.x > a.x {
            (x - a.x) / (b.x - a.x)
        } else {
            0.0
        };
        out.push((x, (a.y + (b.y - a.y) * t).min(h)));
        x += step;
    }
    out
}

/// The node for a `marker` centred on `at`: a dot, a square, or a diamond (also for a triangle).
fn marker_node(m: dodai_core::math::Marker, at: Vec2, color: Color) -> impl Bundle {
    use dodai_core::math::Marker;
    let r = 2.5;
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(at.x - r),
            top: Val::Px(at.y - r),
            width: Val::Px(2.0 * r),
            height: Val::Px(2.0 * r),
            border_radius: BorderRadius::all(if m == Marker::Dot {
                Val::Percent(50.0)
            } else {
                Val::ZERO
            }),
            ..default()
        },
        UiTransform::from_rotation(Rot2::degrees(
            if matches!(m, Marker::Diamond | Marker::Triangle) {
                45.0
            } else {
                0.0
            },
        )),
        BackgroundColor(color),
    )
}

/// A tiny line (or needles) of recent values; with `labels`, hovering a point shows its label,
/// its value and the change from the point before it.
pub struct Sparkline {
    values: Vec<f32>,
    labels: Vec<String>,
    width: f32,
    height: f32,
    needles: bool,
    color: Option<dodai_core::Color>,
    smooth: usize,
    area: bool,
    marker: dodai_core::math::Marker,
    all_points: bool,
    glow: Option<f32>,
    style: dodai_core::math::SparkStyle,
    guide: Option<dodai_core::math::SparkGuide>,
    fluid: bool,
    hover_id: Option<String>,
}

impl Sparkline {
    /// A new one. Content: values.
    pub fn new(values: impl IntoIterator<Item = f32>) -> Self {
        Self {
            values: values.into_iter().collect(),
            labels: Vec::new(),
            width: 96.0,
            height: 28.0,
            needles: false,
            color: None,
            smooth: 0,
            area: false,
            marker: dodai_core::math::Marker::Dot,
            all_points: false,
            glow: None,
            style: dodai_core::math::SparkStyle::Line,
            guide: None,
            fluid: false,
            hover_id: None,
        }
    }
    /// The glow under the line: a radius in px (the theme's own glow when not set).
    #[must_use]
    pub fn glow(mut self, radius: f32) -> Self {
        self.glow = Some(radius);
        self
    }
    /// Drawing style (default `SparkStyle::Line`).
    #[must_use]
    pub fn style(mut self, s: dodai_core::math::SparkStyle) -> Self {
        self.style = s;
        self
    }
    /// A faint dashed reference line at the mean, the peak or a fixed value.
    #[must_use]
    pub fn guide(mut self, g: dodai_core::math::SparkGuide) -> Self {
        self.guide = Some(g);
        self
    }
    /// Stretch to the available width instead of the fixed width.
    #[must_use]
    pub fn fluid(mut self, f: bool) -> Self {
        self.fluid = f;
        self
    }
    /// Identity of the hover areas (the entity's `Name`).
    #[must_use]
    pub fn hover_id(mut self, id: impl Into<String>) -> Self {
        self.hover_id = Some(id.into());
        self
    }
    /// One label per value (a date): enables the hover details.
    #[must_use]
    pub fn labels<S: Into<String>>(mut self, labels: impl IntoIterator<Item = S>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }
    /// One thin vertical line per value instead of the line.
    #[must_use]
    pub fn needles(mut self) -> Self {
        self.needles = true;
        self
    }
    /// Width and height in px.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
    /// Colour (default: the theme's primary).
    #[must_use]
    pub fn color(mut self, c: dodai_core::Color) -> Self {
        self.color = Some(c);
        self
    }
    /// Round the line with `n` interpolated points per segment (0 = straight).
    #[must_use]
    pub fn smooth(mut self, n: usize) -> Self {
        self.smooth = n;
        self
    }
    /// Fill the area under the line.
    #[must_use]
    pub fn area(mut self, a: bool) -> Self {
        self.area = a;
        self
    }
    /// Shape at the line's tip (default `Dot`; `Marker::None` to hide). A `Triangle` is drawn
    /// as a diamond: bevy UI has no triangle primitive.
    #[must_use]
    pub fn marker(mut self, m: dodai_core::math::Marker) -> Self {
        self.marker = m;
        self
    }
    /// Draw the marker on every point instead of only the last.
    #[must_use]
    pub fn all_points(mut self, a: bool) -> Self {
        self.all_points = a;
        self
    }
    /// The bundle to spawn, drawn in the theme's primary colour unless set.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        let colour = crate::theme::color(self.color.unwrap_or(theme.palette.primary));
        use dodai_core::math::SparkStyle;
        let needles = self.needles || self.style == SparkStyle::Needles;
        let raw = spark_points(&self.values, self.width, self.height, needles);
        let pts = if self.smooth > 0 && !needles {
            let t: Vec<(f32, f32)> = raw.iter().map(|p| (p.x, p.y)).collect();
            dodai_core::math::smooth_points(&t, self.smooth)
                .into_iter()
                .map(|(x, y)| Vec2::new(x, y))
                .collect()
        } else {
            raw.clone()
        };
        let pts = if self.style == SparkStyle::Step && !needles {
            let t: Vec<(f32, f32)> = pts.iter().map(|p| (p.x, p.y)).collect();
            dodai_core::math::step_points(&t)
                .into_iter()
                .map(|(x, y)| Vec2::new(x, y))
                .collect()
        } else {
            pts
        };
        let fill: Vec<(f32, f32)> = if self.area && !needles {
            area_columns(&pts, self.height, 2.0)
        } else {
            Vec::new()
        };
        let marks: Vec<Vec2> = match self.marker {
            dodai_core::math::Marker::None if self.style != SparkStyle::Dots => Vec::new(),
            _ if self.all_points || self.style == SparkStyle::Dots => raw.clone(),
            _ => raw.last().copied().into_iter().collect(),
        };
        let (marker, mark_col, height) = (self.marker, colour, self.height);
        let columns: Vec<(f32, f32, f32, f32)> =
            if matches!(self.style, SparkStyle::Bars | SparkStyle::WinLoss) {
                dodai_core::math::spark_columns(
                    &self.values,
                    self.width,
                    self.height,
                    self.style == SparkStyle::WinLoss,
                )
            } else {
                Vec::new()
            };
        let (lo, hi) = dodai_core::math::extent(self.values.iter().copied()).unwrap_or((0.0, 0.0));
        let mut lines: Vec<PlotLine> = Vec::new();
        if let Some(level) = self.guide.and_then(|g| g.level(&self.values)) {
            let y = 2.0
                + (1.0 - dodai_core::math::norm(level.clamp(lo, hi), lo, hi)) * (self.height - 4.0);
            let mut x = 0.0;
            while x < self.width {
                lines.push(PlotLine {
                    color: colour.with_alpha(0.4),
                    width: 1.0,
                    points: vec![Vec2::new(x, y), Vec2::new((x + 3.0).min(self.width), y)],
                });
                x += 6.0;
            }
        }
        if needles {
            lines.extend(pts.iter().map(|p| PlotLine {
                color: colour,
                width: 1.0,
                points: vec![*p, Vec2::new(p.x, self.height)],
            }));
        } else if columns.is_empty() && self.style != SparkStyle::Dots {
            let glow = self.glow.or_else(|| {
                theme
                    .effects
                    .glow_enabled()
                    .then(|| theme.effects.glow_radius())
            });
            if let Some(r) = glow.filter(|r| *r > 0.0) {
                lines.push(PlotLine {
                    color: colour.with_alpha(0.2),
                    width: 1.5 + r.min(6.0),
                    points: pts.clone(),
                });
            }
            lines.push(PlotLine {
                color: colour,
                width: 1.5,
                points: pts,
            });
        }
        let hover = self.labels.len() == self.values.len() && self.values.len() > 1;
        let tips: Vec<String> = if hover {
            (0..self.values.len())
                .map(|i| dodai_core::math::spark_tip(&self.values, &self.labels, i))
                .collect()
        } else {
            Vec::new()
        };
        let name = self.hover_id.clone().map(Name::new);
        (
            Node {
                width: if self.fluid {
                    Val::Percent(100.0)
                } else {
                    Val::Px(self.width)
                },
                height: Val::Px(self.height),
                flex_shrink: 0.0,
                ..default()
            },
            name.unwrap_or_default(),
            Children::spawn((
                Spawn(plot(self.width, self.height, lines)),
                Spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    Children::spawn(SpawnWith(move |layer: &mut ChildSpawner| {
                        for (x, y) in fill {
                            layer.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(x),
                                    top: Val::Px(y),
                                    width: Val::Px(2.0),
                                    height: Val::Px(height - y),
                                    ..default()
                                },
                                BackgroundColor(mark_col.with_alpha(0.18)),
                            ));
                        }
                        for (x0, y0, x1, y1) in columns {
                            layer.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(x0),
                                    top: Val::Px(y0),
                                    width: Val::Px(x1 - x0),
                                    height: Val::Px(y1 - y0),
                                    ..default()
                                },
                                BackgroundColor(mark_col.with_alpha(0.85)),
                            ));
                        }
                        for p in marks {
                            layer.spawn(marker_node(marker, p, mark_col));
                        }
                    })),
                )),
                Spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    Children::spawn(SpawnIter(tips.into_iter().map(|t| {
                        (
                            Node {
                                flex_grow: 1.0,
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            UiTooltip(t),
                        )
                    }))),
                )),
            )),
        )
    }
}

/// One headline number: its label, the value, the change since `previous` as a coloured chip and
/// an optional [`Sparkline`] of the `trend` underneath.
pub struct KpiTile {
    label: String,
    value: f32,
    previous: Option<f32>,
    trend: Vec<f32>,
    trend_labels: Vec<String>,
    lower_is_better: bool,
    format: Option<Box<dyn Fn(f32) -> String + Send + Sync>>,
}

impl KpiTile {
    /// A new one. Content: the label and the value.
    pub fn new(label: impl Into<String>, value: f32) -> Self {
        Self {
            label: label.into(),
            value,
            previous: None,
            trend: Vec::new(),
            trend_labels: Vec::new(),
            lower_is_better: false,
            format: None,
        }
    }
    /// The value last period; the tile shows the change from it.
    #[must_use]
    pub fn previous(mut self, v: f32) -> Self {
        self.previous = Some(v);
        self
    }
    /// Recent values, drawn as a sparkline under the number.
    #[must_use]
    pub fn trend(mut self, values: impl IntoIterator<Item = f32>) -> Self {
        self.trend = values.into_iter().collect();
        self
    }
    /// One label per trend value: hovering the trend shows the point and its change.
    #[must_use]
    pub fn trend_labels<S: Into<String>>(mut self, l: impl IntoIterator<Item = S>) -> Self {
        self.trend_labels = l.into_iter().map(Into::into).collect();
        self
    }
    /// A fall is good news (costs, errors, latency).
    #[must_use]
    pub fn lower_is_better(mut self, l: bool) -> Self {
        self.lower_is_better = l;
        self
    }
    /// Custom number formatter for the value.
    #[must_use]
    pub fn format(mut self, f: impl Fn(f32) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(Box::new(f));
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        let shown = self
            .format
            .as_ref()
            .map_or_else(|| dodai_core::math::fmt_num(self.value), |f| f(self.value));
        let change = dodai_core::math::kpi_change(self.value, self.previous, self.lower_is_better);
        let gap = theme.spacing.xs;
        let spark = (!self.trend.is_empty()).then(|| {
            Sparkline::new(self.trend.clone())
                .labels(self.trend_labels.clone())
                .size(160.0, 32.0)
                .bundle(theme)
        });
        (
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(gap),
                ..default()
            },
            Children::spawn(SpawnWith(move |tile: &mut ChildSpawner| {
                tile.spawn(text(self.label, TextRole::Muted));
                tile.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(gap * 2.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(text(shown, TextRole::Heading));
                    if let Some((d, good)) = change {
                        let tone = if d.abs() < 0.05 {
                            Ink::Muted
                        } else if good {
                            Ink::Tone(dodai_core::Tone::Success)
                        } else {
                            Ink::Tone(dodai_core::Tone::Danger)
                        };
                        row.spawn((
                            text(
                                dodai_core::math::kpi_chip(d),
                                TextRole::Styled {
                                    size: 12.0,
                                    family: Family::Body,
                                    ink: tone,
                                    upper: false,
                                },
                            ),
                            KpiChip,
                        ));
                    }
                });
                if let Some(s) = spark {
                    tile.spawn(s);
                }
            })),
        )
    }
}

/// Marks the change chip of a [`KpiTile`].
#[derive(Component)]
pub struct KpiChip;

/// Which slice of a [`PieChart`] a node belongs to; a press on it sends
/// [`ControlKind::Select`] from that node (spec event
/// `select`). The app owns the selection: read the index, then rebuild the chart with `selected`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiPieSlice(pub usize);

/// Centre, size (tangential × radial) and rotation of each thin spoke that together fill the
/// ring slice from turn `a0` to `a1` between radii `r_in` and `r_out` around `c`. Pure.
pub fn pie_spokes(c: Vec2, r_out: f32, r_in: f32, a0: f32, a1: f32) -> Vec<(Vec2, Vec2, f32)> {
    let n = (((a1 - a0) * 360.0 / 1.5).ceil() as usize).max(1);
    let step = (a1 - a0) / n as f32;
    let (rm, depth) = ((r_out + r_in) / 2.0, r_out - r_in);
    let wide = r_out * step * std::f32::consts::TAU + 1.0;
    (0..n)
        .map(|k| {
            let a = (a0 + (k as f32 + 0.5) * step) * std::f32::consts::TAU;
            (
                c + Vec2::new(rm * a.sin(), -rm * a.cos()),
                Vec2::new(wide, depth),
                a,
            )
        })
        .collect()
}

/// The `(from, to)` turn of each slice over the arc starting at `start` and covering `sweep`
/// turns, each pulled in by half of `gap` px (at radius `r`) per edge so a constant gap shows
/// between neighbours. One slice gets no gap. Pure.
pub fn pie_arcs(values: &[f32], start: f32, sweep: f32, gap: f32, r: f32) -> Vec<(f32, f32)> {
    let edge = if values.iter().filter(|v| **v > 0.0).count() > 1 && r > 0.0 {
        gap / 2.0 / (r * std::f32::consts::TAU)
    } else {
        0.0
    };
    dodai_core::math::pie_turns(values)
        .into_iter()
        .map(|(a, b)| {
            let (a, b) = (start + a * sweep, start + b * sweep);
            if b - a > 2.0 * edge {
                (a + edge, b - edge)
            } else {
                (a, a)
            }
        })
        .collect()
}

/// A pie, or with [`donut`](Self::donut) a ring, of `(name, value)` slices. Hovering a slice
/// shows its name, value and share; pressing one sends `select`; the `selected` slice is lit
/// and the rest dimmed.
pub struct PieChart {
    slices: Vec<(String, f32)>,
    size: f32,
    hole: f32,
    legend: bool,
    popup: bool,
    selected: Option<usize>,
    gap: f32,
    explode: f32,
    colors: Option<Vec<dodai_core::Color>>,
    start: f32,
    sweep: f32,
    selected_color: Option<dodai_core::Color>,
    center: Option<String>,
    rose: bool,
}

impl PieChart {
    /// A new one. Content: the slices.
    pub fn new<S: Into<String>>(slices: impl IntoIterator<Item = (S, f32)>) -> Self {
        Self {
            slices: slices.into_iter().map(|(n, v)| (n.into(), v)).collect(),
            size: 140.0,
            hole: 0.0,
            legend: false,
            popup: true,
            selected: None,
            gap: 2.0,
            explode: 0.0,
            colors: None,
            start: 0.0,
            sweep: 1.0,
            selected_color: None,
            center: None,
            rose: false,
        }
    }
    /// A donut with a hole of this fraction (0 to 0.95) of the radius.
    #[must_use]
    pub fn donut(mut self, hole: f32) -> Self {
        self.hole = hole.clamp(0.0, 0.95);
        self
    }
    /// Diameter in px.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    /// A key beside the disc.
    #[must_use]
    pub fn legend(mut self, on: bool) -> Self {
        self.legend = on;
        self
    }
    /// Shows (default) or hides the popup on hover.
    #[must_use]
    pub fn popup(mut self, on: bool) -> Self {
        self.popup = on;
        self
    }
    /// The selected slice (`None` = nothing): it stays lit, the others dim.
    #[must_use]
    pub fn selected(mut self, i: Option<usize>) -> Self {
        self.selected = i;
        self
    }
    /// Look of the slices (default `PieStyle::Solid`). `Segmented` and `Hud` are rings; `Rose`
    /// scales each radius by its value.
    #[must_use]
    pub fn style(mut self, style: dodai_core::math::PieStyle) -> Self {
        use dodai_core::math::PieStyle;
        match style {
            PieStyle::Segmented | PieStyle::Hud => {
                self.hole = self.hole.max(0.6);
                self.gap = self.gap.max(3.0);
            }
            PieStyle::Rose => self.rose = true,
            PieStyle::Solid => {}
        }
        self
    }
    /// Straight gap between slices in px (default 2, `0` = flush).
    #[must_use]
    pub fn gap(mut self, g: f32) -> Self {
        self.gap = g.max(0.0);
        self
    }
    /// Push every slice outward by `px` (an exploded pie), up to 10.
    #[must_use]
    pub fn explode(mut self, px: f32) -> Self {
        self.explode = px.clamp(0.0, 10.0);
        self
    }
    /// Slice colours (cycled) instead of the theme's series colours.
    #[must_use]
    pub fn colors(mut self, c: impl IntoIterator<Item = dodai_core::Color>) -> Self {
        self.colors = Some(c.into_iter().collect());
        self
    }
    /// Draw only `sweep` of a full turn (`0.5` = half donut), beginning at `start` turns
    /// clockwise from the top (`0.75` = from the left).
    #[must_use]
    pub fn arc(mut self, start: f32, sweep: f32) -> Self {
        self.start = start;
        self.sweep = sweep.clamp(0.05, 1.0);
        self
    }
    /// Outline colour of the selected slice (default: the theme's primary).
    #[must_use]
    pub fn selected_color(mut self, c: dodai_core::Color) -> Self {
        self.selected_color = Some(c);
        self
    }
    /// Text in the middle: the first line as the headline, further lines (after `\n`) as a
    /// caption.
    #[must_use]
    pub fn center(mut self, c: impl Into<String>) -> Self {
        self.center = Some(c.into());
        self
    }
    /// The bundle to spawn, in the theme's series colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        let pad = self.explode + 3.0;
        let r = self.size / 2.0 - 2.0 - self.explode;
        let c = Vec2::splat(self.size / 2.0 + pad);
        let values: Vec<f32> = self.slices.iter().map(|s| s.1).collect();
        let total: f32 = values.iter().map(|v| v.max(0.0)).sum();
        let turns = pie_arcs(&values, self.start, self.sweep, self.gap, r);
        let mut spokes = Vec::new();
        for (i, ((name, v), (a0, a1))) in self.slices.iter().zip(turns).enumerate() {
            if a1 <= a0 {
                continue;
            }
            let base = match &self.colors {
                Some(cs) if !cs.is_empty() => cs[i % cs.len()],
                _ => theme.palette.series_at(i),
            };
            let mut col = crate::theme::color(base);
            if self.selected.is_some_and(|s| s != i) {
                col = col.with_alpha(0.4);
            }
            let tip = self.popup.then(|| {
                UiTooltip(dodai_core::math::pie_tip(
                    name,
                    *v,
                    total,
                    Some(self.selected == Some(i)),
                ))
            });
            let mid = (a0 + a1) / 2.0 * std::f32::consts::TAU;
            let shift = Vec2::new(mid.sin(), -mid.cos()) * self.explode;
            let r = if self.rose {
                let top = values
                    .iter()
                    .copied()
                    .fold(f32::MIN, f32::max)
                    .max(f32::EPSILON);
                r * (v.max(0.0) / top).sqrt()
            } else {
                r
            };
            for (at, dims, rot) in pie_spokes(c + shift, r, r * self.hole, a0, a1) {
                spokes.push((i, col, at, dims, rot, tip.clone()));
            }
            if self.selected == Some(i) {
                let ink = crate::theme::color(self.selected_color.unwrap_or(theme.palette.primary));
                for (at, dims, rot) in pie_spokes(c + shift, r + 3.0, r + 0.5, a0, a1) {
                    spokes.push((i, ink, at, dims, rot, tip.clone()));
                }
            }
        }
        let legend: Vec<(Color, String)> = self
            .slices
            .iter()
            .enumerate()
            .map(|(i, (name, v))| {
                let pct = if total > 0.0 {
                    v.max(0.0) / total * 100.0
                } else {
                    0.0
                };
                (
                    crate::theme::color(theme.palette.series_at(i)),
                    format!("{name} · {}%", dodai_core::math::fmt_num(pct)),
                )
            })
            .collect();
        let (size, gap, show) = (self.size + 2.0 * pad, theme.spacing.lg, self.legend);
        let centre = self.center.clone();
        (
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(gap),
                ..default()
            },
            Children::spawn(SpawnWith(move |row: &mut ChildSpawner| {
                row.spawn(Node {
                    width: Val::Px(size),
                    height: Val::Px(size),
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|disc| {
                    if let Some(txt) = centre {
                        let (head, cap) = txt.split_once('\n').unwrap_or((&txt, ""));
                        disc.spawn(Node {
                            position_type: PositionType::Absolute,
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        })
                        .with_children(|mid| {
                            mid.spawn(text(head.to_string(), TextRole::Heading));
                            if !cap.is_empty() {
                                mid.spawn(text(cap.to_string(), TextRole::Muted));
                            }
                        });
                    }
                    for (i, col, at, dims, rot, tip) in spokes {
                        let mut e = disc.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(at.x - dims.x / 2.0),
                                top: Val::Px(at.y - dims.y / 2.0),
                                width: Val::Px(dims.x),
                                height: Val::Px(dims.y),
                                ..default()
                            },
                            UiTransform::from_rotation(Rot2::radians(rot)),
                            BackgroundColor(col),
                            UiPieSlice(i),
                            ControlPointer::default(),
                        ));
                        if let Some(t) = tip {
                            e.insert(t);
                        }
                    }
                });
                if show {
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(gap / 2.0),
                        ..default()
                    })
                    .with_children(|key| {
                        for (col, text) in legend {
                            key.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(gap / 2.0),
                                ..default()
                            })
                            .with_children(|line| {
                                line.spawn((
                                    Node {
                                        width: Val::Px(10.0),
                                        height: Val::Px(10.0),
                                        ..default()
                                    },
                                    BackgroundColor(col),
                                ));
                                line.spawn(UiText {
                                    raw: text,
                                    role: TextRole::Muted,
                                });
                            });
                        }
                    });
                }
            })),
        )
    }
}

/// Sends `select` when a pie slice is pressed.
type PiePress = (With<UiPieSlice>, Changed<ControlPointer>);

pub(crate) fn pie_select(
    pressed: Query<(Entity, &ControlPointer), PiePress>,
    mut out: MessageWriter<ControlEvent>,
) {
    for (entity, p) in &pressed {
        if *p == ControlPointer::Pressed {
            out.write(ControlEvent {
                entity,
                kind: ControlKind::Select,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_span_the_box_and_needles_sit_mid_column() {
        let l = spark_points(&[1.0, 2.0, 3.0], 90.0, 20.0, false);
        assert_eq!((l[0].x, l[2].x), (0.0, 90.0));
        let n = spark_points(&[1.0, 2.0, 3.0], 90.0, 20.0, true);
        assert_eq!(n[0].x, 15.0);
        assert!(n[2].y < n[0].y, "higher values sit higher");
        assert!(spark_points(&[], 90.0, 20.0, false).is_empty());
    }

    fn count<B: Bundle>(b: B) -> usize {
        let mut app = crate::testing::component_app();
        app.world_mut().spawn(b);
        app.update();
        let w = app.world_mut();
        w.query::<&BackgroundColor>().iter(w).count()
    }

    fn area<B: Bundle>(b: B) -> f32 {
        let mut app = crate::testing::component_app();
        app.world_mut().spawn(b);
        app.update();
        let w = app.world_mut();
        w.query::<(&Node, &BackgroundColor)>()
            .iter(w)
            .map(|(n, _)| match (n.width, n.height) {
                (Val::Px(a), Val::Px(b)) => a * b,
                _ => 0.0,
            })
            .sum()
    }

    #[test]
    fn sparkline_styles_guide_and_glow_change_what_is_spawned() {
        use dodai_core::math::{SparkGuide, SparkStyle};
        let t = dodai_core::themes::all().remove(0);
        let v = [1.0, 4.0, 2.0, 6.0];
        let line = count(Sparkline::new(v).glow(0.0).bundle(&t));
        let bars = count(Sparkline::new(v).style(SparkStyle::Bars).bundle(&t));
        let guided = count(
            Sparkline::new(v)
                .glow(0.0)
                .guide(SparkGuide::Mean)
                .bundle(&t),
        );
        assert!(bars > line, "one column per value: {bars} vs {line}");
        assert!(guided > line, "dashes of the guide: {guided} vs {line}");
        let named = Sparkline::new(v).hover_id("a").bundle(&t);
        let mut app = crate::testing::component_app();
        let id = app.world_mut().spawn(named).id();
        app.update();
        assert_eq!(
            app.world().entity(id).get::<Name>().map(Name::as_str),
            Some("a")
        );
    }

    #[test]
    fn a_rose_pie_covers_less_than_a_flat_one() {
        use dodai_core::math::PieStyle;
        let t = dodai_core::themes::all().remove(0);
        let p = || PieChart::new([("A", 9.0), ("B", 1.0)]);
        assert!(area(p().style(PieStyle::Rose).bundle(&t)) < area(p().bundle(&t)));
    }

    #[test]
    fn spokes_fill_a_slice_between_the_radii_and_turn_with_it() {
        let c = Vec2::splat(50.0);
        let s = pie_spokes(c, 40.0, 20.0, 0.0, 0.25);
        assert_eq!(s.len(), 60);
        assert!(s.iter().all(|(_, d, _)| d.y == 20.0));
        let (first, _, rot) = s[0];
        assert!(
            first.y < 50.0 && first.x > 50.0,
            "starts at the top, going right"
        );
        assert!(rot > 0.0 && rot < 0.1);
        let (last, _, _) = s[59];
        assert!(
            last.x > 70.0 && (last.y - 50.0).abs() < 6.0,
            "ends at three o'clock"
        );
        assert_eq!(pie_spokes(c, 40.0, 0.0, 0.0, 0.0001).len(), 1);
    }

    #[test]
    fn a_pie_spawns_tooltips_dims_the_rest_and_sends_select_on_press() {
        let mut app = crate::testing::component_app();
        let theme = dodai_core::themes::all()[0].clone();
        app.world_mut().spawn(
            PieChart::new([("A", 3.0), ("B", 1.0)])
                .donut(0.6)
                .legend(true)
                .selected(Some(1))
                .bundle(&theme),
        );
        app.update();
        let w = app.world_mut();
        let mut q = w.query::<(Entity, &UiPieSlice, &UiTooltip, &BackgroundColor)>();
        let hits: Vec<_> = q
            .iter(w)
            .map(|(e, s, t, c)| (e, s.0, t.0.clone(), c.0.alpha()))
            .collect();
        assert!(hits.iter().any(|h| h.1 == 0
            && h.2.contains("75%")
            && h.2.ends_with("click to select")
            && h.3 < 1.0));
        assert!(hits
            .iter()
            .any(|h| h.1 == 1 && h.2.ends_with("click to deselect") && h.3 == 1.0));
        let spoke = hits[0].0;
        *w.get_mut::<ControlPointer>(spoke).unwrap() = ControlPointer::Pressed;
        app.update();
        let got: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<ControlEvent>>()
            .drain()
            .collect();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].entity, got[0].kind), (spoke, ControlKind::Select));
    }

    #[test]
    fn a_kpi_tile_shows_the_change_chip_and_a_trend() {
        let mut app = crate::testing::component_app();
        let theme = dodai_core::themes::all()[0].clone();
        app.world_mut().spawn(
            KpiTile::new("Ads", 110.0)
                .previous(100.0)
                .trend([1.0, 2.0, 3.0])
                .trend_labels(["a", "b", "c"])
                .bundle(&theme),
        );
        app.update();
        let w = app.world_mut();
        let mut chips = w.query_filtered::<&UiText, With<KpiChip>>();
        let chip = chips.single(w).unwrap();
        assert_eq!(chip.raw, "▲ 10.0%");
        assert!(matches!(
            chip.role,
            TextRole::Styled {
                ink: Ink::Tone(dodai_core::Tone::Success),
                ..
            }
        ));
        let mut tips = w.query::<&UiTooltip>();
        assert_eq!(tips.iter(w).count(), 3);
        let mut none = crate::testing::component_app();
        none.world_mut()
            .spawn(KpiTile::new("x", 1.0).bundle(&theme));
        none.update();
        let w = none.world_mut();
        assert_eq!(w.query::<&KpiChip>().iter(w).count(), 0);
    }

    #[test]
    fn a_kpi_tile_uses_the_apps_number_format() {
        let mut app = crate::testing::component_app();
        let theme = dodai_core::themes::all()[0].clone();
        app.world_mut().spawn(
            KpiTile::new("Cost", 4.0)
                .format(|v| format!("${v:.2}"))
                .bundle(&theme),
        );
        app.update();
        let w = app.world_mut();
        let mut q = w.query::<&UiText>();
        assert!(q.iter(w).any(|t| t.raw == "$4.00"));
    }

    #[test]
    fn arcs_start_where_told_cover_the_sweep_and_leave_a_gap() {
        let a = pie_arcs(&[1.0, 1.0], 0.75, 0.5, 0.0, 50.0);
        assert_eq!(a, vec![(0.75, 1.0), (1.0, 1.25)]);
        let g = pie_arcs(&[1.0, 1.0], 0.0, 1.0, 4.0, 50.0);
        assert!(g[0].1 < 0.5 && g[1].0 > 0.5, "a gap between the slices");
        assert_eq!(pie_arcs(&[1.0], 0.0, 1.0, 4.0, 50.0), vec![(0.0, 1.0)]);
    }

    #[test]
    fn an_exploded_pie_moves_slices_out_and_a_selection_gets_an_outline() {
        let mut app = crate::testing::component_app();
        let theme = dodai_core::themes::all()[0].clone();
        let n = |chart: PieChart| {
            let mut app = crate::testing::component_app();
            app.world_mut().spawn(chart.bundle(&theme));
            app.update();
            let w = app.world_mut();
            w.query::<&UiPieSlice>().iter(w).count()
        };
        let plain = n(PieChart::new([("A", 1.0), ("B", 1.0)]));
        let picked = n(PieChart::new([("A", 1.0), ("B", 1.0)])
            .selected(Some(0))
            .selected_color(dodai_core::Color::hex(0xff0000)));
        assert!(picked > plain, "the outline adds spokes");
        app.world_mut().spawn(
            PieChart::new([("A", 1.0)])
                .center("76 GB\nTotal")
                .colors([dodai_core::Color::hex(0x00ff00)])
                .explode(6.0)
                .arc(0.0, 0.5)
                .bundle(&theme),
        );
        app.update();
        let w = app.world_mut();
        let mut t = w.query::<&UiText>();
        assert!(t.iter(w).any(|t| t.raw == "76 GB") && t.iter(w).any(|t| t.raw == "Total"));
        let mut bg = w.query_filtered::<&BackgroundColor, With<UiPieSlice>>();
        assert!(bg.iter(w).all(|c| c.0.to_srgba().green > 0.9));
    }

    #[test]
    fn area_columns_follow_the_line_and_markers_pick_their_points() {
        let pts = [Vec2::new(0.0, 10.0), Vec2::new(10.0, 0.0)];
        let cols = area_columns(&pts, 20.0, 5.0);
        assert_eq!(cols, vec![(0.0, 10.0), (5.0, 5.0)]);
        assert!(area_columns(&[], 20.0, 5.0).is_empty());
        let theme = dodai_core::themes::all()[0].clone();
        let count = |s: Sparkline| {
            let mut app = crate::testing::component_app();
            app.world_mut().spawn(s.bundle(&theme));
            app.update();
            let w = app.world_mut();
            w.query::<&Node>().iter(w).count()
        };
        let base = count(Sparkline::new([1.0, 3.0, 2.0]).marker(dodai_core::math::Marker::None));
        assert_eq!(
            count(Sparkline::new([1.0, 3.0, 2.0])),
            base + 1,
            "a tip dot"
        );
        assert_eq!(
            count(Sparkline::new([1.0, 3.0, 2.0]).all_points(true)),
            base + 3
        );
        assert!(
            count(
                Sparkline::new([1.0, 3.0, 2.0])
                    .marker(dodai_core::math::Marker::None)
                    .area(true)
            ) > base
        );
        assert!(
            count(
                Sparkline::new([1.0, 3.0, 2.0])
                    .marker(dodai_core::math::Marker::None)
                    .smooth(4)
            ) > base
        );
    }

    #[test]
    fn a_pie_without_popup_has_no_tooltips() {
        let mut app = crate::testing::component_app();
        let theme = dodai_core::themes::all()[0].clone();
        app.world_mut()
            .spawn(PieChart::new([("A", 1.0)]).popup(false).bundle(&theme));
        app.update();
        let mut q = app.world_mut().query::<&UiTooltip>();
        assert_eq!(q.iter(app.world()).count(), 0);
    }

    #[test]
    fn labelled_sparklines_get_one_tooltip_per_point() {
        let mut app = crate::testing::component_app();
        let theme = dodai_core::themes::all()[0].clone();
        app.world_mut().spawn(
            Sparkline::new([1.0, 3.0, 2.0])
                .labels(["a", "b", "c"])
                .bundle(&theme),
        );
        app.update();
        let mut q = app.world_mut().query::<&UiTooltip>();
        assert_eq!(q.iter(app.world()).count(), 3);
    }
}
