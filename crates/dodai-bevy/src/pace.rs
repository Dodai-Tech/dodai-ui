//! How long an animation runs and whether it plays: the `playback` and `motion` properties of
//! the spinners and bars, and the pace of a control's state changes.

use bevy::prelude::*;
use dodai_core::motion::{Motion, Playback};

/// Playback and cycle length of a looping animation (spinner, indeterminate bar).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiPace {
    /// Loop, run once, or hold still.
    pub playback: Playback,
    /// Seconds per cycle; the design's own when `None`.
    pub cycle: Option<f32>,
    /// Elapsed seconds when it was spawned (set when the animation starts).
    pub born: Option<f32>,
}

impl UiPace {
    /// A pace with this playback and cycle.
    pub fn new(playback: Playback, cycle: Option<f32>) -> Self {
        Self {
            playback,
            cycle,
            born: None,
        }
    }

    /// The clock the animation reads at `now` seconds, for a cycle written as `base` seconds.
    pub fn clock(pace: Option<&UiPace>, now: f32, base: f32) -> f32 {
        let Some(p) = pace else { return now };
        let since = now - p.born.unwrap_or(0.0);
        p.playback.clock(since, p.cycle.unwrap_or(base), base)
    }
}

/// The user's "reduce motion": every transition, glide, entry and lift lands at once. Set it from
/// the platform's preference; off by default.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReduceMotion(pub bool);

impl ReduceMotion {
    /// `motion`, landing at once when motion is reduced.
    pub fn apply(self, motion: Motion) -> Motion {
        if self.0 {
            motion.instant()
        } else {
            motion
        }
    }
}

/// Overrides the design's motion (pace, easing, travel) for this control's own transitions.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiMotion(pub Option<Motion>);

/// How a selection indicator travels. `Glitch` and `Lift` have no travelling fade, so they make
/// the control's colour changes jump.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiAnimation(pub Option<dodai_core::motion::SelectionMotion>);

/// The motion a surface follows: the nearest [`UiMotion`] up its ancestors (three levels), made
/// instant by a [`UiAnimation`] that jumps, else the design's.
pub(crate) fn motion_of(
    start: Entity,
    own: &Query<(Option<&UiMotion>, Option<&UiAnimation>, Option<&ChildOf>)>,
    theme: Motion,
) -> Motion {
    use dodai_core::motion::SelectionMotion as S;
    let mut at = start;
    let mut motion = None;
    let mut snap = false;
    for _ in 0..4 {
        let Ok((m, a, up)) = own.get(at) else { break };
        motion = motion.or(m.and_then(|m| m.0));
        snap |= a.is_some_and(|a| matches!(a.0, Some(S::Glitch | S::Lift)));
        match up {
            Some(p) => at = p.parent(),
            None => break,
        }
    }
    let mut out = motion.unwrap_or(theme);
    if snap {
        out.duration = std::time::Duration::ZERO;
    }
    out
}

/// Records when each [`UiPace`] started.
pub(crate) fn stamp_pace(time: Res<Time>, mut q: Query<&mut UiPace, Added<UiPace>>) {
    for mut p in &mut q {
        if p.born.is_none() {
            p.born = Some(time.elapsed_secs());
        }
    }
}

/// Puts the tick or cross into a switch thumb that asked for `icons`, and keeps it in step with
/// the switch: a tick while on, a cross while off.
pub(crate) fn toggle_marks(
    mut commands: Commands,
    theme: Res<crate::theme::DodaiTheme>,
    toggles: Query<(
        Entity,
        &crate::widgets::UiToggle,
        &crate::widgets::UiToggleLook,
        &Children,
    )>,
    thumbs: Query<Option<&Children>, With<crate::widgets::TogglePart>>,
    mut marks: Query<&mut crate::widgets::UiIcon, With<crate::widgets::ToggleMark>>,
) {
    use dodai_icons::IconId;
    for (_, t, look, kids) in &toggles {
        let is_box = t.kind == crate::widgets::ToggleKind::Checkbox;
        if !(look.icons && t.kind == crate::widgets::ToggleKind::Switch || is_box) {
            continue;
        }
        let want = match (is_box, t.on, look.mixed) {
            (true, _, true) => IconId::Minus,
            (true, _, false) => IconId::Check,
            (false, true, _) => IconId::Check,
            _ => IconId::Close,
        };
        let ink =
            crate::widgets::Foreground(theme.toggle(true, dodai_core::ControlState::Idle).thumb);
        for kid in kids.iter() {
            let Ok(inside) = thumbs.get(kid) else {
                continue;
            };
            match inside.and_then(|c| c.iter().next()) {
                Some(mark) => {
                    if let Ok(mut icon) = marks.get_mut(mark) {
                        if icon.icon != want {
                            icon.icon = want;
                        }
                    }
                }
                None => {
                    commands.entity(kid).with_children(|c| {
                        c.spawn((
                            crate::widgets::ToggleMark,
                            ink,
                            crate::widgets::icon(want, if is_box { 14 } else { 12 }),
                        ));
                    });
                }
            }
        }
    }
}

