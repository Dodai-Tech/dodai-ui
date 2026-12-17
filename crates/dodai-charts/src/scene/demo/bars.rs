//! Bars, comparisons, rank charts, radar, pie and donut.

use std::f32::consts::TAU;

use dodai_core::math::{fmt_num, trim};
use dodai_core::{Color, Theme};

use super::trends::{wave, GUTTER};
use super::Block;
use crate::scene::kit::{arc, segment_cells, Area, Canvas};
use crate::scene::{Anchor, Plot};

const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

const REV: [f32; 6] = [12.0, 18.0, 14.0, 26.0, 22.0, 30.0];
const COST: [f32; 6] = [8.0, 11.0, 13.0, 15.0, 17.0, 16.0];

/// Usage per day and category, as in the gpui showcase: `(category, per-day values)`.
const USAGE: [(&str, [f32; 7]); 3] = [
    ("Streaming", [30.0, 42.0, 38.0, 55.0, 47.0, 61.0, 52.0]),
    ("Downloads", [18.0, 22.0, 30.0, 25.0, 33.0, 28.0, 36.0]),
    ("Browsing", [12.0, 15.0, 11.0, 19.0, 16.0, 21.0, 14.0]),
];
const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Grouped bars with a target band and a cap line (annotations).
fn bar_annotated(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 262.0);
    let a = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 200.0);
    let (lo, hi) = c.nice_y(a, 0.0, 36.0, &fmt_num);
    let slot = a.w / 6.0;
    let (y1, y2) = (a.vy(20.0, lo, hi), a.vy(10.0, lo, hi));
    c.rect(t.palette.primary.with_alpha(0.14), a.x, y1, a.w, y2 - y1);
    c.chip_ink("Plan", a.right() - 40.0, y1 + 10.0, t.palette.primary);
    let cap = a.vy(25.0, lo, hi);
    c.dashed(
        t.palette.text_muted,
        1.0,
        2.0,
        vec![(a.x, cap), (a.right(), cap)],
    );
    c.note("Cap", a.right() - 6.0, cap - 8.0, Anchor::End);
    for i in 0..6 {
        for (k, v) in [REV[i], COST[i]].iter().enumerate() {
            let bw = slot * 0.32;
            let x = a.x + slot * i as f32 + slot * 0.18 + k as f32 * (bw + 2.0);
            let y = a.vy(*v, lo, hi);
            c.bar(c.series(k), x, y, bw, a.bottom() - y, 5.0);
        }
    }
    c.x_labels(a, &MONTHS);
    c.finish()
}

/// The two series stacked.
fn bar_stacked(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 262.0);
    let a = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 200.0);
    let totals: Vec<f32> = (0..6).map(|i| REV[i] + COST[i]).collect();
    let (lo, hi) = c.nice_y(a, 0.0, totals.iter().cloned().fold(0.0, f32::max), &fmt_num);
    let slot = a.w / 6.0;
    for i in 0..6 {
        let (mut base, bw) = (0.0, slot * 0.6);
        for (k, v) in [REV[i], COST[i]].iter().enumerate() {
            let (y0, y1) = (a.vy(base, lo, hi), a.vy(base + v, lo, hi));
            c.bar(
                c.series(k),
                a.x + slot * i as f32 + slot * 0.2,
                y1,
                bw,
                y0 - y1,
                5.0,
            );
            base += v;
        }
    }
    c.x_labels(a, &MONTHS);
    c.finish()
}

/// Horizontal grouped bars.
fn bar_horizontal(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 262.0);
    let a = Area::new(40.0, 6.0, w - 40.0 - 16.0, 236.0);
    let row = a.h / 6.0;
    for i in 0..6 {
        c.note(
            MONTHS[i],
            2.0,
            a.y + row * i as f32 + row / 2.0,
            Anchor::Start,
        );
        for (k, v) in [REV[i], COST[i]].iter().enumerate() {
            let bh = row * 0.32;
            let y = a.y + row * i as f32 + row * 0.18 + k as f32 * (bh + 2.0);
            c.rect(c.series(k), a.x, y, a.w * v / 32.0, bh);
        }
    }
    c.finish()
}

/// Bars per day next to a donut of the categories.
fn usage(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 420.0);
    let a = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 200.0);
    let totals: Vec<f32> = (0..7)
        .map(|d| USAGE.iter().map(|u| u.1[d]).sum::<f32>())
        .collect();
    let (lo, hi) = c.nice_y(a, 0.0, totals.iter().cloned().fold(0.0, f32::max), &fmt_num);
    let slot = a.w / 7.0;
    for d in 0..7 {
        let mut base = 0.0;
        for (k, u) in USAGE.iter().enumerate() {
            let (y0, y1) = (a.vy(base, lo, hi), a.vy(base + u.1[d], lo, hi));
            c.bar(
                c.series(k),
                a.x + slot * d as f32 + slot * 0.2,
                y1,
                slot * 0.6,
                y0 - y1,
                5.0,
            );
            base += u.1[d];
        }
    }
    c.x_labels(a, &DAYS);
    let items: Vec<(&str, Color)> = USAGE
        .iter()
        .enumerate()
        .map(|(k, u)| (u.0, c.series(k)))
        .collect();
    c.legend(&items, GUTTER - 8.0, a.bottom() + 40.0);
    let sums: Vec<f32> = USAGE.iter().map(|u| u.1.iter().sum()).collect();
    let total: f32 = sums.iter().sum();
    let (cx, cy) = (GUTTER + 70.0, 330.0);
    let mut a0 = -TAU / 4.0;
    for (k, s) in sums.iter().enumerate() {
        let a1 = a0 + s / total * TAU;
        c.wedge(c.series(k), (cx, cy), 42.0, 72.0, a0 + 0.01, a1 - 0.01);
        c.note(
            format!("{} · {:.1}%", USAGE[k].0, s / total * 100.0),
            cx + 100.0,
            cy - 22.0 + k as f32 * 22.0,
            Anchor::Start,
        );
        a0 = a1;
    }
    c.finish()
}

/// The bar chart family: usage, annotated, stacked and horizontal.
pub(super) fn bar_set(t: &Theme, w: f32) -> Vec<Block> {
    vec![
        Block {
            heading: "",
            plot: usage(t, w),
        },
        Block {
            heading: "",
            plot: bar_annotated(t, w),
        },
        Block {
            heading: "",
            plot: bar_stacked(t, w),
        },
        Block {
            heading: "",
            plot: bar_horizontal(t, w),
        },
    ]
}

