//! Flows and steps: sankey, split flow, chord, arc diagram, funnel, waterfall.

use std::f32::consts::TAU;

use dodai_core::Theme;

use super::trends::GUTTER;
use super::Block;
use crate::sankey::{layout, Link};
use crate::scene::kit::{arc, Area, Canvas};
use crate::scene::{Anchor, Plot};

/// A ribbon between two vertical spans, as a polygon.
fn ribbon(x0: f32, y0: f32, x1: f32, y1: f32, h: f32) -> Vec<(f32, f32)> {
    let n = 24;
    let curve = |dy0: f32, dy1: f32| -> Vec<(f32, f32)> {
        (0..=n)
            .map(|i| {
                let f = i as f32 / n as f32;
                let s = f * f * (3.0 - 2.0 * f);
                (x0 + (x1 - x0) * f, y0 + dy0 + (y1 + dy1 - y0 - dy0) * s)
            })
            .collect()
    };
    let mut p = curve(0.0, 0.0);
    let mut b = curve(h, h);
    b.reverse();
    p.extend(b);
    p
}

/// Budget flows: income, the budget, teams, spend.
pub(super) fn sankey(t: &Theme, w: f32) -> Plot {
    let h = 290.0;
    let mut c = Canvas::new(t, w, h);
    let names = [
        "Wages · 50",
        "Grants · 20",
        "Sales · 30",
        "Budget · 100",
        "Staff · 45",
        "Ops · 35",
        "R&D · 20",
        "Payroll · 45",
        "Rent · 15",
        "Tools · 20",
    ];
    let links = [
        Link {
            from: 0,
            to: 3,
            value: 50.0,
        },
        Link {
            from: 1,
            to: 3,
            value: 20.0,
        },
        Link {
            from: 2,
            to: 3,
            value: 30.0,
        },
        Link {
            from: 3,
            to: 4,
            value: 45.0,
        },
        Link {
            from: 3,
            to: 5,
            value: 35.0,
        },
        Link {
            from: 3,
            to: 6,
            value: 20.0,
        },
        Link {
            from: 4,
            to: 7,
            value: 45.0,
        },
        Link {
            from: 5,
            to: 8,
            value: 15.0,
        },
        Link {
            from: 5,
            to: 9,
            value: 20.0,
        },
    ];
    let lay = layout(10, &links, 0.04);
    let a = Area::new(2.0, 2.0, w - 4.0, h - 6.0);
    let nw = 10.0;
    let cols = lay.columns.max(2);
    let x_of = |col: usize| a.x + (a.w - nw) * col as f32 / (cols - 1) as f32;
    let pal: Vec<_> = [0usize, 2, 3, 1, 7, 4, 5, 6, 3, 1]
        .iter()
        .map(|k| c.series(*k))
        .collect();
    let color = |i: usize| pal[i];
    for r in &lay.ribbons {
        let (fx, tx) = (x_of(lay.nodes[r.from].col) + nw, x_of(lay.nodes[r.to].col));
        c.fill(
            color(r.from).with_alpha(0.35),
            ribbon(fx, a.y + r.y_from * a.h, tx, a.y + r.y_to * a.h, r.h * a.h),
        );
    }
    for (i, n) in lay.nodes.iter().enumerate() {
        let x = x_of(n.col);
        c.rect(color(i), x, a.y + n.y * a.h, nw, n.h * a.h);
        let last = n.col + 1 == cols;
        let (tx, anchor) = if last {
            (x - 6.0, Anchor::End)
        } else {
            (x + nw + 6.0, Anchor::Start)
        };
        c.text(
            names[i],
            tx,
            a.y + (n.y + n.h / 2.0) * a.h,
            c.fs(),
            t.palette.text,
            anchor,
        );
    }
    c.finish()
}

/// One step of a split flow: label, value, the label it splits from, its group.
type Step = (
    &'static str,
    f32,
    Option<&'static str>,
    Option<&'static str>,
);

