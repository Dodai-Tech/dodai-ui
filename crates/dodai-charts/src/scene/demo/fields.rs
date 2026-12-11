//! Scatter, heatmap, hexbin, the Voronoi family, parallel coordinates, network and time scatter.

use std::f32::consts::TAU;

use dodai_core::math::fmt_num;
use dodai_core::{Color, Theme};

use super::trends::{wave, GUTTER};
use crate::gradient::Gradient;
use crate::scene::kit::{arc, ramp, Area, Canvas};
use crate::scene::{gauss, rnd, Anchor, Plot};

/// Two groups of points.
pub(super) fn scatter(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 256.0);
    let a = Area::new(GUTTER - 10.0, 6.0, w - GUTTER - 4.0, 200.0);
    let g = c.grid_color();
    for v in [0.0, 2.0, 4.0, 6.0, 8.0] {
        let y = a.vy(v, 0.0, 8.0);
        c.line(g, 1.0, vec![(a.x, y), (a.right(), y)]);
        c.note(format!("{v:.0}"), a.x - 8.0, y, Anchor::End);
    }
    for v in [0.0, 5.0, 10.0, 15.0] {
        let x = a.fx((v + 1.5) / 17.5);
        c.line(g, 1.0, vec![(x, a.y), (x, a.bottom())]);
        c.note(format!("{v:.0}"), x, a.bottom() + 14.0, Anchor::Middle);
    }
    for k in 0..2 {
        for i in 0..12 {
            let x = -1.0 + 14.0 * rnd(i, 3.0 + k as f32);
            let y = 0.2 + 6.4 * rnd(i, 11.0 + k as f32);
            c.dot(
                c.series(k),
                (a.fx((x + 1.5) / 17.5), a.vy(y, 0.0, 8.0)),
                8.0,
            );
        }
    }
    c.legend(
        &[("Group 1", c.series(0)), ("Group 2", c.series(1))],
        GUTTER - 10.0,
        a.bottom() + 38.0,
    );
    c.finish()
}

/// A smooth field of 24 hours by 96 steps.
pub(super) fn heatmap(t: &Theme, w: f32) -> Plot {
    let (cols, rows) = (64usize, 24usize);
    let mut c = Canvas::new(t, w, 330.0);
    let a = Area::new(60.0, 22.0, w - 70.0, 270.0);
    let (cw, ch) = (a.w / cols as f32, a.h / rows as f32);
    for r in 0..rows {
        for k in 0..cols {
            let (x, y) = (k as f32 / cols as f32, r as f32 / rows as f32);
            let v = 0.5
                + 0.28 * (x * 11.0 + y * 4.0).sin()
                + 0.2 * (y * 9.0 - x * 5.0).cos()
                + 0.12 * (x * 25.0).sin() * (y * 7.0).sin();
            c.rect(
                ramp(t, Gradient::Theme, v.clamp(0.0, 1.0)).with_alpha(0.92),
                a.x + cw * k as f32,
                a.y + ch * r as f32,
                cw + 0.4,
                ch + 0.4,
            );
        }
    }
    for (i, l) in ["0", "8", "16", "24"].iter().enumerate() {
        c.note(
            *l,
            a.x + a.w * i as f32 / 3.0 * 0.99,
            a.y - 10.0,
            Anchor::Start,
        );
    }
    for (r, l) in [(0.0, "00h"), (8.0, "08h"), (16.0, "16h")] {
        c.note(l, a.x - 12.0, a.y + a.h * r / 24.0 + 10.0, Anchor::End);
    }
    c.finish()
}

