//! Market and process charts: candlestick with indicators, renko, depth, secondary axis, chart
//! stack, gantt.

use dodai_core::math::fmt_num;
use dodai_core::Theme;

use super::trends::{wave, GUTTER};
use super::Block;
use crate::candles::Candle;
use crate::indicators::{bollinger, ema, macd, rsi, sma};
use crate::scene::kit::{smooth, Area, Canvas};
use crate::scene::{Anchor, Plot};

fn closes(n: usize) -> Vec<f32> {
    let mut v = 96.0;
    (0..n)
        .map(|i| {
            v += 0.38 + 2.4 * wave(2, i * 3) * 0.45 + 1.6 * wave(5, i * 7) * 0.3;
            v
        })
        .collect()
}

fn candles(n: usize) -> Vec<Candle> {
    let cl = closes(n);
    (0..n)
        .map(|i| {
            let open = if i == 0 { 96.0 } else { cl[i - 1] };
            let close = cl[i];
            let hi = open.max(close) + 1.0 + 1.4 * (wave(1, i * 5) + 1.0);
            let lo = open.min(close) - 1.0 - 1.4 * (wave(4, i * 5) + 1.0);
            Candle::new(open, hi, lo, close).volume(50.0 + 30.0 * (wave(3, i * 2) + 1.2))
        })
        .collect()
}

fn some(v: &[Option<f32>]) -> Vec<(usize, f32)> {
    v.iter()
        .enumerate()
        .filter_map(|(i, x)| x.map(|x| (i, x)))
        .collect()
}

