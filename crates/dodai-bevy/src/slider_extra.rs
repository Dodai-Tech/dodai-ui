//! What a slider's builder adds to the plain slider: a step to snap to, tick marks, a value
//! readout, a value bubble and an inset icon.

use std::sync::Arc;

use bevy::prelude::*;

use crate::widgets::{ControlEvent, ControlKind, SliderBubble, UiSlider, UiText};

/// Formats the value shown next to a slider or in its bubble.
#[derive(Component, Clone)]
pub struct SliderFormat(pub Arc<dyn Fn(f32) -> String + Send + Sync>);

/// Snap the slider's value to multiples of this from its minimum.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct SliderStep(pub f32);

/// A text of a slider that shows its value: next to it, or in the bubble.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SliderReadout;

/// `v` snapped to multiples of `step` from `min`, within `min..=max`.
pub fn snap(v: f32, min: f32, max: f32, step: f32) -> f32 {
    if step <= 0.0 {
        return v.clamp(min, max);
    }
    (min + ((v - min) / step).round() * step).clamp(min, max)
}

/// How many decimals a step needs to read well.
pub fn decimals_of(step: f32) -> usize {
    let mut d = 0;
    let mut s = step.abs();
    while d < 4 && (s - s.round()).abs() > 1e-4 {
        s *= 10.0;
        d += 1;
    }
    d
}

/// Snaps the value a press or drag just set.
pub(crate) fn snap_sliders(
    mut sliders: Query<(Entity, &SliderStep, &mut UiSlider), Changed<UiSlider>>,
    mut out: MessageWriter<ControlEvent>,
) {
    for (e, step, mut s) in &mut sliders {
        let (min, max) = (s.min, s.max);
        let high = snap(s.value, min, max, step.0);
        let low = s.lo.map(|l| snap(l, min, max, step.0));
        if (high - s.value).abs() > f32::EPSILON || low != s.lo {
            s.value = high;
            s.lo = low;
            out.write(ControlEvent {
                entity: e,
                kind: match low {
                    Some(l) => ControlKind::ChangeRange(l, high),
                    None => ControlKind::Change(high),
                },
            });
        }
    }
}

/// Keeps every readout and bubble showing its slider's value.
pub(crate) fn slider_readouts(
    sliders: Query<(
        &UiSlider,
        Option<&SliderFormat>,
        Option<&SliderStep>,
        &Children,
    )>,
    mut texts: Query<&mut UiText, With<SliderReadout>>,
    holders: Query<&Children, With<SliderBubble>>,
) {
    for (s, format, step, kids) in &sliders {
        let d = step.map_or(0, |st| decimals_of(st.0));
        let show = |v: f32| match format {
            Some(f) => (f.0)(v),
            None => format!("{v:.d$}"),
        };
        let label = match s.lo {
            Some(lo) => format!("{} – {}", show(lo), show(s.value)),
            None => show(s.value),
        };
        for k in kids.iter() {
            if let Ok(mut t) = texts.get_mut(k) {
                if t.raw != label {
                    t.raw = label.clone();
                }
            }
            if let Ok(inner) = holders.get(k) {
                for i in inner.iter() {
                    if let Ok(mut t) = texts.get_mut(i) {
                        if t.raw != label {
                            t.raw = label.clone();
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapping_rounds_to_the_nearest_step_within_range() {
        assert_eq!(snap(0.37, 0.0, 1.0, 0.25), 0.25);
        assert_eq!(snap(0.9, 0.0, 1.0, 0.25), 1.0);
        assert_eq!(snap(7.0, 2.0, 10.0, 3.0), 8.0);
        assert_eq!(snap(5.0, 0.0, 4.0, 0.0), 4.0);
    }

    #[test]
    fn decimals_follow_the_step() {
        assert_eq!(decimals_of(1.0), 0);
        assert_eq!(decimals_of(0.5), 1);
        assert_eq!(decimals_of(0.25), 2);
    }

    #[test]
    fn a_stepped_slider_snaps_what_the_pointer_set() {
        let mut app = App::new();
        app.add_message::<ControlEvent>()
            .add_systems(Update, snap_sliders);
        let e = app
            .world_mut()
            .spawn((
                UiSlider {
                    value: 0.37,
                    min: 0.0,
                    max: 1.0,
                    vertical: false,
                    lo: None,
                },
                SliderStep(0.25),
            ))
            .id();
        app.update();
        assert_eq!(app.world().get::<UiSlider>(e).unwrap().value, 0.25);
    }
}