/// 1 500 points binned into hexagons.
pub(super) fn hexbin(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 290.0);
    let a = Area::new(GUTTER + 8.0, 8.0, w - GUTTER - 20.0, 210.0);
    let (xl, xh, yl, yh) = (-50.0, 150.0, -50.0, 150.0);
    let g = c.grid_color();
    for v in [0.0, 50.0, 100.0, 150.0] {
        let y = a.vy(v, yl, yh);
        c.line(g, 1.0, vec![(a.x, y), (a.right(), y)]);
        c.note(format!("{v:.0}"), a.x - 8.0, y, Anchor::End);
    }
    let pts: Vec<(f32, f32)> = (0..1500)
        .map(|i| {
            let u = 50.0 + 34.0 * gauss(i, 41.0);
            let v = 0.6 * u + 14.0 + 18.0 * gauss(i, 77.0) + 5.0 * wave(2, i);
            (a.x + a.w * (u - xl) / (xh - xl), a.vy(v, yl, yh))
        })
        .collect();
    let r = 8.5;
    let bins = crate::hexbin::hexbin(&pts, r);
    let peak = bins.iter().map(|b| b.count).max().unwrap_or(1) as f32;
    for b in bins
        .iter()
        .filter(|b| b.x > a.x && b.x < a.right() && b.y > a.y && b.y < a.bottom())
    {
        let f = (b.count as f32 / peak).sqrt();
        c.fill(
            ramp(t, Gradient::Theme, 0.15 + 0.85 * f),
            crate::hexbin::hex_corners(b.x, b.y, r - 0.6).to_vec(),
        );
    }
    for v in [-50.0, 0.0, 50.0, 100.0, 150.0] {
        c.note(
            format!("{v:.0}"),
            a.x + a.w * (v - xl) / (xh - xl),
            a.bottom() + 14.0,
            Anchor::Middle,
        );
    }
    c.note("fewer", a.x, a.bottom() + 36.0, Anchor::Start);
    for k in 0..40 {
        let f = k as f32 / 39.0;
        c.rect(
            ramp(t, Gradient::Theme, 0.15 + 0.85 * f),
            a.x + 40.0 + k as f32 * 2.5,
            a.bottom() + 32.0,
            2.6,
            8.0,
        );
    }
    c.note("more", a.x + 148.0, a.bottom() + 36.0, Anchor::Start);
    c.finish()
}

const DEPOTS: [(&str, f32, f32, usize, f32); 11] = [
    ("Harbour", 0.13, 0.19, 0, 0.5),
    ("Docks", 0.11, 0.78, 0, 0.3),
    ("North", 0.45, 0.07, 1, 0.55),
    ("Old town", 0.35, 0.34, 1, 0.45),
    ("Central", 0.51, 0.46, 1, 0.2),
    ("Station", 0.29, 0.67, 1, 0.7),
    ("Airport", 0.46, 0.76, 1, 0.35),
    ("Mill", 0.77, 0.12, 2, 0.8),
    ("Park", 0.88, 0.37, 2, 0.6),
    ("Campus", 0.74, 0.60, 2, 0.9),
    ("South", 0.91, 0.76, 2, 0.95),
];

/// Region `i` of the depots in the series colours gpui gives them.
fn region(c: &Canvas<'_>, i: usize) -> Color {
    c.series([1, 0, 2, 3][i % 4])
}