/// Heikin-Ashi candles with volume and three indicators, then an OHLC bar chart.
pub(super) fn candlestick(t: &Theme, w: f32) -> Vec<Block> {
    let n = 80;
    let raw = candles(n);
    let ha = crate::candles::heikin_ashi(&raw);
    let cl: Vec<f32> = raw.iter().map(|c| c.close).collect();
    let mut c = Canvas::new(t, w, 430.0);
    let x = |a: Area, i: usize| a.x + a.w * (i as f32 + 0.5) / n as f32;
    let (up, dn) = (t.palette.success, t.palette.danger);
    // Price.
    let pa = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 190.0);
    let (bm, bu, bl) = bollinger(&cl, 20, 2.0);
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for k in &ha {
        lo = lo.min(k.low);
        hi = hi.max(k.high);
    }
    let (lo, hi) = c.nice_y(pa, lo - 2.0, hi + 2.0, &fmt_num);
    for (i, k) in ha.iter().enumerate() {
        let col = if k.bullish() { up } else { dn };
        let xi = x(pa, i);
        c.line(
            col,
            1.0,
            vec![(xi, pa.vy(k.high, lo, hi)), (xi, pa.vy(k.low, lo, hi))],
        );
        let (b0, b1) = k.body();
        let (y0, y1) = (pa.vy(b1, lo, hi), pa.vy(b0, lo, hi));
        c.rect(
            col,
            xi - pa.w / n as f32 * 0.34,
            y0,
            pa.w / n as f32 * 0.68,
            (y1 - y0).max(1.0),
        );
    }
    for (v, col, wd) in [
        (&bu, t.palette.danger.with_alpha(0.7), 1.0),
        (&bl, t.palette.danger.with_alpha(0.7), 1.0),
        (&bm, t.palette.warning, 1.4),
    ] {
        c.line(
            col,
            wd,
            some(v)
                .iter()
                .map(|(i, y)| (x(pa, *i), pa.vy(*y, lo, hi)))
                .collect(),
        );
    }
    c.line(
        t.palette.info,
        1.4,
        some(&sma(&cl, 10))
            .iter()
            .map(|(i, y)| (x(pa, *i), pa.vy(*y, lo, hi)))
            .collect(),
    );
    // Volume.
    let va = Area::new(GUTTER, 206.0, pa.w, 42.0);
    for (i, k) in raw.iter().enumerate() {
        let col = if k.bullish() { up } else { dn }.with_alpha(0.55);
        let h = k.volume / 150.0 * va.h;
        c.rect(
            col,
            x(va, i) - va.w / n as f32 * 0.35,
            va.bottom() - h,
            va.w / n as f32 * 0.7,
            h,
        );
    }
    // RSI.
    let ra = Area::new(GUTTER, 262.0, pa.w, 52.0);
    c.y_axis(ra, 0.0, 100.0, &[0.0, 50.0, 100.0], &fmt_num);
    c.line(
        c.series(0),
        1.4,
        some(&rsi(&cl, 14))
            .iter()
            .map(|(i, y)| (x(ra, *i), ra.vy(*y, 0.0, 100.0)))
            .collect(),
    );
    // MACD.
    let ma = Area::new(GUTTER, 332.0, pa.w, 80.0);
    let (line, sig, hist) = macd(&cl, 12, 26, 9);
    let m = line
        .iter()
        .chain(&sig)
        .chain(&hist)
        .flatten()
        .fold(1.0f32, |m, v| m.max(v.abs()))
        * 1.05;
    c.y_axis(ma, -m, m, &[-m, 0.0, m], &|v| format!("{v:.1}"));
    for (i, h) in hist.iter().enumerate() {
        if let Some(h) = h {
            let y = ma.vy(*h, -m, m);
            let z = ma.vy(0.0, -m, m);
            c.rect(
                if *h >= 0.0 { up } else { dn }.with_alpha(0.7),
                x(ma, i) - 1.2,
                y.min(z),
                2.4,
                (y - z).abs().max(0.5),
            );
        }
    }
    c.line(
        c.series(0),
        1.4,
        some(&line)
            .iter()
            .map(|(i, y)| (x(ma, *i), ma.vy(*y, -m, m)))
            .collect(),
    );
    c.line(
        c.series(1),
        1.4,
        some(&sig)
            .iter()
            .map(|(i, y)| (x(ma, *i), ma.vy(*y, -m, m)))
            .collect(),
    );
    let top = c.finish();

    let mut c = Canvas::new(t, w, 230.0);
    let a = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 190.0);
    let bars: [(f32, f32, f32, f32); 6] = [
        (16.5, 17.5, 15.5, 16.0),
        (16.0, 17.2, 15.4, 17.0),
        (17.0, 18.6, 16.4, 16.6),
        (16.6, 18.4, 16.0, 18.2),
        (18.2, 19.4, 17.6, 19.0),
        (19.0, 20.4, 18.0, 18.2),
    ];
    c.y_axis(a, 15.0, 20.0, &[15.0, 20.0], &fmt_num);
    c.y_axis(a, 15.0, 20.0, &[17.5], &fmt_num);
    for (i, (o, h, l, cl)) in bars.iter().enumerate() {
        let col = if cl >= o { up } else { dn };
        let xi = a.slot(i, 6);
        c.line(
            col,
            1.2,
            vec![(xi, a.vy(*h, 15.0, 20.0)), (xi, a.vy(*l, 15.0, 20.0))],
        );
        let (y0, y1) = (a.vy(o.max(*cl), 15.0, 20.0), a.vy(o.min(*cl), 15.0, 20.0));
        c.rect(col, xi - 11.0, y0, 22.0, (y1 - y0).max(1.0));
    }
    c.x_labels(a, &["Jan", "Feb", "Mar", "Apr", "May", "Jun"]);
    vec![
        Block {
            heading: "Heikin-Ashi · volume · SMA · Bollinger · RSI · MACD",
            plot: top,
        },
        Block {
            heading: "OHLC",
            plot: c.finish(),
        },
    ]
}

