//! What a tab strip's builder adds to the plain tabs: per-tab disabling, icons, the secondary
//! style and sideways scrolling.

use bevy::prelude::*;

use crate::widgets::{TabDisabled, TabSecondary, UiTab};

/// The extras asked of a tab strip; the plugin applies them once its tabs exist.
#[derive(Component, Debug, Clone, Default)]
pub struct UiTabsExtra {
    /// Indices of the tabs that cannot be picked.
    pub disabled: Vec<usize>,
    /// The icon of each tab (if any), above its label.
    pub icons: Vec<Option<dodai_icons::IconId>>,
    /// Underlined, on-surface sub-navigation tabs.
    pub secondary: bool,
    /// Natural-width tabs in a strip that scrolls sideways.
    pub scrollable: bool,
    /// Which side of its content the strip sits on; `None` is the design's own
    /// (`Look::tab_position`).
    pub position: Option<dodai_core::TabPosition>,
    /// Where each tab's icon sits relative to its label; `None` is the design's own
    /// (`Look::tab_icon`).
    pub icon_placement: Option<dodai_core::IconPlacement>,
}

/// A tab, not a strip.
type TabOnly = (With<UiTab>, Without<crate::widgets::UiTabs>);
/// An indicator bar, not a tab or a strip.
type BarOnly = (
    With<crate::widgets::TabIndicator>,
    Without<UiTab>,
    Without<crate::widgets::UiTabs>,
);

