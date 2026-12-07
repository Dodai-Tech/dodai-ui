//! The Charts page as scenes: one entry per section of the gpui showcase, each drawn with the
//! same data, axes, labels and legends, so every toolkit that paints a [`Plot`] shows the same
//! charts as gpui.

use super::Plot;
use dodai_core::Theme;

mod bars;
mod dash;
mod dist;
mod fields;
mod flows;
mod market;
mod parts;
mod series;
mod status;
mod trends;

/// One chart of a section, with an optional heading above it.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    /// A heading above the chart (`""` for none).
    pub heading: &'static str,
    /// The chart.
    pub plot: Plot,
}

/// One section of the Charts page.
#[derive(Clone, Copy)]
pub struct Entry {
    /// The section title (the gpui showcase's).
    pub title: &'static str,
    /// A line of explanation above the charts (`""` for none).
    pub note: &'static str,
    /// The hint under the charts (`""` for none).
    pub hint: &'static str,
    /// Draws the charts for a theme, at animation time `now` seconds, `w` px wide.
    pub build: fn(&Theme, f32, f32) -> Vec<Block>,
}

fn one(plot: Plot) -> Vec<Block> {
    vec![Block { heading: "", plot }]
}

/// Every section, in the gpui showcase's order.
pub const SECTIONS: &[Entry] = &[
    Entry {
        title: "Line · area",
        note: "",
        hint: "",
        build: |t, _, w| one(trends::line_area(t, w)),
    },
    Entry {
        title: "Time axis",
        note: "",
        hint: "",
        build: |t, _, w| trends::time_axis(t, w),
    },
    Entry {
        title: "Band",
        note: "Series::band: a forecast and its widening range, under the line.",
        hint: "",
        build: |t, _, w| one(trends::band(t, w)),
    },
    Entry {
        title: "Stacked area",
        note: "",
        hint: "Hover a layer",
        build: |t, _, w| {
            vec![Block {
                heading: "Traffic by source",
                plot: trends::stacked(t, w),
            }]
        },
    },
    Entry {
        title: "Stream",
        note: "StackOffset::Wiggle: the stack floats so the layers bend least.",
        hint: "Hover a layer",
        build: |t, _, w| one(trends::stream(t, w, false)),
    },
    Entry {
        title: "Horizon",
        note: "Latency off its baseline per host, folded into 3 bands.",
        hint: "Hover a strip",
        build: |t, _, w| one(trends::horizon(t, w)),
    },
    Entry {
        title: "Sparkline",
        note: "",
        hint: "",
        build: |t, _, w| one(series::sparklines(t, w)),
    },
    Entry {
        title: "Calendar heatmap",
        note: "",
        hint: "Hover a day",
        build: |t, _, w| {
            vec![Block {
                heading: "Calendar heatmap",
                plot: series::calendar(t, w),
            }]
        },
    },
    Entry {
        title: "Control chart",
        note: "Fill weight per batch, limits from the first 20: one spike, then a shift from batch 23 that the run rule catches.",
        hint: "",
        build: |t, _, w| one(series::control(t, w)),
    },
    Entry {
        title: "Event timeline",
        note: "Service states through a day (hours).",
        hint: "Hover a span",
        build: |t, _, w| one(series::event_timeline(t, w)),
    },
    Entry {
        title: "Span fan",
        note: "Empires: spoke length is how long each lasted (rings mark the centuries), the heavy stretch its peak, and the dot and name its largest extent (million km², by area). Approximate figures.",
        hint: "",
        build: |t, _, w| one(series::span_fan(t, w)),
    },
    Entry {
        title: "Peak range",
        note: "Pollen season: a typical year's weekly airborne pollen by plant (illustrative, mid-latitude city).",
        hint: "Hover a peak",
        build: |t, _, w| one(series::peaks(t, w)),
    },
    Entry {
        title: "Bubble timeline",
        note: "Big volcanic eruptions since 1800: bubble area the volume thrown out (km³ of rock and ash, approximate), coloured by region. Click a region to hide it.",
        hint: "Hover a bubble · click a group to hide it",
        build: |t, _, w| one(series::bubble_timeline(t, w)),
    },
    Entry {
        title: "Bar",
        note: "",
        hint: "Hover a bar",
        build: |t, _, w| one(bars::bar(t, w)),
    },
    Entry {
        title: "Bullet",
        note: "",
        hint: "",
        build: |t, _, w| one(bars::bullet(t, w)),
    },
    Entry {
        title: "Paired bars",
        note: "",
        hint: "",
        build: |t, _, w| {
            vec![Block {
                heading: "Paired bars",
                plot: bars::paired(t, w),
            }]
        },
    },
    Entry {
        title: "Lollipop · Dumbbell",
        note: "",
        hint: "",
        build: |t, _, w| vec![
            Block {
                heading: "Lollipop",
                plot: bars::lollipop(t, w),
            },
            Block {
                heading: "Dumbbell",
                plot: bars::dumbbell(t, w),
            },
        ],
    },
    Entry {
        title: "Slope",
        note: "",
        hint: "Hover a line",
        build: |t, _, w| {
            vec![Block {
                heading: "Slope",
                plot: bars::slope(t, w),
            }]
        },
    },
    Entry {
        title: "Bump",
        note: "Standings by week: who overtook whom. Hover a week for the table.",
        hint: "",
        build: |t, _, w| one(bars::bump(t, w)),
    },
    Entry {
        title: "Radar",
        note: "",
        hint: "",
        build: |t, _, w| one(bars::radar(t, w)),
    },
    Entry {
        title: "Pareto",
        note: "Support tickets by cause; the first few make 80 % of the work.",
        hint: "Hover a bar",
        build: |t, _, w| one(bars::pareto(t, w)),
    },
    Entry {
        title: "Diverging bars",
        note: "Survey answers around neutral; split 2.5 puts neutral across the centre.",
        hint: "Hover a segment",
        build: |t, _, w| bars::diverging(t, w),
    },
    Entry {
        title: "Pie",
        note: "",
        hint: "",
        build: |t, _, w| one(bars::pies(t, w)),
    },
    Entry {
        title: "Donut",
        note: "",
        hint: "",
        build: |t, _, w| one(bars::donuts(t, w)),
    },
    Entry {
        title: "Treemap",
        note: "",
        hint: "",
        build: |t, _, w| {
            vec![Block {
                heading: "Code by language",
                plot: parts::treemap(t, w),
            }]
        },
    },
    Entry {
        title: "Sunburst",
        note: "A budget as nested rings: inner ring by area, outer by team.",
        hint: "Hover a segment",
        build: |t, _, w| one(parts::sunburst(t, w)),
    },
    Entry {
        title: "Icicle",
        note: "The same budget as rows, top level first.",
        hint: "Hover a node",
        build: |t, _, w| one(parts::icicle(t, w)),
    },
    Entry {
        title: "Circle packing",
        note: "The same budget as circles inside circles: each team by area, each area a ring around its teams.",
        hint: "Hover a circle",
        build: |t, _, w| one(parts::circle_packing(t, w)),
    },
    Entry {
        title: "Proportional squares",
        note: "Yearly spend, one square per item: sizes three orders of magnitude apart stay comparable.",
        hint: "Hover a square · click a group to hide it",
        build: |t, _, w| one(parts::squares(t, w)),
    },
    Entry {
        title: "Waffle",
        note: "100 cells, one per percent of traffic.",
        hint: "Hover a cell",
        build: |t, _, w| one(parts::waffle(t, w)),
    },
    Entry {
        title: "Marimekko",
        note: "Column width is a region's revenue, the split its product mix.",
        hint: "Hover a tile",
        build: |t, _, w| one(dist::marimekko(t, w)),
    },
    Entry {
        title: "Radial bar",
        note: "",
        hint: "",
        build: |t, _, w| one(dist::radial_bar(t, w)),
    },
    Entry {
        title: "100% stacked",
        note: "StackOffset::Expand: every step stretched to 100%.",
        hint: "Hover a layer",
        build: |t, _, w| one(trends::stream(t, w, true)),
    },
    Entry {
        title: "Shard map",
        note: "Languages by first-language speakers (millions, approximate), grouped by family.",
        hint: "",
        build: |t, _, w| one(dist::shard_map(t, w)),
    },
    Entry {
        title: "Histogram",
        note: "",
        hint: "",
        build: |t, _, w| {
            vec![Block {
                heading: "Latency distribution",
                plot: dist::histogram(t, w),
            }]
        },
    },
    Entry {
        title: "Box plot",
        note: "",
        hint: "Hover a box",
        build: |t, _, w| {
            vec![Block {
                heading: "Box plot",
                plot: dist::box_plot(t, w),
            }]
        },
    },
    Entry {
        title: "Violin",
        note: "",
        hint: "",
        build: |t, _, w| {
            vec![Block {
                heading: "Violin",
                plot: dist::violin(t, w),
            }]
        },
    },
    Entry {
        title: "Ridgeline",
        note: "One distribution per month on a shared axis.",
        hint: "Hover a ridge",
        build: |t, _, w| one(dist::ridgeline(t, w)),
    },
    Entry {
        title: "Beeswarm",
        note: "Every response time, per endpoint.",
        hint: "Hover a dot",
        build: |t, _, w| one(dist::beeswarm(t, w)),
    },
    Entry {
        title: "Bubble swarm",
        note: "Ventures by yearly growth, sized by revenue: the leaders and the giants at a glance.",
        hint: "Hover a bubble · click a group to hide it",
        build: |t, _, w| one(dist::bubble_swarm(t, w)),
    },
    Entry {
        title: "ECDF",
        note: "Share of requests at or under each latency; the lines mark 50 % and 90 %.",
        hint: "Hover a curve",
        build: |t, _, w| one(dist::ecdf(t, w)),
    },
    Entry {
        title: "Error bars",
        note: "Effect of each change with its 95 % interval; the line is no effect.",
        hint: "Hover a row",
        build: |t, _, w| one(dist::error_bars(t, w)),
    },
    Entry {
        title: "Scatter",
        note: "",
        hint: "",
        build: |t, _, w| one(fields::scatter(t, w)),
    },
    Entry {
        title: "Heatmap",
        note: "",
        hint: "hover a cell",
        build: |t, _, w| one(fields::heatmap(t, w)),
    },
    Entry {
        title: "Hexbin",
        note: "1 500 points binned into hexagons; darker holds more.",
        hint: "Hover a hexagon",
        build: |t, _, w| one(fields::hexbin(t, w)),
    },
    Entry {
        title: "Voronoi diagram",
        note: "Which depot is nearest, anywhere on the map (illustrative sites); the lines join depots whose areas touch.",
        hint: "Hover anywhere: the nearest point",
        build: |t, _, w| one(fields::voronoi(t, w, fields::Vor::Plain)),
    },
    Entry {
        title: "Voronoi heatmap",
        note: "Each depot's cell coloured by its load (illustrative), fading with distance from the depot.",
        hint: "Hover anywhere: the nearest point",
        build: |t, _, w| one(fields::voronoi(t, w, fields::Vor::Heat)),
    },
    Entry {
        title: "Voronoi territories",
        note: "Depots of one region merge into a territory; the Manhattan distance gives boxy borders.",
        hint: "Hover anywhere: the nearest point",
        build: |t, _, w| one(fields::voronoi(t, w, fields::Vor::Territory)),
    },
    Entry {
        title: "Voronoi power diagram",
        note: "Heavier depots own larger cells; relaxing 4 steps evens the layout out.",
        hint: "Hover anywhere: the nearest point",
        build: |t, _, w| one(fields::voronoi(t, w, fields::Vor::Power)),
    },
    Entry {
        title: "Voronoi pie",
        note: "A pie made of weighted Voronoi cells inside a disc.",
        hint: "Hover anywhere: the nearest point",
        build: |t, _, w| one(fields::voronoi_pie(t, w)),
    },
    Entry {
        title: "Voronoi mosaic",
        note: "900 points sampled from a bright blob, relaxed so they crowd where it is bright.",
        hint: "Hover anywhere: the nearest point",
        build: |t, _, w| one(fields::voronoi_mosaic(t, w)),
    },
    Entry {
        title: "Parallel coordinates",
        note: "Five cars across four measures; each axis has its own scale.",
        hint: "Hover a line",
        build: |t, _, w| one(fields::parallel(t, w)),
    },
    Entry {
        title: "Network graph",
        note: "Who works with whom: three teams joined by a few people.",
        hint: "Hover a node",
        build: |t, _, w| one(fields::network(t, w)),
    },
    Entry {
        title: "Time scatter",
        note: "Suspension bridges: main span by year opened, bubble area the bridge's length, rings carry rail too; the line is the trend. Approximate figures.",
        hint: "Hover a point · click a group to hide it",
        build: |t, _, w| one(fields::time_scatter(t, w)),
    },
    Entry {
        title: "Sankey",
        note: "",
        hint: "Hover a node or a flow",
        build: |t, _, w| flows::blocks(flows::sankey(t, w), "Sankey"),
    },
    Entry {
        title: "Split flow",
        note: "Where 100 litres of rain falling on a paved city go (a typical urban water balance, rounded).",
        hint: "Hover a block",
        build: |t, _, w| one(flows::split_flow(t, w)),
    },
    Entry {
        title: "Chord",
        note: "Customers moving between plans over a year.",
        hint: "Hover a group",
        build: |t, _, w| one(flows::chord(t, w)),
    },
    Entry {
        title: "Arc diagram",
        note: "The same team links with everyone in a row.",
        hint: "Hover a node",
        build: |t, _, w| one(flows::arc_diagram(t, w)),
    },
    Entry {
        title: "Funnel",
        note: "",
        hint: "",
        build: |t, _, w| flows::blocks(flows::funnel(t, w), "Conversion funnel"),
    },
    Entry {
        title: "Waterfall",
        note: "",
        hint: "",
        build: |t, _, w| flows::blocks(flows::waterfall(t, w), "Revenue bridge"),
    },
    Entry {
        title: "Candlestick",
        note: "",
        hint: "",
        build: |t, _, w| market::candlestick(t, w),
    },
    Entry {
        title: "Renko",
        note: "",
        hint: "",
        build: |t, _, w| flows::blocks(market::renko(t, w), "Renko · 2.0 bricks"),
    },
    Entry {
        title: "Order book depth",
        note: "",
        hint: "",
        build: |t, _, w| flows::blocks(market::depth(t, w), "Order book depth"),
    },
    Entry {
        title: "Secondary axis",
        note: "",
        hint: "",
        build: |t, _, w| flows::blocks(market::secondary(t, w), "Secondary y axis"),
    },
    Entry {
        title: "Chart stack",
        note: "",
        hint: "",
        build: |t, _, w| one(market::stack(t, w)),
    },
    Entry {
        title: "Gantt",
        note: "",
        hint: "",
        build: |t, _, w| flows::blocks(market::gantt(t, w), "Release plan"),
    },
    Entry {
        title: "Slot grid",
        note: "A radio channel plan: click a channel to exclude it from use (again to bring it back).",
        hint: "",
        build: |t, _, w| one(status::slot_grid(t, w)),
    },
    Entry {
        title: "Status strip",
        note: "A day of health in one strip: a short warning and an outage.",
        hint: "Hover a span",
        build: |t, _, w| one(status::status_strip(t, w)),
    },
    Entry {
        title: "Bucket bar",
        note: "Radios by retry rate, worst left; only the 5–10 % bucket holds one.",
        hint: "Hover a bucket",
        build: |t, _, w| one(status::bucket_bar(t, w)),
    },
    Entry {
        title: "Stage bars",
        note: "Connection success per step: it fades to amber below 95 % and to red at 80 %.",
        hint: "Hover a stage",
        build: |t, _, w| one(status::stage_bars(t, w)),
    },
    Entry {
        title: "Gradient scale",
        note: "Signal strength in dBm: weak on the left, strong on the right.",
        hint: "Hover the scale",
        build: |t, _, w| one(status::gradient_scale(t, w)),
    },
    Entry {
        title: "KPI tile",
        note: "",
        hint: "",
        build: |t, _, w| one(status::kpi_tiles(t, w)),
    },
    Entry {
        title: "Live throughput",
        note: "A network speed test in the netrunner style: each transfer fills its own window during its phase. Stock Sparkline (peak guide), Bullet (clean scale, peak tick), LineChart (axis titles), Stepper and Panel only.",
        hint: "",
        build: |t, now, w| one(dash::live_throughput(t, w, now)),
    },
    Entry {
        title: "Network overview",
        note: "",
        hint: "Hover a span",
        build: |t, _, w| one(dash::network_overview(t, w)),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Every demo draws something finite, with text, at the page's width.
    #[test]
    fn every_demo_draws_finite_shapes() {
        let t = Theme::default();
        for e in SECTIONS {
            let blocks = (e.build)(&t, 1.0, 640.0);
            assert!(!blocks.is_empty(), "{}", e.title);
            for b in blocks {
                let p = &b.plot;
                assert!(p.w > 0.0 && p.h > 0.0, "{}: empty size", e.title);
                assert!(
                    !p.fills.is_empty() || !p.lines.is_empty(),
                    "{}: draws nothing",
                    e.title
                );
                let pts = p
                    .fills
                    .iter()
                    .flat_map(|f| &f.points)
                    .chain(p.lines.iter().flat_map(|l| &l.points));
                for (x, y) in pts {
                    assert!(x.is_finite() && y.is_finite(), "{}: not finite", e.title);
                }
                for l in &p.texts {
                    assert!(l.x.is_finite() && l.y.is_finite(), "{}: text", e.title);
                }
            }
        }
    }

    /// Titles are unique.
    #[test]
    fn titles_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for e in SECTIONS {
            assert!(seen.insert(e.title), "{} twice", e.title);
        }
    }
}
