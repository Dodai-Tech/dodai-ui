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

/// Where 100 litres of rain go.
pub(super) fn split_flow(t: &Theme, w: f32) -> Plot {
    let h = 520.0;
    let mut c = Canvas::new(t, w, h);
    let a = Area::new(0.0, 2.0, w, h - 4.0);
    let ink = t.palette.text;
    let bg = t.palette.background;
    let u = a.w / 100.0;
    // Row 0: rainfall.
    c.rect(ink.with_alpha(0.8), a.x, a.y, a.w, 42.0);
    c.text(
        "RAINFALL",
        a.fx(0.5),
        a.y + 11.0,
        c.fs(),
        bg,
        Anchor::Middle,
    );
    c.text(
        "100%",
        a.fx(0.5),
        a.y + 28.0,
        c.fs() * 1.6,
        bg,
        Anchor::Middle,
    );
    let band = |c: &mut Canvas<'_>, x0: f32, x1: f32, y0: f32, y1: f32, k: usize| {
        let col = c.series(k);
        c.fill(
            col.with_alpha(0.32),
            vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
        );
    };
    // Row 1: runoff, evaporation, infiltration.
    let (y1, hh) = (a.y + 42.0 + 88.0, 42.0);
    let spans = [
        ("RUNOFF", 55.0, 0usize),
        ("EVAPORATION", 30.0, 1),
        ("INFILTRATION", 15.0, 2),
    ];
    let mut x = a.x;
    let mut xs = Vec::new();
    for (name, v, k) in spans {
        band(&mut c, x, x + v * u, a.y + 42.0, y1, k);
        c.rect(c.series(k), x, y1, v * u - 2.0, hh);
        c.text(name, x + v * u / 2.0, y1 + 12.0, c.fs(), bg, Anchor::Middle);
        c.text(
            format!("{v:.0}%"),
            x + v * u / 2.0,
            y1 + 30.0,
            c.fs() * 1.6,
            bg,
            Anchor::Middle,
        );
        xs.push(x);
        x += v * u;
    }
    // Row 2: runoff splits into storm drains and streams; infiltration into groundwater.
    let y2 = y1 + hh + 120.0;
    band(&mut c, xs[0], xs[0] + 40.0 * u, y1 + hh, y2, 0);
    band(&mut c, xs[0] + 40.0 * u, xs[0] + 55.0 * u, y1 + hh, y2, 0);
    c.rect(c.series(0), xs[0], y2, 40.0 * u - 2.0, hh);
    c.text(
        "STORM DRAINS",
        xs[0] + 20.0 * u,
        y2 + 12.0,
        c.fs(),
        bg,
        Anchor::Middle,
    );
    c.text(
        "40%",
        xs[0] + 20.0 * u,
        y2 + 30.0,
        c.fs() * 1.6,
        bg,
        Anchor::Middle,
    );
    c.rect(c.series(0), xs[0] + 40.0 * u, y2, 15.0 * u - 2.0, hh);
    c.text(
        "STREAMS",
        xs[0] + 47.5 * u,
        y2 + 12.0,
        c.fs(),
        bg,
        Anchor::Middle,
    );
    c.text(
        "15%",
        xs[0] + 47.5 * u,
        y2 + 30.0,
        c.fs() * 1.6,
        bg,
        Anchor::Middle,
    );
    band(&mut c, xs[1], xs[1] + 30.0 * u, y1 + hh, y2 + hh + 80.0, 1);
    band(&mut c, xs[2], xs[2] + 10.0 * u, y1 + hh, y2 + hh + 80.0, 2);
    band(
        &mut c,
        xs[2] + 10.0 * u,
        xs[2] + 15.0 * u,
        y1 + hh,
        y2 + hh + 80.0,
        2,
    );
    // Row 3: the outcomes.
    let y3 = y2 + hh + 80.0;
    band(&mut c, xs[0], xs[0] + 28.0 * u, y2 + hh, y3, 0);
    band(&mut c, xs[0] + 28.0 * u, xs[0] + 40.0 * u, y2 + hh, y3, 3);
    band(&mut c, xs[0] + 40.0 * u, xs[0] + 55.0 * u, y2 + hh, y3, 0);
    let outs = [
        ("STRAIGHT TO RIVERS", 28.0, 0usize, xs[0]),
        ("TREATED", 12.0, 3, xs[0] + 28.0 * u),
        ("STREAMS", 15.0, 0, xs[0] + 40.0 * u),
        ("EVAPORATION", 30.0, 1, xs[1]),
        ("SHALLOW GROUNDWATER", 10.0, 2, xs[2]),
        ("DEEP AQUIFER", 5.0, 2, xs[2] + 10.0 * u),
    ];
    for (name, v, k, x) in outs {
        c.rect(c.series(k), x, y3, v * u - 2.0, 34.0);
        let cx = x + v * u / 2.0;
        c.text(
            name,
            cx,
            y3 + 48.0,
            c.fs() - 1.0,
            c.series(k),
            Anchor::Middle,
        );
        c.text(
            format!("{v:.0}%"),
            cx,
            y3 + 68.0,
            c.fs() * 1.7,
            c.series(k),
            Anchor::Middle,
        );
        c.note(format!("{v:.0} L"), cx, y3 + 90.0, Anchor::Middle);
    }
    c.finish()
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
