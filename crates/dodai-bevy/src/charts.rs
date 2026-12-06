//! The charts of the spec, one builder each (`docs/NAMING.md`): the same names as gpui's, over the
//! shared scenes of `dodai-charts`. Setters record their option in [`Opts`]; the ones that shape a
//! plot act for every chart (see `dodai_charts::scene::opts`), the rest are kept for scenes that
//! read them.

use crate::plot::scene;
use crate::widgets::{text, TextRole};
use bevy::ecs::spawn::SpawnWith;
use bevy::prelude::*;
pub use dodai_charts::scene::opts::{Opt, Opts};

/// A chart's column: its title, its plot and, with `legend`, a key of the stroke colours.
fn figure(name: &str, opts: &Opts, theme: &dodai_core::Theme) -> impl Bundle {
    let plot = dodai_charts::scene::opts::draw(name, theme, 0.0, opts);
    let title = opts.text("title").map(str::to_owned);
    let labels = opts.texts("labels");
    let legend = opts.has("legend");
    let gap = theme.spacing.sm;
    (
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(gap),
            ..default()
        },
        Children::spawn(SpawnWith(move |col: &mut ChildSpawner| {
            let Some(plot) = plot else { return };
            if let Some(t) = title {
                col.spawn(text(t, TextRole::Muted));
            }
            col.spawn(scene(&plot));
            if legend {
                let mut colors: Vec<dodai_core::Color> = Vec::new();
                for l in &plot.lines {
                    if l.width >= 1.5 && !colors.contains(&l.color) && colors.len() < 8 {
                        colors.push(l.color);
                    }
                }
                col.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(gap * 2.0),
                    ..default()
                })
                .with_children(|row| {
                    for (i, c) in colors.clone().into_iter().enumerate() {
                        let label = labels
                            .get(i)
                            .cloned()
                            .unwrap_or_else(|| format!("Series {}", i + 1));
                        row.spawn((
                            Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(gap),
                                ..default()
                            },
                            Children::spawn(SpawnWith(move |item: &mut ChildSpawner| {
                                item.spawn((
                                    Node {
                                        width: Val::Px(8.0),
                                        height: Val::Px(8.0),
                                        ..default()
                                    },
                                    BackgroundColor(crate::theme::color(c)),
                                ));
                                item.spawn(text(label, TextRole::Muted));
                            })),
                        ));
                    }
                });
            }
        })),
    )
}

/// The `BarChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct BarChart {
    opts: Opts,
}

impl BarChart {
    /// A new one. Content: series.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Threshold lines and highlighted bands drawn over the plot.
    #[must_use]
    pub fn annotations(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("annotations", vec![v0.into()]);
        self
    }
    /// Fix the value-axis maximum (default: fit data).
    #[must_use]
    pub fn max(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("max", vec![v0.into()]);
        self
    }
    /// Custom number formatter for axis labels, tooltips and value labels.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// Print the value above each bar (vertical, grouped only).
    #[must_use]
    pub fn value_labels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("value_labels", vec![v0.into()]);
        self
    }
    /// Maximum bar thickness in px (default 32).
    #[must_use]
    pub fn bar_width(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("bar_width", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Name of the horizontal axis, centred under the plot (e.g. "Seconds").
    #[must_use]
    pub fn x_title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("x_title", vec![v0.into()]);
        self
    }
    /// Name of the vertical axis, over its value labels (e.g. a unit, "Mbps").
    #[must_use]
    pub fn y_title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("y_title", vec![v0.into()]);
        self
    }
    /// Labels, one per item.
    #[must_use]
    pub fn labels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("labels", vec![v0.into()]);
        self
    }
    /// Height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Lay out horizontally.
    #[must_use]
    pub fn horizontal(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("horizontal", vec![v0.into()]);
        self
    }
    /// Stack the series instead of grouping them.
    #[must_use]
    pub fn stacked(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("stacked", vec![v0.into()]);
        self
    }
    /// Show or hide the legend.
    #[must_use]
    pub fn legend(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("legend", vec![v0.into()]);
        self
    }
    /// Clicking a legend entry hides or shows that series; the axis refits to what is left.
    #[must_use]
    pub fn toggleable(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("toggleable", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("BarChart", &self.opts, theme)
    }
}

/// The `BubbleTimeline` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct BubbleTimeline {
    opts: Opts,
}

impl BubbleTimeline {
    /// A new one. Content: items.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Radius in px of the biggest bubble (default 48, `6..=120`). Shrunk to fit if the pile would outgrow the chart.
    #[must_use]
    pub fn max_radius(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("max_radius", vec![v0.into()]);
        self
    }
    /// What the size measures, for the details line ("records lost").
    #[must_use]
    pub fn size_label(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("size_label", vec![v0.into()]);
        self
    }
    /// How times are written on the axis and in the details (default: plain numbers).
    #[must_use]
    pub fn x_format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("x_format", vec![v0.into()]);
        self
    }
    /// Spread the bubbles either side of the middle (a sized beeswarm) instead of piling them up from the axis (default off).
    #[must_use]
    pub fn centred(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("centred", vec![v0.into()]);
        self
    }
    /// Whether clicking a legend entry hides its group (default on).
    #[must_use]
    pub fn filter(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("filter", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("BubbleTimeline", &self.opts, theme)
    }
}

/// The `SplitFlow` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct SplitFlow {
    opts: Opts,
}

impl SplitFlow {
    /// A new one. Content: steps.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Keep the flow at most `w` px wide, centred (default: the full width). With a tall [`height`](Self::height) this gives the long, narrow poster form, where the ribbons carry the eye down.
    #[must_use]
    pub fn max_width(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("max_width", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("SplitFlow", &self.opts, theme)
    }
}

/// The `Legend` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Legend {
    opts: Opts,
}

