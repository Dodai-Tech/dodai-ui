//! Changes a builder queues for an entity that depend on its properties (a component present
//! only when a flag is set), applied once the entity exists.

use bevy::prelude::*;
use std::sync::Mutex;

type Change = Box<dyn FnOnce(&mut EntityWorldMut) + Send + Sync>;

/// Changes collected by a builder, applied together by one [`Deferred`].
#[derive(Default)]
pub struct Later(Vec<Change>);

impl Later {
    /// Run `f` on the entity.
    pub fn then(&mut self, f: impl FnOnce(&mut EntityWorldMut) + Send + Sync + 'static) {
        self.0.push(Box::new(f));
    }

    /// Add `bundle` as the last child.
    pub fn child(&mut self, bundle: impl Bundle) {
        self.then(move |e| {
            e.with_children(|c| {
                c.spawn(bundle);
            });
        });
    }

    /// Add `bundle` as the child at `index`.
    pub fn child_at(&mut self, index: usize, bundle: impl Bundle) {
        self.then(move |e| {
            let kid = e.world_scope(|w| w.spawn(bundle).id());
            e.insert_children(index, &[kid]);
        });
    }

    /// Set a field of the entity's [`Node`].
    pub fn node(&mut self, f: impl FnOnce(&mut Node) + Send + Sync + 'static) {
        self.then(move |e| {
            if let Some(mut n) = e.get_mut::<Node>() {
                f(&mut n);
            }
        });
    }

    /// All of it as one component.
    pub fn into_deferred(self) -> Deferred {
        Deferred::new(move |e| {
            for f in self.0 {
                f(e);
            }
        })
    }
}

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
