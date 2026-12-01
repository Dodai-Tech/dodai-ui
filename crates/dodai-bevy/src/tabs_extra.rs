//! What a tab strip's builder adds to the plain tabs: per-tab disabling, icons, the secondary
//! style and sideways scrolling.

use bevy::prelude::*;

use crate::widgets::{TabDisabled, TabSecondary, UiTab};

/// The extras asked of a tab strip; [`apply_tab_extras`] applies them once its tabs exist.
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