impl Legend {
    /// A new one. Content: items.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Legend for `series` using palette colours.
    #[must_use]
    pub fn of_series(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("of_series", vec![v0.into(), v1.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Legend", &self.opts, theme)
    }
}

/// The `Bullet` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Bullet {
    opts: Opts,
}

impl Bullet {
    /// A new one. Content: label, value.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into()]);
        Self { opts }
    }
    /// Target marker position.
    #[must_use]
    pub fn target(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("target", vec![v0.into()]);
        self
    }
    /// Upper bounds of the qualitative bands, e.g. `[150, 225, 300]` for poor / fair / good.
    #[must_use]
    pub fn ranges(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("ranges", vec![v0.into()]);
        self
    }
    /// Scale maximum (default: the largest of value, target and ranges).
    #[must_use]
    pub fn max(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("max", vec![v0.into()]);
        self
    }
    /// Round the scale up to a clean number (420 → 500), so a live reading keeps a steady scale and the end reads well. Pair with a [`target`](Self::target) at the peak seen so far for a speed meter.
    #[must_use]
    pub fn nice_scale(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("nice_scale", vec![v0.into()]);
        self
    }
    /// Value bar colour (default: the theme's primary).
    #[must_use]
    pub fn color(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("color", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Bullet", &self.opts, theme)
    }
}

/// The `PairedBars` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct PairedBars {
    opts: Opts,
}

impl PairedBars {
    /// A new one. Content: rows.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Names of the two states (legend and tooltips).
    #[must_use]
    pub fn names(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("names", vec![v0.into(), v1.into()]);
        self
    }
    /// Use one scale for every row instead of one per row.
    #[must_use]
    pub fn shared_scale(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("shared_scale", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("PairedBars", &self.opts, theme)
    }
}

/// The `Lollipop` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Lollipop {
    opts: Opts,
}

impl Lollipop {
    /// A new one. Content: items.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Second value per category: draws a dumbbell between the two.
    #[must_use]
    pub fn compare(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("compare", vec![v0.into()]);
        self
    }
    /// Names of the two states in dumbbell mode.
    #[must_use]
    pub fn names(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("names", vec![v0.into(), v1.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Lollipop", &self.opts, theme)
    }
}

/// The `SlopeChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct SlopeChart {
    opts: Opts,
}

impl SlopeChart {
    /// A new one. Content: items.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Column headers.
    #[must_use]
    pub fn headers(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("headers", vec![v0.into(), v1.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("SlopeChart", &self.opts, theme)
    }
}

/// The `Histogram` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Histogram {
    opts: Opts,
}

impl Histogram {
    /// A new one. Content: values.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Threshold lines and highlighted bands drawn over the plot.
    #[must_use]
    pub fn annotations(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("annotations", vec![v0.into()]);
        self
    }
    /// Overlay a kernel-density curve (scaled to the tallest bin).
    #[must_use]
    pub fn kde(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("kde", vec![v0.into()]);
        self
    }
    /// Mark the mean (solid) and median (dashed) with labelled lines.
    #[must_use]
    pub fn stats(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("stats", vec![v0.into()]);
        self
    }
    /// Number of bins.
    #[must_use]
    pub fn bins(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("bins", vec![v0.into()]);
        self
    }
    /// Colour (default: the theme's).
    #[must_use]
    pub fn color(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("color", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Histogram", &self.opts, theme)
    }
}

/// The `BoxPlot` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct BoxPlot {
    opts: Opts,
}

impl BoxPlot {
    /// A new one. Content: groups.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Notched boxes: the notch is the ~95% confidence interval of the median.
    #[must_use]
    pub fn notch(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("notch", vec![v0.into()]);
        self
    }
    /// Mark each group's mean with a diamond.
    #[must_use]
    pub fn mean(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("mean", vec![v0.into()]);
        self
    }
    /// Draw every sample as a jittered dot behind the box.
    #[must_use]
    pub fn points(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("points", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("BoxPlot", &self.opts, theme)
    }
}

/// The `Sankey` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Sankey {
    opts: Opts,
}

impl Sankey {
    /// A new one. Content: links.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Node bar width in px.
    #[must_use]
    pub fn node_width(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("node_width", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Sankey", &self.opts, theme)
    }
}

/// The `CalendarHeatmap` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct CalendarHeatmap {
    opts: Opts,
}

impl CalendarHeatmap {
    /// A new one. Content: values.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// First day as `(year, month, day)`: sets the weekday and labels months.
    #[must_use]
    pub fn from_date(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>, v2: impl Into<Opt>) -> Self {
        self.opts
            .set("from_date", vec![v0.into(), v1.into(), v2.into()]);
        self
    }
    /// Weekday of the first value when no date is given (`0` Monday).
    #[must_use]
    pub fn start_weekday(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("start_weekday", vec![v0.into()]);
        self
    }
    /// Cell size in px (default 14).
    #[must_use]
    pub fn cell(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("cell", vec![v0.into()]);
        self
    }
    /// Number of intensity levels including "none" (default 5).
    #[must_use]
    pub fn levels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("levels", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("CalendarHeatmap", &self.opts, theme)
    }
}

/// The `ViolinChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct ViolinChart {
    opts: Opts,
}

impl ViolinChart {
    /// A new one. Content: groups.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("ViolinChart", &self.opts, theme)
    }
}

/// The `RoseChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct RoseChart {
    opts: Opts,
}

impl RoseChart {
    /// A new one. Content: items.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Diameter in px.
    #[must_use]
    pub fn size(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("size", vec![v0.into()]);
        self
    }
    /// Hole radius as a fraction `0..0.8` of the outer radius.
    #[must_use]
    pub fn hole(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("hole", vec![v0.into()]);
        self
    }
    /// Value → radius mapping.
    #[must_use]
    pub fn scale(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("scale", vec![v0.into()]);
        self
    }
    /// Show the legend (default on).
    #[must_use]
    pub fn legend(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("legend", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("RoseChart", &self.opts, theme)
    }
}

/// The `SpanFan` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct SpanFan {
    opts: Opts,
}