/// Lays each strip out for its [`TabPosition`](dodai_core::TabPosition): `Start` and `End` stack
/// the tabs top to bottom, and every tab's indicator moves to its edge facing the content. Bevy
/// does not mirror layouts, so `Start` is the left.
pub(crate) fn place_tabs(
    theme: Res<crate::DodaiTheme>,
    mut strips: Query<(&Children, Option<&UiTabsExtra>, &mut Node), With<crate::widgets::UiTabs>>,
    mut tabs: Query<(&Children, &mut Node), TabOnly>,
    mut bars: Query<&mut Node, BarOnly>,
) {
    use dodai_core::TabPosition as P;
    fn set<T: PartialEq>(slot: &mut T, v: T) {
        if *slot != v {
            *slot = v;
        }
    }
    for (kids, extra, mut strip) in &mut strips {
        let at = extra
            .and_then(|e| e.position)
            .unwrap_or(theme.look().tab_position);
        let vertical = at.is_vertical();
        if vertical || strip.flex_direction == FlexDirection::Column {
            set(
                &mut strip.flex_direction,
                if vertical {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
            );
            set(
                &mut strip.align_self,
                if vertical {
                    AlignSelf::FlexStart
                } else {
                    AlignSelf::Auto
                },
            );
        }
        for tab in kids.iter() {
            let Ok((inner, mut node)) = tabs.get_mut(tab) else {
                continue;
            };
            if vertical || node.justify_content == JustifyContent::FlexStart {
                set(
                    &mut node.justify_content,
                    if vertical {
                        JustifyContent::FlexStart
                    } else {
                        JustifyContent::Center
                    },
                );
            }
            for bar in inner.iter() {
                let Ok(mut b) = bars.get_mut(bar) else {
                    continue;
                };
                let (zero, thick, auto) = (Val::Px(0.0), Val::Px(2.0), Val::Auto);
                // left, right, top, bottom, width, height
                let want = match at.indicator_edge() {
                    P::Bottom => (zero, zero, auto, zero, auto, thick),
                    P::Top => (zero, zero, zero, auto, auto, thick),
                    P::Start => (zero, auto, zero, zero, thick, auto),
                    P::End => (auto, zero, zero, zero, thick, auto),
                };
                set(&mut b.left, want.0);
                set(&mut b.right, want.1);
                set(&mut b.top, want.2);
                set(&mut b.bottom, want.3);
                set(&mut b.width, want.4);
                set(&mut b.height, want.5);
            }
        }
    }
}

/// Registers the tab systems that are not in the main set (which is at its size limit).
pub(crate) fn add(app: &mut App) {
    app.add_systems(
        Update,
        place_tabs
            .after(apply_tab_extras)
            .in_set(crate::plugin::DodaiSet),
    );
}

/// The flex direction that lays an icon (the first child) out where `place` says. Bevy does not
/// mirror layouts, so `Start` is the left.
pub fn icon_direction(place: dodai_core::IconPlacement) -> FlexDirection {
    use dodai_core::IconPlacement as I;
    match place {
        I::Top => FlexDirection::Column,
        I::Bottom => FlexDirection::ColumnReverse,
        I::Start => FlexDirection::Row,
        I::End => FlexDirection::RowReverse,
    }
}

/// Applies a strip's [`UiTabsExtra`] to its tabs.
pub(crate) fn apply_tab_extras(
    theme: Res<crate::DodaiTheme>,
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
            if let Some(Some(icon)) = extra.icons.get(i) {
                e.insert_if_new(Node::default());
                let place = if extra.secondary {
                    dodai_core::IconPlacement::Start
                } else {
                    extra.icon_placement.unwrap_or(theme.look().tab_icon)
                };
                e.queue(move |mut w: EntityWorldMut| {
                    if let Some(mut n) = w.get_mut::<Node>() {
                        n.flex_direction = icon_direction(place);
                        n.row_gap = Val::Px(2.0);
                        n.column_gap = Val::Px(6.0);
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
    use crate::builders::{TabItem, Tabs};
    use crate::testing::component_app;

    fn strip(app: &mut App, tabs: Tabs) -> (Entity, Vec<Entity>) {
        app.add_systems(Update, (apply_tab_extras, place_tabs).chain());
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
        let (_, tabs) = strip(
            &mut app,
            Tabs::new([
                TabItem::new("A"),
                TabItem::new("B").disabled(true),
                TabItem::new("C"),
            ]),
        );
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
            Tabs::new([
                TabItem::new("A").icon(dodai_icons::IconId::Star),
                TabItem::new("B"),
            ]),
        );
        let kids = |e: Entity| app.world().get::<Children>(e).map_or(0, |c| c.len());
        assert_eq!(kids(tabs[0]), kids(tabs[1]) + 1);
        assert_eq!(
            app.world().get::<Node>(tabs[0]).unwrap().flex_direction,
            FlexDirection::Column
        );
    }

    #[test]
    fn the_icon_placement_sets_the_direction_of_the_tab() {
        use dodai_core::IconPlacement as I;
        for (p, want) in [
            (I::Top, FlexDirection::Column),
            (I::Bottom, FlexDirection::ColumnReverse),
            (I::Start, FlexDirection::Row),
            (I::End, FlexDirection::RowReverse),
        ] {
            let mut app = component_app();
            let (_, tabs) = strip(
                &mut app,
                Tabs::new([TabItem::new("A").icon(dodai_icons::IconId::Star)]).icon_placement(p),
            );
            assert_eq!(
                app.world().get::<Node>(tabs[0]).unwrap().flex_direction,
                want
            );
        }
    }

    fn indicator(app: &App, tab: Entity) -> Node {
        let kids = app.world().get::<Children>(tab).unwrap();
        kids.iter()
            .find(|k| {
                app.world()
                    .get::<crate::widgets::TabIndicator>(*k)
                    .is_some()
            })
            .and_then(|k| app.world().get::<Node>(k).cloned())
            .expect("a tab has an indicator")
    }

    #[test]
    fn a_top_strip_is_a_row_with_the_indicator_under_each_tab() {
        let mut app = component_app();
        let (id, tabs) = strip(
            &mut app,
            Tabs::new(["A", "B"]).position(dodai_core::TabPosition::Top),
        );
        assert_eq!(
            app.world().get::<Node>(id).unwrap().flex_direction,
            FlexDirection::Row
        );
        let n = indicator(&app, tabs[0]);
        assert_eq!(
            (n.bottom, n.top, n.height),
            (Val::Px(0.0), Val::Auto, Val::Px(2.0))
        );
    }

    #[test]
    fn a_bottom_strip_puts_the_indicator_on_top() {
        let mut app = component_app();
        let (_, tabs) = strip(
            &mut app,
            Tabs::new(["A"]).position(dodai_core::TabPosition::Bottom),
        );
        let n = indicator(&app, tabs[0]);
        assert_eq!((n.top, n.bottom), (Val::Px(0.0), Val::Auto));
    }

    #[test]
    fn a_start_strip_is_a_column_with_the_indicator_on_the_inner_side() {
        let mut app = component_app();
        let (id, tabs) = strip(
            &mut app,
            Tabs::new(["A", "B"]).position(dodai_core::TabPosition::Start),
        );
        assert_eq!(
            app.world().get::<Node>(id).unwrap().flex_direction,
            FlexDirection::Column
        );
        let n = indicator(&app, tabs[1]);
        assert_eq!(
            (n.right, n.left, n.width, n.height),
            (Val::Px(0.0), Val::Auto, Val::Px(2.0), Val::Auto)
        );
    }

    #[test]
    fn an_end_strip_puts_the_indicator_on_its_left() {
        let mut app = component_app();
        let (_, tabs) = strip(
            &mut app,
            Tabs::new(["A"]).position(dodai_core::TabPosition::End),
        );
        let n = indicator(&app, tabs[0]);
        assert_eq!((n.left, n.right), (Val::Px(0.0), Val::Auto));
    }
}
