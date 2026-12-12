//! Sparklines, calendar, control chart, timelines, span fan, peaks and bubble timeline.

use std::f32::consts::TAU;

use dodai_core::math::{fmt_num, spark_columns};
use dodai_core::Theme;

use super::trends::{wave, GUTTER};
use crate::scene::kit::{smooth, Area, Canvas};
use crate::scene::{Anchor, Plot};

fn series_data(n: usize, k: usize) -> Vec<f32> {
    (0..n)
        .map(|i| 50.0 + 22.0 * wave(k, i * 2) + 0.4 * i as f32)
        .collect()
}

/// Which sparkline.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Area,
    Line,
    Smooth,
    Diamond,
    Guide,
    Step,
    Bars,
    Needles,
    Dots,
    WinLoss,
}

fn spark(c: &mut Canvas<'_>, kind: Kind, x: f32, y: f32, w: f32, h: f32, seed: usize) {
    let t = c.t;
    let n = if kind == Kind::WinLoss { 24 } else { 28 };
    let vals = series_data(n, seed);
    let (lo, hi) = dodai_core::math::extent(vals.iter().copied()).unwrap_or((0.0, 1.0));
    let ink = c.series(0);
    let pos = |i: usize, v: f32| {
        (
            x + w * i as f32 / (n - 1) as f32,
            y + h - (v - lo) / (hi - lo).max(1e-3) * h,
        )
    };
    let p: Vec<(f32, f32)> = vals.iter().enumerate().map(|(i, v)| pos(i, *v)).collect();
    match kind {
        Kind::Area | Kind::Line | Kind::Smooth | Kind::Diamond | Kind::Guide => {
            let line = if kind == Kind::Smooth {
                smooth(&p)
            } else {
                p.clone()
            };
            if kind != Kind::Line {
                let mut poly = line.clone();
                poly.push((x + w, y + h));
                poly.push((x, y + h));
                c.fill(ink.with_alpha(0.16), poly);
            }
            if kind == Kind::Guide {
                let g = pos(0, vals[n - 1]).1;
                c.dashed(ink.with_alpha(0.7), 1.0, 3.0, vec![(x, g), (x + w, g)]);
            }
            c.line(ink, 1.5, line);
            let tip = p[n - 1];
            if kind == Kind::Diamond {
                c.fill(
                    ink,
                    vec![
                        (tip.0, tip.1 - 4.0),
                        (tip.0 + 4.0, tip.1),
                        (tip.0, tip.1 + 4.0),
                        (tip.0 - 4.0, tip.1),
                    ],
                );
            } else {
                c.dot(ink, tip, 5.0);
            }
        }
        Kind::Step => c.line(ink, 1.5, dodai_core::math::step_points(&p)),
        Kind::Bars | Kind::WinLoss => {
            let win = kind == Kind::WinLoss;
            let mean = vals.iter().sum::<f32>() / n as f32;
            for (i, (x0, y0, x1, y1)) in spark_columns(&vals, w, h, win).into_iter().enumerate() {
                let colr = if !win {
                    ink
                } else if vals[i] >= mean {
                    t.palette.success
                } else {
                    t.palette.danger
                };
                c.rect(colr, x + x0, y + y0, x1 - x0, y1 - y0);
            }
        }
        Kind::Needles => {
            for (i, v) in vals.iter().enumerate() {
                let q = pos(i, *v);
                c.line(ink.with_alpha(0.8), 1.0, vec![(q.0, y + h), q]);
            }
        }
        Kind::Dots => {
            for (i, v) in vals.iter().enumerate() {
                c.dot(ink, pos(i, *v), 3.5);
            }
        }
    }
}