impl SpanFan {
    /// A new one. Content: items.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// The arc the spokes fill, in turns centred on the top (default 0.75, `0.05..=1`).
    #[must_use]
    pub fn sweep(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("sweep", vec![v0.into()]);
        self
    }
    /// The order the spokes go round in (default: as given).
    #[must_use]
    pub fn order(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("order", vec![v0.into()]);
        self
    }
    /// The hub's radius, as a share of the fan's (default 0.16, `0..=0.6`).
    #[must_use]
    pub fn hub(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("hub", vec![v0.into()]);
        self
    }
    /// Let the legend hide and show groups (default on; needs two groups or more).
    #[must_use]
    pub fn filter(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("filter", vec![v0.into()]);
        self
    }
    /// Formatter for magnitudes in the readout.
    #[must_use]
    pub fn magnitude_format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("magnitude_format", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("SpanFan", &self.opts, theme)
    }
}

/// The `Funnel` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Funnel {
    opts: Opts,
}

impl Funnel {
    /// A new one. Content: stages.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Funnel", &self.opts, theme)
    }
}

/// The `Waterfall` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Waterfall {
    opts: Opts,
}

impl Waterfall {
    /// A new one. Content: steps.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Threshold lines and highlighted bands drawn over the plot.
    #[must_use]
    pub fn annotations(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("annotations", vec![v0.into()]);
        self
    }
    /// Append a "Total" bar (default on).
    #[must_use]
    pub fn total(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("total", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Waterfall", &self.opts, theme)
    }
}

/// The `ScatterPlot` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct ScatterPlot {
    opts: Opts,
}

impl ScatterPlot {
    /// A new one. Content: series.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Threshold lines and highlighted bands drawn over the plot.
    #[must_use]
    pub fn annotations(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("annotations", vec![v0.into()]);
        self
    }
    /// Height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Show or hide the legend.
    #[must_use]
    pub fn legend(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("legend", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("ScatterPlot", &self.opts, theme)
    }
}

/// The `Heatmap` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Heatmap {
    opts: Opts,
}

impl Heatmap {
    /// A new one. Content: rows.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Row labels.
    #[must_use]
    pub fn row_labels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("row_labels", vec![v0.into()]);
        self
    }
    /// Column labels.
    #[must_use]
    pub fn col_labels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("col_labels", vec![v0.into()]);
        self
    }
    /// Let cells grow to fill the full width instead of capping at 4× the cell size.
    #[must_use]
    pub fn stretch(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("stretch", vec![v0.into()]);
        self
    }
    /// Cell size in px.
    #[must_use]
    pub fn cell(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("cell", vec![v0.into()]);
        self
    }
    /// Colour scale; `Gradient::Theme` (default) mixes surface → primary.
    #[must_use]
    pub fn gradient(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("gradient", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Heatmap", &self.opts, theme)
    }
}

/// The `Sunburst` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Sunburst {
    opts: Opts,
}

impl Sunburst {
    /// A new one. Content: root.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// The empty middle, as a share of the radius (default 0.25, `0..=0.8`).
    #[must_use]
    pub fn hole(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("hole", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Sunburst", &self.opts, theme)
    }
}

/// The `Icicle` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Icicle {
    opts: Opts,
}

impl Icicle {
    /// A new one. Content: root.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Icicle", &self.opts, theme)
    }
}

/// The `Waffle` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Waffle {
    opts: Opts,
}

impl Waffle {
    /// A new one. Content: items.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Columns and rows of the grid (each `1..=50`).
    #[must_use]
    pub fn grid(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("grid", vec![v0.into(), v1.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Waffle", &self.opts, theme)
    }
}

/// The `Marimekko` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Marimekko {
    opts: Opts,
}

impl Marimekko {
    /// A new one. Content: segments, columns.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Marimekko", &self.opts, theme)
    }
}

/// The `BumpChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct BumpChart {
    opts: Opts,
}

impl BumpChart {
    /// A new one. Content: series.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Step labels under the chart, one per value.
    #[must_use]
    pub fn labels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("labels", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("BumpChart", &self.opts, theme)
    }
}

/// The `RidgelineChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct RidgelineChart {
    opts: Opts,
}

impl RidgelineChart {
    /// A new one. Content: groups.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// How tall a ridge may rise, in row heights (default 1.8; 1 = no overlap).
    #[must_use]
    pub fn overlap(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("overlap", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("RidgelineChart", &self.opts, theme)
    }
}

/// The `HorizonChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct HorizonChart {
    opts: Opts,
}

impl HorizonChart {
    /// A new one. Content: series.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// How many bands each strip folds into (default 3, 1..=5).
    #[must_use]
    pub fn bands(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("bands", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("HorizonChart", &self.opts, theme)
    }
}

/// The `LineChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct LineChart {
    opts: Opts,
}

