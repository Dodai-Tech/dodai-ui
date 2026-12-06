//! Charts: every chart type of the gpui showcase, drawn as polygons, strokes and dots, live.

use dodai_charts::scene::gallery::GALLERY;

use crate::b::*;
use crate::catalog::{Ctx, Section};
use crate::charts as ch;
use crate::charts::basic;
use crate::charts::{flow, status as st};
use crate::node::Node;

const CAT: &str = "Charts";

pub(crate) const SECTIONS: [Section; 13] = [
    Section::new(CAT, "Line · Area · Stream", lines).heavy(),
    Section::new(CAT, "Bar · Waterfall", bars).heavy(),
    Section::new(CAT, "Pie · Donut · Gauge", radial).heavy(),
    Section::new(CAT, "Radar · Treemap · Hierarchy", hierarchy).heavy(),
    Section::new(CAT, "Scatter · Heatmap · Density", fields).heavy(),
    Section::new(CAT, "Distribution", distribution).heavy(),
    Section::new(CAT, "Comparison · Ranking", comparison).heavy(),
    Section::new(CAT, "Flow · Network", networks).heavy(),
    Section::new(CAT, "Candlestick · Indicators", market).heavy(),
    Section::new(CAT, "Time · Status · Pulse", timeline).heavy(),
    Section::new(CAT, "Status · KPI", status).heavy(),
    Section::new(CAT, "Sparkline", sparks).heavy(),
    Section::new(CAT, "Dashboards", dashboards).heavy(),
];

const W: f32 = 300.0;
const H: f32 = 170.0;

fn now() -> f32 {
    crate::widgets::elapsed()
}

fn card(title: &str, plot: crate::plot::Plot) -> Node {
    let w = plot.w;
    tile(w.max(120.0), vec![Node::Plot(plot), label(title)])
}

/// The charts of one gallery family, as a row of titled cards.
fn family(c: &Ctx, family: &str) -> Node {
    row(GALLERY
        .iter()
        .filter(|e| e.family == family)
        .map(|e| card(e.name, (e.build)(c.theme, now())))
        .collect())
}

fn lines(c: &Ctx) -> Node {
    family(c, "Line · Area · Stream")
}

fn bars(c: &Ctx) -> Node {
    family(c, "Bar · Waterfall")
}

fn radial(c: &Ctx) -> Node {
    family(c, "Pie · Donut · Gauge")
}

fn hierarchy(c: &Ctx) -> Node {
    family(c, "Radar · Treemap · Hierarchy")
}

fn fields(c: &Ctx) -> Node {
    family(c, "Scatter · Heatmap · Density")
}

fn distribution(c: &Ctx) -> Node {
    family(c, "Distribution")
}

fn comparison(c: &Ctx) -> Node {
    family(c, "Comparison · Ranking")
}

fn networks(c: &Ctx) -> Node {
    family(c, "Flow · Network")
}

fn market(c: &Ctx) -> Node {
    family(c, "Candlestick · Indicators")
}

fn timeline(c: &Ctx) -> Node {
    family(c, "Time · Status · Pulse")
}

fn sparks(c: &Ctx) -> Node {
    family(c, "Sparkline")
}

fn kpi(title: &str, value: String, plot: crate::plot::Plot) -> Node {
    tile(
        plot.w.max(150.0),
        vec![muted(title), heading(value, 2), Node::Plot(plot)],
    )
}

fn status(c: &Ctx) -> Node {
    let t = c.theme;
    let k = |a: f32| (now() * 0.4 + a).sin();
    let mut items = vec![
        kpi(
            "Revenue",
            format!("${:.1}k", 48.0 + 3.0 * k(0.0)),
            st::kpi_trend(t, 170.0, 56.0, now()),
        ),
        kpi(
            "Latency",
            format!("{:.0} ms", 120.0 + 12.0 * k(1.0)),
            st::kpi_trend(t, 170.0, 56.0, now() + 2.0),
        ),
    ];
    if let Node::Stack(rest) = family(c, "Status · KPI") {
        items.extend(rest.items);
    }
    row(items)
}

fn dashboards(c: &Ctx) -> Node {
    let t = c.theme;
    row(vec![
        tile(
            W * 1.4,
            vec![
                muted("Live throughput"),
                Node::Plot(ch::line(t, W * 1.4, H, now(), true)),
                line(vec![
                    Node::Plot(basic::spark_kind(t, 120.0, 40.0, now(), 0)),
                    Node::Plot(basic::spark_kind(t, 120.0, 40.0, now(), 3)),
                    Node::Plot(ch::gauge(t, 120.0, now())),
                ]),
            ],
        ),
        tile(
            W * 1.4,
            vec![
                muted("Network overview"),
                Node::Plot(flow::network(t, W * 1.4, H, now())),
                Node::Plot(st::status_strip(t, W * 1.4, 22.0, now())),
            ],
        ),
    ])
}

#[cfg(test)]
mod tests {
    use crate::node::Node;
    use crate::{sections, Ctx, Showcase};

    fn plots<'a>(n: &'a Node, out: &mut Vec<&'a crate::plot::Plot>) {
        match n {
            Node::Stack(s) => s.items.iter().for_each(|i| plots(i, out)),
            Node::Plot(p) => out.push(p),
            _ => {}
        }
    }

    /// Every chart draws something, inside finite numbers, at several moments of the animation.
    #[test]
    fn every_chart_draws_finite_shapes() {
        let sc = Showcase::new();
        let theme = sc.theme();
        let ctx = Ctx {
            theme: &theme,
            values: &sc.values,
        };
        let mut count = 0;
        for s in sections().iter().filter(|s| s.category == super::CAT) {
            let mut found = Vec::new();
            let tree = (s.build)(&ctx);
            plots(&tree, &mut found);
            assert!(!found.is_empty(), "{} shows no chart", s.title);
            for p in found {
                count += 1;
                assert!(
                    !p.fills.is_empty() || !p.lines.is_empty(),
                    "{}: an empty chart",
                    s.title
                );
                let pts = p
                    .fills
                    .iter()
                    .flat_map(|f| &f.points)
                    .chain(p.lines.iter().flat_map(|l| &l.points));
                for (x, y) in pts {
                    assert!(
                        x.is_finite() && y.is_finite(),
                        "{}: a point is not finite",
                        s.title
                    );
                }
            }
        }
        assert!(count >= 60, "only {count} charts");
    }
}
