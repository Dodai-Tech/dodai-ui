//! Part-to-whole bars and distributions: marimekko, radial bar, shard map, histogram, box plot,
//! violin, ridgeline, beeswarm, bubble swarm, ECDF and error bars.

use std::f32::consts::TAU;

use dodai_core::math::fmt_num;
use dodai_core::Theme;

use super::trends::GUTTER;
use crate::scene::kit::{arc, Area, Canvas};
use crate::scene::{gauss, Anchor, Plot};

/// Region revenue by product.
pub(super) fn marimekko(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 250.0);
    let cols = vec![
        vec![48.0, 32.0, 20.0],
        vec![15.0, 55.0, 12.0],
        vec![30.0, 14.0, 44.0],
        vec![22.0, 34.0, 16.0],
    ];
    let names = ["North", "South", "East", "West"];
    let a = Area::new(2.0, 2.0, w - 4.0, 198.0);
    for (ci, col) in crate::share::marimekko(&cols).iter().enumerate() {
        let mut mid = 0.0;
        for (si, tile) in col.iter().enumerate() {
            let (x, y) = (a.x + tile.x0 * a.w, a.y + tile.y0 * a.h);
            c.rect(
                c.series(si).with_alpha(0.9),
                x,
                y,
                (tile.x1 - tile.x0) * a.w - 1.5,
                (tile.y1 - tile.y0) * a.h - 1.5,
            );
            mid = x + (tile.x1 - tile.x0) * a.w / 2.0;
        }
        c.note(names[ci], mid, a.bottom() + 14.0, Anchor::Middle);
    }
    c.legend(
        &[
            ("Hardware", c.series(0)),
            ("Software", c.series(1)),
            ("Services", c.series(2)),
        ],
        2.0,
        a.bottom() + 38.0,
    );
    c.finish()
}

/// Three concentric arcs.
pub(super) fn radial_bar(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 160.0);
    let ctr = (78.0, 78.0);
    let rows = [("CPU", 72.0), ("RAM", 48.0), ("Disk", 31.0)];
    for (i, (_, v)) in rows.iter().enumerate() {
        let r = 66.0 - i as f32 * 13.0;
        c.line(t.palette.border.with_alpha(0.5), 9.0, arc(ctr, r, 0.0, TAU));
        c.line(
            c.series(i),
            9.0,
            arc(ctr, r, -TAU / 4.0, -TAU / 4.0 + v / 100.0 * TAU),
        );
    }
    for (i, (n, v)) in rows.iter().enumerate() {
        let y = 36.0 + i as f32 * 24.0;
        c.rect(c.series(i), 176.0, y - 4.5, 9.0, 9.0);
        c.note(format!("{n} · {v:.0}%"), 192.0, y, Anchor::Start);
    }
    c.finish()
}

/// Languages by first-language speakers, grouped by family.
pub(super) fn shard_map(t: &Theme, w: f32) -> Plot {
    let groups: [(&str, &[(&str, f32)]); 9] = [
        (
            "Sino-Tibetan",
            &[
                ("Mandarin", 940.0),
                ("Cantonese", 86.0),
                ("Wu", 83.0),
                ("Min Nan", 50.0),
                ("Jin", 47.0),
                ("Burmese", 33.0),
            ],
        ),
        (
            "Indo-European",
            &[
                ("Spanish", 485.0),
                ("English", 380.0),
                ("Hindi", 345.0),
                ("Portuguese", 236.0),
                ("Bengali", 234.0),
                ("Russian", 148.0),
                ("Punjabi", 113.0),
                ("Marathi", 83.0),
                ("German", 75.0),
                ("French", 74.0),
                ("Urdu", 70.0),
                ("Italian", 64.0),
                ("Persian", 57.0),
                ("Gujarati", 57.0),
                ("Polish", 40.0),
            ],
        ),
        ("Afro-Asiatic", &[("Arabic", 380.0), ("Hausa", 50.0)]),
        (
            "Dravidian",
            &[("Telugu", 83.0), ("Tamil", 79.0), ("Malayalam", 37.0)],
        ),
        ("Japonic", &[("Japanese", 123.0)]),
        ("Koreanic", &[("Korean", 81.0)]),
        ("Austronesian", &[("Javanese", 68.0)]),
        ("Niger-Congo", &[("Yoruba", 46.0)]),
        ("Austro-Asiatic", &[("Vietnamese", 86.0)]),
    ];
    let h = 560.0;
    let mut c = Canvas::new(t, w, h);
    let vals: Vec<Vec<f32>> = groups
        .iter()
        .map(|g| g.1.iter().map(|i| i.1).collect())
        .collect();
    let outline = crate::shards::Outline::Circle.polygon();
    let (shards, _) = crate::shards::layout(&vals, &outline);
    let (r, ctr) = (h / 2.0 - 8.0, (w / 2.0, h / 2.0));
    let map = |p: (f32, f32)| (ctr.0 + p.0 * r, ctr.1 + p.1 * r);
    let ink = t.palette.background;
    for s in &shards {
        if s.poly.len() < 3 {
            continue;
        }
        let col = c.series(s.group).mix(t.palette.text, 0.45).with_alpha(0.95);
        let poly: Vec<(f32, f32)> = s.poly.iter().map(|p| map(*p)).collect();
        c.fill(col, poly.clone());
        c.outline(ink, 1.4, poly);
        let (name, v) = groups[s.group].1[s.item];
        let area = crate::shards::area(&s.poly) * r * r;
        let (cx, cy) = map(crate::shards::centroid(&s.poly));
        let size = (area.sqrt() * 0.16).clamp(8.0, 20.0);
        if area > 700.0 {
            c.text(
                name,
                cx,
                cy - size * 0.55,
                size.min(c.fs() * 1.8),
                ink,
                Anchor::Middle,
            );
            c.text(
                format!("{v:.0}M"),
                cx,
                cy + size * 0.6,
                size.min(c.fs() * 1.8),
                ink,
                Anchor::Middle,
            );
        }
    }
    c.finish()
}