/// Bricks of 2.0.
pub(super) fn renko(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 250.0);
    let a = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 200.0);
    let cl: Vec<f32> = (0..64)
        .map(|i| 101.0 + 9.0 * wave(2, i * 2) * 0.8 + 3.0 * wave(7, i * 5))
        .collect();
    let bricks = crate::renko::renko(&cl, 2.0);
    let (lo, hi) = c.nice_y(a, 90.0, 115.0, &fmt_num);
    let bw = (a.w / (bricks.len().max(1) as f32)).min(14.0);
    for (i, b) in bricks.iter().enumerate() {
        let col = if b.up {
            t.palette.success
        } else {
            t.palette.danger
        };
        let (y0, y1) = (a.vy(b.hi.min(hi), lo, hi), a.vy(b.lo.max(lo), lo, hi));
        c.rect(
            col,
            a.x + 6.0 + (a.w - 12.0) * i as f32 / bricks.len().max(1) as f32,
            y0 + 0.5,
            bw - 1.0,
            (y1 - y0 - 1.0).max(1.0),
        );
    }
    c.finish()
}

/// Cumulative bids and asks.
pub(super) fn depth(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 236.0);
    let a = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 190.0);
    let bids: Vec<(f32, f32)> = (0..14)
        .map(|i| {
            (
                100.0 - 0.5 * i as f32,
                5.0 + 3.0 * wave(2, i * 3).abs() + 1.0 * i as f32 * 0.2,
            )
        })
        .collect();
    let asks: Vec<(f32, f32)> = (0..14)
        .map(|i| (100.4 + 0.5 * i as f32, 4.0 + 3.0 * wave(5, i * 3).abs()))
        .collect();
    let (b, k) = crate::depth::depth_curves(&bids, &asks);
    let (xl, xh) = (91.5, 109.0);
    let yh = 80.0;
    c.y_axis(a, 0.0, yh, &[0.0, 20.0, 40.0, 60.0, 80.0], &fmt_num);
    let px = |p: f32| a.fx((p - xl) / (xh - xl));
    for (curve, col) in [(&b, t.palette.success), (&k, t.palette.danger)] {
        let step: Vec<(f32, f32)> = curve
            .iter()
            .flat_map(|(p, s)| [(px(*p), a.vy(*s, 0.0, yh))])
            .collect();
        let stepped = dodai_core::math::step_points(&step);
        let mut poly = stepped.clone();
        if let (Some(f), Some(l)) = (stepped.first(), stepped.last()) {
            poly.push((l.0, a.bottom()));
            poly.push((f.0, a.bottom()));
        }
        c.fill(col.with_alpha(0.22), poly);
        c.line(col, 1.6, stepped);
    }
    for p in [94.5, 100.2, 106.0] {
        c.note(format!("{p}"), px(p), a.bottom() + 14.0, Anchor::Middle);
    }
    c.finish()
}

/// Revenue on the left axis, margin on the right.
pub(super) fn secondary(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 258.0);
    let a = Area::new(GUTTER, 6.0, w - GUTTER - 44.0, 190.0);
    c.y_axis(a, 0.0, 40.0, &[0.0, 10.0, 20.0, 30.0, 40.0], &fmt_num);
    for (i, v) in [0.0, 0.1, 0.2, 0.3, 0.4].iter().enumerate() {
        c.note(
            format!("{v:.1}").trim_end_matches(".0").to_string(),
            a.right() + 10.0,
            a.bottom() - a.h * i as f32 / 4.0,
            Anchor::Start,
        );
    }
    let rev = [15.5, 18.0, 14.5, 28.5, 19.5, 32.5];
    let mar = [0.2, 0.21, 0.17, 0.29, 0.29, 0.31];
    let p0: Vec<(f32, f32)> = rev
        .iter()
        .enumerate()
        .map(|(i, v)| (a.slot(i, 6), a.vy(*v, 0.0, 40.0)))
        .collect();
    let p1: Vec<(f32, f32)> = mar
        .iter()
        .enumerate()
        .map(|(i, v)| (a.slot(i, 6), a.vy(*v, 0.0, 0.4)))
        .collect();
    c.line(c.series(0), 2.0, p0);
    c.line(c.series(1), 2.0, p1);
    c.x_labels(a, &["Jan", "Feb", "Mar", "Apr", "May", "Jun"]);
    c.legend(
        &[("Revenue", c.series(0)), ("Margin %", c.series(1))],
        GUTTER - 8.0,
        a.bottom() + 40.0,
    );
    c.finish()
}