/// Revenue, profit and orders against their targets.
pub(super) fn bullet(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 130.0);
    let a = Area::new(100.0, 8.0, w - 100.0 - 70.0, 104.0);
    // name, value, target, max, label
    let rows = [
        ("Revenue", 255.0, 270.0, 300.0, "270"),
        ("Profit", 19.0, 22.0, 30.0, "22"),
        ("Orders", 1.45, 1.5, 2.0, "1.5k"),
    ];
    let rh = a.h / 3.0;
    for (i, (name, v, tg, mx, l)) in rows.iter().enumerate() {
        let y = a.y + rh * i as f32 + rh / 2.0;
        c.note(*name, 2.0, y, Anchor::Start);
        for (k, f) in [1.0f32, 0.75, 0.5].iter().enumerate() {
            c.rect(
                t.palette.text.with_alpha(0.06 + 0.05 * k as f32),
                a.x,
                y - 14.0,
                a.w * f,
                28.0,
            );
        }
        c.rect(t.palette.primary, a.x, y - 6.0, a.w * v / mx, 12.0);
        let tx = a.x + a.w * tg / mx;
        c.line(t.palette.text, 2.0, vec![(tx, y - 12.0), (tx, y + 12.0)]);
        c.note(*l, a.right() + 14.0, y, Anchor::Start);
    }
    c.finish()
}

/// Two quarters side by side, with the change.
pub(super) fn paired(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 170.0);
    let a = Area::new(110.0, 6.0, w - 110.0 - 60.0, 120.0);
    let rows = [
        ("Latency ms", 180.0, 126.0, "-30%", false),
        ("Errors", 38.0, 46.0, "+21%", true),
        ("Users k", 48.0, 69.0, "+44%", true),
    ];
    let rh = a.h / 3.0;
    for (i, (name, q1, q2, d, up)) in rows.iter().enumerate() {
        let y = a.y + rh * i as f32;
        c.note(*name, 2.0, y + rh / 2.0, Anchor::Start);
        let mx = f32::max(*q1, *q2);
        c.rect(c.series(0), a.x, y + 6.0, a.w * q1 / mx, 11.0);
        c.rect(c.series(1), a.x, y + 18.0, a.w * q2 / mx, 11.0);
        c.text(
            *d,
            a.right() + 12.0,
            y + rh / 2.0,
            c.fs(),
            if *up {
                t.palette.success
            } else {
                t.palette.danger
            },
            Anchor::Start,
        );
    }
    c.legend(
        &[("Q1", c.series(0)), ("Q2", c.series(1))],
        2.0,
        a.bottom() + 28.0,
    );
    c.finish()
}

/// Stems and dots.
pub(super) fn lollipop(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 236.0);
    let a = Area::new(GUTTER, 8.0, w - GUTTER - 6.0, 190.0);
    let (lo, hi) = c.nice_y(a, 0.0, 30.0, &fmt_num);
    let vals = [12.0, 18.0, 10.0, 24.5, 15.5];
    for (i, v) in vals.iter().enumerate() {
        let (x, y) = (a.slot(i, 5), a.vy(*v, lo, hi));
        c.line(c.series(0), 1.6, vec![(x, a.bottom()), (x, y)]);
        c.dot(c.series(0), (x, y), 12.0);
    }
    c.x_labels(a, &["Mon", "Tue", "Wed", "Thu", "Fri"]);
    c.finish()
}

/// Two dots joined by a bar.
pub(super) fn dumbbell(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 258.0);
    let a = Area::new(GUTTER, 8.0, w - GUTTER - 6.0, 190.0);
    let (lo, hi) = c.nice_y(a, 0.0, 30.0, &fmt_num);
    let rows = [(18.0, 12.5), (18.5, 15.0), (17.0, 10.0), (23.5, 22.0)];
    for (i, (a1, b1)) in rows.iter().enumerate() {
        let x = a.slot(i, 4);
        c.line(
            c.series(0),
            3.0,
            vec![(x, a.vy(*a1, lo, hi)), (x, a.vy(*b1, lo, hi))],
        );
        c.dot(c.series(1), (x, a.vy(*a1, lo, hi)), 12.0);
        c.dot(c.series(0), (x, a.vy(*b1, lo, hi)), 12.0);
    }
    c.x_labels(a, &["North", "South", "East", "West"]);
    c.legend(
        &[("2023", c.series(0)), ("2024", c.series(1))],
        GUTTER - 8.0,
        a.bottom() + 40.0,
    );
    c.finish()
}

/// Five items from 2023 to 2024.
pub(super) fn slope(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 300.0);
    let (x0, x1) = (w * 0.2, w * 0.8);
    c.note("2023", 2.0, 14.0, Anchor::Start);
    c.note("2024", w - 2.0, 14.0, Anchor::End);
    let items = [
        ("Alpha", 12.0, 18.0),
        ("Beta", 20.0, 15.0),
        ("Gamma", 9.0, 9.0),
        ("Delta", 14.0, 22.0),
    ];
    let y = |v: f32| 270.0 - v / 24.0 * 240.0;
    for (name, a0, a1) in items {
        let col = if a1 > a0 {
            t.palette.success
        } else if a1 < a0 {
            t.palette.danger
        } else {
            t.palette.text_muted
        };
        c.line(col, 2.0, vec![(x0, y(a0)), (x1, y(a1))]);
        c.text(
            format!("{name} {a0:.0}"),
            x0 - 6.0,
            y(a0),
            c.fs(),
            t.palette.text,
            Anchor::End,
        );
        c.text(
            format!("{a1:.0} {name}"),
            x1 + 6.0,
            y(a1),
            c.fs(),
            t.palette.text,
            Anchor::Start,
        );
    }
    c.finish()
}

fn wk(k: usize, i: usize) -> f32 {
    wave(k * 2, i * 5)
}

/// Standings by week.
pub(super) fn bump(t: &Theme, w: f32) -> Plot {
    let weeks = ["W1", "W2", "W3", "W4", "W5", "W6", "W7", "W8"];
    let teams = ["Otters", "Herons", "Lynx", "Moths", "Crows"];
    let mut c = Canvas::new(t, w, 230.0);
    let a = Area::new(90.0, 14.0, w - 180.0, 160.0);
    let mut totals = [0.0f32; 5];
    let mut ranks = vec![[0usize; 5]; weeks.len()];
    for (i, row) in ranks.iter_mut().enumerate() {
        for (k, tot) in totals.iter_mut().enumerate() {
            *tot += 10.0 + 4.0 * wk(k, i);
        }
        let mut order: Vec<usize> = (0..5).collect();
        order.sort_by(|x, y| totals[*y].total_cmp(&totals[*x]));
        for (r, k) in order.into_iter().enumerate() {
            row[k] = r;
        }
    }
    let y = |r: usize| a.y + a.h * r as f32 / 4.0;
    let x = |i: usize| a.x + a.w * i as f32 / (weeks.len() - 1) as f32;
    for k in 0..5 {
        let p: Vec<(f32, f32)> = (0..weeks.len()).map(|i| (x(i), y(ranks[i][k]))).collect();
        c.line(c.series(k), 2.5, crate::scene::kit::smooth(&p));
        for q in &p {
            c.dot(c.series(k), *q, 9.0);
            c.dot(t.palette.background, *q, 3.5);
        }
        c.text(
            teams[k],
            a.x - 18.0,
            y(ranks[0][k]),
            c.fs(),
            t.palette.text,
            Anchor::End,
        );
        c.text(
            teams[k],
            a.right() + 18.0,
            y(ranks[weeks.len() - 1][k]),
            c.fs(),
            t.palette.text,
            Anchor::Start,
        );
    }
    for (i, l) in weeks.iter().enumerate() {
        c.note(*l, x(i), a.bottom() + 24.0, Anchor::Middle);
    }
    c.finish()
}