fn pastel(c: Color, t: &Theme) -> Color {
    // Pale on a dark design, pale on a light one too: lighten toward the lighter of text and
    // background, never toward dark ink.
    let (a, b) = (t.palette.text, t.palette.background);
    let light = if a.luminance() > b.luminance() { a } else { b };
    c.mix(light, 0.55).with_alpha(0.92)
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Vor {
    Plain,
    Heat,
    Territory,
    Power,
}

/// The gpui showcase's order of the depots, which its weights and loads follow.
const GPUI_ORDER: [&str; 11] = [
    "North", "Harbour", "Old town", "Mill", "Central", "Docks", "Park", "Station", "Campus",
    "South", "Airport",
];

/// Paints the pixel field of the depots (territories or power diagram) and its borders;
/// returns where the sites ended up (relaxing moves them).
fn paint_field(
    c: &mut Canvas<'_>,
    (w, h): (f32, f32),
    sites: &[(f32, f32)],
    kind: Vor,
) -> Vec<(f32, f32)> {
    use crate::voronoi::{raster, Metric, Site, Spec, NONE};
    let t = c.t;
    let cell = 3.0;
    let (rw, rh) = ((w / cell).ceil() as usize, (h / cell).ceil() as usize);
    let power = kind == Vor::Power;
    let pts: Vec<Site> = DEPOTS
        .iter()
        .zip(sites)
        .map(|(d, s)| {
            let order = GPUI_ORDER.iter().position(|n| *n == d.0).unwrap_or(0);
            Site {
                x: s.0 / cell,
                y: s.1 / cell,
                weight: power.then(|| 1.0 + (order * 5 % 7) as f32),
                category: Some(d.3),
            }
        })
        .collect();
    let spec = if power {
        Spec {
            weighted: true,
            relax: 4,
            merge: false,
            ..Spec::default()
        }
    } else {
        Spec {
            metric: Metric::Manhattan,
            ..Spec::default()
        }
    };
    let r = raster(&pts, rw, rh, &spec);
    let tints: Vec<Color> = (0..4)
        .map(|k| {
            t.palette
                .surface
                .mix(pastel(region(c, k), t).with_alpha(1.0), 0.92)
        })
        .collect();
    let colour = |i: usize| {
        let k = DEPOTS[r.own[i] as usize].3;
        tints[k % 4]
    };
    for y in 0..rh {
        let mut x = 0;
        while x < rw {
            let i = y * rw + x;
            if r.own[i] == NONE {
                x += 1;
                continue;
            }
            let mut e = x + 1;
            while e < rw && r.own[y * rw + e] != NONE && colour(i) == colour(y * rw + e) {
                e += 1;
            }
            let col = colour(i);
            c.rect(
                col,
                x as f32 * cell,
                y as f32 * cell,
                (e - x) as f32 * cell,
                cell + 1.5, // overlap: no hairline between rows
            );
            x = e;
        }
    }
    let edge = t.palette.background.mix(t.palette.text, 0.25);
    for y in 0..rh {
        for x in 0..rw {
            let i = y * rw + x;
            if r.own[i] == NONE {
                continue;
            }
            let (px, py) = (x as f32 * cell, y as f32 * cell);
            if x + 1 < rw && r.own[i + 1] != NONE && r.group[i + 1] != r.group[i] {
                c.line(edge, 1.0, vec![(px + cell, py), (px + cell, py + cell)]);
            }
            if y + 1 < rh && r.own[i + rw] != NONE && r.group[i + rw] != r.group[i] {
                c.line(edge, 1.0, vec![(px, py + cell), (px + cell, py + cell)]);
            }
        }
    }
    r.sites
        .iter()
        .take(DEPOTS.len())
        .map(|p| (p.0 * cell, p.1 * cell))
        .collect()
}

/// The depots map as a Voronoi diagram.
pub(super) fn voronoi(t: &Theme, w: f32, kind: Vor) -> Plot {
    let h = (w * 0.75).round();
    let mut c = Canvas::new(t, w, h + 30.0);
    let mut sites: Vec<(f32, f32)> = DEPOTS.iter().map(|d| (d.1 * w, d.2 * h)).collect();
    // Ink on the pale cells: the darker of text and background.
    let ink = if t.palette.text.luminance() < t.palette.background.luminance() {
        t.palette.text
    } else {
        t.palette.background
    };
    // Territories (Manhattan metric, merged regions) and the relaxed power diagram are pixel
    // fields, as in gpui: a polygon split cannot draw them.
    if matches!(kind, Vor::Territory | Vor::Power) {
        sites = paint_field(&mut c, (w, h), &sites, kind);
    }
    let cells = if matches!(kind, Vor::Territory | Vor::Power) {
        Vec::new()
    } else {
        crate::voronoi::diagram(&sites, w, h).cells
    };
    for (i, cell) in cells.iter().enumerate() {
        let d = DEPOTS[i];
        if cell.len() < 3 {
            continue;
        }
        match kind {
            Vor::Heat => {
                let s = sites[i];
                for step in 0..32 {
                    let k = 1.0 - step as f32 * 0.03;
                    let f = (d.4 * (0.35 + 0.65 * k)).clamp(0.0, 1.0);
                    let poly: Vec<(f32, f32)> = cell
                        .iter()
                        .map(|p| (s.0 + (p.0 - s.0) * k, s.1 + (p.1 - s.1) * k))
                        .collect();
                    c.fill(ramp(t, Gradient::Viridis, f), poly);
                }
            }
            _ => c.fill(pastel(region(&c, d.3), t), cell.clone()),
        }
        if !matches!(kind, Vor::Territory | Vor::Heat) {
            c.outline(ink.with_alpha(0.8), 1.2, cell.clone());
        }
    }
    if kind == Vor::Plain {
        for (i, j) in crate::voronoi::diagram(&sites, w, h).links {
            c.line(
                t.palette.text.with_alpha(0.25),
                1.0,
                vec![sites[i], sites[j]],
            );
        }
    }
    for (i, d) in DEPOTS.iter().enumerate() {
        c.disc(ink, sites[i], 5.0);
        c.disc(region(&c, d.3), sites[i], 3.2);
        c.text(
            d.0,
            sites[i].0,
            sites[i].1 - 14.0,
            c.fs(),
            if kind == Vor::Heat {
                t.palette.text
            } else {
                ink
            },
            Anchor::Middle,
        );
    }
    c.finish()
}

/// A pie made of weighted Voronoi cells inside a disc.
pub(super) fn voronoi_pie(t: &Theme, w: f32) -> Plot {
    let h = 340.0;
    let mut c = Canvas::new(t, w, h);
    let items = [
        ("Rent", 40.0, 0usize),
        ("Food", 25.0, 1),
        ("Fuel", 14.0, 2),
        ("Fun", 9.0, 3),
    ];
    let vals: Vec<f32> = items.iter().map(|i| i.1).collect();
    let outline = crate::shards::Outline::Circle.polygon();
    let r = h / 2.0 - 10.0;
    let ctr = (w / 2.0, h / 2.0);
    let cells = crate::shards::voronoi(&outline, &vals, 11);
    let ink = t.palette.background;
    for (i, cell) in cells.iter().enumerate() {
        let poly: Vec<(f32, f32)> = cell
            .iter()
            .map(|p| (ctr.0 + p.0 * r, ctr.1 + p.1 * r))
            .collect();
        c.fill(pastel(c.series(items[i].2), t), poly.clone());
        c.outline(ink.with_alpha(0.8), 1.2, poly);
        if cell.len() >= 3 {
            let cc = crate::shards::centroid(cell);
            let p = (ctr.0 + cc.0 * r, ctr.1 + cc.1 * r);
            c.disc(ink, (p.0, p.1), 5.0);
            c.disc(c.series(items[i].2), (p.0, p.1), 3.2);
            c.text(items[i].0, p.0, p.1 - 13.0, c.fs(), ink, Anchor::Middle);
        }
    }
    c.finish()
}

/// 900 points sampled from a bright blob, drawn as cells.
pub(super) fn voronoi_mosaic(t: &Theme, w: f32) -> Plot {
    let h = (w * 0.64).round();
    let mut c = Canvas::new(t, w, h);
    let n = 220;
    let dens: Vec<Vec<f32>> = (0..20)
        .map(|r| {
            (0..40)
                .map(|k| {
                    let (x, y) = ((k as f32 - 19.5) / 14.0, (r as f32 - 9.5) / 7.0);
                    (-(x * x + y * y) * 1.6).exp()
                })
                .collect()
        })
        .collect();
    let sites: Vec<(f32, f32, f32)> = crate::voronoi::stipple(&dens, n, 3, 5);
    let pts: Vec<(f32, f32)> = sites
        .iter()
        .map(|s| (s.0 / 40.0 * w, (1.0 - s.1 / 20.0) * h))
        .collect();
    let d = crate::voronoi::diagram(&pts, w, h);
    for (i, cell) in d.cells.iter().enumerate() {
        c.fill(
            ramp(t, Gradient::Viridis, sites[i].2.clamp(0.0, 1.0)),
            cell.clone(),
        );
    }
    c.finish()
}

/// Five cars across four measures.
pub(super) fn parallel(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 252.0);
    let a = Area::new(2.0, 24.0, w - 4.0, 180.0);
    let names = ["Power", "Weight", "Range", "Price"];
    let ranges = ["110 – 420", "1080 – 2150", "390 – 780", "22 – 98"];
    let cars: [[f32; 4]; 5] = [
        [0.0, 0.52, 0.0, 1.0],
        [0.15, 1.0, 0.45, 0.6],
        [0.5, 0.45, 1.0, 0.0],
        [0.62, 0.1, 0.1, 0.45],
        [0.3, 0.24, 0.5, 0.35],
    ];
    let x = |i: usize| {
        if i == 0 {
            a.x
        } else if i == 3 {
            a.right()
        } else {
            a.fx(i as f32 / 3.0)
        }
    };
    let g = t.palette.text_muted;
    for i in 0..4 {
        c.line(
            g.with_alpha(0.6),
            1.0,
            vec![(x(i), a.y), (x(i), a.bottom())],
        );
        c.text(
            names[i],
            x(i),
            a.y - 14.0,
            c.fs(),
            t.palette.text,
            if i == 0 {
                Anchor::Start
            } else if i == 3 {
                Anchor::End
            } else {
                Anchor::Middle
            },
        );
        c.note(
            ranges[i],
            x(i),
            a.bottom() + 16.0,
            if i == 0 {
                Anchor::Start
            } else if i == 3 {
                Anchor::End
            } else {
                Anchor::Middle
            },
        );
    }
    c.line(
        g.with_alpha(0.6),
        1.0,
        vec![(a.x, a.bottom()), (a.right(), a.bottom())],
    );
    for (k, car) in cars.iter().enumerate() {
        let p: Vec<(f32, f32)> = car
            .iter()
            .enumerate()
            .map(|(i, v)| (x(i), a.bottom() - v * a.h))
            .collect();
        c.line(c.series(k).with_alpha(0.85), 1.6, p);
    }
    c.finish()
}

