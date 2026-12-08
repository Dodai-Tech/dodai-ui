//! Geometry of the Material 3 time-picker dial (toolkit-free): where the 12 labels sit, where a
//! hand points and which value a touch lands on.

use std::f32::consts::TAU;

/// What the dial is choosing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DialMode {
    /// Hours (1-12 on the dial).
    #[default]
    Hour,
    /// Minutes (0-55 in fives on the dial).
    Minute,
}

/// Dial size in dp: the M3 clock dial is 256 dp across.
pub const SIZE: f32 = 256.0;
/// Radius of the label ring, from the centre.
pub const LABEL_RADIUS: f32 = 101.0;
/// Diameter of the selector circle behind the chosen label.
pub const SELECTOR: f32 = 48.0;

/// Number of labels on the dial.
pub const LABELS: u32 = 12;

/// Angle of label `i` (0 = top, clockwise), in radians.
pub fn label_angle(i: u32) -> f32 {
    (i % LABELS) as f32 / LABELS as f32 * TAU
}

/// Offset from the dial centre of a point at `angle` (0 = top, clockwise) and `radius`.
pub fn offset(angle: f32, radius: f32) -> (f32, f32) {
    (angle.sin() * radius, -angle.cos() * radius)
}

/// Text of label `i`: hours show 12, 1, 2 … 11; minutes 00, 05 … 55.
pub fn label(mode: DialMode, i: u32) -> String {
    let i = i % LABELS;
    match mode {
        DialMode::Hour => format!("{}", if i == 0 { 12 } else { i }),
        DialMode::Minute => format!("{:02}", i * 5),
    }
}

/// Angle the hand points at for a 24-hour `hour` or a `minute`.
pub fn value_angle(mode: DialMode, hour: u32, minute: u32) -> f32 {
    match mode {
        DialMode::Hour => (hour % 12) as f32 / 12.0 * TAU,
        DialMode::Minute => (minute % 60) as f32 / 60.0 * TAU,
    }
}

/// The value a touch at `(dx, dy)` from the centre lands on: hour `0..12` (12 is 0) or minute
/// `0..60`, snapped to `step` minutes.
pub fn value_at(mode: DialMode, dx: f32, dy: f32, step: u32) -> u32 {
    let turn = (dx.atan2(-dy) / TAU).rem_euclid(1.0);
    match mode {
        DialMode::Hour => ((turn * 12.0).round() as u32) % 12,
        DialMode::Minute => {
            let step = step.max(1);
            (((turn * 60.0 / step as f32).round() as u32) * step) % 60
        }
    }
}

/// 24-hour value for a dial hour `0..12` that keeps the AM/PM half of `current`.
pub fn hour24(dial: u32, current: u32) -> u32 {
    dial % 12 + if current % 24 >= 12 { 12 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touches_land_on_the_nearest_value() {
        assert_eq!(value_at(DialMode::Hour, 0.0, -50.0, 1), 0);
        assert_eq!(value_at(DialMode::Hour, 50.0, 0.0, 1), 3);
        assert_eq!(value_at(DialMode::Hour, 0.0, 50.0, 1), 6);
        assert_eq!(value_at(DialMode::Hour, -50.0, 0.0, 1), 9);
        assert_eq!(value_at(DialMode::Minute, 50.0, 0.0, 1), 15);
        assert_eq!(value_at(DialMode::Minute, 50.0, 3.0, 5), 15);
        assert_eq!(value_at(DialMode::Minute, -1.0, -50.0, 5), 0);
    }

    #[test]
    fn labels_and_hours() {
        assert_eq!(label(DialMode::Hour, 0), "12");
        assert_eq!(label(DialMode::Minute, 11), "55");
        assert_eq!(hour24(3, 15), 15);
        assert_eq!(hour24(0, 9), 0);
        assert_eq!(hour24(0, 13), 12);
    }

    #[test]
    fn offsets_start_at_the_top() {
        let (x, y) = offset(label_angle(0), 100.0);
        assert!(x.abs() < 1e-3 && (y + 100.0).abs() < 1e-3);
        let (x, y) = offset(label_angle(3), 100.0);
        assert!((x - 100.0).abs() < 1e-3 && y.abs() < 1e-3);
    }
}
