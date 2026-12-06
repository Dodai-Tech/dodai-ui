//! The chart gallery: every chart of the library as a named builder, so any toolkit can list and
//! draw them all (`for e in GALLERY { (e.build)(theme, now) }`).

use super::Plot;
use super::{basic, basic::Radial, flow, market as mk, status as st};
use crate::layers::StackOffset;
use dodai_core::Theme;

/// A standard plot width px.
const W: f32 = 300.0;
/// A standard plot height px.
const H: f32 = 170.0;
/// A standard square plot side px.
const S: f32 = 180.0;

/// One chart of the gallery.
#[derive(Clone, Copy)]
pub struct Entry {
    /// The family it is listed under (a showcase section).
    pub family: &'static str,
    /// Its name; unique within the family.
    pub name: &'static str,
    /// Draws it for a theme at animation time `now` seconds.
    pub build: fn(&Theme, f32) -> Plot,
}

/// Every chart, in listing order.
pub const GALLERY: &[Entry] = &[
    Entry {
        family: "Line · Area · Stream",
        name: "Line",
        build: |t, now| super::line(t, W, H, now, false),
    },
    Entry {
        family: "Line · Area · Stream",
        name: "Area",
        build: |t, now| super::line(t, W, H, now, true),
    },
    Entry {
        family: "Line · Area · Stream",
        name: "Stacked area",
        build: |t, now| basic::stacked_area(t, W, H, now),
    },
    Entry {
        family: "Line · Area · Stream",
        name: "Stream graph",
        build: |t, now| flow::streams(t, W, H, now, StackOffset::Wiggle),
    },
    Entry {
        family: "Line · Area · Stream",
        name: "100% stack",
        build: |t, now| flow::streams(t, W, H, now, StackOffset::Expand),
    },
    Entry {
        family: "Line · Area · Stream",
        name: "Secondary axis",
        build: |t, now| mk::secondary_axis(t, W, H, now),
    },
    Entry {
        family: "Line · Area · Stream",
        name: "Time axis",
        build: |t, now| st::time_axis(t, W, H, now),
    },
    Entry {
        family: "Line · Area · Stream",
        name: "Band",
        build: |t, now| st::band(t, W, H, now),
    },
    Entry {
        family: "Line · Area · Stream",
        name: "Annotated threshold",
        build: |t, now| st::annotated(t, W, H, now),
    },
    Entry {
        family: "Line · Area · Stream",
        name: "Small multiples",
        build: |t, now| st::small_multiples(t, W, H, now),
    },
    Entry {
        family: "Bar · Waterfall",
        name: "Bar",
        build: |t, now| super::bars(t, W, H, now, false),
    },
    Entry {
        family: "Bar · Waterfall",
        name: "Stacked bar",
        build: |t, now| super::bars(t, W, H, now, true),
    },
    Entry {
        family: "Bar · Waterfall",
        name: "Horizontal, grouped",
        build: |t, now| basic::hbars(t, W, H, now),
    },
    Entry {
        family: "Bar · Waterfall",
        name: "Paired bars",
        build: |t, now| basic::paired_bars(t, W, H, now),
    },
    Entry {
        family: "Bar · Waterfall",
        name: "Waterfall",
        build: |t, now| basic::waterfall(t, W, H, now),
    },
    Entry {
        family: "Bar · Waterfall",
        name: "Funnel",
        build: |t, now| basic::funnel(t, W * 0.7, H, now),
    },
    Entry {
        family: "Bar · Waterfall",
        name: "Marimekko",
        build: |t, now| flow::marimekko(t, W, H, now),
    },
    Entry {
        family: "Pie · Donut · Gauge",
        name: "Pie",
        build: |t, now| super::pie(t, S, now, false),
    },
    Entry {
        family: "Pie · Donut · Gauge",
        name: "Donut",
        build: |t, now| super::pie(t, S, now, true),
    },
    Entry {
        family: "Pie · Donut · Gauge",
        name: "Exploded",
        build: |t, now| basic::radial(t, S, now, Radial::Exploded),
    },
    Entry {
        family: "Pie · Donut · Gauge",
        name: "Rose",
        build: |t, now| basic::radial(t, S, now, Radial::Rose),
    },
    Entry {
        family: "Pie · Donut · Gauge",
        name: "Half donut",
        build: |t, now| basic::radial(t, S, now, Radial::Half),
    },
    Entry {
        family: "Pie · Donut · Gauge",
        name: "Three-quarter",
        build: |t, now| basic::radial(t, S, now, Radial::ThreeQuarter),
    },
    Entry {
        family: "Pie · Donut · Gauge",
        name: "Segmented",
        build: |t, now| basic::radial(t, S, now, Radial::Segmented),
    },
    Entry {
        family: "Pie · Donut · Gauge",
        name: "Radial bar",
        build: |t, now| basic::radial_bar(t, S, now),
    },
    Entry {
        family: "Pie · Donut · Gauge",
        name: "Gauge",
        build: |t, now| super::gauge(t, W * 0.7, now),
    },
    Entry {
        family: "Radar · Treemap · Hierarchy",
        name: "Radar",
        build: |t, now| super::radar(t, S + 20.0, now),
    },
    Entry {
        family: "Radar · Treemap · Hierarchy",
        name: "Treemap",
        build: |t, now| super::treemap(t, W, H, now),
    },
    Entry {
        family: "Radar · Treemap · Hierarchy",
        name: "Sunburst",
        build: |t, now| flow::sunburst(t, S + 20.0, now),
    },
    Entry {
        family: "Radar · Treemap · Hierarchy",
        name: "Icicle",
        build: |t, now| flow::icicle(t, W, H, now),
    },
    Entry {
        family: "Radar · Treemap · Hierarchy",
        name: "Circle packing",
        build: |t, now| flow::circle_pack(t, S + 20.0, now),
    },
    Entry {
        family: "Radar · Treemap · Hierarchy",
        name: "Proportional squares",
        build: |t, now| flow::squares(t, W, H, now),
    },
    Entry {
        family: "Radar · Treemap · Hierarchy",
        name: "Waffle",
        build: |t, now| flow::waffle(t, S, now),
    },
    Entry {
        family: "Radar · Treemap · Hierarchy",
        name: "Shard map",
        build: |t, now| flow::shard_map(t, S + 20.0, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Scatter and bubble",
        build: |t, now| super::scatter(t, W, H, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Heatmap",
        build: |t, now| super::heat(t, W, H, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Hexbin",
        build: |t, now| flow::hex_bins(t, W, H, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Voronoi diagram",
        build: |t, now| flow::voronoi_map(t, W, H, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Voronoi heatmap",
        build: |t, now| flow::voronoi_heat(t, W, H, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Voronoi territories",
        build: |t, now| flow::voronoi_territories(t, W, H, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Voronoi power diagram",
        build: |t, now| flow::voronoi_power(t, W, H, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Voronoi pie",
        build: |t, now| flow::voronoi_pie(t, W, H, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Voronoi mosaic",
        build: |t, now| flow::voronoi_mosaic(t, W, H, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Time scatter and frontier",
        build: |t, now| flow::time_scatter(t, W, H, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Beeswarm",
        build: |t, now| flow::beeswarm(t, W, H * 0.7, now),
    },
    Entry {
        family: "Scatter · Heatmap · Density",
        name: "Calendar heatmap",
        build: |t, now| mk::calendar_heat(t, W, H * 0.7, now),
    },
    Entry {
        family: "Distribution",
        name: "Histogram",
        build: |t, now| basic::histogram(t, W, H, now),
    },
    Entry {
        family: "Distribution",
        name: "Box plot",
        build: |t, now| basic::box_plot(t, W, H, now),
    },
    Entry {
        family: "Distribution",
        name: "Violin",
        build: |t, now| basic::violin(t, W, H, now),
    },
    Entry {
        family: "Distribution",
        name: "ECDF",
        build: |t, now| basic::ecdf(t, W, H, now),
    },
    Entry {
        family: "Distribution",
        name: "Error bars",
        build: |t, now| basic::error_bars(t, W, H, now),
    },
    Entry {
        family: "Distribution",
        name: "Ridgeline",
        build: |t, now| flow::ridgeline(t, W, H, now),
    },
    Entry {
        family: "Distribution",
        name: "Horizon",
        build: |t, now| flow::horizon_strips(t, W, H, now),
    },
    Entry {
        family: "Distribution",
        name: "Peak range",
        build: |t, now| flow::peak_range(t, W, H, now),
    },
    Entry {
        family: "Distribution",
        name: "Bubble swarm",
        build: |t, now| st::bubble_swarm(t, W, H * 0.7, now),
    },
    Entry {
        family: "Comparison · Ranking",
        name: "Bullet",
        build: |t, now| basic::bullet(t, W, H, now),
    },
    Entry {
        family: "Comparison · Ranking",
        name: "Lollipop",
        build: |t, now| basic::lollipop(t, W, H, now, false),
    },
    Entry {
        family: "Comparison · Ranking",
        name: "Dumbbell",
        build: |t, now| basic::lollipop(t, W, H, now, true),
    },
    Entry {
        family: "Comparison · Ranking",
        name: "Slope",
        build: |t, now| basic::slope(t, W * 0.7, H, now),
    },
    Entry {
        family: "Comparison · Ranking",
        name: "Bump",
        build: |t, now| flow::bump(t, W, H, now),
    },
    Entry {
        family: "Comparison · Ranking",
        name: "Parallel coordinates",
        build: |t, now| flow::parallel(t, W, H, now),
    },
    Entry {
        family: "Comparison · Ranking",
        name: "Pareto",
        build: |t, now| st::pareto(t, W, H, now),
    },
    Entry {
        family: "Comparison · Ranking",
        name: "Diverging bars",
        build: |t, now| st::diverging(t, W, H, now),
    },
    Entry {
        family: "Flow · Network",
        name: "Sankey",
        build: |t, now| flow::sankey_flow(t, W, H, now),
    },
    Entry {
        family: "Flow · Network",
        name: "Chord",
        build: |t, now| flow::chord_ring(t, S + 20.0, now),
    },
    Entry {
        family: "Flow · Network",
        name: "Split flow",
        build: |t, now| flow::split_flow(t, W, H, now),
    },
    Entry {
        family: "Flow · Network",
        name: "Network",
        build: |t, now| flow::network(t, W, H, now),
    },
    Entry {
        family: "Flow · Network",
        name: "Arc diagram",
        build: |t, now| flow::arc_diagram(t, W, H, now),
    },
    Entry {
        family: "Candlestick · Indicators",
        name: "Candlestick",
        build: |t, now| super::candles(t, W, H, now),
    },
    Entry {
        family: "Candlestick · Indicators",
        name: "Heikin-Ashi",
        build: |t, now| mk::heikin(t, W, H, now),
    },
    Entry {
        family: "Candlestick · Indicators",
        name: "Renko",
        build: |t, now| mk::renko_bricks(t, W, H, now),
    },
    Entry {
        family: "Candlestick · Indicators",
        name: "Order book depth",
        build: |t, now| mk::depth_book(t, W, H, now),
    },
    Entry {
        family: "Candlestick · Indicators",
        name: "Bollinger bands",
        build: |t, now| mk::bollinger(t, W, H, now),
    },
    Entry {
        family: "Candlestick · Indicators",
        name: "RSI and MACD",
        build: |t, now| mk::indicator_panels(t, W, H, now),
    },
    Entry {
        family: "Candlestick · Indicators",
        name: "Price and volume",
        build: |t, now| mk::price_volume(t, W, H, now),
    },
    Entry {
        family: "Time · Status · Pulse",
        name: "Gantt",
        build: |t, now| mk::gantt_chart(t, W, H, now),
    },
    Entry {
        family: "Time · Status · Pulse",
        name: "Event timeline",
        build: |t, now| mk::event_timeline(t, W, H, now),
    },
    Entry {
        family: "Time · Status · Pulse",
        name: "State spans",
        build: |t, now| mk::state_spans(t, W, H * 0.7, now),
    },
    Entry {
        family: "Time · Status · Pulse",
        name: "Control chart",
        build: |t, now| mk::control_chart(t, W, H, now),
    },
    Entry {
        family: "Time · Status · Pulse",
        name: "Span fan",
        build: |t, now| flow::span_fan(t, S + 20.0, now),
    },
    Entry {
        family: "Time · Status · Pulse",
        name: "Bubble timeline",
        build: |t, now| st::bubble_timeline(t, W, H * 0.7, now),
    },
    Entry {
        family: "Time · Status · Pulse",
        name: "Pulse: ECG, pleth, respiration",
        build: |t, now| mk::pulse_traces(t, W, H, now),
    },
    Entry {
        family: "Status · KPI",
        name: "Slot grid",
        build: |t, now| st::slot_grid(t, W, H * 0.7, now),
    },
    Entry {
        family: "Status · KPI",
        name: "Status strip",
        build: |t, now| st::status_strip(t, W, 28.0, now),
    },
    Entry {
        family: "Status · KPI",
        name: "Bucket bar",
        build: |t, now| st::bucket_bar(t, W * 0.7, H * 0.8, now),
    },
    Entry {
        family: "Status · KPI",
        name: "Stage bars",
        build: |t, now| st::stage_bars(t, W * 0.7, H * 0.8, now),
    },
    Entry {
        family: "Status · KPI",
        name: "Gradient scale",
        build: |t, now| st::gradient_scale(t, W, 48.0, now),
    },
    Entry {
        family: "Sparkline",
        name: "Line",
        build: |t, now| super::spark(t, W * 0.7, 70.0, now),
    },
    Entry {
        family: "Sparkline",
        name: "Bars",
        build: |t, now| basic::spark_kind(t, W * 0.7, 70.0, now, 0),
    },
    Entry {
        family: "Sparkline",
        name: "Step",
        build: |t, now| basic::spark_kind(t, W * 0.7, 70.0, now, 1),
    },
    Entry {
        family: "Sparkline",
        name: "Dots",
        build: |t, now| basic::spark_kind(t, W * 0.7, 70.0, now, 2),
    },
    Entry {
        family: "Sparkline",
        name: "Win / loss",
        build: |t, now| basic::spark_kind(t, W * 0.7, 70.0, now, 3),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_draws_finite_shapes_over_time() {
        let t = dodai_core::Theme::default();
        assert!(GALLERY.len() >= 90);
        for e in GALLERY {
            for now in [0.0, 1.7, 9.3] {
                let p = (e.build)(&t, now);
                assert!(
                    !p.fills.is_empty() || !p.lines.is_empty(),
                    "{}: empty",
                    e.name
                );
                let pts = p
                    .fills
                    .iter()
                    .flat_map(|f| &f.points)
                    .chain(p.lines.iter().flat_map(|l| &l.points));
                assert!(
                    pts.into_iter().all(|(x, y)| x.is_finite() && y.is_finite()),
                    "{}: not finite",
                    e.name
                );
            }
        }
    }

    #[test]
    fn names_are_unique_per_family() {
        let mut seen = std::collections::HashSet::new();
        for e in GALLERY {
            assert!(seen.insert((e.family, e.name)), "{} twice", e.name);
        }
    }
}