/// A line over a strip of pills that share the x axis.
pub(super) fn stack(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 330.0);
    let a = Area::new(GUTTER, 6.0, w - GUTTER - 6.0, 190.0);
    c.y_axis(a, 0.0, 8.0, &[0.0, 2.0, 4.0, 6.0, 8.0], &fmt_num);
    let vals = [2.8, 3.7, 3.2, 4.9, 6.4, 5.5];
    let p: Vec<(f32, f32)> = vals
        .iter()
        .enumerate()
        .map(|(i, v)| (a.slot(i, 6), a.vy(*v, 0.0, 8.0)))
        .collect();
    c.line(c.series(0), 2.0, p);
    let b = Area::new(GUTTER, 228.0, a.w, 70.0);
    c.y_axis(b, 0.0, 6.0, &[0.0, 2.0, 4.0, 6.0], &fmt_num);
    for (i, v) in [3.5_f32, 3.5, 1.0, 4.0, 6.0, 3.2].iter().enumerate() {
        // A pill sized by its value, as the cut-cornered marks gpui draws.
        let (x, hgt) = (b.slot(i, 6), 4.0 + v * 4.0);
        c.rrect(
            c.series(0),
            x - 16.0,
            b.bottom() - 12.0 - hgt,
            32.0,
            hgt,
            8.0,
        );
    }
    let _ = (smooth(&[]), ema(&[1.0], 1));
    c.finish()
}

/// The release plan.
pub(super) fn gantt(t: &Theme, w: f32) -> Plot {
    use crate::gantt::{layout, Task};
    let mut c = Canvas::new(t, w, 150.0);
    let tasks = [
        Task::new("Design", 0.0, 10.0).progress(1.0),
        Task::new("Build", 8.0, 20.0).after(0).progress(0.7),
        Task::new("Test", 18.0, 28.0).after(1).progress(0.3),
        Task::new("Ship", 27.0, 32.0).after(2),
    ];
    let lay = layout(&tasks);
    let a = Area::new(70.0, 6.0, w - 80.0, 100.0);
    let rh = a.h / tasks.len() as f32;
    let g = c.grid_color();
    for k in 0..5 {
        let x = a.fx(k as f32 / 4.0);
        c.line(g, 1.0, vec![(x, a.y), (x, a.bottom())]);
    }
    for (i, task) in tasks.iter().enumerate() {
        c.note(
            task.name.clone(),
            2.0,
            a.y + rh * i as f32 + rh / 2.0,
            Anchor::Start,
        );
    }
    for b in &lay.bars {
        let col = c.series(b.row);
        let (x, y) = (a.fx(b.x), a.y + rh * b.row as f32 + 4.0);
        c.rect(col.with_alpha(0.35), x, y, b.w * a.w, rh - 8.0);
        c.rect(col, x, y, b.done * a.w, rh - 8.0);
    }
    for (f, to) in &lay.links {
        let (a0, b0) = (&lay.bars[*f], &lay.bars[*to]);
        let (x0, y0) = (a.fx(a0.x + a0.w), a.y + rh * a0.row as f32 + rh / 2.0);
        let (x1, y1) = (a.fx(b0.x), a.y + rh * b0.row as f32 + rh / 2.0);
        c.line(
            t.palette.text_muted,
            1.0,
            vec![(x0, y0), (x0 + 6.0, y0), (x0 + 6.0, y1), (x1, y1)],
        );
    }
    c.finish()
}