impl LineChart {
    /// A new one. Content: series.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// The glow ("shadow") under the lines: the theme's own, none, or a radius.
    #[must_use]
    pub fn glow(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("glow", vec![v0.into()]);
        self
    }
    /// Threshold lines and highlighted bands drawn over the plot.
    #[must_use]
    pub fn annotations(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("annotations", vec![v0.into()]);
        self
    }
    /// Fix the Y axis to `lo..=hi` (default: fit data, including zero).
    #[must_use]
    pub fn y_range(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("y_range", vec![v0.into(), v1.into()]);
        self
    }
    /// Custom number formatter for axis labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// Show horizontal gridlines (default on).
    #[must_use]
    pub fn grid(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("grid", vec![v0.into()]);
        self
    }
    /// Line thickness in px (default: the design's chart style).
    #[must_use]
    pub fn stroke_width(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("stroke_width", vec![v0.into()]);
        self
    }
    /// Step (staircase) interpolation instead of straight segments.
    #[must_use]
    pub fn stepped(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("stepped", vec![v0.into()]);
        self
    }
    /// Force the Y axis to include zero (default on).
    #[must_use]
    pub fn include_zero(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("include_zero", vec![v0.into()]);
        self
    }
    /// Series drawn against a second y axis on the right; its gridlines align with the primary axis.
    #[must_use]
    pub fn secondary(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("secondary", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Name of the horizontal axis, centred under the plot (e.g. "Seconds").
    #[must_use]
    pub fn x_title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("x_title", vec![v0.into()]);
        self
    }
    /// Name of the vertical axis, over its value labels (e.g. a unit, "Mbps").
    #[must_use]
    pub fn y_title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("y_title", vec![v0.into()]);
        self
    }
    /// X-axis category labels.
    #[must_use]
    pub fn labels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("labels", vec![v0.into()]);
        self
    }
    /// Height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Fill under each line.
    #[must_use]
    pub fn area(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("area", vec![v0.into()]);
        self
    }
    /// Draw smooth curves instead of straight segments.
    #[must_use]
    pub fn smooth(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("smooth", vec![v0.into()]);
        self
    }
    /// Vertical hairline that snaps to the nearest sample under the pointer, with a value readout for every series.
    #[must_use]
    pub fn crosshair(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("crosshair", vec![v0.into()]);
        self
    }
    /// Hoverable point markers (default on).
    #[must_use]
    pub fn points(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("points", vec![v0.into()]);
        self
    }
    /// Show or hide the legend.
    #[must_use]
    pub fn legend(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("legend", vec![v0.into()]);
        self
    }
    /// Place the points by timestamp (unix seconds, UTC) instead of equal slots, and label the x axis with calendar-aligned ticks (seconds … years, chosen from the span). Sample `i` of every series sits at `stamps[i]`. Use [`LineChart::utc_offset`] for a local zone.
    #[must_use]
    pub fn time_axis(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("time_axis", vec![v0.into()]);
        self
    }
    /// Fixed UTC offset in seconds for the time axis labels (default 0 = UTC).
    #[must_use]
    pub fn utc_offset(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("utc_offset", vec![v0.into()]);
        self
    }
    /// Draw each series with its own dash pattern (solid, dashed, dotted, dash-dot), so the lines stay apart without relying on colour (colour-blind and print safe).
    #[must_use]
    pub fn patterns(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("patterns", vec![v0.into()]);
        self
    }
    /// Clicking a legend entry hides or shows that series; the axis refits to what is left.
    #[must_use]
    pub fn toggleable(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("toggleable", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("LineChart", &self.opts, theme)
    }
}

/// The `RenkoChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct RenkoChart {
    opts: Opts,
}

impl RenkoChart {
    /// A new one. Content: closes, brick.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("RenkoChart", &self.opts, theme)
    }
}

/// The `DepthChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct DepthChart {
    opts: Opts,
}

impl DepthChart {
    /// A new one. Content: bids, asks.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into()]);
        Self { opts }
    }
    /// The glow ("shadow") under the lines: the theme's own, none, or a radius.
    #[must_use]
    pub fn glow(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("glow", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("DepthChart", &self.opts, theme)
    }
}

/// The `Gantt` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Gantt {
    opts: Opts,
}

impl Gantt {
    /// A new one. Content: tasks.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Format task times in tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// Title text.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Width of the task-name column.
    #[must_use]
    pub fn label_width(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("label_width", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Gantt", &self.opts, theme)
    }
}

/// The `ChartStack` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct ChartStack {
    opts: Opts,
}

impl ChartStack {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            opts: Opts::default(),
        }
    }
    /// Add a pane of relative `weight`; `build` receives its height in px.
    #[must_use]
    pub fn pane(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("pane", vec![v0.into(), v1.into()]);
        self
    }
    /// Total height of the stack in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Gap in px.
    #[must_use]
    pub fn gap(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("gap", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("ChartStack", &self.opts, theme)
    }
}

/// The `TimeScatter` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct TimeScatter {
    opts: Opts,
}

impl TimeScatter {
    /// A new one. Content: points.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Let the legend hide and show groups (default on; needs two groups or more).
    #[must_use]
    pub fn filter(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("filter", vec![v0.into()]);
        self
    }
    /// Draw the record frontier: the best value so far, as a staircase.
    #[must_use]
    pub fn frontier(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("frontier", vec![v0.into()]);
        self
    }
    /// Draw the least-squares trend line through all points.
    #[must_use]
    pub fn trend(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("trend", vec![v0.into()]);
        self
    }
    /// Join each group's points in time order.
    #[must_use]
    pub fn trails(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("trails", vec![v0.into()]);
        self
    }
    /// A dashed reference line at value `y`, labelled `label` (a target, a break-even, ...).
    #[must_use]
    pub fn reference(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("reference", vec![v0.into(), v1.into()]);
        self
    }
    /// Formatter for times (the x axis).
    #[must_use]
    pub fn x_format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("x_format", vec![v0.into()]);
        self
    }
    /// Formatter for bubble sizes in the readout.
    #[must_use]
    pub fn size_format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("size_format", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("TimeScatter", &self.opts, theme)
    }
}

/// The `ParallelCoordinates` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct ParallelCoordinates {
    opts: Opts,
}

impl ParallelCoordinates {
    /// A new one. Content: axes, items.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("ParallelCoordinates", &self.opts, theme)
    }
}

