//! Line, area, band, stacked, stream and horizon charts.

use dodai_core::math::{fmt_num, nice_ticks};
use dodai_core::Theme;

use crate::horizon;
use crate::layers::{layers_extent, stack_layers, StackOffset};
use crate::scene::kit::{smooth, Area, Canvas};
use crate::scene::{Anchor, Plot};

use super::Block;

/// The gpui showcase's demo wobble: `k` picks the curve, `i` the step.
pub(super) fn wave(k: usize, i: usize) -> f32 {
    let (k, i) = (k as f32, i as f32);
    (i * 0.21 + k * 1.7).sin() + 0.5 * (i * 0.057 + k).cos() + 0.3 * (i * 0.6 + k * 3.1).sin()
}

/// Left room for y labels px.
pub(super) const GUTTER: f32 = 44.0;
const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

fn pts(a: Area, vals: &[f32], lo: f32, hi: f32) -> Vec<(f32, f32)> {
    let n = vals.len();
    vals.iter()
        .enumerate()
        .map(|(i, v)| (a.slot(i, n), a.vy(*v, lo, hi)))
        .collect()
}

/// Revenue and cost with a launch band and a target line.
pub(super) fn line_area(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 272.0);
    let a = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 200.0);
    let (lo, hi) = c.nice_y(a, 0.0, 30.0, &fmt_num);
    let (s0, s1) = (c.series(0), c.series(1));
    let alpha = t.chart_style().area_alpha;
    let rev = [12.0, 18.0, 14.0, 26.0, 22.0, 30.0];
    let cost = [8.0, 11.0, 13.0, 15.0, 17.0, 16.0];
    let (x2, x3) = (a.slot(2, 6), a.slot(3, 6));
    c.rect(t.palette.primary.with_alpha(0.14), x2, a.y, x3 - x2, a.h);
    c.chip_ink("Launch", x2, a.y + 10.0, t.palette.primary);
    let ty = a.vy(20.0, lo, hi);
    c.dashed(
        t.palette.text_muted,
        1.0,
        2.0,
        vec![(a.x, ty), (a.right(), ty)],
    );
    c.note("Target", a.right() - 6.0, ty + 10.0, Anchor::End);
    for (k, (vals, col)) in [(&rev, s0), (&cost, s1)].into_iter().enumerate() {
        let p = smooth(&pts(a, vals, lo, hi));
        let mut poly = p.clone();
        poly.push((p[p.len() - 1].0, a.bottom()));
        poly.push((p[0].0, a.bottom()));
        c.fill(col.with_alpha(alpha), poly.clone());
        c.hatch(&poly, k);
        if k == 0 {
            c.line(col, t.chart_style().line_width, p);
        } else {
            c.dashed(col, t.chart_style().line_width, 8.0, p);
        }
    }
    c.x_labels(a, &MONTHS);
    c.legend(
        &[("Revenue", s0), ("Cost", s1)],
        GUTTER - 8.0,
        a.bottom() + 40.0,
    );
    c.finish()
}

/// A time axis: a day in hours, then a year in months.
pub(super) fn time_axis(t: &Theme, w: f32) -> Vec<Block> {
    let first = {
        let mut c = Canvas::new(t, w, 148.0);
        let a = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 110.0);
        let vals = [
            3.0, 8.0, 6.0, 14.0, 18.0, 25.0, 20.0, 17.0, 14.0, 12.0, 8.0, 5.0,
        ];
        let ticks = nice_ticks(0.0, 30.0, 3);
        c.y_axis(a, 0.0, 30.0, &ticks, &fmt_num);
        let n = vals.len() - 1;
        let p: Vec<(f32, f32)> = vals
            .iter()
            .enumerate()
            .map(|(i, v)| (a.fx(0.03 + 0.94 * i as f32 / n as f32), a.vy(*v, 0.0, 30.0)))
            .collect();
        let mut poly = p.clone();
        poly.push((p[n].0, a.bottom()));
        poly.push((p[0].0, a.bottom()));
        c.fill(c.series(0).with_alpha(t.chart_style().area_alpha), poly);
        c.line(c.series(0), t.chart_style().line_width, p);
        for (i, l) in ["09:00", "12:00", "15:00", "18:00"].iter().enumerate() {
            c.note(
                *l,
                a.fx(0.2 + 0.2 * i as f32),
                a.bottom() + 14.0,
                Anchor::Middle,
            );
        }
        c.finish()
    };
    let second = {
        let mut c = Canvas::new(t, w, 190.0);
        let a = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 150.0);
        let vals = [
            5.0, 3.5, 4.0, 6.5, 7.0, 5.0, 6.0, 11.0, 12.0, 12.5, 12.0, 10.5, 10.0, 11.5, 13.0, 15.0,
        ];
        let ticks = nice_ticks(0.0, 15.0, 3);
        c.y_axis(a, 0.0, 15.0, &ticks, &fmt_num);
        let n = vals.len() - 1;
        let p: Vec<(f32, f32)> = vals
            .iter()
            .enumerate()
            .map(|(i, v)| (a.fx(0.03 + 0.94 * i as f32 / n as f32), a.vy(*v, 0.0, 15.0)))
            .collect();
        c.line(c.series(0), t.chart_style().line_width, smooth(&p));
        for (f, l) in [(0.23, "Apr"), (0.45, "Jul"), (0.68, "Oct"), (0.9, "2025")] {
            c.note(l, a.fx(f), a.bottom() + 14.0, Anchor::Middle);
        }
        c.finish()
    };
    vec![
        Block {
            heading: "",
            plot: first,
        },
        Block {
            heading: "",
            plot: second,
        },
    ]
}

