//! Status charts: slot grid, strip, buckets, stage bars, gradient scale and KPI tiles.

use dodai_core::{Color, Theme};

use super::trends::wave;
use crate::gradient::Gradient;
use crate::scene::kit::{ramp, Area, Canvas};
use crate::scene::{Anchor, Plot};

#[derive(Clone, Copy, PartialEq)]
enum Slot {
    Use,
    Enabled,
    Dfs,
    Na,
    Off,
}

fn slot(c: &mut Canvas<'_>, kind: Slot, x: f32, y: f32, w: f32, h: f32) {
    let t = c.t;
    let r = h / 2.0;
    let (fill, edge): (Option<Color>, Color) = match kind {
        Slot::Use => (Some(t.palette.success), t.palette.success),
        Slot::Enabled => (None, t.palette.text_muted),
        Slot::Dfs => (
            Some(t.palette.text_muted.with_alpha(0.18)),
            t.palette.text_muted,
        ),
        Slot::Na => (Some(t.palette.warning.with_alpha(0.28)), t.palette.warning),
        Slot::Off => (
            Some(t.palette.danger.with_alpha(0.3)),
            t.palette.danger.with_alpha(0.0),
        ),
    };
    if let Some(f) = fill {
        c.rrect(f, x, y, w, h, r);
    }
    let cut = t.shape.chamfer.min(w / 2.0).min(h / 2.0);
    let p = if cut >= 0.5 {
        // The design's cut corner (bottom right), as gpui draws the slot.
        vec![
            (x, y),
            (x + w, y),
            (x + w, y + h - cut),
            (x + w - cut, y + h),
            (x, y + h),
        ]
    } else {
        let mut p = crate::scene::kit::arc(
            (x + r, y + r),
            r,
            std::f32::consts::TAU / 4.0,
            std::f32::consts::TAU * 0.75,
        );
        p.extend(crate::scene::kit::arc(
            (x + w - r, y + r),
            r,
            -std::f32::consts::TAU / 4.0,
            std::f32::consts::TAU / 4.0,
        ));
        p
    };
    if kind == Slot::Dfs {
        let area = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
        let ink = t.palette.text_muted.with_alpha(0.6);
        for seg in crate::hatch::hatch_segments(&area, crate::hatch::Hatch::Slash) {
            c.line(ink, 1.0, seg.to_vec());
        }
    }
    c.outline(edge.with_alpha(0.9), 1.2, p);
}

/// A radio channel plan.
pub(super) fn slot_grid(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 440.0);
    let ink = t.palette.text;
    c.text("2.4 GHz", 2.0, 10.0, c.fs() * 1.3, ink, Anchor::Start);
    c.note("2412–2484 MHz", 74.0, 12.0, Anchor::Start);
    c.note("Channels", 2.0, 40.0, Anchor::Start);
    let (x0, step) = (84.0, (w - 100.0) / 14.0);
    for ch in 0..14 {
        c.note(
            format!("{}", ch + 1),
            x0 + step * ch as f32 + step / 2.0,
            40.0,
            Anchor::Middle,
        );
    }
    c.note("20 MHz", 2.0, 72.0, Anchor::Start);
    for ch in 0..14 {
        let kind = match ch {
            5 => Slot::Use,
            0 | 10 => Slot::Enabled,
            13 => Slot::Na,
            _ => Slot::Off,
        };
        slot(
            &mut c,
            kind,
            x0 + step * ch as f32 + step / 2.0 - 11.0,
            61.0,
            22.0,
            22.0,
        );
    }
    c.note("40 MHz", 2.0, 108.0, Anchor::Start);
    for ch in 0..10 {
        let kind = if ch == 9 { Slot::Na } else { Slot::Enabled };
        slot(
            &mut c,
            kind,
            x0 + step * ch as f32 + 2.0,
            97.0,
            step * 1.9 - 4.0,
            22.0,
        );
    }
    c.text("5 GHz", 2.0, 160.0, c.fs() * 1.3, ink, Anchor::Start);
    c.note("5180–5885 MHz", 60.0, 162.0, Anchor::Start);
    c.note("Channels", 2.0, 190.0, Anchor::Start);
    let s5 = (w - 100.0) / 25.0;
    let chans = [
        36, 40, 44, 48, 52, 56, 60, 64, 100, 104, 108, 112, 116, 120, 124, 128, 132, 136, 140, 144,
        149, 153, 157, 161, 165,
    ];
    for (i, ch) in chans.iter().enumerate().filter(|(i, _)| i % 2 == 0) {
        c.note(
            format!("{ch}"),
            x0 + s5 * i as f32 + s5 / 2.0,
            190.0,
            Anchor::Middle,
        );
    }
    let rows = [
        ("20 MHz", 1usize, 25usize, 222.0),
        ("40 MHz", 2, 12, 258.0),
        ("80 MHz", 4, 6, 294.0),
        ("160 MHz", 8, 2, 330.0),
    ];
    for (name, span, n, y) in rows {
        c.note(name, 2.0, y, Anchor::Start);
        for i in 0..n {
            let kind = if y == 258.0 && i == 0 {
                Slot::Use
            } else if i * span >= 20 && span <= 4 {
                Slot::Na
            } else if i * span >= 8 {
                Slot::Dfs
            } else {
                Slot::Enabled
            };
            let wd = s5 * span as f32 - if span == 1 { 5.0 } else { 4.0 };
            slot(
                &mut c,
                kind,
                x0 + s5 * (i * span) as f32 + 2.0,
                y - 11.0,
                wd,
                22.0,
            );
        }
    }
    c.legend(
        &[
            ("In use", t.palette.success),
            ("Enabled", t.palette.text_muted),
            ("DFS", t.palette.text_muted.with_alpha(0.5)),
            ("Not available", t.palette.warning),
            ("Excluded", t.palette.danger.with_alpha(0.5)),
        ],
        2.0,
        384.0,
    );
    c.finish()
}

