//! Chart builders (see `builders.rs` and `docs/NAMING.md`).

use crate::plot::{plot, PlotLine};
use crate::widgets::UiTooltip;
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