/// Three teams joined by a few people.
pub(super) fn network(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 330.0);
    // The nodes span x -0.015..0.98: fit them between a left margin and room for the labels.
    let u = |x: f32, y: f32| (24.0 + (x + 0.015) / 0.995 * (w - 84.0), y * 320.0 + 6.0);
    // name, x, y, team
    let nodes = [
        ("Hal", 0.05, 0.02, 2usize),
        ("Ivy", 0.34, 0.12, 2),
        ("Gus", 0.03, 0.2, 2),
        ("", 0.52, 0.28, 2),
        ("Fay", 0.0, 0.64, 1),
        ("Eli", -0.015, 0.84, 1),
        ("Dee", 0.22, 0.84, 1),
        ("Ada", 0.86, 0.62, 0),
        ("Cy", 0.66, 0.86, 0),
        ("Bo", 0.98, 0.84, 0),
    ];
    let edges = [
        (0, 1),
        (0, 2),
        (2, 1),
        (1, 3),
        (3, 7),
        (2, 4),
        (4, 5),
        (4, 6),
        (5, 6),
        (6, 8),
        (8, 7),
        (8, 9),
        (7, 9),
    ];
    let pos = |i: usize| u(nodes[i].1, nodes[i].2);
    for (a, b) in edges {
        c.line(
            t.palette.text_muted.with_alpha(0.7),
            1.5,
            vec![pos(a), pos(b)],
        );
    }
    for (i, n) in nodes.iter().enumerate() {
        let p = pos(i);
        c.disc(c.series(n.3), p, 9.0);
        if !n.0.is_empty() {
            c.text(
                n.0,
                p.0 + 14.0,
                p.1,
                c.fs() + 1.0,
                t.palette.text,
                Anchor::Start,
            );
        }
    }
    c.finish()
}

