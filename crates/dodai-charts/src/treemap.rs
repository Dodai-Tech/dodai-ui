//! Treemap layout: rectangles whose areas follow their values. Pure.

/// Treemap rectangles `(x, y, w, h)` for `values` inside `w × h`, in input
/// order; each area is proportional to its value. Pure.
pub fn treemap_layout(values: &[f32], w: f32, h: f32) -> Vec<(f32, f32, f32, f32)> {
    let mut items: Vec<(usize, f32)> = values
        .iter()
        .enumerate()
        .map(|(i, v)| (i, v.max(0.0)))
        .collect();
    items.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut out = vec![(0.0, 0.0, 0.0, 0.0); values.len()];
    split(&items, 0.0, 0.0, w, h, &mut out);
    out
}

fn split(items: &[(usize, f32)], x: f32, y: f32, w: f32, h: f32, out: &mut [(f32, f32, f32, f32)]) {
    match items {
        [] => {}
        [(i, _)] => out[*i] = (x, y, w, h),
        _ => {
            let total: f32 = items.iter().map(|i| i.1).sum();
            if total <= 0.0 {
                for (i, _) in items {
                    out[*i] = (x, y, 0.0, 0.0);
                }
                return;
            }
            let (mut acc, mut k) = (0.0, 0);
            while k < items.len() - 1 && acc + items[k].1 / 2.0 < total / 2.0 {
                acc += items[k].1;
                k += 1;
            }
            let k = k.clamp(1, items.len() - 1);
            let first: f32 = items[..k].iter().map(|i| i.1).sum();
            let f = first / total;
            if w >= h {
                split(&items[..k], x, y, w * f, h, out);
                split(&items[k..], x + w * f, y, w * (1.0 - f), h, out);
            } else {
                split(&items[..k], x, y, w, h * f, out);
                split(&items[k..], x, y + h * f, w, h * (1.0 - f), out);
            }
        }
    }
}