/// The split-flow chart of `steps`, `h` tall: blocks as wide as their amount, hung under the
/// slice of their parent they came from and joined by ribbons; every end branch runs on to
/// one bottom row, captioned with its share and amount. The gpui `SplitFlow`, same layout.
fn cascade_chart(t: &Theme, w: f32, h: f32, steps: &[Step], unit: &str) -> Plot {
    use crate::cascade::{self, Node, BLOCK, GAP, STREAM};
    let mut c = Canvas::new(t, w, h);
    let nodes: Vec<Node> = steps
        .iter()
        .enumerate()
        .map(|(i, s)| Node {
            parent: s.2.and_then(|p| steps[..i].iter().rposition(|q| q.0 == p)),
            value: s.1,
        })
        .collect();
    let (all, origin, pass) = cascade::reach_bottom(&nodes);
    let depth = cascade::levels(&all).into_iter().max().map_or(0, |m| m + 1);
    // Colour slot per group, in order of appearance; ungrouped steps take the next ones.
    let mut names: Vec<&str> = Vec::new();
    for g in steps.iter().filter_map(|s| s.3) {
        if !names.contains(&g) {
            names.push(g);
        }
    }
    let mut lone = names.len();
    let slots: Vec<usize> = steps
        .iter()
        .map(|s| match s.3 {
            Some(g) => names.iter().position(|n| *n == g).unwrap_or(0),
            None => {
                lone += 1;
                lone - 1
            }
        })
        .collect();
    let total: f32 = nodes
        .iter()
        .filter(|n| n.parent.is_none())
        .map(|n| n.value)
        .sum();
    let fs = c.fs();
    let big = t.typography.size_xl;
    let foot = fs * 1.4 + big * 1.3 + fs * 1.4 + 6.0;
    let (_, top) = cascade::rows(h - 4.0, depth, foot);
    let blocks = cascade::layout(&all, w, GAP);
    let seam = t.palette.background;
    for (i, bl) in blocks.iter().enumerate() {
        let Some(src) = bl.source else { continue };
        let col = c.series(slots[origin[i]]).with_alpha(STREAM);
        let y0 = top(bl.level - 1) + BLOCK + 2.0;
        c.fill(
            col,
            cascade::ribbon(src, (bl.x0, bl.x1), y0, top(bl.level) + 2.0, 20),
        );
    }
    let mut pills: Vec<[f32; 4]> = Vec::new();
    let mut taken: Vec<[f32; 4]> = Vec::new();
    let word = |s: &str, size: f32| s.chars().count() as f32 * size * 0.62;
    let hit = |a: &[f32; 4], b: &[f32; 4]| a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
    for (i, bl) in blocks.iter().enumerate() {
        let o = origin[i];
        if bl.x1 <= bl.x0 {
            continue;
        }
        let col = c.series(slots[o]);
        let ink = t.on(col);
        let y = top(bl.level) + 2.0;
        let carried = pass[i] && bl.level + 1 < depth;
        c.rect(
            if carried { col.with_alpha(STREAM) } else { col },
            bl.x0,
            y,
            bl.x1 - bl.x0,
            BLOCK,
        );
        if !pass[i] {
            c.line(
                seam.with_alpha(0.7),
                2.0,
                vec![(bl.x0, y + 1.0), (bl.x1, y + 1.0)],
            );
        }
        let (mid, room) = ((bl.x0 + bl.x1) / 2.0, bl.x1 - bl.x0 - 8.0);
        let name = steps[o].0.to_uppercase();
        let share = format!("{:.0}%", steps[o].1 / total.max(f32::EPSILON) * 100.0);
        let bottom = bl.level + 1 == depth;
        if !pass[i] && !bottom {
            if word(&name, fs) <= room {
                c.text(&name, mid, y + BLOCK * 0.28, fs, ink, Anchor::Middle);
                c.text(&share, mid, y + BLOCK * 0.68, big, ink, Anchor::Middle);
            } else {
                // Too narrow for its name: a pill on its ribbon that misses the other pills.
                let text = format!("{name} {share}");
                let half = word(&text, fs) / 2.0 + 6.0;
                let px = mid.clamp(half, (w - half).max(half));
                let next = top(bl.level + 1) + 2.0;
                let free = [0.45, 0.7, 0.2].into_iter().find_map(|f| {
                    let py = y + BLOCK + (next - y - BLOCK) * f;
                    let b = [
                        px - half,
                        py - fs * 0.7 - 3.0,
                        px + half,
                        py + fs * 0.7 + 3.0,
                    ];
                    pills.iter().all(|p| !hit(&b, p)).then_some((py, b))
                });
                if let Some((py, b)) = free {
                    c.rect(col, b[0], b[1], b[2] - b[0], b[3] - b[1]);
                    c.text(&text, px, py, fs, ink, Anchor::Middle);
                    pills.push(b);
                } else {
                    c.text(&share, mid, y + BLOCK / 2.0, fs, ink, Anchor::Middle);
                }
            }
        }
        if bottom {
            // Outcomes: name, share and amount under the bottom row.
            let y1 = y + BLOCK + 3.0;
            let amount = format!("{:.0} {unit}", steps[o].1);
            let mut put = |c: &mut Canvas<'_>, s: &str, size: f32, yy: f32, ink| {
                let half = word(s, size) / 2.0;
                let b = [mid - half, yy, mid + half, yy + size * 1.2];
                if taken.iter().all(|p| !hit(&b, p)) {
                    c.text(s, mid, yy + size * 0.6, size, ink, Anchor::Middle);
                    taken.push(b);
                    true
                } else {
                    false
                }
            };
            put(&mut c, &name, fs, y1, col);
            if put(&mut c, &share, big, y1 + fs * 1.4, col) {
                let muted = c.muted();
                put(&mut c, &amount, fs, y1 + fs * 1.4 + big * 1.3, muted);
            }
        }
    }
    c.finish()
}