/// Suspension bridges: main span by year opened.
pub(super) fn time_scatter(t: &Theme, w: f32) -> Plot {
    let h = 470.0;
    let mut c = Canvas::new(t, w, h);
    let a = Area::new(54.0, 10.0, w - 54.0 - 90.0, 400.0);
    let (xl, xh, yl, yh) = (1800.0, 2050.0, 0.0, 2500.0);
    let g = c.grid_color();
    for v in [0.0, 500.0, 1000.0, 1500.0, 2000.0, 2500.0] {
        let y = a.vy(v, yl, yh);
        c.line(g, 1.0, vec![(a.x, y), (a.right(), y)]);
        c.note(format!("{v:.0} m"), a.x - 8.0, y, Anchor::End);
    }
    for v in [1800.0, 1850.0, 1900.0, 1950.0, 2000.0, 2050.0] {
        let x = a.fx((v - xl) / (xh - xl));
        c.line(g, 1.0, vec![(x, a.y), (x, a.bottom())]);
        c.note(format!("{v:.0}"), x, a.bottom() + 14.0, Anchor::Middle);
    }
    for (v, l) in [(2000.0, "2 km span"), (1000.0, "1 km span")] {
        let y = a.vy(v, yl, yh);
        c.dashed(
            t.palette.text_muted,
            1.0,
            4.0,
            vec![(a.x, y), (a.right(), y)],
        );
        c.chip(l, a.x + 2.0, y);
    }
    c.line(
        t.palette.text_muted.with_alpha(0.6),
        1.0,
        vec![
            (a.fx(0.0), a.vy(0.0, yl, yh)),
            (a.fx(1.0), a.vy(1900.0, yl, yh)),
        ],
    );
    // name, year, span m, length km, group (0 Europe, 1 Americas, 2 Asia)
    let b = [
        ("1915 Canakkale", 2022.0, 2023.0, 3.0, 2usize),
        ("Akashi Kaikyo", 1998.0, 1991.0, 3.9, 2),
        ("Yangsigang", 2019.0, 1700.0, 3.2, 2),
        ("Great Belt East", 1998.0, 1624.0, 2.7, 0),
        ("Yavuz Sultan Selim", 2016.0, 1408.0, 2.2, 2),
        ("Hardanger", 2013.0, 1310.0, 1.4, 0),
        ("Golden Gate", 1937.0, 1280.0, 2.7, 1),
        ("Humber", 1981.0, 1410.0, 2.2, 0),
        ("Bosphorus", 1973.0, 1074.0, 1.5, 2),
        ("George Washington", 1931.0, 1067.0, 1.5, 1),
        ("Tacoma Narrows", 1950.0, 853.0, 1.6, 1),
        ("Lions Gate", 1938.0, 473.0, 1.5, 1),
        ("Ambassador", 1929.0, 564.0, 2.1, 1),
        ("Brooklyn", 1883.0, 486.0, 1.8, 1),
        ("Williamsburg", 1903.0, 488.0, 2.2, 1),
        ("Clifton", 1864.0, 214.0, 0.4, 0),
        ("Menai", 1826.0, 177.0, 0.5, 0),
    ];
    for (i, (name, year, span, len, grp)) in b.iter().enumerate() {
        let p = (a.fx((year - xl) / (xh - xl)), a.vy(*span, yl, yh));
        let r = 5.0 + len * 2.8;
        c.disc(c.series(*grp).with_alpha(0.9), p, r);
        c.text(
            *name,
            p.0 + r + 4.0,
            p.1 + if i % 2 == 0 { 0.0 } else { 12.0 },
            c.fs(),
            t.palette.text,
            Anchor::Start,
        );
    }
    c.legend(
        &[
            ("Europe", c.series(0)),
            ("Americas", c.series(1)),
            ("Asia", c.series(2)),
        ],
        a.x,
        a.bottom() + 40.0,
    );
    let _ = (TAU, arc((0.0, 0.0), 1.0, 0.0, 1.0), fmt_num(0.0));
    c.finish()
}