/// A forecast with its widening range.
pub(super) fn band(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 236.0);
    let a = Area::new(GUTTER, 22.0, w - GUTTER - 6.0, 160.0);
    c.note("Orders / day", 0.0, 8.0, Anchor::Start);
    let actual: Vec<f32> = (0..12).map(|i| 40.0 + 6.0 * wave(1, i * 3)).collect();
    let fc: Vec<f32> = (0..12).map(|i| 42.0 + 0.8 * i as f32).collect();
    let sp: Vec<f32> = (0..12).map(|i| 2.0 + 0.9 * i as f32).collect();
    let hi_v: Vec<f32> = fc.iter().zip(&sp).map(|(f, s)| f + s).collect();
    let lo_v: Vec<f32> = fc.iter().zip(&sp).map(|(f, s)| f - s).collect();
    let all = actual.iter().chain(&hi_v).chain(&lo_v).copied();
    let (mn, mx) = dodai_core::math::extent(all).unwrap_or((0.0, 1.0));
    let (lo, hi) = c.nice_y(a, mn, mx, &fmt_num);
    let (s0, s1) = (c.series(0), c.series(1));
    let top = pts(a, &hi_v, lo, hi);
    let mut poly = top;
    poly.extend(pts(a, &lo_v, lo, hi).into_iter().rev());
    c.fill(s1.with_alpha(t.chart_style().area_alpha), poly);
    c.line(s0, t.chart_style().line_width, pts(a, &actual, lo, hi));
    c.line(s1, t.chart_style().line_width, pts(a, &fc, lo, hi));
    c.legend(
        &[("Actual", s0), ("Forecast", s1)],
        GUTTER - 8.0,
        a.bottom() + 22.0,
    );
    c.finish()
}

/// Traffic by source: three stacked layers.
pub(super) fn stacked(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 262.0);
    let a = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 200.0);
    let rows = [
        vec![12.0, 17.0, 12.0, 25.0, 23.0, 30.0],
        vec![10.0, 11.0, 14.0, 15.0, 17.0, 14.0],
        vec![4.0, 5.0, 10.0, 8.0, 11.0, 16.0],
    ];
    let layers = stack_layers(&rows, StackOffset::Zero);
    let (_, mx) = layers_extent(&layers);
    let (lo, hi) = c.nice_y(a, 0.0, mx, &fmt_num);
    let alpha = t.chart_style().area_alpha.max(0.4);
    for (k, l) in layers.iter().enumerate() {
        let col = c.series(k);
        let n = l.len();
        let up: Vec<(f32, f32)> = l
            .iter()
            .enumerate()
            .map(|(i, (_, u))| (a.slot(i, n), a.vy(*u, lo, hi)))
            .collect();
        let mut poly = up.clone();
        poly.extend(
            l.iter()
                .enumerate()
                .rev()
                .map(|(i, (b, _))| (a.slot(i, n), a.vy(*b, lo, hi))),
        );
        c.fill(col.with_alpha(alpha), poly);
        c.line(col, t.chart_style().line_width, up);
    }
    c.x_labels(a, &MONTHS);
    let items: Vec<(&str, _)> = ["Web", "App", "API"]
        .into_iter()
        .enumerate()
        .map(|(k, n)| (n, c.series(k)))
        .collect();
    c.legend(&items, GUTTER - 8.0, a.bottom() + 42.0);
    c.finish()
}

