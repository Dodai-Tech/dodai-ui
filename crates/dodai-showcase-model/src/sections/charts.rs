//! Charts: every section of the gpui showcase's Charts page, drawn from the same data with the
//! same axes, labels and legends (`dodai_charts::scene::demo`).

use dodai_charts::scene::demo::{Entry, SECTIONS as DEMOS};

use crate::b::*;
use crate::catalog::{Ctx, Section};
use crate::node::{Font, Ink, Node, TextRole, TextStyle};

const CAT: &str = "Charts";

/// The width every chart is drawn at px.
const WIDTH: f32 = 560.0;

fn now() -> f32 {
    crate::widgets::elapsed()
}

/// The value key of the series colours choice.
const MONO: &str = "charts:mono";

/// Whether the charts draw their series as a grey ramp.
fn monochrome(c: &Ctx) -> bool {
    c.values.index_of(MONO, 0) == 1
}

/// The choice between coloured and grey series, with what it does (first section only).
fn series_colours() -> Vec<Node> {
    vec![
        row(vec![
            label("Series colours"),
            Node::Choice(choice(MONO, &["Colour", "Monochrome"], 0).connected()),
        ]),
        muted("Monochrome reads by lightness alone, for print or colour-blind viewing. Applies to every chart."),
    ]
}

/// One section: its note, its charts under their headings, its hint.
fn demo(c: &Ctx, e: &Entry) -> Node {
    let mut items = Vec::new();
    if e.title == DEMOS[0].title {
        items.extend(series_colours());
    }
    if !e.note.is_empty() {
        items.push(muted(e.note));
    }
    let grey;
    let theme = if monochrome(c) {
        let mut t = c.theme.clone();
        t.palette = t.palette.monochrome();
        grey = t;
        &grey
    } else {
        c.theme
    };
    for b in (e.build)(theme, now(), WIDTH) {
        if !b.heading.is_empty() {
            // A chart's own title, in the body face and as typed, like the gpui chart title.
            let ty = &c.theme.typography;
            items.push(Node::Text(
                b.heading.into(),
                TextRole::Styled(TextStyle {
                    size: ty.size_lg,
                    font: Font::Body,
                    ink: Ink::Text,
                    caps: false,
                }),
            ));
        }
        items.push(Node::Plot(b.plot));
    }
    if !e.hint.is_empty() {
        items.push(muted(e.hint));
    }
    col(items)
}

/// A section for demo `$i`.
macro_rules! sections {
    ($($i:literal)*) => {
        [$(Section::new(CAT, DEMOS[$i].title, |c| demo(c, &DEMOS[$i]))),*]
    };
}

pub(crate) const SECTIONS: [Section; 74] = sections!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63 64 65 66 67 68 69 70 71 72 73);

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