/// A latency histogram with its fitted curve.
pub(super) fn histogram(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 232.0);
    let a = Area::new(GUTTER, 8.0, w - GUTTER - 6.0, 180.0);
    let counts = [5.0, 10.0, 15.0, 20.0, 23.0, 20.0, 16.0, 10.0, 5.0];
    let labels = [
        "0ms", "2ms", "4ms", "5ms", "7ms", "9ms", "11ms", "12ms", "14ms",
    ];
    c.nice_y(a, 0.0, 30.0, &fmt_num);
    let n = counts.len();
    let bw = a.w / n as f32;
    let top = c.series(0);
    for (i, v) in counts.iter().enumerate() {
        let h = v / 30.0 * a.h;
        c.bar(
            top,
            a.x + bw * i as f32 + 2.0,
            a.bottom() - h,
            bw - 4.0,
            h,
            6.0,
        );
    }
    let curve: Vec<(f32, f32)> = (0..=60)
        .map(|k| {
            let f = k as f32 / 60.0;
            let z = (f - 0.5) / 0.26;
            (
                a.x + a.w * (0.02 + 0.96 * f),
                a.bottom() - 24.0 * (-z * z / 2.0).exp() / 30.0 * a.h + 2.0,
            )
        })
        .collect();
    c.line(c.series(1), 1.8, curve);
    let mx = a.fx(0.5);
    c.dashed(
        t.palette.text_muted,
        1.0,
        2.0,
        vec![(mx, a.y), (mx, a.bottom())],
    );
    c.chip("mean 8ms · median 8ms", mx + 4.0, a.y + 9.0);
    let ay = a.vy(20.0, 0.0, 30.0);
    c.dashed(
        t.palette.text_muted,
        1.0,
        2.0,
        vec![(a.x, ay), (a.right(), ay)],
    );
    c.chip("Alert", a.right() - 40.0, ay + 10.0);
    c.x_labels(a, &labels);
    c.finish()
}