/// The sparkline family.
pub(super) fn sparklines(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 372.0);
    let cell = (w - 12.0) / 4.0;
    let small = [
        ("Line + area", Kind::Area),
        ("Line only", Kind::Line),
        ("Smooth", Kind::Smooth),
        ("Hover for details", Kind::Area),
    ];
    let row2 = [("Diamond tip", Kind::Diamond), ("Peak guide", Kind::Guide)];
    let row3 = [
        ("Step", Kind::Step),
        ("Bars", Kind::Bars),
        ("Needles", Kind::Needles),
        ("Dots", Kind::Dots),
    ];
    let mut y = 4.0;
    for (i, (name, k)) in small.iter().enumerate() {
        let x = i as f32 * cell;
        spark(&mut c, *k, x, y, cell - 24.0, 32.0, i);
        c.note(*name, x, y + 46.0, Anchor::Start);
    }
    y += 76.0;
    for (i, (name, k)) in row2.iter().enumerate() {
        let x = i as f32 * cell * 2.0;
        spark(&mut c, *k, x, y, cell * 2.0 - 24.0, 32.0, i + 4);
        c.note(*name, x, y + 46.0, Anchor::Start);
    }
    y += 76.0;
    for (i, (name, k)) in row3.iter().enumerate() {
        let x = i as f32 * cell;
        spark(&mut c, *k, x, y, cell - 24.0, 32.0, i + 6);
        c.note(*name, x, y + 46.0, Anchor::Start);
    }
    y += 76.0;
    spark(&mut c, Kind::WinLoss, 0.0, y, cell * 2.0 - 24.0, 32.0, 3);
    c.note("Win / loss", 0.0, y + 46.0, Anchor::Start);
    y += 76.0;
    spark(&mut c, Kind::Area, 0.0, y, cell * 2.0 - 24.0, 32.0, 9);
    c.note("Live stream", 0.0, y + 46.0, Anchor::Start);
    c.finish()
}

/// Contributions over half a year.
pub(super) fn calendar(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 190.0);
    let (cols, rows, cell, gap) = (26usize, 7usize, 16.0f32, 3.0f32);
    let x0 = 44.0;
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    for (i, m) in months.iter().enumerate() {
        c.note(
            *m,
            x0 + (i as f32 * 4.35) * (cell + gap),
            10.0,
            Anchor::Start,
        );
    }
    for (r, d) in [(0usize, "Mon"), (2, "Wed"), (4, "Fri")] {
        c.note(
            d,
            x0 - 8.0,
            30.0 + r as f32 * (cell + gap) + cell / 2.0,
            Anchor::End,
        );
    }
    let ink = c.series(0);
    for col in 0..cols {
        for r in 0..rows {
            let v = (wave(2, col * 7 + r * 3) * 0.5 + 0.5 + 0.2 * wave(5, col + r)).clamp(0.0, 1.0);
            let level = (v * 4.0) as usize;
            let a = [0.10, 0.28, 0.5, 0.75, 1.0][level.min(4)];
            c.rect(
                ink.with_alpha(a),
                x0 + col as f32 * (cell + gap),
                22.0 + r as f32 * (cell + gap),
                cell,
                cell,
            );
        }
    }
    let y = 22.0 + rows as f32 * (cell + gap) + 14.0;
    c.note("Less", x0, y, Anchor::Start);
    for k in 0..4 {
        c.rect(
            ink.with_alpha([0.1, 0.28, 0.5, 0.75][k]),
            x0 + 30.0 + k as f32 * 12.0,
            y - 5.0,
            10.0,
            10.0,
        );
    }
    c.note("More", x0 + 84.0, y, Anchor::Start);
    c.finish()
}

/// A control chart: a spike, then a shift.
pub(super) fn control(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 236.0);
    let a = Area::new(70.0, 8.0, w - 70.0 - 10.0, 190.0);
    let n = 40;
    let vals: Vec<f32> = (0..n)
        .map(|i| {
            let base = 500.0 + 2.2 * wave(4, i * 5);
            if i == 14 {
                511.0
            } else if i >= 22 {
                base + 3.2
            } else {
                base
            }
        })
        .collect();
    let (lo, hi) = (490.0, 515.0);
    let ticks = [490.0, 495.0, 500.0, 505.0, 510.0, 515.0];
    c.y_axis(a, lo, hi, &ticks, &|v| format!("{v:.1} g"));
    let (l1, l2) = (494.2, 506.4);
    c.rect(
        t.palette.primary.with_alpha(0.14),
        a.x,
        a.vy(l2, lo, hi),
        a.w,
        a.vy(l1, lo, hi) - a.vy(l2, lo, hi),
    );
    let cy = a.vy(500.3, lo, hi);
    c.line(
        t.palette.text.with_alpha(0.8),
        1.0,
        vec![(a.x, cy), (a.right(), cy)],
    );
    let p: Vec<(f32, f32)> = vals
        .iter()
        .enumerate()
        .map(|(i, v)| (a.x + a.w * (i as f32 + 0.5) / n as f32, a.vy(*v, lo, hi)))
        .collect();
    let ink = c.series(0);
    c.line(ink, 1.2, p.clone());
    for (i, q) in p.iter().enumerate() {
        let out = vals[i] > l2 || vals[i] < l1 || (i >= 22 && i % 2 == 0);
        c.dot(
            if out { t.palette.danger } else { ink },
            *q,
            if out { 7.0 } else { 4.5 },
        );
    }
    c.note(
        "Centre 500.3 g (from the first 20) · limits 494.2 g – 506.4 g · 16 flagged (outside, or a run of 9)",
        0.0,
        a.bottom() + 24.0,
        Anchor::Start,
    );
    c.finish()
}