/// The `Hexbin` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Hexbin {
    opts: Opts,
}

impl Hexbin {
    /// A new one. Content: points.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Hexagon radius in px (default 10, `4..=40`).
    #[must_use]
    pub fn radius(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("radius", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Hexbin", &self.opts, theme)
    }
}

/// The `NetworkGraph` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct NetworkGraph {
    opts: Opts,
}

impl NetworkGraph {
    /// A new one. Content: nodes, links.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into()]);
        Self { opts }
    }
    /// A group per node (by index), coloured alike; nodes without one share the first colour.
    #[must_use]
    pub fn groups(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("groups", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("NetworkGraph", &self.opts, theme)
    }
}

/// The `ChordDiagram` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct ChordDiagram {
    opts: Opts,
}

impl ChordDiagram {
    /// A new one. Content: names, matrix.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("ChordDiagram", &self.opts, theme)
    }
}

/// The `ArcDiagram` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct ArcDiagram {
    opts: Opts,
}

impl ArcDiagram {
    /// A new one. Content: nodes, links.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("ArcDiagram", &self.opts, theme)
    }
}

/// The `ProportionalSquares` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct ProportionalSquares {
    opts: Opts,
}

impl ProportionalSquares {
    /// A new one. Content: groups.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Let the legend hide and show groups (default on; needs two groups or more).
    #[must_use]
    pub fn filter(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("filter", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("ProportionalSquares", &self.opts, theme)
    }
}

/// The `CirclePack` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct CirclePack {
    opts: Opts,
}

impl CirclePack {
    /// A new one. Content: root.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("CirclePack", &self.opts, theme)
    }
}

/// The `Treemap` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Treemap {
    opts: Opts,
}

impl Treemap {
    /// A new one. Content: items.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Treemap", &self.opts, theme)
    }
}

/// The `RadialBar` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct RadialBar {
    opts: Opts,
}

impl RadialBar {
    /// A new one. Content: rings.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// The glow ("shadow") under the lines: the theme's own, none, or a radius.
    #[must_use]
    pub fn glow(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("glow", vec![v0.into()]);
        self
    }
    /// Size in px.
    #[must_use]
    pub fn size(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("size", vec![v0.into()]);
        self
    }
    /// Show or hide the legend.
    #[must_use]
    pub fn legend(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("legend", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("RadialBar", &self.opts, theme)
    }
}

/// The `PeakRange` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct PeakRange {
    opts: Opts,
}

impl PeakRange {
    /// A new one. Content: series.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Labels spread evenly under the horizon (months, years, ...).
    #[must_use]
    pub fn x_labels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("x_labels", vec![v0.into()]);
        self
    }
    /// Stand the series on `n` horizons (series `i` on lane `i % n`; lane 0 is lowest and in front). Default 1.
    #[must_use]
    pub fn lanes(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("lanes", vec![v0.into()]);
        self
    }
    /// Light the top of each mountain above this share of its summit (default 1: off).
    #[must_use]
    pub fn cap(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("cap", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("PeakRange", &self.opts, theme)
    }
}

/// The `ControlChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct ControlChart {
    opts: Opts,
}

impl ControlChart {
    /// A new one. Content: values.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Sample labels under the chart (shown when there is one per value).
    #[must_use]
    pub fn labels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("labels", vec![v0.into()]);
        self
    }
    /// Set the centre and limits from the first `n` samples only (a known stable period), then judge every sample against them. Default: all samples.
    #[must_use]
    pub fn baseline(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("baseline", vec![v0.into()]);
        self
    }
    /// How many σ the limits sit from the centre (default 3, `1..=6`).
    #[must_use]
    pub fn sigma(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("sigma", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("ControlChart", &self.opts, theme)
    }
}

/// The `EventTimeline` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct EventTimeline {
    opts: Opts,
}

impl EventTimeline {
    /// A new one. Content: lanes.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("EventTimeline", &self.opts, theme)
    }
}

/// The `Pulse` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Pulse {
    opts: Opts,
}