/// Three notched box plots.
pub(super) fn box_plot(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 232.0);
    let a = Area::new(GUTTER, 8.0, w - GUTTER - 6.0, 180.0);
    c.y_axis(a, 0.0, 15.0, &[0.0, 5.0, 10.0, 15.0], &fmt_num);
    // min q1 median q3 max mean
    let boxes = [
        ("A", [2.5, 3.6, 4.4, 5.6, 9.3, 4.9]),
        ("B", [4.0, 6.1, 7.0, 7.8, 12.3, 7.0]),
        ("C", [1.5, 2.4, 3.0, 4.0, 4.7, 3.1]),
    ];
    for (i, (name, [mn, q1, md, q3, mx, mean])) in boxes.iter().enumerate() {
        let x = a.slot(i, 3);
        let col = c.series(i);
        let y = |v: f32| a.vy(v, 0.0, 15.0);
        c.line(col, 1.4, vec![(x, y(*mn)), (x, y(*mx))]);
        for v in [mn, mx] {
            c.line(col, 1.4, vec![(x - 10.0, y(*v)), (x + 10.0, y(*v))]);
        }
        // A notched box, as gpui's: the notch narrows the box around the median.
        let (bw, ci) = (20.0, (q3 - q1) * 0.4);
        let notch = |dy: f32| y(md + dy);
        let shape = vec![
            (x - bw, y(*q3)),
            (x + bw, y(*q3)),
            (x + bw, notch(ci)),
            (x + bw / 2.0, y(*md)),
            (x + bw, notch(-ci)),
            (x + bw, y(*q1)),
            (x - bw, y(*q1)),
            (x - bw, notch(-ci)),
            (x - bw / 2.0, y(*md)),
            (x - bw, notch(ci)),
        ];
        c.fill(col.with_alpha(0.55), shape.clone());
        c.outline(col, 1.4, shape);
        c.line(
            t.palette.text,
            2.0,
            vec![(x - bw / 2.0, y(*md)), (x + bw / 2.0, y(*md))],
        );
        let m = (x, y(*mean));
        c.fill(
            t.palette.text,
            vec![
                (m.0, m.1 - 4.0),
                (m.0 + 4.0, m.1),
                (m.0, m.1 + 4.0),
                (m.0 - 4.0, m.1),
            ],
        );
        c.note(*name, x, a.bottom() + 14.0, Anchor::Middle);
    }
    c.finish()
}

fn violin_data(k: usize, mean: f32, sd: f32, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| mean + sd * gauss(i, k as f32 + 0.5))
        .collect()
}

/// Three violins.
pub(super) fn violin(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 252.0);
    let a = Area::new(GUTTER, 8.0, w - GUTTER - 6.0, 200.0);
    let (lo, hi) = (-5.0, 20.0);
    c.y_axis(a, lo, hi, &[-5.0, 0.0, 5.0, 10.0, 15.0, 20.0], &fmt_num);
    let sets = [("A", 10.0, 3.6), ("B", 14.0, 1.4), ("C", 8.0, 4.6)];
    for (i, (name, mean, sd)) in sets.iter().enumerate() {
        let vals = violin_data(i, *mean, *sd, 120);
        let d = crate::density::kde(&vals, 48);
        let x = a.slot(i, 3);
        let col = c.series(i);
        let maxw = a.w / 3.0 * 0.4;
        let y_of = |k: usize| {
            a.vy(
                d.lo + (d.hi - d.lo) * k as f32 / (d.y.len() - 1) as f32,
                lo,
                hi,
            )
        };
        let (mn, mx) = dodai_core::math::extent(vals.iter().copied()).unwrap_or((0.0, 1.0));
        // Only the density between the smallest and the largest value, as gpui draws it.
        let kept: Vec<usize> = (0..d.y.len())
            .filter(|&k| {
                let v = d.lo + (d.hi - d.lo) * k as f32 / (d.y.len() - 1) as f32;
                v >= mn && v <= mx
            })
            .collect();
        let mut poly: Vec<(f32, f32)> =
            kept.iter().map(|&k| (x + d.y[k] * maxw, y_of(k))).collect();
        poly.extend(kept.iter().rev().map(|&k| (x - d.y[k] * maxw, y_of(k))));
        c.fill(col.with_alpha(0.55), poly.clone());
        c.outline(col, 1.4, poly);
        c.line(
            t.palette.text,
            1.0,
            vec![(x, a.vy(mn, lo, hi)), (x, a.vy(mx, lo, hi))],
        );
        let mut s = vals.clone();
        s.sort_by(f32::total_cmp);
        let (q1, q3) = (s[s.len() / 4], s[s.len() * 3 / 4]);
        c.rect(
            t.palette.text,
            x - 5.0,
            a.vy(q3, lo, hi),
            10.0,
            a.vy(q1, lo, hi) - a.vy(q3, lo, hi),
        );
        let m = (x, a.vy(*mean, lo, hi));
        c.fill(
            t.palette.background,
            vec![
                (m.0, m.1 - 7.0),
                (m.0 + 7.0, m.1),
                (m.0, m.1 + 7.0),
                (m.0 - 7.0, m.1),
            ],
        );
        c.note(*name, x, a.bottom() + 14.0, Anchor::Middle);
    }
    c.finish()
}