/// Service states through a day.
pub(super) fn event_timeline(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 206.0);
    let a = Area::new(64.0, 6.0, w - 64.0 - 10.0, 120.0);
    let rows = ["api", "db", "search", "mail"];
    let spans: [&[(f32, f32, usize)]; 4] = [
        &[(0.0, 9.8, 0), (9.8, 10.6, 1), (10.6, 25.0, 0)],
        &[(0.0, 3.2, 0), (3.2, 3.8, 2), (3.8, 25.0, 0)],
        &[
            (0.0, 14.8, 0),
            (14.8, 15.4, 3),
            (15.4, 17.0, 1),
            (17.0, 25.0, 0),
        ],
        &[(0.0, 25.0, 0)],
    ];
    let rh = a.h / 4.0;
    for (r, name) in rows.iter().enumerate() {
        let y = a.y + rh * r as f32;
        c.note(*name, a.x - 10.0, y + rh / 2.0, Anchor::End);
        for (s, e, k) in spans[r] {
            c.rect(
                c.series(*k),
                a.fx(s / 25.0),
                y + 3.0,
                (e - s) / 25.0 * a.w,
                rh - 6.0,
            );
        }
    }
    for k in 0..=5 {
        c.note(
            format!("{:.1}h", k as f32 * 5.0),
            a.fx(k as f32 / 5.0),
            a.bottom() + 16.0,
            Anchor::Middle,
        );
    }
    let names = ["Up", "Degraded", "Maintenance", "Down"];
    let items: Vec<(&str, _)> = names
        .iter()
        .enumerate()
        .map(|(k, n)| (*n, c.series(k)))
        .collect();
    c.legend(&items, 54.0, a.bottom() + 44.0);
    c.finish()
}

/// Empires as spokes: how long each lasted, and its largest extent.
pub(super) fn span_fan(t: &Theme, w: f32) -> Plot {
    // The longest spoke (262px at full size) and its label must fit the canvas: scale the fan.
    let k = ((w / 2.0 - 100.0) / 262.0).clamp(0.3, 1.0);
    let h = 620.0 * k.max(0.75);
    let mut c = Canvas::new(t, w, h);
    let ctr = (w / 2.0, h * 0.5);
    let rings = [(150.0 * k, "500"), (270.0 * k, "1000")];
    for (r, l) in rings {
        c.outline(
            c.grid_color(),
            1.0,
            crate::scene::kit::arc(ctr, r, 0.0, TAU),
        );
        c.note(l, ctr.0 + 4.0, ctr.1 + r + 6.0, Anchor::Start);
    }
    // name, start (fraction of the fan), length px, size px
    let data = [
        ("Egypt (New Kingdom)", 0.50, 70.0, 3.0),
        ("Akkadian", 0.52, 60.0, 4.0),
        ("Neo-Assyrian", 0.54, 82.0, 6.0),
        ("Achaemenid", 0.57, 88.0, 7.0),
        ("Maurya", 0.60, 96.0, 6.0),
        ("Seleucid", 0.63, 90.0, 6.0),
        ("Parthian", 0.66, 110.0, 5.0),
        ("Han", 0.70, 130.0, 6.0),
        ("Roman", 0.74, 150.0, 6.0),
        ("Gupta", 0.77, 85.0, 5.0),
        ("Umayyad", 0.80, 70.0, 7.0),
        ("Tang", 0.84, 100.0, 6.0),
        ("Byzantine", 0.85, 190.0, 4.0),
        ("Abbasid", 0.90, 130.0, 8.0),
        ("Song", 0.93, 96.0, 6.0),
        ("Mongol", 0.96, 70.0, 12.0),
        ("Ming", 0.99, 86.0, 7.0),
        ("Ottoman", 1.04, 130.0, 7.0),
        ("Portuguese", 1.12, 150.0, 7.0),
        ("Spanish", 1.17, 168.0, 9.0),
        ("British", 1.22, 180.0, 11.0),
    ];
    for (i, (name, f, len, size)) in data.iter().enumerate() {
        // Chronological, clockwise from the lower left over the top to the lower right.
        let ang = TAU * 0.40 + (f - 0.5) / 0.72 * TAU * 0.78;
        let col = c.series(i);
        let (s, co) = ang.sin_cos();
        let inner = (ctr.0 + co * 24.0 * k, ctr.1 + s * 24.0 * k);
        let tip = (
            ctr.0 + co * (24.0 + len * 1.25) * k,
            ctr.1 + s * (24.0 + len * 1.25) * k,
        );
        c.line(col.with_alpha(0.8), 2.0, vec![inner, tip]);
        c.dot(col, tip, *size + 4.0);
        let right = co >= 0.0;
        c.text(
            *name,
            tip.0 + if right { 10.0 } else { -10.0 },
            tip.1,
            c.fs() + *size * 0.35,
            col,
            if right { Anchor::Start } else { Anchor::End },
        );
    }
    c.finish()
}

