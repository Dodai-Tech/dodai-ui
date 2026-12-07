//! The two dashboards: live throughput and network overview.

use dodai_core::Theme;

use super::trends::{wave, GUTTER};
use crate::scene::kit::{arc, Area, Canvas};
use crate::scene::{Anchor, Plot};

/// A speed test: download and upload while they run.
pub(super) fn live_throughput(t: &Theme, w: f32, now: f32) -> Plot {
    let mut c = Canvas::new(t, w, 430.0);
    let steps = [
        "Locate", "Server", "Latency", "Download", "Upload", "Jitter",
    ];
    let cell = (w - 4.0) / steps.len() as f32;
    for (i, s) in steps.iter().enumerate() {
        let x = 2.0 + cell * i as f32;
        let done = i < 2;
        let col = if done {
            t.palette.text
        } else {
            t.palette.text_muted
        };
        c.outline(
            col,
            1.2,
            arc((x + 11.0, 14.0), 11.0, 0.0, std::f32::consts::TAU),
        );
        if done {
            c.disc(t.palette.text, (x + 11.0, 14.0), 11.0);
        }
        c.text(
            if done {
                "✓".to_string()
            } else {
                format!("{}", i + 1)
            },
            x + 11.0,
            14.0,
            c.fs(),
            if done { t.palette.background } else { col },
            Anchor::Middle,
        );
        c.text(
            *s,
            x + 28.0,
            14.0,
            c.fs() + 1.0,
            t.palette.text,
            Anchor::Start,
        );
    }
    let pw = (w - 16.0) / 2.0;
    for (k, (name, col)) in [
        ("↓ Download", t.palette.success),
        ("↑ Upload", t.palette.info),
    ]
    .iter()
    .enumerate()
    {
        let x = 2.0 + k as f32 * (pw + 12.0);
        c.rrect(
            t.palette.surface_raised.with_alpha(0.5),
            x,
            44.0,
            pw,
            250.0,
            14.0,
        );
        c.text(*name, x + 16.0, 70.0, c.fs() + 2.0, *col, Anchor::Start);
        c.text(
            "peak 0.0",
            x + pw - 16.0,
            70.0,
            c.fs(),
            t.palette.text_muted,
            Anchor::End,
        );
        c.text(
            "0.0 Mbps",
            x + 16.0,
            112.0,
            c.fs() * 2.4,
            t.palette.text,
            Anchor::Start,
        );
        c.rrect(
            t.palette.border.with_alpha(0.6),
            x + 16.0,
            140.0,
            pw - 60.0,
            8.0,
            4.0,
        );
        c.note("0", x + pw - 24.0, 144.0, Anchor::Start);
        let n = 60;
        for i in 0..n {
            let h = 18.0 + 4.0 * (now * 3.0 + i as f32 * 0.4).sin().abs();
            let bx = x + 16.0 + (pw - 32.0) * i as f32 / n as f32;
            c.rect(
                col.with_alpha(0.9),
                bx,
                270.0 - h / 2.0,
                (pw - 32.0) / n as f32 - 1.0,
                h / 2.0,
            );
        }
    }
    c.rrect(
        t.palette.surface_raised.with_alpha(0.4),
        2.0,
        308.0,
        w - 4.0,
        112.0,
        14.0,
    );
    c.note("Result", 16.0, 334.0, Anchor::Start);
    for (i, l) in ["Download", "Upload", "Ping", "Jitter"].iter().enumerate() {
        let x = 16.0 + i as f32 * 84.0;
        c.note(*l, x, 366.0, Anchor::Start);
        c.line(t.palette.text, 1.5, vec![(x, 392.0), (x + 12.0, 392.0)]);
    }
    c.note("testing…", 360.0, 392.0, Anchor::Start);
    c.finish()
}

/// Downloads and clients through a day, the status strip, and who is on the network.
pub(super) fn network_overview(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 400.0);
    let a = Area::new(GUTTER + 6.0, 14.0, w - GUTTER - 56.0, 150.0);
    c.y_axis(a, 0.0, 150.0, &[0.0, 50.0, 100.0, 150.0], &|v| {
        format!("{v:.0}")
    });
    for (i, v) in [0.0, 10.0, 20.0, 30.0].iter().enumerate() {
        c.note(
            format!("{v:.0}"),
            a.right() + 10.0,
            a.bottom() - a.h * i as f32 / 3.0,
            Anchor::Start,
        );
    }
    let n = 64;
    let x = |i: usize| a.x + 6.0 + (a.w - 12.0) * i as f32 / (n - 1) as f32;
    let down: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let spike = [(10, 100.0), (14, 60.0), (33, 140.0), (51, 80.0)]
                .iter()
                .map(|(k, h)| h * (-((i as f32 - *k as f32) / 1.2).powi(2)).exp())
                .sum::<f32>();
            (
                x(i),
                a.vy(2.0 + 1.5 * wave(2, i * 4).abs() + spike, 0.0, 150.0),
            )
        })
        .collect();
    let clients: Vec<(f32, f32)> = (0..n)
        .map(|i| (x(i), a.vy(19.0 + 2.0 * wave(5, i * 6), 0.0, 30.0)))
        .collect();
    c.line(c.series(0), 1.8, down);
    c.line(c.series(1), 1.8, clients);
    for (k, l) in ["2 PM", "6 PM", "10 PM", "2 AM", "6 AM", "10 AM", "Now"]
        .iter()
        .enumerate()
    {
        c.note(*l, a.fx(k as f32 / 6.0), a.bottom() + 14.0, Anchor::Middle);
    }
    c.legend(
        &[("Download Mbps", c.series(0)), ("Clients", c.series(1))],
        a.x - 6.0,
        a.bottom() + 36.0,
    );
    c.line(
        t.palette.success,
        7.0,
        vec![(a.x, a.bottom() + 62.0), (a.right(), a.bottom() + 62.0)],
    );
    c.dot(t.palette.warning, (a.fx(0.07), a.bottom() + 62.0), 7.0);
    c.dot(t.palette.danger, (a.fx(0.92), a.bottom() + 62.0), 7.0);
    c.note("Hover a span", a.x - 6.0, a.bottom() + 86.0, Anchor::Start);
    for (row, (title, items)) in [
        (
            "Top clients",
            ["Laptop", "Phone", "Tablet", "TV", "Console"],
        ),
        ("Top apps", ["Streaming", "Video", "Chat", "Tools", "Files"]),
    ]
    .iter()
    .enumerate()
    {
        let y = 280.0 + row as f32 * 70.0;
        c.text(
            *title,
            16.0,
            y - 24.0,
            c.fs() + 1.0,
            t.palette.text,
            Anchor::Start,
        );
        for (i, it) in items.iter().enumerate() {
            let cx = 38.0 + i as f32 * 64.0;
            c.outline(
                t.palette.text_muted,
                1.2,
                arc((cx, y), 16.0, 0.0, std::f32::consts::TAU),
            );
            c.text(
                it.chars()
                    .take(if row == 0 { 1 } else { 2 })
                    .collect::<String>()
                    .to_uppercase(),
                cx,
                y,
                c.fs(),
                t.palette.text,
                Anchor::Middle,
            );
            if row == 0 {
                c.note(*it, cx, y + 28.0, Anchor::Middle);
            }
        }
    }
    c.finish()
}