/// A stream graph (`expand` = false: wiggle) or a 100% stack.
pub(super) fn stream(t: &Theme, w: f32, expand: bool) -> Plot {
    let mut c = Canvas::new(t, w, if expand { 250.0 } else { 196.0 });
    let genres = ["Ambient", "Jazz", "Techno", "Folk", "Soul"];
    let rows: Vec<Vec<f32>> = (0..5)
        .map(|k| {
            (0..24)
                .map(|i| (4.0 + 3.0 * wave(k, i * 2)).max(0.3))
                .collect()
        })
        .collect();
    let off = if expand {
        StackOffset::Expand
    } else {
        StackOffset::Wiggle
    };
    let layers = stack_layers(&rows, off);
    let (lo, hi) = layers_extent(&layers);
    let (x0, h) = if expand {
        (GUTTER, 190.0)
    } else {
        (28.0, 180.0)
    };
    let a = Area::new(x0, 8.0, w - x0 - 8.0, h);
    if expand {
        let ticks = [0.0, 0.25, 0.5, 0.75, 1.0];
        c.y_axis(a, 0.0, 1.0, &ticks, &|v| format!("{:.0}%", v * 100.0));
    }
    for (k, l) in layers.iter().enumerate() {
        let col = c.series(k);
        let n = l.len();
        let x = |i: usize| a.x + a.w * i as f32 / (n - 1) as f32;
        let up: Vec<(f32, f32)> = l
            .iter()
            .enumerate()
            .map(|(i, (_, u))| (x(i), a.vy(*u, lo, hi)))
            .collect();
        let mut poly = up.clone();
        poly.extend(
            l.iter()
                .enumerate()
                .rev()
                .map(|(i, (b, _))| (x(i), a.vy(*b, lo, hi))),
        );
        c.fill(col.with_alpha(0.55), poly);
        c.line(col.with_alpha(0.9), 1.5, up);
    }
    if expand {
        let items: Vec<(&str, _)> = genres
            .iter()
            .enumerate()
            .map(|(k, n)| (*n, c.series(k)))
            .collect();
        c.legend(&items, GUTTER - 8.0, a.bottom() + 20.0);
    }
    c.finish()
}

/// Latency per host, folded into three bands.
pub(super) fn horizon(t: &Theme, w: f32) -> Plot {
    let hosts = ["eu-1", "eu-2", "us-1", "us-2", "ap-1"];
    let (strip, bands, n) = (30.0, 3usize, 120usize);
    let mut c = Canvas::new(t, w, hosts.len() as f32 * strip + 64.0);
    let a = Area::new(54.0, 4.0, w - 54.0 - 4.0, strip * 5.0);
    let (up, down) = (t.palette.success, t.palette.danger);
    let mut band_ms = 0.0;
    for (k, h) in hosts.iter().enumerate() {
        let vals: Vec<f32> = (0..n)
            .map(|i| 30.0 * wave(k + 5, i) * (1.0 + 0.4 * k as f32 / 4.0))
            .collect();
        let band = horizon::band_for(&vals, bands);
        band_ms = band;
        let (y0, y1) = (a.y + strip * k as f32, a.y + strip * (k as f32 + 1.0));
        c.note(*h, a.x - 8.0, (y0 + y1) / 2.0, Anchor::End);
        let colw = a.w / n as f32;
        for b in 0..bands {
            for (positive, col) in [(true, up), (false, down)] {
                let mut i = 0;
                while i < n {
                    let f = |i: usize| {
                        let v = vals[i];
                        if (v >= 0.0) == positive {
                            horizon::fold(v, band, bands)[b]
                        } else {
                            0.0
                        }
                    };
                    if f(i) <= 0.0 {
                        i += 1;
                        continue;
                    }
                    let mut j = i;
                    while j < n && f(j) > 0.0 {
                        j += 1;
                    }
                    let y_of = |fr: f32| {
                        if positive {
                            y1 - fr * strip
                        } else {
                            y0 + fr * strip
                        }
                    };
                    let base = if positive { y1 } else { y0 };
                    let mut poly = vec![(a.x + colw * i as f32, base)];
                    for k2 in i..j {
                        let y = y_of(f(k2));
                        poly.push((a.x + colw * k2 as f32, y));
                        poly.push((a.x + colw * (k2 + 1) as f32, y));
                    }
                    poly.push((a.x + colw * j as f32, base));
                    c.fill(col.with_alpha(0.42), poly);
                    i = j;
                }
            }
        }
    }
    let y = a.bottom() + 16.0;
    c.note(format!("Each band {band_ms:.0} ms"), a.x, y, Anchor::Start);
    c.text("▲ above zero", a.x + 120.0, y, c.fs(), up, Anchor::Start);
    c.text("▼ below zero", a.x + 214.0, y, c.fs(), down, Anchor::Start);
    c.finish()
}