/// One distribution per month.
pub(super) fn ridgeline(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 236.0);
    let a = Area::new(70.0, 4.0, w - 70.0 - 10.0, 190.0);
    let (lo, hi) = (-10.0, 30.0);
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    let g = c.grid_color();
    for (k, m) in months.iter().enumerate() {
        let base = a.y + 30.0 + k as f32 * 28.0;
        let (mu, sd) = (2.0 + 3.2 * k as f32, 1.4 + 0.15 * k as f32);
        let pts: Vec<(f32, f32)> = (0..=80)
            .map(|i| {
                let x = lo + (hi - lo) * i as f32 / 80.0;
                let z = (x - mu) / sd;
                let bump = (-z * z / 2.0).exp()
                    + 0.12 * (-((x - mu - 2.0 * sd) / (sd * 0.7)).powi(2) / 2.0).exp();
                (a.x + a.w * (x - lo) / (hi - lo), base - bump * 44.0)
            })
            .collect();
        let mut poly = pts.clone();
        poly.push((a.right(), base));
        poly.push((a.x, base));
        c.line(g, 1.0, vec![(a.x, base), (a.right(), base)]);
        c.fill(c.series(k).with_alpha(0.85), poly);
        c.line(c.series(k), 1.2, pts);
        c.note(*m, a.x - 14.0, base - 4.0, Anchor::End);
    }
    for v in [-10.0, 0.0, 10.0, 20.0, 30.0] {
        c.note(
            format!("{v:.0}°"),
            a.x + a.w * (v - lo) / (hi - lo),
            a.bottom() + 14.0,
            Anchor::Middle,
        );
    }
    c.finish()
}

/// Response times per endpoint.
pub(super) fn beeswarm(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 250.0);
    let a = Area::new(110.0, 4.0, w - 110.0 - 10.0, 200.0);
    let rows = [
        ("/login", 150.0, 16.0, 0usize),
        ("/search", 230.0, 36.0, 1),
        ("/pay", 345.0, 24.0, 2),
    ];
    let g = c.grid_color();
    for k in 0..=4 {
        let x = a.fx(k as f32 / 4.0);
        c.line(g, 1.0, vec![(x, a.y), (x, a.bottom())]);
        c.note(
            format!("{} ms", k * 100),
            x,
            a.bottom() + 14.0,
            Anchor::Middle,
        );
    }
    for (r, (name, mean, sd, k)) in rows.iter().enumerate() {
        let cy = a.y + 36.0 + r as f32 * 66.0;
        c.note(*name, a.x - 14.0, cy, Anchor::End);
        let xs: Vec<f32> = (0..56)
            .map(|i| (mean + sd * gauss(i, *k as f32 + 3.0)).clamp(10.0, 399.0))
            .collect();
        let px: Vec<f32> = xs.iter().map(|x| a.x + a.w * x / 400.0).collect();
        let rs = vec![3.4; px.len()];
        let off = crate::pack::swarm_sized(&px, &rs);
        for (x, o) in px.iter().zip(off) {
            c.dot(c.series(*k), (*x, cy + o), 6.5);
        }
    }
    c.finish()
}

/// Ventures by growth, sized by revenue.
pub(super) fn bubble_swarm(t: &Theme, w: f32) -> Plot {
    let h = 330.0;
    let mut c = Canvas::new(t, w, h);
    // name, revenue, growth %, group
    let d = [
        ("Gridly", 2400.0, 10.0, 0usize),
        ("Medi", 3100.0, 9.0, 1),
        ("Dose", 300.0, 16.0, 1),
        ("Care", 1200.0, 22.0, 1),
        ("Volt", 610.0, 19.0, 0),
        ("", 280.0, 27.0, 2),
        ("Pay", 950.0, 33.0, 2),
        ("Sol", 820.0, 30.0, 0),
        ("Pulse", 470.0, 46.0, 1),
        ("Tidal", 130.0, 57.0, 0),
        ("Coin", 330.0, 63.0, 2),
        ("Gene", 110.0, 72.0, 1),
        ("Vault", 2700.0, 6.0, 2),
        ("Ledger", 1800.0, 12.0, 2),
    ];
    let a = Area::new(40.0, 10.0, w - 80.0, 260.0);
    let xs: Vec<f32> = d.iter().map(|b| a.x + a.w * b.2 / 80.0).collect();
    let rs: Vec<f32> = d
        .iter()
        .map(|b| 5.0 + (b.1 / 3100.0_f32).sqrt() * 26.0)
        .collect();
    let ys = crate::pack::pile_up(&xs, &rs);
    for (i, b) in d.iter().enumerate() {
        let ctr = (xs[i], a.bottom() - ys[i] - 2.0);
        c.disc(c.series(b.3).with_alpha(0.9), ctr, rs[i]);
        if rs[i] > 15.0 {
            c.text(
                b.0,
                ctr.0,
                ctr.1 - 7.0,
                c.fs(),
                t.palette.background,
                Anchor::Middle,
            );
            c.text(
                fmt_num(b.1),
                ctr.0,
                ctr.1 + 7.0,
                c.fs(),
                t.palette.background,
                Anchor::Middle,
            );
        } else if !b.0.is_empty() {
            c.text(
                b.0,
                ctr.0,
                ctr.1 - rs[i] - 8.0,
                c.fs(),
                t.palette.text,
                Anchor::Middle,
            );
        }
    }
    c.line(
        c.grid_color(),
        1.0,
        vec![(a.x, a.bottom()), (a.right(), a.bottom())],
    );
    for k in 0..=8 {
        c.note(
            format!("{}%", k * 10),
            a.fx(k as f32 / 8.0),
            a.bottom() + 14.0,
            Anchor::Middle,
        );
    }
    c.legend(
        &[
            ("Energy", c.series(0)),
            ("Health", c.series(1)),
            ("Money", c.series(2)),
        ],
        30.0,
        a.bottom() + 40.0,
    );
    c.finish()
}

