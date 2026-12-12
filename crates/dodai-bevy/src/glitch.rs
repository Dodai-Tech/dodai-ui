//! The glitch cut-in of a selection: when a tab, segment, row, chip or page becomes the chosen
//! one on a design whose selection motion is [`SelectionMotion::Glitch`] (Cyberpunk), it jitters
//! sideways and two colour-split ghosts settle onto it, as in gpui's selection marker.

use bevy::prelude::*;
use dodai_core::motion::{Glitch, SelectionMotion};
use dodai_core::Kit;

use crate::kit::UiKit;
use crate::pace::{UiAnimation, UiMotion};
use crate::surface::Surface;
use crate::theme::DodaiTheme;
use crate::widgets::UiTab;

/// Most a slice or ghost strays, px (gpui's `AMP`).
const AMP: f32 = 14.0;

/// Whether an item was the chosen one last frame, and how far its glitch has run.
#[derive(Component, Debug, Clone, Copy, Default)]
pub(crate) struct GlitchState {
    was: bool,
    /// Seconds into the glitch, `None` when idle.
    age: Option<f32>,
}

/// One colour-split ghost of a glitching item (`side` is `-1.0` or `1.0`).
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct GlitchGhost {
    side: f32,
    n: u32,
}

/// Whether `kit` is a chosen item.
fn chosen(kit: Kit) -> bool {
    matches!(
        kit,
        Kit::Segment { selected: true }
            | Kit::Row { selected: true }
            | Kit::Chip { selected: true }
            | Kit::Page { selected: true }
    )
}

/// The selection motion an item follows: the nearest [`UiAnimation`] up its ancestors, else the
/// design's.
fn motion_for(
    start: Entity,
    own: &Query<(Option<&UiAnimation>, Option<&ChildOf>)>,
    design: SelectionMotion,
) -> SelectionMotion {
    let mut at = start;
    for _ in 0..4 {
        let Ok((a, up)) = own.get(at) else { break };
        if let Some(m) = a.and_then(|a| a.0) {
            return m;
        }
        match up {
            Some(p) => at = p.parent(),
            None => break,
        }
    }
    design
}

/// An item that can be chosen, and its glitch state once seen.
type Item = (
    Entity,
    Option<&'static UiKit>,
    Option<&'static UiTab>,
    Option<&'static mut GlitchState>,
);

/// Items whose chosen state may have changed.
type Moved = Or<(Changed<UiKit>, Changed<UiTab>)>;

/// Starts a glitch on every item that just became the chosen one.
pub(crate) fn start_glitch(
    mut commands: Commands,
    theme: Res<DodaiTheme>,
    still: Res<crate::pace::ReduceMotion>,
    mut items: Query<Item, Moved>,
    own: Query<(Option<&UiAnimation>, Option<&ChildOf>)>,
) {
    let design = theme.look().selection;
    for (e, kit, tab, state) in &mut items {
        let now = kit.is_some_and(|k| chosen(k.0)) || tab.is_some_and(|t| t.active);
        let Some(mut state) = state else {
            // First sight: remember it, no glitch for what is chosen from the start.
            commands.entity(e).insert(GlitchState {
                was: now,
                age: None,
            });
            continue;
        };
        let rose = now && !state.was;
        state.was = now;
        if rose && !still.0 && motion_for(e, &own, design) == SelectionMotion::Glitch {
            state.age = Some(0.0);
            let colours = [
                (theme.palette.info, -1.0, 0),
                (theme.palette.danger, 1.0, 1),
            ];
            commands.entity(e).with_children(|c| {
                for (colour, side, n) in colours {
                    c.spawn((
                        GlitchGhost { side, n },
                        Surface {
                            fill: Some(colour.with_alpha(0.0)),
                            ..default()
                        },
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ));
                }
            });
        }
    }
}

/// Runs the glitches: the item and its ghosts jitter and fade until they settle.
pub(crate) fn run_glitch(
    mut commands: Commands,
    theme: Res<DodaiTheme>,
    time: Res<Time>,
    mut items: Query<(
        Entity,
        &mut GlitchState,
        Option<&UiMotion>,
        Option<&Children>,
    )>,
    mut ghosts: Query<(&GlitchGhost, &mut Node, &mut Surface), Without<GlitchState>>,
    mut moved: Query<&mut UiTransform, With<GlitchState>>,
) {
    for (e, mut state, m, kids) in &mut items {
        let Some(age) = state.age else { continue };
        let motion = m.and_then(|m| m.0).unwrap_or(theme.motion).speed(0.5);
        let dur = motion.duration.as_secs_f32().max(1e-3);
        let age = age + time.delta_secs();
        let g = Glitch {
            progress: (age / dur).min(1.0),
        };
        let done = age >= dur;
        state.age = if done { None } else { Some(age) };
        if let Ok(mut t) = moved.get_mut(e) {
            let dx = if done { 0.0 } else { g.slice_dx(0, AMP * 0.5) };
            t.translation = Val2::px(dx, 0.0);
        }
        let Some(kids) = kids else { continue };
        for kid in kids.iter() {
            let Ok((gh, mut n, mut s)) = ghosts.get_mut(kid) else {
                continue;
            };
            if done {
                commands.entity(kid).despawn();
                continue;
            }
            n.left = Val::Px(g.amplitude(AMP) * gh.side * 0.5);
            let colour = if gh.n == 0 {
                theme.palette.info
            } else {
                theme.palette.danger
            };
            s.fill = Some(colour.with_alpha(g.ghost(gh.n)));
        }
    }
}

pub(crate) fn add(app: &mut App) {
    app.add_systems(
        Update,
        (start_glitch, run_glitch)
            .chain()
            .after(crate::kit::press_input),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::segmented;

    fn app(id: &str) -> App {
        let mut app = crate::testing::component_app();
        let mut sw = dodai_core::switcher();
        assert!(sw.select(id));
        app.insert_resource(DodaiTheme::with_switcher(sw));
        add(&mut app);
        app
    }

    fn ghosts(app: &mut App) -> usize {
        app.world_mut()
            .query::<&GlitchGhost>()
            .iter(app.world())
            .count()
    }

    fn choose(app: &mut App, seg: Entity) {
        app.world_mut().get_mut::<UiKit>(seg).unwrap().0 = Kit::Segment { selected: true };
    }

    #[test]
    fn a_newly_chosen_segment_glitches_on_cyberpunk_and_settles() {
        let mut app = app("cyberpunk");
        let strip = app.world_mut().spawn(segmented(&["a", "b", "c"], 0)).id();
        app.update();
        let seg = app.world().get::<Children>(strip).unwrap()[1];
        choose(&mut app, seg);
        app.update();
        app.update();
        assert_eq!(ghosts(&mut app), 2);
        for _ in 0..200 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            app.update();
        }
        assert_eq!(ghosts(&mut app), 0);
    }

    #[test]
    fn designs_that_do_not_glitch_leave_the_selection_alone() {
        let mut app = app("dodai-dark");
        let strip = app.world_mut().spawn(segmented(&["a", "b"], 0)).id();
        app.update();
        let seg = app.world().get::<Children>(strip).unwrap()[1];
        choose(&mut app, seg);
        app.update();
        app.update();
        assert_eq!(ghosts(&mut app), 0);
    }
}
