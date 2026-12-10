//! [`Motion`] (duration + easing + entry) and the entry effects.

use crate::motion::Easing;
use std::time::Duration;

/// Duration + easing, with a speed multiplier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub duration: Duration,
    pub easing: Easing,
    /// Wait before the entry / value-in animation starts (stagger).
    pub delay: Duration,
    /// How components enter (see [`EntryKind`]).
    pub entry: EntrySet,
    /// How lively the design system is: drives springs and gesture sizes in mixins.
    pub personality: crate::motion::Personality,
    /// How values travel to a new target: eased over `duration`, or on the personality's spring.
    pub travel: crate::motion::Travel,
    /// How fast springs run (`2` settles in half the time). [`Motion::speed`] scales it with
    /// the duration.
    pub pace: f32,
}

/// How a component animates in when it first appears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EntryKind {
    /// No entry animation (values also jump straight to their target).
    None,
    #[default]
    Fade,
    /// Fade while rising 14 px.
    Rise,
    /// Fade while dropping in 14 px.
    Drop,
    SlideLeft,
    SlideRight,
}

/// A composition of entry effects (opacity multiplies, offsets add), each
/// with an optional own duration in ms (`0` = the motion's default).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct EntrySet {
    mask: u8,
    ms: [u16; 5],
    grow: u16,
    stagger: u16,
}

impl EntrySet {
    pub const NONE: EntrySet = EntrySet {
        mask: 0,
        ms: [0; 5],
        grow: 0,
        stagger: 0,
    };
    pub fn of(k: EntryKind) -> Self {
        Self::NONE.with(k)
    }
    pub fn with(mut self, k: EntryKind) -> Self {
        self.mask |= k.bit();
        self
    }
    pub fn without(mut self, k: EntryKind) -> Self {
        self.mask &= !k.bit();
        self
    }
    pub fn toggled(mut self, k: EntryKind) -> Self {
        self.mask ^= k.bit();
        self
    }
    pub fn contains(self, k: EntryKind) -> bool {
        self.mask & k.bit() != 0
    }
    pub fn is_empty(self) -> bool {
        self.mask == 0
    }
    /// Duration of value-in (fill/sweep/grow) animations in ms (`0` = default).
    pub fn grow_ms(self) -> u16 {
        self.grow
    }
    pub fn with_grow_ms(mut self, ms: u16) -> Self {
        self.grow = ms;
        self
    }
    /// Delay between consecutive children of a scoped panel in ms.
    pub fn stagger_ms(self) -> u16 {
        self.stagger
    }
    pub fn with_stagger_ms(mut self, ms: u16) -> Self {
        self.stagger = ms;
        self
    }
    /// Own duration for `k` in ms (`0` = default).
    pub fn ms_of(self, k: EntryKind) -> u16 {
        k.slot().map_or(0, |i| self.ms[i])
    }
    /// Set `k`'s own duration (ms; `0` = default) and enable it.
    pub fn with_ms(mut self, k: EntryKind, ms: u16) -> Self {
        if let Some(i) = k.slot() {
            self.ms[i] = ms;
        }
        self.with(k)
    }
    fn dur_ms(self, k: EntryKind, default: Duration) -> f32 {
        match self.ms_of(k) {
            0 => default.as_secs_f32() * 1000.0,
            n => n as f32,
        }
    }
    /// Total animation length: the longest active effect.
    pub fn duration(self, default: Duration) -> Duration {
        let ms = EntryKind::ALL
            .iter()
            .filter(|k| self.contains(**k))
            .map(|k| self.dur_ms(*k, default))
            .fold(1.0, f32::max);
        Duration::from_secs_f32(ms / 1000.0)
    }
    /// Combined `(opacity, dx, dy)` at overall progress `p` (each effect
    /// finishes at its own duration). Pure.
    pub fn frame(self, p: f32, default: Duration) -> (f32, f32, f32) {
        let total = self.duration(default).as_secs_f32() * 1000.0;
        EntryKind::ALL.iter().filter(|k| self.contains(**k)).fold(
            (1.0, 0.0, 0.0),
            |(o, x, y), k| {
                let pk = (p * total / self.dur_ms(*k, default)).clamp(0.0, 1.0);
                let (ko, kx, ky) = k.frame(pk);
                (o * ko, x + kx, y + ky)
            },
        )
    }
}

impl From<EntryKind> for EntrySet {
    fn from(k: EntryKind) -> Self {
        EntrySet::of(k)
    }
}