/// Latency before and after.
pub(super) fn ecdf(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 252.0);
    let a = Area::new(GUTTER + 6.0, 8.0, w - GUTTER - 16.0, 188.0);
    c.y_axis(a, 0.0, 1.0, &[0.0, 0.25, 0.5, 0.75, 1.0], &|v| {
        format!("{:.0}%", v * 100.0)
    });
    for k in 0..=4 {
        c.note(
            format!("{}", k * 100),
            a.fx(k as f32 / 4.0),
            a.bottom() + 14.0,
            Anchor::Middle,
        );
    }
    for f in [0.5, 0.9] {
        let y = a.vy(f, 0.0, 1.0);
        c.line(
            t.palette.text_muted.with_alpha(0.7),
            1.0,
            vec![(a.x, y), (a.right(), y)],
        );
    }
    for (k, (mean, sd)) in [(235.0, 62.0), (190.0, 46.0)].iter().enumerate() {
        let vals: Vec<f32> = (0..120)
            .map(|i| (mean + sd * gauss(i, 9.0 + k as f32 * 4.0)).clamp(0.0, 400.0))
            .collect();
        let mut p = vec![(a.x, a.bottom())];
        let mut prev = 0.0;
        for (x, f) in crate::density::ecdf(&vals) {
            let px = a.fx(x / 400.0);
            p.push((px, a.vy(prev, 0.0, 1.0)));
            p.push((px, a.vy(f, 0.0, 1.0)));
            prev = f;
        }
        p.push((a.right(), a.vy(1.0, 0.0, 1.0)));
        c.line(c.series(k), 1.8, p);
    }
    c.legend(
        &[("Before", c.series(0)), ("After", c.series(1))],
        GUTTER,
        a.bottom() + 38.0,
    );
    c.finish()
}

/// Effect of each change with its 95% interval.
pub(super) fn error_bars(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 190.0);
    let a = Area::new(110.0, 4.0, w - 110.0 - 10.0, 140.0);
    let rows = [
        ("Bigger button", 3.0, 6.7, 9.8),
        ("New copy", -3.5, 0.9, 5.0),
        ("Shorter form", 4.0, 7.4, 11.6),
        ("Dark hero", -4.6, -2.0, 0.6),
        ("Free trial", 5.2, 10.0, 14.6),
    ];
    let x = |v: f32| a.fx((v + 5.0) / 20.0);
    let g = c.grid_color();
    for v in [-5.0, 0.0, 5.0, 10.0, 15.0] {
        c.line(
            if v == 0.0 { t.palette.text_muted } else { g },
            1.0,
            vec![(x(v), a.y), (x(v), a.bottom())],
        );
        c.note(format!("{v:+.1}%"), x(v), a.bottom() + 14.0, Anchor::Middle);
    }
    let rh = a.h / rows.len() as f32;
    for (i, (name, lo, est, hi)) in rows.iter().enumerate() {
        let y = a.y + rh * (i as f32 + 0.5);
        c.note(*name, a.x - 12.0, y, Anchor::End);
        let ink = c.series(0);
        c.line(ink, 1.0, vec![(x(*lo), y), (x(*hi), y)]);
        for v in [lo, hi] {
            c.line(ink, 1.0, vec![(x(*v), y - 5.0), (x(*v), y + 5.0)]);
        }
        c.rect(ink, x(*est) - 3.5, y - 3.5, 7.0, 7.0);
    }
    c.finish()
}