/// Where 100 litres of rain go, and (tall) where fresh water goes.
pub(super) fn split_flows(t: &Theme, w: f32) -> Vec<Block> {
    let rain: [Step; 10] = [
        ("Rainfall", 100.0, None, None),
        ("Runoff", 55.0, Some("Rainfall"), Some("Over the ground")),
        (
            "Evaporation",
            30.0,
            Some("Rainfall"),
            Some("Back to the air"),
        ),
        (
            "Infiltration",
            15.0,
            Some("Rainfall"),
            Some("Into the ground"),
        ),
        (
            "Storm drains",
            40.0,
            Some("Runoff"),
            Some("Over the ground"),
        ),
        ("Streams", 15.0, Some("Runoff"), Some("Over the ground")),
        (
            "Shallow groundwater",
            10.0,
            Some("Infiltration"),
            Some("Into the ground"),
        ),
        (
            "Deep aquifer",
            5.0,
            Some("Infiltration"),
            Some("Into the ground"),
        ),
        (
            "Straight to rivers",
            28.0,
            Some("Storm drains"),
            Some("Over the ground"),
        ),
        ("Treated", 12.0, Some("Storm drains"), Some("Treated")),
    ];
    let fresh: [Step; 14] = [
        ("Fresh water drawn", 100.0, None, None),
        ("Farming", 70.0, Some("Fresh water drawn"), Some("Farming")),
        (
            "Industry",
            19.0,
            Some("Fresh water drawn"),
            Some("Industry"),
        ),
        ("Homes", 11.0, Some("Fresh water drawn"), Some("Homes")),
        ("Taken up by crops", 40.0, Some("Farming"), Some("Farming")),
        (
            "Lost from canals",
            15.0,
            Some("Farming"),
            Some("Back to nature"),
        ),
        (
            "Field runoff",
            15.0,
            Some("Farming"),
            Some("Back to nature"),
        ),
        ("Cooling", 15.0, Some("Industry"), Some("Industry")),
        ("Used up", 4.0, Some("Industry"), Some("Industry")),
        ("Wastewater", 9.0, Some("Homes"), Some("Homes")),
        ("Drunk & cooked", 2.0, Some("Homes"), Some("Homes")),
        (
            "Returned warm",
            15.0,
            Some("Cooling"),
            Some("Back to nature"),
        ),
        ("Treated", 5.0, Some("Wastewater"), Some("Back to nature")),
        ("Untreated", 4.0, Some("Wastewater"), Some("Polluted")),
    ];
    vec![
        Block {
            heading: "",
            plot: cascade_chart(t, w, 520.0, &rain, "L"),
        },
        Block {
            heading: "The tall form: where 100 units of fresh water go",
            plot: cascade_chart(t, w.min(560.0), 820.0, &fresh, "units"),
        },
    ]
}