impl Pulse {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            opts: Opts::default(),
        }
    }
    /// Electrocardiogram at `bpm`.
    #[must_use]
    pub fn ecg(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("ecg", vec![v0.into()]);
        self
    }
    /// SpO₂ plethysmograph at `bpm`.
    #[must_use]
    pub fn pleth(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("pleth", vec![v0.into()]);
        self
    }
    /// Arterial pressure wave at `bpm`.
    #[must_use]
    pub fn art(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("art", vec![v0.into()]);
        self
    }
    /// Respiration at `rpm` breaths per minute.
    #[must_use]
    pub fn resp(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("resp", vec![v0.into()]);
        self
    }
    /// EEG-like activity.
    #[must_use]
    pub fn eeg(mut self) -> Self {
        self.opts.set("eeg", vec![]);
        self
    }
    /// Any other generated kind (sine, square, triangle) at `rate` cycles/min.
    #[must_use]
    pub fn kind(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("kind", vec![v0.into(), v1.into()]);
        self
    }
    /// Play back recorded `samples` (nominally `-1..=1`) at `rate` Hz, looping.
    #[must_use]
    pub fn data(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("data", vec![v0.into(), v1.into()]);
        self
    }
    /// ECG rhythm (normal, atrial fibrillation, ST elevation, ...).
    #[must_use]
    pub fn rhythm(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("rhythm", vec![v0.into()]);
        self
    }
    /// Beat-to-beat timing variation `0..=1` (heart-rate variability).
    #[must_use]
    pub fn variability(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("variability", vec![v0.into()]);
        self
    }
    /// Random noise amplitude `0..=0.5` (electrode / motion artefact).
    #[must_use]
    pub fn noise(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("noise", vec![v0.into()]);
        self
    }
    /// Baseline wander amplitude `0..=0.5`.
    #[must_use]
    pub fn wander(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("wander", vec![v0.into()]);
        self
    }
    /// Distinguish two otherwise identical traces.
    #[must_use]
    pub fn seed(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("seed", vec![v0.into()]);
        self
    }
    /// Sweep, scroll or static.
    #[must_use]
    pub fn mode(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("mode", vec![v0.into()]);
        self
    }
    /// Animate (default on). Off draws one still frame.
    #[must_use]
    pub fn live(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("live", vec![v0.into()]);
        self
    }
    /// Seconds of signal across the screen (default 6).
    #[must_use]
    pub fn seconds(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("seconds", vec![v0.into()]);
        self
    }
    /// Playback speed (`1` real time).
    #[must_use]
    pub fn speed(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("speed", vec![v0.into()]);
        self
    }
    /// Amplitude gain (default 1).
    #[must_use]
    pub fn gain(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("gain", vec![v0.into()]);
        self
    }
    /// Background grid.
    #[must_use]
    pub fn grid(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("grid", vec![v0.into()]);
        self
    }
    /// Large grid cells across the width (default 12).
    #[must_use]
    pub fn cells(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("cells", vec![v0.into()]);
        self
    }
    /// Trace colour (default by signal kind).
    #[must_use]
    pub fn color(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("color", vec![v0.into()]);
        self
    }
    /// Line width in px.
    #[must_use]
    pub fn line_width(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("line_width", vec![v0.into()]);
        self
    }
    /// Glow under the trace.
    #[must_use]
    pub fn glow(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("glow", vec![v0.into()]);
        self
    }
    /// How strongly older parts of the trace fade: `0` none, `1` strong.
    #[must_use]
    pub fn trail(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("trail", vec![v0.into()]);
        self
    }
    /// Width of the erased gap ahead of the sweep head, as a fraction of the screen (default 0.06).
    #[must_use]
    pub fn gap(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("gap", vec![v0.into()]);
        self
    }
    /// Shade the area between the trace and its baseline.
    #[must_use]
    pub fn fill(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("fill", vec![v0.into()]);
        self
    }
    /// A bright dot at the write head (default on).
    #[must_use]
    pub fn head(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("head", vec![v0.into()]);
        self
    }
    /// Mark detected peaks (R waves) with small ticks.
    #[must_use]
    pub fn markers(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("markers", vec![v0.into()]);
        self
    }
    /// Draw a 1 mV calibration pulse at the left edge.
    #[must_use]
    pub fn calibration(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("calibration", vec![v0.into()]);
        self
    }
    /// A LED beside the readout that flashes with each beat.
    #[must_use]
    pub fn beat_led(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("beat_led", vec![v0.into()]);
        self
    }
    /// Lead / channel label, e.g. `"II"`.
    #[must_use]
    pub fn label(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("label", vec![v0.into()]);
        self
    }
    /// A fixed readout: value and unit, e.g. `("98", "%")`.
    #[must_use]
    pub fn readout(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("readout", vec![v0.into(), v1.into()]);
        self
    }
    /// Show the signal's rate as the readout (bpm for ECG, rpm for resp).
    #[must_use]
    pub fn rate_label(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("rate_label", vec![v0.into()]);
        self
    }
    /// Alarm limits for the rate readout: outside `lo..=hi` it turns red and blinks.
    #[must_use]
    pub fn alarm(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("alarm", vec![v0.into(), v1.into()]);
        self
    }
    /// Footer text, e.g. `"25 mm/s · 10 mm/mV"`.
    #[must_use]
    pub fn footer(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("footer", vec![v0.into()]);
        self
    }
    /// Screen size in px.
    #[must_use]
    pub fn size(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("size", vec![v0.into(), v1.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Pulse", &self.opts, theme)
    }
}

/// The `RadarChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct RadarChart {
    opts: Opts,
}

impl RadarChart {
    /// A new one. Content: axes, series.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into()]);
        Self { opts }
    }
    /// The glow ("shadow") under the lines: the theme's own, none, or a radius.
    #[must_use]
    pub fn glow(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("glow", vec![v0.into()]);
        self
    }
    /// Size in px.
    #[must_use]
    pub fn size(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("size", vec![v0.into()]);
        self
    }
    /// Maximum value.
    #[must_use]
    pub fn max(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("max", vec![v0.into()]);
        self
    }
    /// Show or hide the legend.
    #[must_use]
    pub fn legend(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("legend", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("RadarChart", &self.opts, theme)
    }
}

/// The `ShardMap` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct ShardMap {
    opts: Opts,
}

impl ShardMap {
    /// A new one. Content: groups.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// The outline to fill (default: a circle).
    #[must_use]
    pub fn outline(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("outline", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("ShardMap", &self.opts, theme)
    }
}

/// The `Beeswarm` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Beeswarm {
    opts: Opts,
}

impl Beeswarm {
    /// A new one. Content: groups.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Dot radius in px (default 3.5, `1..=10`).
    #[must_use]
    pub fn radius(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("radius", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Beeswarm", &self.opts, theme)
    }
}

/// The `Ecdf` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Ecdf {
    opts: Opts,
}

impl Ecdf {
    /// A new one. Content: series.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Ecdf", &self.opts, theme)
    }
}

/// The `ErrorBars` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct ErrorBars {
    opts: Opts,
}

impl ErrorBars {
    /// A new one. Content: rows.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// A vertical reference line at `v`.
    #[must_use]
    pub fn reference(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("reference", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("ErrorBars", &self.opts, theme)
    }
}

/// The `SlotGrid` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct SlotGrid {
    opts: Opts,
}