/// A day of health in one strip.
pub(super) fn status_strip(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 24.0);
    c.line(t.palette.success, 8.0, vec![(8.0, 12.0), (w - 8.0, 12.0)]);
    c.dot(t.palette.warning, (w * 0.077, 12.0), 8.0);
    c.dot(t.palette.danger, (w * 0.92, 12.0), 8.0);
    c.finish()
}

/// Radios by retry rate: only one bucket is lit.
pub(super) fn bucket_bar(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 60.0);
    let labels = ["35%+", "25%", "20%", "15%", "10%", "5%", "0%"];
    let cell = (w - 4.0) / 7.0;
    let tones = [
        t.palette.danger,
        t.palette.danger.mix(t.palette.warning, 0.4),
        t.palette.warning.mix(t.palette.danger, 0.3),
        t.palette.warning.mix(t.palette.success, 0.3),
        t.palette.success,
        t.palette.success,
        t.palette.success,
    ];
    for (i, l) in labels.iter().enumerate() {
        let x = 2.0 + cell * i as f32;
        let lit = i == 4;
        c.rrect(
            tones[i].with_alpha(if lit { 1.0 } else { 0.25 }),
            x,
            4.0,
            cell - 8.0,
            16.0,
            8.0,
        );
        if lit {
            c.text(
                "1",
                x + (cell - 8.0) / 2.0,
                12.0,
                c.fs(),
                t.palette.background,
                Anchor::Middle,
            );
        }
        c.note(*l, x, 38.0, Anchor::Start);
    }
    c.finish()
}

/// Success per connection step.
pub(super) fn stage_bars(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 52.0);
    let stages = [
        ("Association", 1.0),
        ("Authentication", 0.97),
        ("Address", 0.94),
        ("Names", 1.0),
    ];
    let cell = (w - 4.0) / 4.0;
    for (i, (name, v)) in stages.iter().enumerate() {
        let x = 2.0 + cell * i as f32;
        let col = if *v >= 0.95 {
            t.palette.success
        } else if *v >= 0.8 {
            t.palette.warning
        } else {
            t.palette.danger
        };
        c.rrect(
            t.palette.border.with_alpha(0.5),
            x,
            4.0,
            cell - 10.0,
            18.0,
            9.0,
        );
        c.rrect(col, x, 4.0, (cell - 10.0) * v, 18.0, 9.0);
        c.text(
            *name,
            x + 10.0,
            13.0,
            c.fs(),
            t.palette.background,
            Anchor::Start,
        );
        c.text(
            format!("{:.0}%", v * 100.0),
            x,
            38.0,
            c.fs(),
            col,
            Anchor::Start,
        );
    }
    c.finish()
}