/// A typical year's weekly airborne pollen by plant.
pub(super) fn peaks(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 360.0);
    let a = Area::new(12.0, 30.0, w - 24.0, 280.0);
    // name, month centre (0..12), width, height
    let plants = [
        ("Hazel", 1.2, 0.55, 0.16),
        ("Alder", 2.0, 0.7, 0.25),
        ("Birch", 3.4, 0.55, 0.62),
        ("Ash", 3.6, 0.5, 0.52),
        ("Oak", 4.0, 0.6, 0.44),
        ("Grass", 5.5, 1.2, 1.0),
        ("Nettle", 7.2, 1.3, 0.45),
        ("Mugwort", 8.0, 1.0, 0.36),
        ("Plantain", 6.7, 1.3, 0.26),
        ("Ragweed", 8.8, 0.7, 0.68),
    ];
    let order = [5usize, 6, 8, 7, 4, 3, 2, 9, 1, 0];
    for &k in &order {
        let (name, mid, sd, hgt) = plants[k];
        let col = c.series(k);
        let n = 120;
        let top: Vec<(f32, f32)> = (0..=n)
            .map(|i| {
                let m = 12.0 * i as f32 / n as f32;
                let v = hgt * (-((m - mid) / sd).powi(2) / 2.0).exp();
                (a.fx(m / 12.0), a.bottom() - v * a.h * 0.78)
            })
            .collect();
        let mut poly = top.clone();
        poly.push((a.right(), a.bottom()));
        poly.push((a.x, a.bottom()));
        c.fill(col.with_alpha(0.85), poly);
        let peak = a.bottom() - hgt * a.h * 0.78;
        c.chip(
            name,
            a.fx(mid / 12.0) - name.chars().count() as f32 * 3.0 - 6.0,
            peak - 12.0,
        );
    }
    c.line(
        c.grid_color(),
        1.0,
        vec![(a.x, a.bottom()), (a.right(), a.bottom())],
    );
    for (i, m) in [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .enumerate()
    {
        c.note(
            *m,
            a.fx((i as f32 + 0.5) / 12.0),
            a.bottom() + 16.0,
            Anchor::Middle,
        );
    }
    let _ = (fmt_num(0.0), GUTTER);
    c.finish()
}

