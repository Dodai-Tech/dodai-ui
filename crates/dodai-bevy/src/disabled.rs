//! A shared disabled state: a control carrying `UiDisabled(true)` ignores the pointer, itself
//! and everything under it, so it neither highlights nor sends a [`crate::widgets::ControlEvent`].

use bevy::prelude::*;

use crate::widgets::{ControlEvent, ControlKind, UiButton};

/// Switches interaction with a control off (`true`) or on (`false`).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiDisabled(pub bool);

/// An overlay that closes on Escape: it sends [`ControlKind::Dismiss`] and despawns.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct UiDismiss;

/// A close button that dismisses `.0` when pressed.
#[derive(Component, Clone, Copy, Debug)]
pub struct UiDismissButton(pub Entity);

pub(crate) fn dismiss_on_press(
    q: Query<&UiDismissButton>,
    mut messages: ResMut<Messages<ControlEvent>>,
    mut cursor: Local<bevy::ecs::message::MessageCursor<ControlEvent>>,
    mut commands: Commands,
) {
    let targets: Vec<Entity> = cursor
        .read(&messages)
        .filter(|e| e.kind == ControlKind::Click)
        .filter_map(|e| q.get(e.entity).ok().map(|d| d.0))
        .collect();
    for t in targets {
        messages.write(ControlEvent {
            entity: t,
            kind: ControlKind::Dismiss,
        });
        commands.entity(t).despawn();
    }
}

/// A cross that tells `.0` to go (a chip's remove): it sends [`ControlKind::Remove`] for it and
/// leaves the removing to the app.
#[derive(Component, Clone, Copy, Debug)]
pub struct UiRemoveButton(pub Entity);

pub(crate) fn remove_on_press(
    q: Query<&UiRemoveButton>,
    mut messages: ResMut<Messages<ControlEvent>>,
    mut cursor: Local<bevy::ecs::message::MessageCursor<ControlEvent>>,
) {
    let targets: Vec<Entity> = cursor
        .read(&messages)
        .filter(|e| e.kind == ControlKind::Click)
        .filter_map(|e| q.get(e.entity).ok().map(|d| d.0))
        .collect();
    for t in targets {
        messages.write(ControlEvent {
            entity: t,
            kind: ControlKind::Remove,
        });
    }
}

pub(crate) fn dismiss_on_escape(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    q: Query<Entity, With<UiDismiss>>,
    mut commands: Commands,
    mut out: MessageWriter<ControlEvent>,
) {
    if !keys.is_some_and(|k| k.just_pressed(KeyCode::Escape)) {
        return;
    }
    for e in &q {
        out.write(ControlEvent {
            entity: e,
            kind: ControlKind::Dismiss,
        });
        commands.entity(e).despawn();
    }
}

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
    fn close_button_dismisses_its_target() {
        let mut app = App::new();
        app.add_message::<ControlEvent>()
            .add_systems(Update, dismiss_on_press);
        let banner = app.world_mut().spawn_empty().id();
        let btn = app.world_mut().spawn(UiDismissButton(banner)).id();
        app.world_mut().write_message(ControlEvent {
            entity: btn,
            kind: ControlKind::Click,
        });
        app.update();
        assert!(app.world().get_entity(banner).is_err());
    }

    #[test]
    fn escape_dismisses_overlays() {
        let mut app = App::new();
        app.add_message::<ControlEvent>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, dismiss_on_escape);
        let e = app.world_mut().spawn(UiDismiss).id();
        app.update();
        assert!(app.world().get_entity(e).is_ok());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert!(app.world().get_entity(e).is_err());
    }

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