/// Two units on five axes.
pub(super) fn radar(t: &Theme, w: f32) -> Plot {
    let h = 330.0;
    let mut c = Canvas::new(t, w, h);
    let ctr = (w / 2.0, h / 2.0 - 8.0);
    let r = 118.0;
    let axes = ["Speed", "Power", "Range", "Armor", "Stealth"];
    let at = |i: usize, k: f32| {
        let ang = -TAU / 4.0 + i as f32 * TAU / 5.0;
        (ctr.0 + r * k * ang.cos(), ctr.1 + r * k * ang.sin())
    };
    let g = c.grid_color();
    for ring in [0.25, 0.5, 0.75, 1.0] {
        let p: Vec<(f32, f32)> = (0..5).map(|i| at(i, ring)).collect();
        c.grid_loop(p);
    }
    for (i, name) in axes.iter().enumerate() {
        c.line(g, 1.0, vec![ctr, at(i, 1.0)]);
        let p = at(i, 1.12);
        c.text(*name, p.0, p.1, c.fs(), t.palette.text, Anchor::Middle);
    }
    for (k, vals) in [[0.92, 0.62, 0.45, 0.35, 0.6], [0.7, 0.95, 0.28, 0.9, 0.3]]
        .iter()
        .enumerate()
    {
        let p: Vec<(f32, f32)> = vals.iter().enumerate().map(|(i, v)| at(i, *v)).collect();
        c.fill(c.series(k).with_alpha(0.25), p.clone());
        c.outline(c.series(k), 1.8, p);
    }
    c.legend(
        &[("Unit A", c.series(0)), ("Unit B", c.series(1))],
        w / 2.0 - 60.0,
        h - 12.0,
    );
    c.finish()
}

/// Support tickets by cause.
pub(super) fn pareto(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 252.0);
    let a = Area::new(GUTTER, 8.0, w - GUTTER - 54.0, 190.0);
    let causes = [
        "Sync", "Login", "Billing", "Crash", "Other", "Export", "Search",
    ];
    let vals = [220.0, 120.0, 70.0, 35.0, 20.0, 18.0, 10.0];
    c.y_axis(a, 0.0, 300.0, &[0.0, 100.0, 200.0, 300.0], &fmt_num);
    let total: f32 = vals.iter().sum();
    let slot = a.w / 7.0;
    let mut acc = 0.0;
    let mut line = Vec::new();
    for (i, v) in vals.iter().enumerate() {
        let h = v / 300.0 * a.h;
        c.bar(
            c.series(0).with_alpha(1.0 - 0.1 * i as f32),
            a.x + slot * i as f32 + 8.0,
            a.bottom() - h,
            slot - 16.0,
            h,
            4.0,
        );
        acc += v;
        line.push((a.slot(i, 7), a.bottom() - acc / total * a.h));
    }
    let y80 = a.bottom() - 0.8 * a.h;
    c.line(
        t.palette.text_muted,
        1.0,
        vec![(a.x, y80), (a.right(), y80)],
    );
    c.line(c.series(1), 1.8, line.clone());
    for p in line {
        c.dot(c.series(1), p, 6.0);
    }
    for (k, l) in ["0%", "25%", "50%", "75%", "100%"].iter().enumerate() {
        c.note(
            *l,
            a.right() + 10.0,
            a.bottom() - a.h * k as f32 / 4.0,
            Anchor::Start,
        );
    }
    c.x_labels(a, &causes);
    c.finish()
}

/// Survey answers around a neutral centre.
pub(super) fn diverging(t: &Theme, w: f32) -> Vec<Block> {
    let mut c = Canvas::new(t, w, 236.0);
    let a = Area::new(120.0, 4.0, w - 130.0, 140.0);
    let rows = [
        ("Easy to start", [4.0, 9.0, 18.0, 41.0, 28.0]),
        ("Fast enough", [12.0, 15.0, 22.0, 33.0, 18.0]),
        ("Fair price", [26.0, 22.0, 16.0, 22.0, 14.0]),
        ("Would recommend", [3.0, 5.0, 14.0, 44.0, 34.0]),
    ];
    let cx = a.fx(0.5);
    let unit = a.w / 2.0 / 100.0;
    let rh = a.h / 4.0;
    for (i, (name, row)) in rows.iter().enumerate() {
        let y = a.y + rh * i as f32;
        c.note(*name, a.x - 12.0, y + rh / 2.0, Anchor::End);
        for (k, (s, e)) in crate::layers::diverging(row, 2.5).into_iter().enumerate() {
            let col = [
                c.series(0),
                c.series(0).mix(t.palette.text, 0.0).with_alpha(0.55),
                t.palette.text_muted,
                c.series(1).with_alpha(0.6),
                c.series(1),
            ][k];
            c.rect(col, cx + s * unit, y + 5.0, (e - s) * unit, rh - 10.0);
        }
    }
    for (k, v) in [-100.0_f32, -50.0, 0.0, 50.0, 100.0].iter().enumerate() {
        c.note(
            format!("{:.0}%", v.abs()),
            a.fx(k as f32 / 4.0),
            a.bottom() + 14.0,
            Anchor::Middle,
        );
    }
    let names = [
        "Strongly disagree",
        "Disagree",
        "Neutral",
        "Agree",
        "Strongly agree",
    ];
    let cols = [
        c.series(0),
        c.series(0).with_alpha(0.55),
        t.palette.text_muted,
        c.series(1).with_alpha(0.6),
        c.series(1),
    ];
    let items: Vec<(&str, Color)> = names.iter().copied().zip(cols).collect();
    c.legend(&items, 2.0, a.bottom() + 44.0);
    let survey = c.finish();

    let mut c = Canvas::new(t, w, 262.0);
    let a = Area::new(54.0, 4.0, w - 64.0, 200.0);
    let groups = ["0–19", "20–29", "30–39", "40–49", "50–59", "60–69", "70+"];
    let men = [14.0, 13.0, 12.0, 11.0, 10.0, 8.8, 6.0];
    let women = [13.5, 13.7, 12.8, 11.5, 10.8, 9.8, 7.2];
    let cx = a.fx(0.5);
    let unit = a.w / 2.0 / 15.0;
    let rh = a.h / 7.0;
    c.line(t.palette.text_muted, 1.0, vec![(cx, a.y), (cx, a.bottom())]);
    for i in 0..7 {
        let y = a.y + rh * (6 - i) as f32;
        c.note(groups[i], a.x - 12.0, y + rh / 2.0, Anchor::End);
        c.rect(
            c.series(0),
            cx - men[i] * unit,
            y + 3.0,
            men[i] * unit,
            rh - 6.0,
        );
        c.rect(c.series(1), cx, y + 3.0, women[i] * unit, rh - 6.0);
    }
    for (k, v) in [15.0, 10.0, 5.0, 0.0, 5.0, 10.0, 15.0].iter().enumerate() {
        c.note(
            format!("{v:.1}M"),
            a.fx(k as f32 / 6.0),
            a.bottom() + 14.0,
            Anchor::Middle,
        );
    }
    c.legend(
        &[("Men", c.series(0)), ("Women", c.series(1))],
        2.0,
        a.bottom() + 40.0,
    );
    vec![
        Block {
            heading: "",
            plot: survey,
        },
        Block {
            heading: "",
            plot: c.finish(),
        },
    ]
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Classic,
    Flush,
    Gaps,
    Exploded,
    Mono,
    Rose,
    Half,
}

