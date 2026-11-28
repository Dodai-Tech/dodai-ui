//! A shared disabled state: a control carrying `UiDisabled(true)` ignores the pointer, itself
//! and everything under it, so it neither highlights nor sends a [`crate::ControlEvent`].

use bevy::prelude::*;

use crate::widgets::UiButton;

/// Switches interaction with a control off (`true`) or on (`false`).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiDisabled(pub bool);

pub(crate) fn apply_disabled(
    mut commands: Commands,
    changed: Query<(Entity, &UiDisabled, Option<&Children>), Changed<UiDisabled>>,
    kids: Query<Option<&Children>>,
    mut buttons: Query<&mut UiButton>,
) {
    for (e, d, children) in &changed {
        if !d.0 && children.is_none() && buttons.get(e).is_err() {
            continue;
        }
        if let Ok(mut b) = buttons.get_mut(e) {
            b.disabled = d.0;
        }
        if !d.0 {
            commands.entity(e).insert(Pickable::default());
            continue;
        }
        let mut stack = vec![e];
        while let Some(n) = stack.pop() {
            commands.entity(n).insert(Pickable::IGNORE);
            if let Ok(Some(c)) = kids.get(n) {
                stack.extend(c.iter());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_control_and_children_ignore_the_pointer() {
        let mut app = App::new();
        app.add_systems(Update, apply_disabled);
        let child = app.world_mut().spawn_empty().id();
        let root = app
            .world_mut()
            .spawn(UiDisabled(true))
            .add_child(child)
            .id();
        app.update();
        assert_eq!(app.world().get::<Pickable>(root), Some(&Pickable::IGNORE));
        assert_eq!(app.world().get::<Pickable>(child), Some(&Pickable::IGNORE));
        app.world_mut().entity_mut(root).insert(UiDisabled(false));
        app.update();
        assert_eq!(
            app.world().get::<Pickable>(root),
            Some(&Pickable::default())
        );
    }
}
