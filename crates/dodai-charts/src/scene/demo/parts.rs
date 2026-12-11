//! Part-to-whole charts: treemap, sunburst, icicle, circle packing, squares, waffle.

use std::f32::consts::TAU;

use dodai_core::Theme;

use crate::hierarchy::{partition, Node};
use crate::scene::kit::{Area, Canvas};
use crate::scene::{Anchor, Plot};
use crate::share::waffle_cells;
use crate::treemap::treemap_layout;

/// The corner radius of tiles px.
fn radius(t: &Theme) -> f32 {
    t.role_shape(dodai_core::ShapeRole::Card).radius.min(12.0)
}

/// Code by language.
pub(super) fn treemap(t: &Theme, w: f32) -> Plot {
    let items = [
        ("Rust", 52.0),
        ("Kotlin", 28.0),
        ("TS", 18.0),
        ("Go", 12.0),
        ("C", 9.0),
        ("Other", 6.0),
    ];
    let mut c = Canvas::new(t, w, 224.0);
    let vals: Vec<f32> = items.iter().map(|i| i.1).collect();
    let (gw, gh) = (w - 4.0, 220.0);
    let on = t.palette.background;
    // Laid out in unit space, as gpui does, so the splits fall the same way.
    for (i, (x, y, rw, rh)) in treemap_layout(&vals, 1.0, 1.0).into_iter().enumerate() {
        let (x, y, rw, rh) = (x * gw, y * gh, rw * gw, rh * gh);
        let (x, y) = (x + 2.0 + 1.5, y + 1.5);
        let fill = c.series(i).with_alpha(0.8);
        c.rrect(fill, x, y, rw - 3.0, rh - 3.0, radius(t));
        c.text(items[i].0, x + 8.0, y + 14.0, c.fs(), on, Anchor::Start);
        if rh >= 44.0 {
            c.text(
                format!("{:.0}", items[i].1),
                x + 8.0,
                y + 31.0,
                c.fs(),
                on,
                Anchor::Start,
            );
        }
    }
    c.finish()
}

fn budget() -> Node {
    Node::branch(
        "Budget",
        [
            Node::branch(
                "Product",
                [
                    Node::leaf("Design", 14.0),
                    Node::leaf("Engineering", 30.0),
                    Node::leaf("Research", 6.0),
                ],
            ),
            Node::branch(
                "Go to market",
                [Node::leaf("Sales", 15.0), Node::leaf("Marketing", 10.0)],
            ),
            Node::branch(
                "Operations",
                [
                    Node::leaf("Cloud", 5.0),
                    Node::leaf("Infra", 8.0),
                    Node::leaf("Support", 3.0),
                ],
            ),
        ],
    )
}

/// The budget as nested rings.
pub(super) fn sunburst(t: &Theme, w: f32) -> Plot {
    let h = 300.0;
    let mut c = Canvas::new(t, w, h);
    let ctr = (w / 2.0, h / 2.0 - 4.0);
    let (r0, ring) = (34.0, 42.0);
    let spans = partition(&budget());
    for s in &spans {
        let a0 = -TAU / 4.0 + s.start * TAU;
        let a1 = -TAU / 4.0 + s.end * TAU;
        let col = c.series(s.branch);
        let alpha = if s.depth == 0 { 0.95 } else { 0.6 };
        let (ri, ro) = (
            r0 + s.depth as f32 * ring,
            r0 + (s.depth as f32 + 1.0) * ring - 2.0,
        );
        c.wedge(col.with_alpha(alpha), ctr, ri, ro, a0 + 0.004, a1 - 0.004);
    }
    c.text("138k", ctr.0, ctr.1, c.fs(), t.palette.text, Anchor::Middle);
    c.finish()
}

/// The same budget as rows.
pub(super) fn icicle(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 130.0);
    let (rowh, gap) = (34.0, 2.0);
    let on = t.palette.background;
    for s in partition(&budget()) {
        let x = 2.0 + s.start * (w - 4.0);
        let cw = (s.end - s.start) * (w - 4.0);
        let y = 2.0 + s.depth as f32 * (rowh + gap);
        c.rect(
            c.series(s.branch)
                .with_alpha(if s.depth == 0 { 0.95 } else { 0.75 }),
            x,
            y,
            cw - gap,
            rowh,
        );
        if cw > 44.0 {
            c.text(
                s.label.clone(),
                x + 7.0,
                y + rowh / 2.0,
                c.fs(),
                on,
                Anchor::Start,
            );
        }
    }
    c.finish()
}