fn tile_pie(c: &mut Canvas<'_>, st: Style, vals: &[f32], cx: f32, cy: f32, r: f32) {
    let t = c.t;
    let total: f32 = vals.iter().sum();
    let vmax = vals.iter().copied().fold(f32::EPSILON, f32::max);
    let half = st == Style::Half;
    let (mut a0, span) = if half {
        (-TAU / 2.0, TAU / 2.0)
    } else {
        (-TAU / 4.0, TAU)
    };
    // gpui's gaps: 2 px by default, none for Flush, 6 px for Wide gaps, 1 px for Rose.
    let gap = match st {
        Style::Flush => 0.0,
        Style::Gaps => 6.0,
        Style::Rose => 1.0,
        _ => 2.0,
    };
    // gpui's Rose guides: 1 px rings centred on 0.38, 0.69 and 1.0 of the radius, in the border
    // colour and under the slices. A stroke centred on a radius is the ring from half a pixel
    // inside it to half a pixel outside.
    if st == Style::Rose {
        for frac in [0.38, 0.69, 1.0] {
            c.wedge(
                t.palette.border,
                (cx, cy),
                r * frac - 0.5,
                r * frac + 0.5,
                0.0,
                TAU,
            );
        }
    }
    for (i, v) in vals.iter().enumerate() {
        let sweep = v / total * span;
        let a1 = a0 + sweep;
        let mid = (a0 + a1) / 2.0;
        let (mut ctr, mut rr) = ((cx, cy), r);
        if st == Style::Exploded {
            ctr = (cx + 6.0 * mid.cos(), cy + 6.0 * mid.sin());
        }
        if st == Style::Rose {
            rr = r * (0.38 + 0.62 * (v / vmax).clamp(0.0, 1.0));
        }
        let col = if st == Style::Mono {
            t.palette.primary.mix(t.palette.background, i as f32 * 0.17)
        } else {
            c.series(i)
        };
        c.gap_wedge(col, ctr, (0.0, rr), (a0, a1), gap);
        a0 = a1;
    }
}

/// Pie variants. Values are the base values of the gpui showcase's pie tiles (`charts_page.rs`).
pub(super) fn pies(t: &Theme, w: f32) -> Plot {
    let cols = grid_cols(w);
    let mut c = Canvas::new(t, w, grid_height(7, cols));
    let langs = [52.0, 28.0, 20.0];
    let quarters = [30.0, 24.0, 26.0, 20.0];
    let mono = [40.0, 25.0, 18.0, 11.0, 6.0];
    let rose = [9.0, 5.0, 7.0, 3.0, 8.0, 4.0];
    // (tile, style, legend, slice values); the legend names the languages of the first two.
    let items: [(&str, Style, bool, &[f32]); 7] = [
        ("Classic", Style::Classic, true, &langs),
        ("Flush slices", Style::Flush, true, &langs),
        ("Wide gaps", Style::Gaps, false, &quarters),
        ("Exploded", Style::Exploded, false, &quarters),
        ("Monochrome", Style::Mono, false, &mono),
        ("Rose", Style::Rose, false, &rose),
        ("Half pie", Style::Half, false, &langs),
    ];
    for (n, (name, st, legend, vals)) in items.iter().enumerate() {
        let (cx, cy) = tile_centre(w, n);
        tile_pie(&mut c, *st, vals, cx, cy, 72.0);
        c.text(
            *name,
            cx,
            cy + 96.0,
            c.fs() + 1.0,
            t.palette.text_muted,
            Anchor::Middle,
        );
        if *legend {
            let total: f32 = vals.iter().sum();
            for (i, (l, v)) in ["Rust", "Kotlin", "Other"]
                .iter()
                .zip(vals.iter())
                .enumerate()
            {
                let y = cy - 24.0 + i as f32 * 20.0;
                c.rect(c.series(i), cx + 84.0, y - 4.5, 9.0, 9.0);
                c.note(
                    format!("{l} · {}%", trim(v / total * 100.0)),
                    cx + 100.0,
                    y,
                    Anchor::Start,
                );
            }
        }
    }
    c.finish()
}

/// Columns of a tile grid: two on a narrow canvas, so tiles and their legends fit.
fn grid_cols(w: f32) -> usize {
    if w < 700.0 {
        2
    } else {
        3
    }
}

/// The height of a grid of `n` tiles in `cols` columns.
fn grid_height(n: usize, cols: usize) -> f32 {
    100.0 + (n.div_ceil(cols) - 1) as f32 * 230.0 + 110.0
}

/// Centre of tile `n` in the grid of `donuts` and `pies`, `w` px wide.
fn tile_centre(w: f32, n: usize) -> (f32, f32) {
    let cols = grid_cols(w);
    let cell = w / cols as f32;
    (
        cell * (n % cols) as f32 + cell * 0.36,
        100.0 + (n / cols) as f32 * 230.0,
    )
}

/// gpui's HUD decorations (`pie.rs`, `hud_scale`), drawn round a ring of radius `r`: 72 ticks,
/// every sixth one long and in the major colour, and 48 dashes, each 0.01 turn, on a ring 6 px
/// inside the hole. The ticks sit outside the ring and the dashes inside the hole, so drawing them
/// over the slices changes nothing. Turns run from 12 o'clock, clockwise, as gpui's. Glow is not
/// drawn: gpui adds it only on a theme with glow, which the scene has no look for. Pure.
fn hud_scale(
    c: &mut Canvas<'_>,
    centre: (f32, f32),
    r: f32,
    hole: f32,
    minor: Color,
    major: Color,
) {
    let at = |radius: f32, turn: f32| {
        let th = turn * TAU - TAU / 4.0;
        (centre.0 + radius * th.cos(), centre.1 + radius * th.sin())
    };
    for k in 0..72 {
        let turn = k as f32 / 72.0;
        let (outer, width, colour) = if k % 6 == 0 {
            (r + 11.0, 1.5, major)
        } else {
            (r + 7.0, 1.0, minor)
        };
        c.line(colour, width, vec![at(r + 4.0, turn), at(outer, turn)]);
    }
    let ring = r * hole - 6.0;
    for k in 0..48 {
        let turn = k as f32 / 48.0;
        let th0 = turn * TAU - TAU / 4.0;
        let th1 = (turn + 0.01) * TAU - TAU / 4.0;
        c.line(major, 1.0, arc(centre, ring, th0, th1));
    }
}

