//! Hatching that tells series apart without colour: the pure geometry, shared by every toolkit.

/// A hatching drawn over a mark to tell series apart without colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hatch {
    /// Rising diagonals.
    Slash,
    /// Falling diagonals.
    Backslash,
    /// Both.
    Cross,
}

/// The hatching of series `i`: the first is solid, the rest cycle through [`Hatch`] (matching
/// the line dashes of the same index).
pub fn hatch_of(i: usize) -> Option<Hatch> {
    match i % 4 {
        0 => None,
        1 => Some(Hatch::Slash),
        2 => Some(Hatch::Backslash),
        _ => Some(Hatch::Cross),
    }
}

/// The hatch segments of `kind` clipped to a polygon (any simple shape, even-odd). The lines sit
/// on a grid fixed in the polygon's own coordinates, so neighbouring pieces of one shape line up.
pub fn hatch_segments(poly: &[(f32, f32)], kind: Hatch) -> Vec<[(f32, f32); 2]> {
    let mut out = Vec::new();
    if poly.len() < 3 || poly.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return out;
    }
    for (sign, on) in [
        (1.0_f32, kind != Hatch::Backslash),
        (-1.0, kind != Hatch::Slash),
    ] {
        if !on {
            continue;
        }
        // Lines x + sign·y = k.
        let ks: Vec<f32> = poly.iter().map(|p| p.0 + sign * p.1).collect();
        let lo = ks.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = ks.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let mut k = (lo / HATCH_STEP).ceil() * HATCH_STEP;
        while k < hi {
            let mut xs: Vec<(f32, f32)> = Vec::new();
            for (i, p) in poly.iter().enumerate() {
                let q = poly[(i + 1) % poly.len()];
                let (fp, fq) = (p.0 + sign * p.1 - k, q.0 + sign * q.1 - k);
                if (fp < 0.0) != (fq < 0.0) {
                    let u = fp / (fp - fq);
                    let x = p.0 + (q.0 - p.0) * u;
                    xs.push((x, (k - x) * sign));
                }
            }
            xs.sort_by(|a, b| a.0.total_cmp(&b.0));
            out.extend(xs.chunks_exact(2).map(|pair| [pair[0], pair[1]]));
            k += HATCH_STEP;
        }
    }
    out
}

/// Distance between hatch lines, px.
pub const HATCH_STEP: f32 = 6.0;