/// The budget as circles inside circles.
pub(super) fn circle_packing(t: &Theme, w: f32) -> Plot {
    let h = 320.0;
    let mut c = Canvas::new(t, w, h);
    let side = h - 20.0;
    let (ox, oy) = (w / 2.0 - side / 2.0, 10.0);
    let root = budget();
    for d in crate::pack::circle_pack(&root) {
        let ctr = (ox + d.x * side, oy + d.y * side);
        let col = c.series(d.branch);
        let r = d.r * side;
        if d.leaf {
            c.disc(col.with_alpha(0.8), ctr, r);
            if r > 18.0 {
                c.text(
                    d.label.clone(),
                    ctr.0,
                    ctr.1,
                    c.fs(),
                    t.palette.text,
                    Anchor::Middle,
                );
            }
        } else {
            c.disc(col.with_alpha(0.14), ctr, r);
            c.outline(
                col.with_alpha(0.6),
                1.0,
                crate::scene::kit::arc(ctr, r, 0.0, TAU),
            );
            if d.depth == 0 {
                c.text(
                    d.label.clone(),
                    ctr.0,
                    ctr.1 - r + 12.0,
                    c.fs(),
                    t.palette.text,
                    Anchor::Middle,
                );
            }
        }
    }
    c.finish()
}

/// Yearly spend, one square per item.
pub(super) fn squares(t: &Theme, w: f32) -> Plot {
    // The gpui showcase's data: public items first, then private ones, a colour per group.
    let items = [
        ("Health", 1_840.0, 0usize),
        ("Pensions", 1_310.0, 0),
        ("Schools", 760.0, 0),
        ("Defence", 420.0, 0),
        ("Transport", 260.0, 0),
        ("Science", 95.0, 0),
        ("Arts", 18.0, 0),
        ("Cloud", 980.0, 1),
        ("Phones", 640.0, 1),
        ("Games", 210.0, 1),
        ("Streaming", 130.0, 1),
        ("Pet food", 72.0, 1),
        ("Fonts", 4.0, 1),
    ];
    let s = w - 4.0;
    let ratio = 0.5;
    let plot_h = s * ratio;
    let mut c = Canvas::new(t, w, plot_h + 40.0);
    let vals: Vec<f32> = items.iter().map(|i| i.1).collect();
    let sq = crate::pack::square_pack(&vals, ratio);
    let gap = t.spacing.xs / 2.0;
    for (i, q) in sq.iter().enumerate() {
        let side = q.side * s;
        let (x, y) = (2.0 + q.x * s + gap / 2.0, 2.0 + q.y * s + gap / 2.0);
        let side = (side - gap).max(0.0);
        let fill = c.series(items[i].2);
        c.rect(fill.with_alpha(0.9), x, y, side, side);
        let on = t.on(fill);
        let line = c.fs() * 1.4;
        let (cx, cy) = (x + side / 2.0, y + side / 2.0);
        let fits = side - 8.0 >= items[i].0.chars().count() as f32 * c.fs() * 0.6;
        if !fits {
        } else if side >= line * 3.0 {
            c.text(
                items[i].0,
                cx,
                cy - line / 2.0 + 4.0,
                c.fs(),
                on,
                Anchor::Middle,
            );
            c.text(
                format!("{:.0}bn", items[i].1),
                cx,
                cy + line / 2.0 + 4.0,
                c.fs(),
                on,
                Anchor::Middle,
            );
        } else if side >= line * 1.6 {
            c.text(items[i].0, cx, cy + 4.0, c.fs(), on, Anchor::Middle);
        }
    }
    c.legend(
        &[("Public", c.series(0)), ("Private", c.series(1))],
        4.0,
        plot_h + 24.0,
    );
    c.finish()
}

/// 100 cells, one per percent of traffic.
pub(super) fn waffle(t: &Theme, w: f32) -> Plot {
    let mut c = Canvas::new(t, w, 236.0);
    let shares = [
        ("Mobile", 58.0),
        ("Desktop", 31.0),
        ("Tablet", 8.0),
        ("Other", 3.0),
    ];
    let counts = waffle_cells(&shares.map(|s| s.1), 100);
    let (cell, gap) = (16.0, 3.0);
    let mut k = 0;
    for (i, n) in counts.iter().enumerate() {
        for _ in 0..*n {
            let (col, row) = (k / 10, k % 10);
            c.rect(
                c.series(i),
                2.0 + col as f32 * (cell + gap),
                2.0 + row as f32 * (cell + gap),
                cell,
                cell,
            );
            k += 1;
        }
    }
    let a = Area::new(0.0, 0.0, w, 0.0);
    let _ = a;
    let names: Vec<String> = shares
        .iter()
        .map(|s| format!("{} {:.0}%", s.0, s.1))
        .collect();
    let items: Vec<(&str, _)> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (n.as_str(), c.series(i)))
        .collect();
    c.legend(&items, 2.0, 214.0);
    c.finish()
}