/// Customers moving between plans.
pub(super) fn chord(t: &Theme, w: f32) -> Plot {
    let h = 340.0;
    let mut c = Canvas::new(t, w, h);
    let names = ["Free", "Basic", "Pro", "Team"];
    let m = vec![
        vec![30.0, 22.0, 6.0, 3.0],
        vec![8.0, 20.0, 16.0, 5.0],
        vec![2.0, 6.0, 24.0, 10.0],
        vec![5.0, 1.0, 4.0, 14.0],
    ];
    let lay = crate::chord::chord(&m, 0.02);
    let ctr = (w / 2.0, h / 2.0);
    let r = 128.0;
    let ang = |turn: f32| -TAU / 4.0 + turn * TAU;
    let pt = |turn: f32, rr: f32| (ctr.0 + rr * ang(turn).cos(), ctr.1 + rr * ang(turn).sin());
    let colors = [0usize, 1, 2, 3];
    for rb in &lay.ribbons {
        let bez = |a: (f32, f32), b: (f32, f32)| -> Vec<(f32, f32)> {
            (0..=16)
                .map(|i| {
                    let f = i as f32 / 16.0;
                    let q = (1.0 - f) * (1.0 - f);
                    (
                        q * a.0 + 2.0 * f * (1.0 - f) * ctr.0 + f * f * b.0,
                        q * a.1 + 2.0 * f * (1.0 - f) * ctr.1 + f * f * b.1,
                    )
                })
                .collect()
        };
        let mut p: Vec<(f32, f32)> = arc(ctr, r - 6.0, ang(rb.source.0), ang(rb.source.1));
        p.extend(bez(pt(rb.source.1, r - 6.0), pt(rb.target.0, r - 6.0)));
        p.extend(arc(ctr, r - 6.0, ang(rb.target.0), ang(rb.target.1)));
        p.extend(bez(pt(rb.target.1, r - 6.0), pt(rb.source.0, r - 6.0)));
        c.fill(c.series(colors[rb.from]).with_alpha(0.4), p);
    }
    for (i, (s, e)) in lay.groups.iter().enumerate() {
        c.line(c.series(colors[i]), 9.0, arc(ctr, r, ang(*s), ang(*e)));
        let mid = pt((s + e) / 2.0, r + 24.0);
        c.text(
            names[i],
            mid.0,
            mid.1,
            c.fs(),
            t.palette.text,
            Anchor::Middle,
        );
    }
    c.finish()
}