impl EntryKind {
    fn slot(self) -> Option<usize> {
        (self.bit() != 0).then(|| self.bit().trailing_zeros() as usize)
    }
    fn bit(self) -> u8 {
        match self {
            EntryKind::None => 0,
            EntryKind::Fade => 1,
            EntryKind::Rise => 2,
            EntryKind::Drop => 4,
            EntryKind::SlideLeft => 8,
            EntryKind::SlideRight => 16,
        }
    }
    pub const ALL: [EntryKind; 6] = [
        EntryKind::None,
        EntryKind::Fade,
        EntryKind::Rise,
        EntryKind::Drop,
        EntryKind::SlideLeft,
        EntryKind::SlideRight,
    ];
    pub fn label(self) -> &'static str {
        match self {
            EntryKind::None => "None",
            EntryKind::Fade => "Fade",
            EntryKind::Rise => "Rise",
            EntryKind::Drop => "Drop",
            EntryKind::SlideLeft => "Slide from left",
            EntryKind::SlideRight => "Slide from right",
        }
    }
    /// `(opacity, dx, dy)` at eased progress `p` (px offsets). Pure.
    pub fn frame(self, p: f32) -> (f32, f32, f32) {
        let q = 1.0 - p;
        match self {
            EntryKind::None => (1.0, 0.0, 0.0),
            EntryKind::Fade => (p, 0.0, 0.0),
            EntryKind::Rise => (p, 0.0, 14.0 * q),
            EntryKind::Drop => (p, 0.0, -14.0 * q),
            EntryKind::SlideLeft => (p, -28.0 * q, 0.0),
            EntryKind::SlideRight => (p, 28.0 * q, 0.0),
        }
    }
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            duration: Duration::from_millis(220),
            easing: Easing::EaseOut,
            delay: Duration::ZERO,
            entry: EntrySet::of(EntryKind::Fade),
            personality: crate::motion::Personality::Smooth,
            travel: crate::motion::Travel::Eased,
            pace: 1.0,
        }
    }
}

impl Motion {
    pub fn new(duration: Duration, easing: Easing) -> Self {
        Self {
            duration,
            easing,
            delay: Duration::ZERO,
            entry: EntrySet::of(EntryKind::Fade),
            personality: crate::motion::Personality::Smooth,
            travel: crate::motion::Travel::Eased,
            pace: 1.0,
        }
    }
    pub fn duration(mut self, d: Duration) -> Self {
        self.duration = d;
        self
    }
    pub fn millis(self, ms: u64) -> Self {
        self.duration(Duration::from_millis(ms))
    }
    pub fn personality(mut self, p: crate::motion::Personality) -> Self {
        self.personality = p;
        self
    }
    pub fn entry(mut self, k: impl Into<EntrySet>) -> Self {
        self.entry = k.into();
        self
    }
    /// Start the entry / value-in animation after `d`.
    pub fn delay(mut self, d: Duration) -> Self {
        self.delay = d;
        self
    }
    pub fn easing(mut self, e: Easing) -> Self {
        self.easing = e;
        self
    }
    /// Scale speed: `2.0` halves the duration and delay and runs springs twice as fast.
    pub fn speed(mut self, factor: f32) -> Self {
        let k = factor.max(0.01);
        self.duration = self.duration.div_f32(k);
        self.delay = self.delay.div_f32(k);
        self.pace *= k;
        self
    }
    /// How values travel to a new target (see [`Travel`](crate::motion::Travel)).
    pub fn travel(mut self, t: crate::motion::Travel) -> Self {
        self.travel = t;
        self
    }
    /// The spring values travel on with [`Travel::Spring`](crate::motion::Travel::Spring): the
    /// personality's, at this motion's pace.
    pub fn spring(&self) -> crate::motion::Spring {
        self.personality.spring().faster(self.pace)
    }
    /// What a CSS `transition` needs to travel like this motion: seconds, and the
    /// `transition-timing-function`. Eased travel is the duration on the easing; spring travel
    /// is the spring's step response, sampled into `linear(..)` over the time it takes to
    /// settle (so a web toolkit moves a value the way [`Glide`](crate::motion::Glide) does).
    pub fn css_transition(&self) -> (f32, String) {
        match self.travel {
            crate::motion::Travel::Eased => (self.duration.as_secs_f32(), self.easing.to_css()),
            crate::motion::Travel::Spring => {
                let s = self.spring();
                let step = 1.0 / 120.0;
                let mut settle = step;
                let mut t = 0.0;
                while t < 3.0 {
                    if (s.at(t, 0.0, 0.0, 1.0).0 - 1.0).abs() > 0.002 {
                        settle = t + step;
                    }
                    t += step;
                }
                let n = |v: f32| {
                    let s = format!("{v:.3}");
                    s.trim_end_matches('0').trim_end_matches('.').to_string()
                };
                let pts: Vec<String> = (0..=24)
                    .map(|i| match i {
                        24 => "1".to_string(),
                        _ => n(s.at(settle * i as f32 / 24.0, 0.0, 0.0, 1.0).0),
                    })
                    .collect();
                (settle, format!("linear({})", pts.join(", ")))
            }
        }
    }
    /// The same motion landing at once: no duration, delay or entry, eased travel.
    pub fn instant(self) -> Self {
        Self {
            duration: Duration::ZERO,
            delay: Duration::ZERO,
            entry: EntrySet::NONE,
            travel: crate::motion::Travel::Eased,
            ..self
        }
    }
    /// Linear progress `0..=1` after `elapsed` seconds (past `delay`).
    pub fn progress(&self, elapsed: f32) -> f32 {
        let d = self.duration.as_secs_f32().max(1e-3);
        ((elapsed - self.delay.as_secs_f32()) / d).clamp(0.0, 1.0)
    }
    /// The whole entry for a host that only has a clock: `(opacity, dx, dy)` after
    /// `elapsed` seconds, with this motion's easing, delay and entry effects applied.
    pub fn entry_frame(&self, elapsed: f32) -> (f32, f32, f32) {
        let total = self.entry.duration(self.duration).as_secs_f32().max(1e-3);
        let t = ((elapsed - self.delay.as_secs_f32()) / total).clamp(0.0, 1.0);
        self.entry.frame(self.eased(t), self.duration)
    }
    /// Eased progress for linear `t`.
    pub fn eased(&self, t: f32) -> f32 {
        self.easing.apply(t)
    }
}

