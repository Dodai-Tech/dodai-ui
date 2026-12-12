//! The strips of a desktop window: [`StatusBar`] (a docked footer of status text) and
//! [`PropertyGrid`] (labelled values with inline editors). The menu bar is in [`crate::menu`].

use bevy::prelude::*;

use crate::deferred::Later;
use crate::kit::{kit, Kit};
use crate::widgets::{divider, divider_vertical, text, TextRole};

/// A docked footer strip: status text at the start and at the end, small and muted, thin
/// rules between the items. What the text says is the app's business.
pub struct StatusBar {
    leading: Vec<String>,
    trailing: Vec<String>,
    separators: bool,
}

impl StatusBar {
    /// An empty bar.
    pub fn new() -> Self {
        Self {
            leading: Vec::new(),
            trailing: Vec::new(),
            separators: true,
        }
    }
    /// A text item at the start.
    #[must_use]
    pub fn item(mut self, text: impl Into<String>) -> Self {
        self.leading.push(text.into());
        self
    }
    /// A text item at the end.
    #[must_use]
    pub fn trailing(mut self, text: impl Into<String>) -> Self {
        self.trailing.push(text.into());
        self
    }
    /// Thin rules between the items (on by default).
    #[must_use]
    pub fn separators(mut self, on: bool) -> Self {
        self.separators = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        let seps = self.separators;
        for items in [self.leading, self.trailing] {
            later.child((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                },
                Children::spawn(bevy::ecs::spawn::SpawnWith(
                    move |c: &mut ChildSpawner<'_>| {
                        for (i, t) in items.into_iter().enumerate() {
                            if seps && i > 0 {
                                c.spawn(divider_vertical());
                            }
                            c.spawn(text(t, TextRole::Caption));
                        }
                    },
                )),
            ));
        }
        (
            kit(Kit::StatusBar),
            Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                flex_shrink: 0.0,
                ..default()
            },
            later.into_deferred(),
        )
    }
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

/// Labelled values: a muted label column beside a value column, a hairline between rows. A
/// value is text, or any bundle (an input, a switch) for an inline editor.
pub struct PropertyGrid {
    label_share: f32,
    later: Later,
    rows: usize,
}

impl PropertyGrid {
    /// An empty grid.
    pub fn new() -> Self {
        Self {
            label_share: 40.0,
            later: Later::default(),
            rows: 0,
        }
    }
    /// The percentage of the width the label column takes, 10 to 90 (40 by default). Set it
    /// before adding rows.
    #[must_use]
    pub fn label_width(mut self, percent: f32) -> Self {
        self.label_share = percent.clamp(10.0, 90.0);
        self
    }
    /// A row of plain text.
    #[must_use]
    pub fn row(self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.row_with(label, text(value, TextRole::Body))
    }
    /// A row whose value is any bundle (an inline editor).
    #[must_use]
    pub fn row_with(mut self, label: impl Into<String>, value: impl Bundle) -> Self {
        if self.rows > 0 {
            self.later.child(divider());
        }
        self.rows += 1;
        let share = self.label_share;
        self.later.child((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                ..default()
            },
            children![
                (
                    Node {
                        width: Val::Percent(share),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    children![text(label, TextRole::Muted)],
                ),
                (
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                    children![value],
                ),
            ],
        ));
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            self.later.into_deferred(),
        )
    }
}

impl Default for PropertyGrid {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_status_bar_holds_two_groups_with_rules_between_items() {
        let mut app = crate::testing::component_app();
        let bar = app
            .world_mut()
            .spawn(
                StatusBar::new()
                    .item("Ready")
                    .item("Ln 1")
                    .trailing("UTF-8")
                    .bundle(),
            )
            .id();
        app.update();
        app.update();
        let groups: Vec<Entity> = app.world().get::<Children>(bar).unwrap().iter().collect();
        assert_eq!(groups.len(), 2);
        // Two texts and a rule at the start; one text at the end.
        assert_eq!(app.world().get::<Children>(groups[0]).unwrap().len(), 3);
        assert_eq!(app.world().get::<Children>(groups[1]).unwrap().len(), 1);
    }

    #[test]
    fn a_property_grid_puts_a_rule_between_rows_only() {
        let mut app = crate::testing::component_app();
        let grid = app
            .world_mut()
            .spawn(
                PropertyGrid::new()
                    .row("Name", "Wall")
                    .row("Layer", "Structure")
                    .row("Height", "2.6 m")
                    .bundle(),
            )
            .id();
        app.update();
        app.update();
        // 3 rows and 2 rules.
        assert_eq!(app.world().get::<Children>(grid).unwrap().len(), 5);
    }
}