/// Donut variants.
pub(super) fn donuts(t: &Theme, w: f32) -> Plot {
    let cols = grid_cols(w);
    let mut c = Canvas::new(t, w, grid_height(8, cols));
    // gpui reads the soft look (Material-like themes) for its segmented cells.
    let soft = t.look().soft_elevation;
    // Base values of the gpui showcase's donut tiles (`charts_page.rs`).
    let langs = [52.0, 28.0, 20.0];
    let quarters = [30.0, 24.0, 26.0, 20.0];
    // (tile, slice values, hole, segmented, centre text). Holes are gpui's `.donut(..)` arguments
    // with the style minimums applied: Segmented 0.55, HUD 0.76 (`pie.rs`).
    let items: [(&str, &[f32], f32, bool, &str); 8] = [
        ("Centre value", &[3.0, 2.0, 1.0], 0.62, false, "6"),
        ("Thin ring", &quarters, 0.84, false, "100"),
        ("Thick ring", &quarters, 0.42, false, ""),
        ("Segmented", &langs, 0.55, true, "100"),
        ("HUD ring", &quarters, 0.76, false, "4"),
        ("Half donut", &[68.0, 32.0], 0.7, false, "68%"),
        ("Three-quarter", &[72.0, 28.0], 0.78, false, "72"),
        ("Monochrome", &[40.0, 25.0, 18.0, 11.0, 6.0], 0.6, false, ""),
    ];
    for (n, (name, vals, hole, seg, center)) in items.iter().enumerate() {
        let (cx, cy) = tile_centre(w, n);
        let r = 72.0;
        let half = *name == "Half donut";
        let (start, span) = match *name {
            "Half donut" => (-TAU / 2.0, TAU / 2.0),
            // gpui's `.arc(0.625, 0.75)` counts turns from 12 o'clock: angle = turn * TAU - TAU / 4.
            "Three-quarter" => (TAU * (0.625 - 0.25), TAU * 0.75),
            _ => (-TAU / 4.0, TAU),
        };
        let colour = |i: usize| match *name {
            "Three-quarter" if i == 0 => t.palette.success,
            "Three-quarter" => t.palette.border,
            "Monochrome" => t
                .palette
                .secondary
                .mix(t.palette.background, i as f32 * 0.17),
            _ => c.series(i),
        };
        let cols: Vec<_> = (0..vals.len()).map(colour).collect();
        let total: f32 = vals.iter().sum();
        // gpui's gaps: 2 px between slices, 4 px on Thick ring.
        let gap = if *name == "Thick ring" { 4.0 } else { 2.0 };
        let mut a0 = start;
        for (i, v) in vals.iter().enumerate() {
            let a1 = a0 + v / total * span;
            if *seg {
                for cell in segment_cells((cx, cy), r * *hole, r, a0, a1, gap, soft) {
                    c.fill(cols[i], cell);
                }
            } else {
                c.gap_wedge(cols[i], (cx, cy), (r * *hole, r), (a0, a1), gap);
            }
            a0 = a1;
        }
        if *name == "HUD ring" && !soft {
            hud_scale(
                &mut c,
                (cx, cy),
                r,
                *hole,
                t.palette.border,
                t.palette.text_muted,
            );
        }
        if !center.is_empty() {
            c.text(
                *center,
                cx,
                cy + if half { -12.0 } else { 0.0 },
                c.fs() * 1.6,
                t.palette.text,
                Anchor::Middle,
            );
        }
        if n == 0 {
            let total: f32 = vals.iter().sum();
            for (i, (l, v)) in ["A", "B", "C"].iter().zip(vals.iter()).enumerate() {
                let y = cy - 24.0 + i as f32 * 20.0;
                c.rect(c.series(i), cx + 84.0, y - 4.5, 9.0, 9.0);
                c.note(
                    format!("{l} · {}%", trim(v / total * 100.0)),
                    cx + 100.0,
                    y,
                    Anchor::Start,
                );
            }
        }
        c.text(
            *name,
            cx,
            cy + 96.0,
            c.fs() + 1.0,
            t.palette.text_muted,
            Anchor::Middle,
        );
    }
    c.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `p` is inside the polygon `poly` (even-odd ray cast).
    fn contains(poly: &[(f32, f32)], (x, y): (f32, f32)) -> bool {
        let mut inside = false;
        let mut j = poly.len().saturating_sub(1);
        for i in 0..poly.len() {
            let ((xi, yi), (xj, yj)) = (poly[i], poly[j]);
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                inside = !inside;
            }
            j = i;
        }
        inside
    }

    /// The "Three-quarter" donut is gpui's `.arc(0.625, 0.75)`: it opens at the lower left and
    /// leaves the bottom quarter empty, whichever slice colours the rest.
    #[test]
    fn three_quarter_donut_leaves_the_bottom_open() {
        let t = Theme::default();
        let w = 900.0;
        let plot = donuts(&t, w);
        // Item 6 of the grid: column 0, row 2.
        let cell = w / grid_cols(w) as f32;
        let c = (cell * 0.36, 100.0 + 2.0 * 230.0);
        let covered = |turn: f32| {
            let p = dodai_core::math::polar(c.0, c.1, 64.0, turn);
            plot.fills.iter().any(|f| contains(&f.points, p))
        };
        assert!(!covered(0.5), "bottom must be open");
        assert!(covered(0.75), "left must be drawn");
        assert!(covered(0.0), "top must be drawn");
        assert!(covered(0.25), "right must be drawn");
    }

    /// The fills of `plot` that reach within `reach` px of `c`.
    fn fills_near(plot: &Plot, c: (f32, f32), reach: f32) -> Vec<&crate::scene::Poly> {
        plot.fills
            .iter()
            .filter(|f| {
                f.points
                    .iter()
                    .any(|&(x, y)| (x - c.0).hypot(y - c.1) <= reach)
            })
            .collect()
    }

    /// Inner and outer radius of the ring at `c`, measured from its fills: the smallest and the
    /// largest distance from `c` at which a ray (every half degree, 0.5 px steps) meets a fill.
    fn ring_radii(plot: &Plot, c: (f32, f32)) -> (f32, f32) {
        let near = fills_near(plot, c, 78.0);
        let (mut inner, mut outer) = (f32::MAX, 0.0_f32);
        for k in 0..720 {
            let a = k as f32 * TAU / 720.0;
            let (mut first, mut last) = (None, None);
            for s in 0..=156 {
                let rho = s as f32 * 0.5;
                let p = (c.0 + rho * a.cos(), c.1 + rho * a.sin());
                if near.iter().any(|f| contains(&f.points, p)) {
                    first.get_or_insert(rho);
                    last = Some(rho);
                }
            }
            if let (Some(f), Some(l)) = (first, last) {
                inner = inner.min(f);
                outer = outer.max(l);
            }
        }
        (inner, outer)
    }

    /// The share (percent) of the covered angles at radius `rho` that each slice colour takes,
    /// largest first.
    fn slice_shares(plot: &Plot, c: (f32, f32), rho: f32) -> Vec<f32> {
        let near = fills_near(plot, c, rho + 1.0);
        let mut counts: Vec<(dodai_core::Color, usize)> = Vec::new();
        for k in 0..720 {
            let a = k as f32 * TAU / 720.0;
            let p = (c.0 + rho * a.cos(), c.1 + rho * a.sin());
            if let Some(f) = near.iter().find(|f| contains(&f.points, p)) {
                match counts.iter_mut().find(|(col, _)| *col == f.color) {
                    Some((_, n)) => *n += 1,
                    None => counts.push((f.color, 1)),
                }
            }
        }
        let covered: usize = counts.iter().map(|(_, n)| n).sum();
        let mut shares: Vec<f32> = counts
            .iter()
            .map(|(_, n)| *n as f32 * 100.0 / covered.max(1) as f32)
            .collect();
        shares.sort_by(|a, b| b.total_cmp(a));
        shares
    }

    /// Each donut tile is measured from its fills against gpui's showcase: the hole is the
    /// `.donut(..)` argument, raised to the style minimum (Segmented 0.55, HUD 0.76 in `pie.rs`),
    /// and the slices take the showcase's base shares (`charts_page.rs`, the values wander ±25%).
    /// Tolerances: the ray sampling reads a hole up to 0.01 high; the cells of the Segmented
    /// ring (gpui: 36 to the turn) move its shares by up to 2.5 points.
    #[test]
    fn donut_tiles_match_gpui_holes_and_shares() {
        let t = Theme::default();
        let w = 900.0;
        let plot = donuts(&t, w);
        // (tile, hole, slice shares largest first)
        let tiles: [(&str, f32, &[f32]); 8] = [
            ("Centre value", 0.62, &[50.0, 33.3, 16.7]),
            ("Thin ring", 0.84, &[30.0, 26.0, 24.0, 20.0]),
            ("Thick ring", 0.42, &[30.0, 26.0, 24.0, 20.0]),
            ("Segmented", 0.55, &[52.0, 28.0, 20.0]),
            ("HUD ring", 0.76, &[30.0, 26.0, 24.0, 20.0]),
            ("Half donut", 0.7, &[68.0, 32.0]),
            ("Three-quarter", 0.78, &[72.0, 28.0]),
            ("Monochrome", 0.6, &[40.0, 25.0, 18.0, 11.0, 6.0]),
        ];
        for (n, (name, hole, shares)) in tiles.iter().enumerate() {
            let c = tile_centre(w, n);
            let (inner, outer) = ring_radii(&plot, c);
            assert!((outer - 72.0).abs() < 1.0, "{name}: outer radius {outer}");
            let measured = inner / outer;
            assert!(
                (measured - hole).abs() < 0.015,
                "{name}: hole {measured:.3}, gpui {hole}"
            );
            let got = slice_shares(&plot, c, (inner + outer) / 2.0);
            assert_eq!(got.len(), shares.len(), "{name}: slices {got:?}");
            for (g, e) in got.iter().zip(shares.iter()) {
                assert!(
                    (g - e).abs() < 2.5,
                    "{name}: shares {got:?}, gpui {shares:?}"
                );
            }
        }
    }

    /// The Centre value legend shows the base shares of its 3 : 2 : 1 fixture.
    #[test]
    fn centre_value_legend_shows_gpui_shares() {
        let t = Theme::default();
        let plot = donuts(&t, 900.0);
        let texts: Vec<&str> = plot.texts.iter().map(|l| l.text.as_str()).collect();
        for want in ["A · 50%", "B · 33.3%", "C · 16.7%"] {
            assert!(texts.contains(&want), "{want} missing from {texts:?}");
        }
    }

    /// The points of `plot`'s fills that lie within `reach` px of `c`, in plot order.
    fn fills_within(plot: &Plot, c: (f32, f32), reach: f32) -> Vec<&crate::scene::Poly> {
        plot.fills
            .iter()
            .filter(|f| {
                f.points
                    .iter()
                    .all(|&(x, y)| (x - c.0).hypot(y - c.1) <= reach)
            })
            .collect()
    }

    /// Area of a simple polygon (shoelace formula).
    fn area(p: &[(f32, f32)]) -> f32 {
        let n = p.len();
        let twice: f32 = (0..n)
            .map(|i| {
                let (a, b) = (p[i], p[(i + 1) % n]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum();
        twice.abs() / 2.0
    }

    /// Each slice's share of the pie by area (percent), largest first. Area fits a pie whose
    /// slices share a radius, and it does not move with an exploded slice's offset.
    fn area_shares(plot: &Plot, c: (f32, f32)) -> Vec<f32> {
        let areas: Vec<f32> = fills_within(plot, c, 80.0)
            .iter()
            .map(|f| area(&f.points))
            .collect();
        let total: f32 = areas.iter().sum();
        let mut shares: Vec<f32> = areas
            .iter()
            .map(|a| a * 100.0 / total.max(f32::EPSILON))
            .collect();
        shares.sort_by(|a, b| b.total_cmp(a));
        shares
    }

    /// The pie tiles against gpui's showcase values (`charts_page.rs`), measured as the areas
    /// of the drawn slices. The Rose tile has its own test.
    #[test]
    fn pie_tiles_match_gpui_shares() {
        let t = Theme::default();
        let w = 900.0;
        let plot = pies(&t, w);
        // (tile, tile index, slice shares largest first)
        let tiles: [(&str, usize, &[f32]); 6] = [
            ("Classic", 0, &[52.0, 28.0, 20.0]),
            ("Flush slices", 1, &[52.0, 28.0, 20.0]),
            ("Wide gaps", 2, &[30.0, 26.0, 24.0, 20.0]),
            ("Exploded", 3, &[30.0, 26.0, 24.0, 20.0]),
            ("Monochrome", 4, &[40.0, 25.0, 18.0, 11.0, 6.0]),
            ("Half pie", 6, &[52.0, 28.0, 20.0]),
        ];
        for (name, n, shares) in tiles {
            let got = area_shares(&plot, tile_centre(w, n));
            assert_eq!(got.len(), shares.len(), "{name}: slices {got:?}");
            for (g, e) in got.iter().zip(shares) {
                assert!(
                    (g - e).abs() < 2.5,
                    "{name}: shares {got:?}, gpui {shares:?}"
                );
            }
        }
    }

    /// The Rose tile follows gpui's values (9 : 5 : 7 : 3 : 8 : 4): the angles follow the values,
    /// and each radius follows its value up to the largest one (9), with the scene's own
    /// `0.38 + 0.62 * v / peak` (gpui's `rfac`, the peak taken from the data).
    #[test]
    fn rose_slices_follow_their_values() {
        let t = Theme::default();
        let w = 900.0;
        let plot = pies(&t, w);
        let c = tile_centre(w, 5);
        let values = [9.0, 5.0, 7.0, 3.0, 8.0, 4.0];
        let slices: Vec<_> = fills_within(&plot, c, 80.0)
            .into_iter()
            .filter(|f| f.color != t.palette.border)
            .collect();
        assert_eq!(slices.len(), values.len(), "rose slices");
        for (i, (f, v)) in slices.iter().zip(values).enumerate() {
            let radius = f
                .points
                .iter()
                .map(|&(x, y)| (x - c.0).hypot(y - c.1))
                .fold(0.0_f32, f32::max);
            let want = 72.0 * (0.38 + 0.62 * v / 9.0);
            assert!(
                (radius - want).abs() < 0.6,
                "slice {i}: radius {radius}, want {want}"
            );
        }
        // Inside every slice, so the covered angles are the slices' shares.
        let got = slice_shares(&plot, c, 20.0);
        let want = [25.0, 22.2, 19.4, 13.9, 11.1, 8.3];
        assert_eq!(got.len(), want.len(), "rose angles {got:?}");
        for (g, e) in got.iter().zip(want) {
            assert!((g - e).abs() < 2.5, "rose angles {got:?}, gpui {want:?}");
        }
    }

    /// The exploded slices leave the centre by gpui's `.explode(6.0)`: the furthest point of each
    /// outer arc is 6 px beyond the rim, where the unexploded Classic pie stops at the rim.
    #[test]
    fn exploded_slices_move_six_px() {
        let t = Theme::default();
        let w = 900.0;
        let plot = pies(&t, w);
        let far = |f: &crate::scene::Poly, c: (f32, f32)| {
            f.points
                .iter()
                .map(|&(x, y)| (x - c.0).hypot(y - c.1))
                .fold(0.0_f32, f32::max)
        };
        let c = tile_centre(w, 0);
        for f in fills_within(&plot, c, 80.0) {
            assert!(
                (far(f, c) - 72.0).abs() < 0.25,
                "classic reaches {}",
                far(f, c)
            );
        }
        let c = tile_centre(w, 3);
        let slices = fills_within(&plot, c, 80.0);
        assert_eq!(slices.len(), 4, "exploded slices");
        for f in slices {
            let d = far(f, c);
            assert!((d - 78.0).abs() < 0.25, "exploded reaches {d} px");
        }
    }

    /// The angular runs at radius `rho` around `c` that no fill of the plot covers, as widths in
    /// radians. Sampled every tenth of a degree.
    fn uncovered_runs(plot: &Plot, c: (f32, f32), rho: f32) -> Vec<f32> {
        const STEPS: usize = 3600;
        let near = fills_within(plot, c, 80.0);
        let covered: Vec<bool> = (0..STEPS)
            .map(|k| {
                let a = k as f32 * TAU / STEPS as f32;
                let p = (c.0 + rho * a.cos(), c.1 + rho * a.sin());
                near.iter().any(|f| contains(&f.points, p))
            })
            .collect();
        let Some(start) = covered.iter().position(|&x| x) else {
            return Vec::new();
        };
        let mut runs = Vec::new();
        let mut run = 0;
        for j in 1..=STEPS {
            if covered[(start + j) % STEPS] {
                if run > 0 {
                    runs.push(run as f32 * TAU / STEPS as f32);
                }
                run = 0;
            } else {
                run += 1;
            }
        }
        runs
    }

    /// The gaps between the pie slices are gpui's straight gaps: a strip of constant width `gap`,
    /// so at radius `rho` the uncovered angle is `2 asin(gap / 2 rho)`, which narrows as the
    /// radius grows. Flush slices leave no gap at all.
    #[test]
    fn pie_gaps_are_straight_and_match_gpui_widths() {
        let t = Theme::default();
        let w = 900.0;
        let plot = pies(&t, w);
        // (tile, tile index, gpui gap px, slices, radii inside every slice)
        let tiles: [(&str, usize, f32, usize, &[f32]); 5] = [
            ("Classic", 0, 2.0, 3, &[30.0, 60.0]),
            ("Flush slices", 1, 0.0, 3, &[30.0, 60.0]),
            ("Wide gaps", 2, 6.0, 4, &[30.0, 60.0]),
            ("Monochrome", 4, 2.0, 5, &[30.0, 60.0]),
            ("Rose", 5, 1.0, 6, &[30.0]),
        ];
        // One sample of `uncovered_runs`: a tenth of a degree.
        let step = TAU / 3600.0;
        for (name, n, gap, slices, radii) in tiles {
            let c = tile_centre(w, n);
            for &rho in radii {
                let runs = uncovered_runs(&plot, c, rho);
                if gap == 0.0 {
                    assert!(runs.iter().all(|&r| r <= step), "{name} at {rho}: {runs:?}");
                    continue;
                }
                assert_eq!(runs.len(), slices, "{name} at {rho}: gaps {runs:?}");
                let want = 2.0 * (gap / 2.0 / rho).asin();
                for run in runs {
                    assert!(
                        (run - want).abs() < 3.0 * step,
                        "{name} at {rho}: gap {:.2}°, want {:.2}°",
                        run.to_degrees(),
                        want.to_degrees()
                    );
                }
            }
        }
    }

    /// The Classic legend shows gpui's language shares.
    #[test]
    fn classic_legend_shows_gpui_shares() {
        let t = Theme::default();
        let plot = pies(&t, 900.0);
        let texts: Vec<&str> = plot.texts.iter().map(|l| l.text.as_str()).collect();
        for want in ["Rust · 52%", "Kotlin · 28%", "Other · 20%"] {
            assert!(texts.contains(&want), "{want} missing from {texts:?}");
        }
    }

    /// Donut gaps are gpui's straight gaps: 2 px by default and 4 px for Thick ring. At radius
    /// `rho` each boundary between slices is `2 asin(gap / 2 rho)` wide, so it narrows as the radius
    /// grows. A partial arc leaves its ends open, so only the boundaries inside the arc are counted.
    #[test]
    fn donut_gaps_are_straight_and_match_gpui_widths() {
        let t = Theme::default();
        let w = 900.0;
        let plot = donuts(&t, w);
        // (tile, tile index, gpui gap px, boundaries (one per slice on a full ring), radii in the ring)
        let tiles: [(&str, usize, f32, usize, &[f32]); 7] = [
            ("Centre value", 0, 2.0, 3, &[50.0, 65.0]),
            ("Thin ring", 1, 2.0, 4, &[66.0]),
            ("Thick ring", 2, 4.0, 4, &[40.0, 60.0]),
            ("HUD ring", 4, 2.0, 4, &[63.0]),
            ("Half donut", 5, 2.0, 1, &[60.0]),
            ("Three-quarter", 6, 2.0, 1, &[64.0]),
            ("Monochrome", 7, 2.0, 5, &[50.0, 65.0]),
        ];
        let step = TAU / 3600.0;
        for (name, n, gap, boundaries, radii) in tiles {
            let c = tile_centre(w, n);
            for &rho in radii {
                // Boundaries are narrow; the open end of a partial arc is the wide run.
                let inside: Vec<f32> = uncovered_runs(&plot, c, rho)
                    .into_iter()
                    .filter(|r| *r < 30f32.to_radians())
                    .collect();
                assert_eq!(inside.len(), boundaries, "{name} at {rho}: gaps {inside:?}");
                let want = 2.0 * (gap / 2.0 / rho).asin();
                for run in inside {
                    assert!(
                        (run - want).abs() < 3.0 * step,
                        "{name} at {rho}: gap {:.2}\u{00b0}, want {:.2}\u{00b0}",
                        run.to_degrees(),
                        want.to_degrees()
                    );
                }
            }
        }
    }

    /// gpui's Segmented ring cuts each slice into cells, `per_turn` to the turn, each set in by
    /// `gap` turns: the hard look 36 and 0.004, the soft (Material-like) look 16 and 0.012, which
    /// gpui reads from `soft_elevation`. The slice boundaries are straight-gapped at the rim, so at
    /// a radius the gaps have two widths: the cell gap, and the boundary (its rim trim plus the cell
    /// gap). Every cell is one fill, and each is separated from the next by one gap.
    #[test]
    fn segmented_ring_is_cut_into_gpui_cells() {
        let w = 900.0;
        let c = tile_centre(w, 3);
        let looks = [
            (Theme::default(), false, 36.0, 0.004),
            (dodai_core::material::light(), true, 16.0, 0.012),
        ];
        for (t, soft, per_turn, gap_turns) in looks {
            assert_eq!(t.look().soft_elevation, soft, "the look's soft flag");
            let plot = donuts(&t, w);
            let cells = fills_within(&plot, c, 80.0).len();
            // Each of the three slices rounds its cells up: at most one extra cell apiece.
            let per_turn = per_turn as usize;
            assert!(
                cells <= per_turn + 3 && cells + 3 >= per_turn,
                "{cells} cells for {per_turn} to the turn (soft {soft})"
            );
            let runs = uncovered_runs(&plot, c, 50.0);
            assert_eq!(runs.len(), cells, "one gap per cell: {runs:?}");
            let step = TAU / 3600.0;
            let cell_gap = gap_turns * TAU;
            let boundary = 2.0 * (1.0 / 72.0f32).asin() + cell_gap;
            let mut boundaries = 0;
            for run in &runs {
                if (run - boundary).abs() < 3.0 * step {
                    boundaries += 1;
                } else {
                    assert!(
                        (run - cell_gap).abs() < 3.0 * step,
                        "gap {:.2}\u{00b0} is neither the cell gap nor a boundary (soft {soft})",
                        run.to_degrees()
                    );
                }
            }
            assert_eq!(
                boundaries, 3,
                "one boundary per slice (soft {soft}): {runs:?}"
            );
        }
    }

    /// gpui's Rose guides: three 1 px rings, strokes centred on 0.38, 0.69 and 1.0 of the radius,
    /// in the theme's border colour, drawn under the slices. A Rose tile has them; a pie does not.
    /// Checked on the hard look and on the soft one (Material).
    #[test]
    fn rose_guides_are_gpui_rings_under_the_slices() {
        let w = 900.0;
        let looks = [
            (Theme::default(), "hard"),
            (dodai_core::material::light(), "soft"),
        ];
        for (t, look) in looks {
            let plot = pies(&t, w);
            let border = t.palette.border;
            let near_centre = |c: (f32, f32)| {
                plot.fills.iter().enumerate().filter(move |(_, f)| {
                    f.points
                        .iter()
                        .all(|&(x, y)| (x - c.0).hypot(y - c.1) <= 80.0)
                })
            };
            let c = tile_centre(w, 5);
            let guides: Vec<(usize, &crate::scene::Poly)> =
                near_centre(c).filter(|(_, f)| f.color == border).collect();
            assert_eq!(guides.len(), 3, "{look}: guide rings");
            for ((_, f), frac) in guides.iter().zip([0.38_f32, 0.69, 1.0]) {
                let rs: Vec<f32> = f
                    .points
                    .iter()
                    .map(|&(x, y)| (x - c.0).hypot(y - c.1))
                    .collect();
                let inner = rs.iter().copied().fold(f32::MAX, f32::min);
                let outer = rs.iter().copied().fold(0.0_f32, f32::max);
                let (want_in, want_out) = (72.0 * frac - 0.5, 72.0 * frac + 0.5);
                assert!(
                    (inner - want_in).abs() < 0.25 && (outer - want_out).abs() < 0.25,
                    "{look}: ring {inner}..{outer}, want {want_in}..{want_out}"
                );
            }
            let first_slice = near_centre(c)
                .find(|(_, f)| f.color != border)
                .map(|(i, _)| i)
                .expect("the slices");
            assert!(
                guides.iter().all(|(i, _)| *i < first_slice),
                "{look}: a guide is drawn over a slice"
            );
            // A pie has no guides.
            let c0 = tile_centre(w, 0);
            assert_eq!(
                near_centre(c0).filter(|(_, f)| f.color == border).count(),
                0,
                "{look}: a pie with guides"
            );
        }
    }

    /// gpui's HUD decorations (`hud_scale`): 72 ticks round the ring, every sixth long and major,
    /// and 48 dashes on a ring 6 px inside the hole. The hard look draws them; the soft look draws
    /// none (gpui: `hud = style == Hud && !soft`).
    #[test]
    fn hud_ring_has_gpui_tick_scale_and_dashes_on_the_hard_look() {
        let w = 900.0;
        let c = tile_centre(w, 4);
        let (hole, r) = (0.76_f32, 72.0_f32);
        let looks = [
            (Theme::default(), true),
            (dodai_core::material::light(), false),
        ];
        for (t, hard) in looks {
            let plot = donuts(&t, w);
            let near: Vec<&crate::scene::Line> = plot
                .lines
                .iter()
                .filter(|l| {
                    l.points
                        .iter()
                        .all(|&(x, y)| (x - c.0).hypot(y - c.1) <= 90.0)
                })
                .collect();
            if !hard {
                assert!(
                    near.is_empty(),
                    "the soft look draws {} decorations",
                    near.len()
                );
                continue;
            }
            let ticks: Vec<_> = near.iter().filter(|l| l.points.len() == 2).collect();
            let dashes: Vec<_> = near.iter().filter(|l| l.points.len() > 2).collect();
            assert_eq!(ticks.len(), 72, "ticks");
            assert_eq!(dashes.len(), 48, "dashes");
            let at = |radius: f32, turn: f32| {
                let th = turn * TAU - TAU / 4.0;
                (c.0 + radius * th.cos(), c.1 + radius * th.sin())
            };
            let close = |p: (f32, f32), q: (f32, f32)| (p.0 - q.0).hypot(p.1 - q.1) < 0.3;
            for (k, tick) in ticks.iter().enumerate() {
                let major = k % 6 == 0;
                let turn = k as f32 / 72.0;
                let outer = if major { r + 11.0 } else { r + 7.0 };
                assert!(
                    close(tick.points[0], at(r + 4.0, turn)),
                    "tick {k} inner end"
                );
                assert!(close(tick.points[1], at(outer, turn)), "tick {k} outer end");
                let (width, colour) = if major {
                    (1.5, t.palette.text_muted)
                } else {
                    (1.0, t.palette.border)
                };
                assert_eq!(tick.width, width, "tick {k} width");
                assert_eq!(tick.color, colour, "tick {k} colour");
            }
            let ring = r * hole - 6.0;
            for (k, dash) in dashes.iter().enumerate() {
                let turn = k as f32 / 48.0;
                assert!(close(dash.points[0], at(ring, turn)), "dash {k} start");
                let last = dash.points[dash.points.len() - 1];
                assert!(close(last, at(ring, turn + 0.01)), "dash {k} end");
                assert!(
                    dash.points
                        .iter()
                        .all(|&p| ((p.0 - c.0).hypot(p.1 - c.1) - ring).abs() < 0.3),
                    "dash {k} leaves its ring"
                );
                assert_eq!(dash.width, 1.0, "dash {k} width");
                assert_eq!(dash.color, t.palette.text_muted, "dash {k} colour");
            }
        }
    }
}