/// How a loading indicator plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Playback {
    /// Repeat forever (default).
    #[default]
    Loop,
    /// Run one cycle, then rest at its end.
    Once,
    /// Static, mid-cycle frame; no animation.
    Stopped,
}

impl Playback {
    /// The clock an animation reads: `since` seconds after it started, for a cycle of `cycle`
    /// seconds that the animation was written for at `base` seconds. Looping runs on; `Once`
    /// stops at the end of the first cycle; `Stopped` holds the middle of the cycle.
    pub fn clock(self, since: f32, cycle: f32, base: f32) -> f32 {
        let scale = if cycle > 0.0 { base / cycle } else { 1.0 };
        match self {
            Playback::Loop => since * scale,
            Playback::Once => since.min(cycle.max(0.0)) * scale,
            Playback::Stopped => 0.5 * base,
        }
    }
}

#[cfg(test)]
mod css_transition_tests {
    use super::*;
    use crate::motion::{Easing, Travel};

    #[test]
    fn eased_travel_is_the_duration_on_the_easing() {
        let m = Motion::new(
            Duration::from_millis(300),
            Easing::CubicBezier(0.2, 0.0, 0.0, 1.0),
        );
        let (secs, css) = m.css_transition();
        assert!((secs - 0.3).abs() < 1e-6);
        assert_eq!(css, "cubic-bezier(0.2, 0, 0, 1)");
    }

    #[test]
    fn spring_travel_is_the_springs_step_response_over_its_settle_time() {
        let m = Motion::default().travel(Travel::Spring);
        let (secs, css) = m.css_transition();
        assert!(secs > 0.1 && secs < 2.0, "settles in {secs}s");
        assert!(css.starts_with("linear(0, "), "{css}");
        assert!(css.ends_with(", 1)"), "{css}");
        // A faster pace settles sooner.
        let (fast, _) = m.speed(2.0).css_transition();
        assert!(fast < secs);
        // A bouncy personality overshoots 1 on the way.
        let bouncy = Motion::default()
            .personality(crate::motion::Personality::Playful)
            .travel(Travel::Spring);
        let (_, css) = bouncy.css_transition();
        assert!(
            css.split(", ").any(|p| p
                .trim_start_matches("linear(")
                .parse::<f32>()
                .is_ok_and(|v| v > 1.0)),
            "{css}"
        );
    }
}
