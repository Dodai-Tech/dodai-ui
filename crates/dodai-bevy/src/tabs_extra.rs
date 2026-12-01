//! What a tab strip's builder adds to the plain tabs: per-tab disabling, icons, the secondary
//! style and sideways scrolling.

use bevy::prelude::*;

use crate::widgets::{TabDisabled, TabSecondary, UiTab};

/// The extras asked of a tab strip; the plugin applies them once its tabs exist.
#[derive(Component, Debug, Clone, Default)]
pub struct UiTabsExtra {
    /// Indices of the tabs that cannot be picked.
    pub disabled: Vec<usize>,
    /// One icon per tab, above its label.
    pub icons: Vec<dodai_icons::IconId>,
    /// Underlined, on-surface sub-navigation tabs.
    pub secondary: bool,
    /// Natural-width tabs in a strip that scrolls sideways.
    pub scrollable: bool,
}

/// Applies a strip's [`UiTabsExtra`] to its tabs.
pub(crate) fn apply_tab_extras(
    mut commands: Commands,
    strips: Query<(Entity, &UiTabsExtra, &Children), Added<UiTabsExtra>>,
    tabs: Query<(), With<UiTab>>,
) {
    for (strip, extra, kids) in &strips {
        if extra.scrollable {
            commands.entity(strip).insert((
                crate::data::UiScrollArea,
                crate::data::UiScrollX,
                Node {
                    flex_direction: FlexDirection::Row,
                    overflow: Overflow::scroll_x(),
                    max_width: Val::Percent(100.0),
                    ..default()
                },
            ));
        }
        let tabs: Vec<Entity> = kids.iter().filter(|k| tabs.contains(*k)).collect();
        for (i, tab) in tabs.iter().enumerate() {
            let mut e = commands.entity(*tab);
            if extra.secondary {
                e.insert(TabSecondary);
            }
            if extra.disabled.contains(&i) {
                e.insert((TabDisabled, crate::disabled::UiDisabled(true)));
            }
            if let Some(icon) = extra.icons.get(i) {
                e.insert_if_new(Node::default());
                e.queue(|mut w: EntityWorldMut| {
                    if let Some(mut n) = w.get_mut::<Node>() {
                        n.flex_direction = FlexDirection::Column;
                        n.row_gap = Val::Px(2.0);
                    }
                });
                let icon = *icon;
                let id = e.id();
                let glyph = commands.spawn(crate::widgets::icon(icon, 20)).id();
                commands.entity(id).insert_children(0, &[glyph]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builders::Tabs;
    use crate::testing::component_app;

    fn strip(app: &mut App, tabs: Tabs) -> (Entity, Vec<Entity>) {
        app.add_systems(Update, apply_tab_extras);
        let id = app.world_mut().spawn(tabs.bundle()).id();
        app.update();
        app.update();
        let tabs: Vec<Entity> = app
            .world()
            .get::<Children>(id)
            .unwrap()
            .iter()
            .filter(|k| app.world().get::<UiTab>(*k).is_some())
            .collect();
        (id, tabs)
    }

    #[test]
    fn a_disabled_tab_is_marked_and_the_others_are_not() {
        let mut app = component_app();
        let (_, tabs) = strip(&mut app, Tabs::new(["A", "B", "C"]).disabled([1]));
        assert_eq!(tabs.len(), 3);
        let has = |e: Entity| app.world().get::<TabDisabled>(e).is_some();
        assert_eq!(
            [has(tabs[0]), has(tabs[1]), has(tabs[2])],
            [false, true, false]
        );
        assert!(app
            .world()
            .get::<crate::disabled::UiDisabled>(tabs[1])
            .is_some());
    }

    #[test]
    fn the_secondary_style_marks_every_tab() {
        let mut app = component_app();
        let (_, tabs) = strip(&mut app, Tabs::new(["A", "B"]).secondary(true));
        assert!(tabs
            .iter()
            .all(|t| app.world().get::<TabSecondary>(*t).is_some()));
        let mut app = component_app();
        let (_, plain) = strip(&mut app, Tabs::new(["A", "B"]));
        assert!(plain
            .iter()
            .all(|t| app.world().get::<TabSecondary>(*t).is_none()));
    }

    #[test]
    fn a_scrollable_strip_scrolls_sideways_and_a_plain_one_does_not() {
        let mut app = component_app();
        let (id, _) = strip(&mut app, Tabs::new(["A", "B"]).scrollable(true));
        let n = app.world().get::<Node>(id).unwrap();
        assert_eq!(n.overflow.x, OverflowAxis::Scroll);
        assert!(app.world().get::<crate::data::UiScrollX>(id).is_some());
        let mut app = component_app();
        let (id, _) = strip(&mut app, Tabs::new(["A", "B"]));
        assert!(app.world().get::<crate::data::UiScrollX>(id).is_none());
    }

    #[test]
    fn icons_go_above_the_label_of_their_tab_only() {
        let mut app = component_app();
        let (_, tabs) = strip(
            &mut app,
            Tabs::new(["A", "B"]).icons([dodai_icons::IconId::Star]),
        );
        let kids = |e: Entity| app.world().get::<Children>(e).map_or(0, |c| c.len());
        assert_eq!(kids(tabs[0]), kids(tabs[1]) + 1);
        assert_eq!(
            app.world().get::<Node>(tabs[0]).unwrap().flex_direction,
            FlexDirection::Column
        );
    }
}