impl SlotGrid {
    /// A new one. Content: slots.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// A row of blocks.
    #[must_use]
    pub fn row(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("row", vec![v0.into(), v1.into()]);
        self
    }
    /// A title and a quieter note above the grid ("2.4 GHz", "2412–2484 MHz").
    #[must_use]
    pub fn caption(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("caption", vec![v0.into(), v1.into()]);
        self
    }
    /// Name of the slot header row, shown in the row-label column ("Channels").
    #[must_use]
    pub fn corner(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("corner", vec![v0.into()]);
        self
    }
    /// Thin rails with the slot names underneath, for an overview.
    #[must_use]
    pub fn compact(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("compact", vec![v0.into()]);
        self
    }
    /// A legend underneath naming the states in [`SlotState::ALL`] order (the domain's own words; `SlotState::ALL.map(SlotState::label)` for generic ones).
    #[must_use]
    pub fn legend(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("legend", vec![v0.into()]);
        self
    }
    /// Called with `(row, block)` when a block is clicked.
    #[must_use]
    pub fn on_pick(mut self, attrs: impl Into<String>) -> Self {
        self.opts.set("on_pick", vec![Opt::Text(attrs.into())]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("SlotGrid", &self.opts, theme)
    }
}

/// The `StatusStrip` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct StatusStrip {
    opts: Opts,
}

impl StatusStrip {
    /// A new one. Content: lo, hi, spans.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>, v2: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into(), v2.into()]);
        Self { opts }
    }
    /// Custom formatter for the span bounds in the readout.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("StatusStrip", &self.opts, theme)
    }
}

/// The `BucketBar` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct BucketBar {
    opts: Opts,
}

impl BucketBar {
    /// A new one. Content: edges, counts.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into()]);
        Self { opts }
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("BucketBar", &self.opts, theme)
    }
}

/// The `StageBars` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct StageBars {
    opts: Opts,
}

impl StageBars {
    /// A new one. Content: stages.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Custom formatter for the rates (default "97%").
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("StageBars", &self.opts, theme)
    }
}

/// The `GradientScale` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct GradientScale {
    opts: Opts,
}

impl GradientScale {
    /// A new one. Content: lo, hi, value.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>, v2: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into(), v2.into()]);
        Self { opts }
    }
    /// Low values are the good ones (latency, error rate).
    #[must_use]
    pub fn low_is_good(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("low_is_good", vec![v0.into()]);
        self
    }
    /// Custom formatter for the tick labels.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("GradientScale", &self.opts, theme)
    }
}

/// The `ParetoChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct ParetoChart {
    opts: Opts,
}

impl ParetoChart {
    /// A new one. Content: items.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// The cumulative share that ends the vital few (default 0.8, `0..=1`).
    #[must_use]
    pub fn cutoff(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("cutoff", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("ParetoChart", &self.opts, theme)
    }
}

/// The `DivergingBars` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct DivergingBars {
    opts: Opts,
}

impl DivergingBars {
    /// A new one. Content: parts, rows.
    pub fn new(v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into(), v1.into()]);
        Self { opts }
    }
    /// How many parts sit left of the centre; a fraction puts that part across it.
    #[must_use]
    pub fn split(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("split", vec![v0.into()]);
        self
    }
    /// Scale every row to 100 % (default on; off keeps the raw values, as for a pyramid).
    #[must_use]
    pub fn percent(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("percent", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("DivergingBars", &self.opts, theme)
    }
}

/// The `StackedAreaChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct StackedAreaChart {
    opts: Opts,
}

impl StackedAreaChart {
    /// A new one. Content: series.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// The glow ("shadow") under the lines: the theme's own, none, or a radius.
    #[must_use]
    pub fn glow(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("glow", vec![v0.into()]);
        self
    }
    /// Threshold lines and highlighted bands drawn over the plot.
    #[must_use]
    pub fn annotations(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("annotations", vec![v0.into()]);
        self
    }
    /// Where the stack sits: on zero (default), stretched to 100%, or floating as a stream graph ([`StackOffset::Silhouette`], [`StackOffset::Wiggle`]; no value axis then).
    #[must_use]
    pub fn offset(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("offset", vec![v0.into()]);
        self
    }
    /// Labels, one per item.
    #[must_use]
    pub fn labels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("labels", vec![v0.into()]);
        self
    }
    /// Show or hide the legend.
    #[must_use]
    pub fn legend(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("legend", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("StackedAreaChart", &self.opts, theme)
    }
}

/// The `Candlestick` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct Candlestick {
    opts: Opts,
}

impl Candlestick {
    /// A new one. Content: candles.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// Labels, one per item.
    #[must_use]
    pub fn labels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("labels", vec![v0.into()]);
        self
    }
    /// Candles (default), Heikin-Ashi or OHLC bars.
    #[must_use]
    pub fn style(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("style", vec![v0.into()]);
        self
    }
    /// Volume bars along the bottom of the price pane.
    #[must_use]
    pub fn volume(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("volume", vec![v0.into()]);
        self
    }
    /// Add a price overlay (call repeatedly).
    #[must_use]
    pub fn overlay(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("overlay", vec![v0.into()]);
        self
    }
    /// Add an indicator pane under the chart (call repeatedly).
    #[must_use]
    pub fn pane(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("pane", vec![v0.into()]);
        self
    }
    /// Buy/sell markers.
    #[must_use]
    pub fn markers(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("markers", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("Candlestick", &self.opts, theme)
    }
}

/// The `VoronoiChart` chart of the spec, drawn from `dodai-charts`.
#[derive(Clone, Debug, Default)]
pub struct VoronoiChart {
    opts: Opts,
}