/// Signal strength in dBm.
pub(super) fn gradient_scale(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 58.0);
    let a = Area::new(8.0, 6.0, w - 16.0, 14.0);
    let n = 80;
    for i in 0..n {
        let f = i as f32 / n as f32;
        let col = t
            .palette
            .danger
            .mix(t.palette.warning, (f * 2.0).min(1.0))
            .mix(t.palette.success, ((f - 0.5) * 2.0).clamp(0.0, 1.0))
            .with_alpha(0.55);
        c.rect(col, a.x + a.w * f, a.y, a.w / n as f32 + 0.5, a.h);
    }
    let mx = a.fx(0.5);
    c.disc(t.palette.background, (mx, a.y + a.h / 2.0), 9.0);
    c.outline(
        t.palette.warning,
        2.0,
        crate::scene::kit::arc((mx, a.y + a.h / 2.0), 9.0, 0.0, std::f32::consts::TAU),
    );
    for k in 0..=12 {
        c.note(
            format!("{}", -90 + k * 5),
            a.fx(k as f32 / 12.0),
            a.bottom() + 20.0,
            Anchor::Middle,
        );
    }
    let _ = (ramp(t, Gradient::Viridis, 0.0), wave(0, 0));
    c.finish()
}

/// Four KPI tiles with a trend.
pub(super) fn kpi_tiles(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 330.0);
    // title, value, change %, up is good, seed
    let tiles = [
        ("Revenue", "$131.9k", 17.7_f32, true, 1usize),
        ("Error rate", "0.42%", -31.1, false, 2),
        ("Latency p95", "318 ms", 15.2, false, 3),
        ("Active users", "9412", 0.1, true, 4),
    ];
    let cell = (w - 12.0) / 2.0;
    for (i, (title, value, d, good_up, seed)) in tiles.iter().enumerate() {
        let (col, row) = (i % 2, i / 2);
        let (x, y) = (2.0 + cell * col as f32, 2.0 + row as f32 * 160.0);
        c.text(
            *title,
            x,
            y + 10.0,
            c.fs() + 1.0,
            t.palette.text_muted,
            Anchor::Start,
        );
        c.text(
            *value,
            x,
            y + 44.0,
            c.fs() * 2.3,
            t.palette.text,
            Anchor::Start,
        );
        let vw = value.chars().count() as f32 * 15.0 + 12.0;
        let good = (*d >= 0.0) == *good_up;
        let col_d = if good {
            t.palette.success
        } else {
            t.palette.danger
        };
        let ty = y + 50.0;
        let up = *d >= 0.0;
        let tri = if up {
            vec![
                (x + vw, ty + 4.0),
                (x + vw + 5.0, ty - 5.0),
                (x + vw + 10.0, ty + 4.0),
            ]
        } else {
            vec![
                (x + vw, ty - 5.0),
                (x + vw + 10.0, ty - 5.0),
                (x + vw + 5.0, ty + 4.0),
            ]
        };
        c.fill(col_d, tri);
        c.text(
            format!("{:.1}%", d.abs()),
            x + vw + 16.0,
            ty,
            c.fs(),
            col_d,
            Anchor::Start,
        );
        let pts: Vec<(f32, f32)> = (0..10)
            .map(|k| {
                let v = 0.5
                    + 0.25 * wave(*seed, k * 4)
                    + if *d >= 0.0 { 0.04 } else { -0.04 } * k as f32;
                (x + (cell - 40.0) * k as f32 / 9.0, y + 112.0 - v * 44.0)
            })
            .collect();
        let mut poly = pts.clone();
        poly.push((pts[9].0, y + 118.0));
        poly.push((pts[0].0, y + 118.0));
        let ink = t.palette.primary;
        c.fill(ink.with_alpha(0.16), poly);
        c.line(ink, 1.4, pts.clone());
        c.dot(ink, pts[9], 5.0);
        c.note("Hover for the change", x, y + 134.0, Anchor::Start);
    }
    c.finish()
}