/// A team's links in a row.
pub(super) fn arc_diagram(t: &Theme, w: f32) -> Plot {
    let h = 230.0;
    let mut c = Canvas::new(t, w, h);
    let names = [
        "Ada", "Bo", "Cy", "Dee", "Eli", "Fay", "Gus", "Hal", "Ivy", "Jo",
    ];
    let base = h - 56.0;
    let x = |i: usize| 20.0 + (w - 40.0) * i as f32 / 9.0;
    let links = [
        (0, 9),
        (0, 1),
        (0, 2),
        (1, 2),
        (2, 3),
        (3, 4),
        (3, 5),
        (4, 5),
        (5, 6),
        (6, 7),
        (6, 8),
        (7, 8),
        (8, 9),
    ];
    for (a, b) in links {
        let (xa, xb) = (x(a), x(b));
        let (cx, r) = ((xa + xb) / 2.0, (xb - xa) / 2.0);
        let pts: Vec<(f32, f32)> = (0..=48)
            .map(|k| {
                let ang = TAU / 2.0 * k as f32 / 48.0;
                (
                    cx - r * ang.cos(),
                    base - r * ang.sin() * if b - a > 2 { 0.62 } else { 0.9 },
                )
            })
            .collect();
        c.line(c.series(a).with_alpha(0.85), 1.8, pts);
    }
    for (i, n) in names.iter().enumerate() {
        c.disc(c.series(i), (x(i), base), 6.0);
        c.note(*n, x(i), base + 26.0, Anchor::Middle);
    }
    c.finish()
}

/// Visits down to paid.
pub(super) fn funnel(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 226.0);
    let stages = [
        ("Visits · 1k (100%)", 1.0),
        ("Signups · 620 (62%)", 0.62),
        ("Trials · 340 (34%)", 0.34),
        ("Paid · 120 (12%)", 0.12),
    ];
    let sh = 52.0;
    let cx = w / 2.0;
    for (i, (name, f)) in stages.iter().enumerate() {
        let next = stages.get(i + 1).map_or(*f * 0.6, |s| s.1);
        let (y, top, bot) = (
            2.0 + sh * i as f32,
            f * (w - 4.0) / 2.0,
            next * (w - 4.0) / 2.0,
        );
        c.fill(
            c.series(i),
            vec![
                (cx - top, y),
                (cx + top, y),
                (cx + bot, y + sh - 1.0),
                (cx - bot, y + sh - 1.0),
            ],
        );
        c.text(
            *name,
            cx,
            y + sh / 2.0,
            c.fs(),
            t.palette.background,
            Anchor::Middle,
        );
    }
    c.finish()
}

/// A revenue bridge.
pub(super) fn waterfall(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 232.0);
    let a = Area::new(GUTTER + 6.0, 8.0, w - GUTTER - 14.0, 190.0);
    let ticks = [0.0, 20.0, 40.0, 60.0, 80.0];
    c.y_axis(a, 0.0, 80.0, &ticks, &|v| format!("${v:.0}k"));
    let steps = [
        ("Start", 44.0),
        ("Sales", 26.0),
        ("Refunds", -7.0),
        ("Ads", -4.0),
        ("Upsell", 9.0),
    ];
    let mut level = 0.0;
    let n = steps.len() + 1;
    let slot = a.w / n as f32;
    for (i, (name, d)) in steps.iter().enumerate() {
        let (lo, hi) = if i == 0 {
            (0.0, *d)
        } else if *d >= 0.0 {
            (level, level + d)
        } else {
            (level + d, level)
        };
        let col = if *d >= 0.0 {
            t.palette.success
        } else {
            t.palette.danger
        };
        let (y0, y1) = (a.vy(hi, 0.0, 80.0), a.vy(lo, 0.0, 80.0));
        c.rrect(
            col,
            a.x + slot * i as f32 + slot * 0.2,
            y0,
            slot * 0.6,
            y1 - y0,
            8.0,
        );
        level += d;
        c.note(*name, a.slot(i, n), a.bottom() + 14.0, Anchor::Middle);
    }
    let y0 = a.vy(level, 0.0, 80.0);
    c.rrect(
        t.palette.primary,
        a.x + slot * (n - 1) as f32 + slot * 0.2,
        y0,
        slot * 0.6,
        a.bottom() - y0,
        8.0,
    );
    c.note("Total", a.slot(n - 1, n), a.bottom() + 14.0, Anchor::Middle);
    c.finish()
}

pub(super) fn blocks(plot: Plot, heading: &'static str) -> Vec<Block> {
    vec![Block { heading, plot }]
}