impl VoronoiChart {
    /// A new one. Content: points.
    pub fn new(v0: impl Into<Opt>) -> Self {
        let mut opts = Opts::default();
        opts.set("data", vec![v0.into()]);
        Self { opts }
    }
    /// A pie drawn as a Voronoi diagram: one weighted site per `(label, value)` on a ring, inside a disc, so the wedges follow the values.
    #[must_use]
    pub fn ring(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("ring", vec![v0.into()]);
        self
    }
    /// A mosaic: `n` points sampled from `density[row][col]` (row 0 on top), relaxed `relax` times so they crowd where the density is high, each coloured by the density there.
    #[must_use]
    pub fn stipple(
        mut self,
        v0: impl Into<Opt>,
        v1: impl Into<Opt>,
        v2: impl Into<Opt>,
        v3: impl Into<Opt>,
    ) -> Self {
        self.opts
            .set("stipple", vec![v0.into(), v1.into(), v2.into(), v3.into()]);
        self
    }
    /// Fix the visible data window `x0..x1`, `y0..y1` instead of fitting it to the points. Invalid bounds (not finite, or empty) fall back to fitting.
    #[must_use]
    pub fn bounds(
        mut self,
        v0: impl Into<Opt>,
        v1: impl Into<Opt>,
        v2: impl Into<Opt>,
        v3: impl Into<Opt>,
    ) -> Self {
        self.opts
            .set("bounds", vec![v0.into(), v1.into(), v2.into(), v3.into()]);
        self
    }
    /// Colour each cell by its point's value along `g`.
    #[must_use]
    pub fn gradient(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("gradient", vec![v0.into()]);
        self
    }
    /// A temporary extra site at the data position `(x, y)`, like a cursor.
    #[must_use]
    pub fn probe(mut self, v0: impl Into<Opt>, v1: impl Into<Opt>) -> Self {
        self.opts.set("probe", vec![v0.into(), v1.into()]);
        self
    }
    /// Tick labels along the bottom and left edges, in data units (default: off).
    #[must_use]
    pub fn axes(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("axes", vec![v0.into()]);
        self
    }
    /// Hovering a point links it to the points whose cells touch its own (default: on).
    #[must_use]
    pub fn neighbours(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("neighbours", vec![v0.into()]);
        self
    }
    /// Draw the Delaunay links between neighbouring points (default: off).
    #[must_use]
    pub fn links(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("links", vec![v0.into()]);
        self
    }
    /// Name each point on the plot (default: on).
    #[must_use]
    pub fn labels(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("labels", vec![v0.into()]);
        self
    }
    /// Draw the borders between cells and territories (default: on).
    #[must_use]
    pub fn borders(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("borders", vec![v0.into()]);
        self
    }
    /// Draw a dot on each point (default: on).
    #[must_use]
    pub fn site_dots(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("site_dots", vec![v0.into()]);
        self
    }
    /// Fade each pixel with its distance from its point (default: off).
    #[must_use]
    pub fn shade_by_distance(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("shade_by_distance", vec![v0.into()]);
        self
    }
    /// The distance that decides the nearest point (default: Euclidean).
    #[must_use]
    pub fn metric(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("metric", vec![v0.into()]);
        self
    }
    /// Heavier points own larger cells: a power diagram (default: off).
    #[must_use]
    pub fn weighted(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("weighted", vec![v0.into()]);
        self
    }
    /// Each spot takes its farthest point instead of its nearest (default: off).
    #[must_use]
    pub fn farthest(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("farthest", vec![v0.into()]);
        self
    }
    /// Colour each spot by the majority category among its `k` nearest points.
    #[must_use]
    pub fn knn(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("knn", vec![v0.into()]);
        self
    }
    /// Lloyd steps: points move to their cells' centres (up to 30), evening the cells out.
    #[must_use]
    pub fn relax(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("relax", vec![v0.into()]);
        self
    }
    /// Same-category cells share one region with no border between them (default: on).
    #[must_use]
    pub fn merge(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("merge", vec![v0.into()]);
        self
    }
    /// Fill only the inscribed disc (default: off).
    #[must_use]
    pub fn clip_circle(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("clip_circle", vec![v0.into()]);
        self
    }
    /// Drift the points around their places; 0 leaves them (default: 0).
    #[must_use]
    pub fn phase(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("phase", vec![v0.into()]);
        self
    }
    /// Equal x and y scale, so distances are true (for maps; default: off).
    #[must_use]
    pub fn square(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("square", vec![v0.into()]);
        self
    }
    /// Chart height in px.
    #[must_use]
    pub fn height(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("height", vec![v0.into()]);
        self
    }
    /// Title above the chart.
    #[must_use]
    pub fn title(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("title", vec![v0.into()]);
        self
    }
    /// Custom number formatter for labels and tooltips.
    #[must_use]
    pub fn format(mut self, v0: impl Into<Opt>) -> Self {
        self.opts.set("format", vec![v0.into()]);
        self
    }
    /// The bundle to spawn, in the theme's colours.
    pub fn bundle(self, theme: &dodai_core::Theme) -> impl Bundle {
        figure("VoronoiChart", &self.opts, theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chart_spawns_a_plot_with_its_options() {
        let mut app = crate::testing::component_app();
        let theme = dodai_core::themes::all().remove(0);
        let id = app
            .world_mut()
            .spawn(
                LineChart::new(0)
                    .area(true)
                    .title("Load")
                    .legend(true)
                    .bundle(&theme),
            )
            .id();
        app.update();
        let w = app.world();
        let kids = w.entity(id).get::<Children>().map_or(0, |c| c.len());
        assert!(kids >= 3, "title, plot and legend: {kids}");
    }

    #[test]
    fn an_unknown_chart_spawns_nothing() {
        let mut app = crate::testing::component_app();
        let theme = dodai_core::themes::all().remove(0);
        let id = app
            .world_mut()
            .spawn(figure("Nope", &Opts::default(), &theme))
            .id();
        app.update();
        assert!(app
            .world()
            .entity(id)
            .get::<Children>()
            .is_none_or(|c| c.is_empty()));
    }
}
