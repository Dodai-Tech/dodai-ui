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

/// A tiny line (or needles) of recent values; with `labels`, hovering a point shows its label,
/// its value and the change from the point before it.
pub struct Sparkline {
    values: Vec<f32>,
    labels: Vec<String>,
    width: f32,
    height: f32,
    needles: bool,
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
        }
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
    /// The bundle to spawn, drawn in the theme's primary colour.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        let colour = crate::theme::color(theme.palette.primary);
        let pts = spark_points(&self.values, self.width, self.height, self.needles);
        let lines: Vec<PlotLine> = if self.needles {
            pts.iter()
                .map(|p| PlotLine {
                    color: colour,
                    width: 1.0,
                    points: vec![*p, Vec2::new(p.x, self.height)],
                })
                .collect()
        } else {
            vec![PlotLine {
                color: colour,
                width: 1.5,
                points: pts,
            }]
        };
        let hover = self.labels.len() == self.values.len() && self.values.len() > 1;
        let tips: Vec<String> = if hover {
            (0..self.values.len())
                .map(|i| dodai_core::math::spark_tip(&self.values, &self.labels, i))
                .collect()
        } else {
            Vec::new()
        };
        (
            Node {
                width: Val::Px(self.width),
                height: Val::Px(self.height),
                flex_shrink: 0.0,
                ..default()
            },
            Children::spawn((
                Spawn(plot(self.width, self.height, lines)),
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
    /// The bundle to spawn.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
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
                    row.spawn(text(
                        dodai_core::math::fmt_num(self.value),
                        TextRole::Heading,
                    ));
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
    /// The bundle to spawn, in the theme's series colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        let r = self.size / 2.0 - 2.0;
        let c = Vec2::splat(self.size / 2.0);
        let values: Vec<f32> = self.slices.iter().map(|s| s.1).collect();
        let total: f32 = values.iter().map(|v| v.max(0.0)).sum();
        let turns = dodai_core::math::pie_turns(&values);
        let mut spokes = Vec::new();
        for (i, ((name, v), (a0, a1))) in self.slices.iter().zip(turns).enumerate() {
            if a1 <= a0 {
                continue;
            }
            let mut col = crate::theme::color(theme.palette.series_at(i));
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
            for (at, dims, rot) in pie_spokes(c, r, r * self.hole, a0, a1) {
                spokes.push((i, col, at, dims, rot, tip.clone()));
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
        let (size, gap, show) = (self.size, theme.spacing.lg, self.legend);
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