/// Big volcanic eruptions since 1800: area is the volume thrown out.
pub(super) fn bubble_timeline(t: &Theme, w: f32) -> Plot {
    let h = 350.0;
    let mut c = Canvas::new(t, w, h);
    // name, year, km3, region
    let data = [
        ("Tambora", 1815.0_f32, 150.0_f32, 0usize),
        ("Krakatau", 1883.0, 20.0, 0),
        ("Santa Maria", 1902.0, 8.5, 1),
        ("Novarupta", 1912.0, 14.0, 1),
        ("Quizapu", 1932.0, 10.0, 1),
        ("Pinatubo", 1991.0, 10.0, 2),
        ("Hunga Tonga", 2022.0, 6.0, 2),
        ("Cordón Caulle", 2011.0, 1.0, 1),
        ("Chaitén", 2008.0, 1.0, 1),
        ("Hudson", 1991.0, 4.3, 1),
        ("St Helens", 1980.0, 1.0, 1),
        ("Kelud", 1990.0, 0.2, 0),
        ("Sakurajima", 1914.0, 1.5, 2),
        ("Ksudach", 1907.0, 2.5, 2),
        ("Tarawera", 1886.0, 1.7, 2),
        ("Cosigüina", 1835.0, 6.0, 1),
        ("Galunggung", 1822.0, 0.3, 0),
    ];
    let (x0, x1, base) = (24.0, w - 24.0, h - 70.0);
    let yr = |y: f32| x0 + 70.0 + (y - 1800.0) / 250.0 * (x1 - x0 - 100.0);
    let rad = |v: f32| 4.0 + (v / 150.0).sqrt() * 78.0;
    let mut placed: Vec<(f32, f32, f32)> = Vec::new();
    let mut order: Vec<usize> = (0..data.len()).collect();
    order.sort_by(|a, b| data[*b].2.total_cmp(&data[*a].2));
    let mut spots: Vec<(f32, f32)> = Vec::new();
    for &i in &order {
        let (_, year, v, _) = data[i];
        let r = rad(v);
        let x = yr(year);
        let mut y = base - r;
        let mut step = 0.0;
        while placed
            .iter()
            .any(|(px, py, pr)| ((px - x).powi(2) + (py - y).powi(2)).sqrt() < pr + r + 2.0)
            && step < 400.0
        {
            step += 6.0;
            y = base - r - step;
        }
        placed.push((x, y, r));
        spots.push((x, y));
    }
    for (k, &i) in order.iter().enumerate() {
        let (name, _, v, reg) = data[i];
        let r = rad(v);
        let (x, y) = spots[k];
        let col = c.series(reg);
        c.disc(col.with_alpha(0.9), (x, y), r);
        let inside = r > 22.0 && r * 2.0 > name.chars().count() as f32 * c.fs() * 0.6 + 6.0;
        if inside {
            c.text(
                name,
                x,
                y - 5.0,
                c.fs(),
                t.palette.background,
                Anchor::Middle,
            );
            c.text(
                format!("{v:.0} km³"),
                x,
                y + 8.0,
                c.fs(),
                t.palette.background,
                Anchor::Middle,
            );
        } else {
            // Outside: to the right when it clears the other bubbles, else to the left.
            let len = name.chars().count() as f32 * c.fs() * 0.6;
            let clear = |lx: f32, ly: f32| {
                let (x0, x1) = (lx.min(lx + len), lx.max(lx + len));
                !placed.iter().enumerate().any(|(j, (px, py, pr))| {
                    if j == k {
                        return false;
                    }
                    let nx = px.clamp(x0, x1);
                    (px - nx).powi(2) + (py - ly).powi(2) < pr * pr
                })
            };
            let above = clear(x - len / 2.0, y - r - 8.0);
            if clear(x + r + 4.0, y) {
                c.text(name, x + r + 4.0, y, c.fs(), t.palette.text, Anchor::Start);
            } else if clear(x - r - 4.0 - len, y) {
                c.text(name, x - r - 4.0, y, c.fs(), t.palette.text, Anchor::End);
            } else if above {
                c.text(name, x, y - r - 4.0, c.fs(), t.palette.text, Anchor::Middle);
            } else {
                c.text(name, x + r + 4.0, y, c.fs(), t.palette.text, Anchor::Start);
            }
        }
    }
    c.line(
        c.grid_color(),
        1.0,
        vec![(x0, base + 8.0), (x1, base + 8.0)],
    );
    for yv in [1800.0, 1850.0, 1900.0, 1950.0, 2000.0, 2050.0] {
        c.note(
            format!("{yv:.0}"),
            yr(yv) - 4.0,
            base + 24.0,
            Anchor::Middle,
        );
    }
    let names = [
        "Indonesia",
        "Americas",
        "Pacific & Asia",
        "Europe & Atlantic",
    ];
    let items: Vec<(&str, _)> = names
        .iter()
        .enumerate()
        .map(|(k, n)| (*n, c.series(k)))
        .collect();
    c.legend(&items, 12.0, base + 50.0);
    c.finish()
}
