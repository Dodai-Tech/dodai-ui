//! Changes a builder queues for an entity that depend on its properties (a component present
//! only when a flag is set), applied once the entity exists.

use bevy::prelude::*;
use std::sync::Mutex;

type Change = Box<dyn FnOnce(&mut EntityWorldMut) + Send + Sync>;

/// A one-shot change to the entity it sits on: [`run_deferred`] runs it, then removes this.
#[derive(Component)]
pub struct Deferred(Mutex<Option<Change>>);

impl Deferred {
    /// Run `f` on the entity once.
    pub fn new(f: impl FnOnce(&mut EntityWorldMut) + Send + Sync + 'static) -> Self {
        Self(Mutex::new(Some(Box::new(f))))
    }
}

/// Runs every [`Deferred`].
pub(crate) fn run_deferred(mut commands: Commands, q: Query<(Entity, &Deferred)>) {
    for (e, d) in &q {
        let Some(f) = d.0.lock().ok().and_then(|mut g| g.take()) else {
            continue;
        };
        commands.entity(e).queue(move |mut w: EntityWorldMut| {
            f(&mut w);
            w.remove::<Deferred>();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component)]
    struct Marked;

    #[test]
    fn a_deferred_change_runs_once_and_is_removed() {
        let mut app = App::new();
        app.add_systems(Update, run_deferred);
        let e = app
            .world_mut()
            .spawn(Deferred::new(|e| {
                e.insert(Marked);
            }))
            .id();
        app.update();
        assert!(app.world().entity(e).contains::<Marked>());
        assert!(!app.world().entity(e).contains::<Deferred>());
    }
}