/// The light band that sweeps across a skeleton.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SweepBar;

/// A sweep band: a translucent column that the plugin slides over its parent.
pub fn sweep_bar() -> impl Bundle {
    (
        SweepBar,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(40.0),
            height: Val::Percent(100.0),
            left: Val::Percent(-40.0),
            ..default()
        },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.28)),
    )
}

/// Slides each [`SweepBar`] across its parent, on the parent's [`UiPace`].
pub(crate) fn animate_sweeps(
    time: Res<Time>,
    paces: Query<&UiPace>,
    mut bars: Query<(&ChildOf, &mut Node), With<SweepBar>>,
) {
    let now = time.elapsed_secs();
    for (owner, mut n) in &mut bars {
        let t = UiPace::clock(paces.get(owner.parent()).ok(), now, 1.6);
        let left = Val::Percent(-40.0 + (t / 1.6).fract() * 140.0);
        if n.left != left {
            n.left = left;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_stops_after_one_cycle_and_stopped_holds_still() {
        let once = UiPace {
            playback: Playback::Once,
            cycle: Some(2.0),
            born: Some(1.0),
        };
        let a = UiPace::clock(Some(&once), 3.0, 1.0);
        let b = UiPace::clock(Some(&once), 30.0, 1.0);
        assert_eq!(a, b);
        let held = UiPace::new(Playback::Stopped, None);
        assert_eq!(
            UiPace::clock(Some(&held), 1.0, 1.0),
            UiPace::clock(Some(&held), 9.0, 1.0)
        );
        assert_eq!(UiPace::clock(None, 4.0, 1.0), 4.0);
    }

    #[test]
    fn a_longer_cycle_runs_slower() {
        let slow = UiPace {
            playback: Playback::Loop,
            cycle: Some(2.0),
            born: Some(0.0),
        };
        assert_eq!(UiPace::clock(Some(&slow), 1.0, 1.0), 0.5);
    }

    fn resolve(world: &mut World, start: Entity, theme: Motion) -> Motion {
        type Own<'a> = Query<
            'a,
            'a,
            (
                Option<&'static UiMotion>,
                Option<&'static UiAnimation>,
                Option<&'static ChildOf>,
            ),
        >;
        let mut state: bevy::ecs::system::SystemState<Own> =
            bevy::ecs::system::SystemState::new(world);
        let q = state.get(world).unwrap();
        motion_of(start, &q, theme)
    }

    fn slow() -> Motion {
        Motion {
            duration: std::time::Duration::from_millis(900),
            ..Motion::default()
        }
    }

    #[test]
    fn a_control_takes_the_nearest_motion_up_its_parents_else_the_design() {
        let mut w = World::new();
        let theme = Motion::default();
        let leaf = w.spawn_empty().id();
        assert_eq!(resolve(&mut w, leaf, theme), theme);
        let parent = w.spawn(UiMotion(Some(slow()))).id();
        let child = w.spawn(ChildOf(parent)).id();
        assert_eq!(resolve(&mut w, child, theme), slow());
    }

    #[test]
    fn glitch_and_lift_make_the_change_instant_and_the_others_do_not() {
        use dodai_core::motion::SelectionMotion as S;
        let mut w = World::new();
        let theme = slow();
        for (a, instant) in [(S::Glitch, true), (S::Lift, true), (S::Slide, false)] {
            let e = w.spawn(UiAnimation(Some(a))).id();
            let got = resolve(&mut w, e, theme).duration;
            assert_eq!(got.is_zero(), instant, "{a:?}");
        }
    }
}
