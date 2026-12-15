//! Navigation: items, bars, rails, drawers, sheets, app bars, the tree navigation and search.
//!
//! The item lists are a [`UiSelectGroup`]: pressing an item selects it, clears the others and
//! reports [`ControlKind::Select`].

#![allow(clippy::type_complexity)]

use bevy::ecs::spawn::SpawnWith;
use bevy::prelude::*;
use dodai_core::CardVariant;

use crate::interact::{UiSelectGroup, UiSelectable};
use crate::kit::{kit, kit_pressable, Kit};
use crate::parts::{column, glyph, row, wide, Glyph};
use crate::widgets::{heading, text, ControlEvent, ControlKind, ControlPointer, TextRole};

type Spawner<'a> = ChildSpawner<'a>;

/// Which navigation part a box is: its sizes, gaps and indent come from the design's
/// navigation tokens (`Theme::navigation`, the ones gpui reads), not from numbers in the spawn.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavLayout {
    /// A row of a rail, bar or drawer.
    Item,
    /// A row of a tree, `depth` levels in.
    TreeRow(usize),
    /// The narrow column of a rail.
    Rail,
    /// A drawer.
    Drawer,
    /// A bottom bar.
    Bar,
}

impl NavLayout {
    /// The padding this part takes (the left indent of a tree row, the row padding of an item).
    pub(crate) fn pad(self, theme: &dodai_core::Theme, pad: &mut UiRect) {
        let k = theme.navigation();
        match self {
            Self::Item => {
                pad.left = Val::Px(k.item_padding);
                pad.right = Val::Px(k.item_padding);
            }
            Self::TreeRow(depth) => pad.left = Val::Px(k.item_padding + k.indent * depth as f32),
            Self::Rail | Self::Drawer => pad.left = Val::Px(k.container_padding),
            Self::Bar => {}
        }
        if matches!(self, Self::Rail | Self::Drawer) {
            pad.right = Val::Px(k.container_padding);
            pad.top = Val::Px(k.container_padding);
            pad.bottom = Val::Px(k.container_padding);
        }
    }

    /// The gap between the children.
    pub(crate) fn gap(self, theme: &dodai_core::Theme) -> f32 {
        theme.navigation().item_content_gap
    }
}

/// Sets the sizes of the navigation parts from the design's tokens.
pub(crate) fn style_navigation(
    theme: Res<crate::theme::DodaiTheme>,
    mut q: Query<(&NavLayout, &mut Node)>,
) {
    let k = theme.navigation();
    for (l, mut n) in &mut q {
        let (w, h, gap) = match l {
            NavLayout::Item => (None, Some(k.item_height), None),
            NavLayout::TreeRow(d) => (
                None,
                Some(if *d == 0 {
                    k.item_height
                } else {
                    k.nested_height
                }),
                None,
            ),
            NavLayout::Rail => (Some(k.rail_width), None, Some(k.item_gap)),
            NavLayout::Drawer => (Some(k.drawer_max_width.min(360.0)), None, Some(k.item_gap)),
            NavLayout::Bar => (None, Some(k.bar_height), None),
        };
        if let Some(w) = w {
            if n.width != Val::Px(w) {
                n.width = Val::Px(w);
            }
        }
        if let Some(h) = h {
            if n.min_height != Val::Px(h) {
                n.min_height = Val::Px(h);
            }
        }
        if let Some(g) = gap {
            if n.row_gap != Val::Px(g) {
                n.row_gap = Val::Px(g);
            }
        }
    }
}

/// One navigation entry (a row; selected = the filled indicator).
pub fn navigation_item(label: impl Into<String>, selected: bool) -> impl Bundle {
    let label = label.into();
    (
        kit_pressable(Kit::Row { selected }),
        NavLayout::Item,
        Node {
            width: Val::Percent(100.0),
            ..default()
        },
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            c.spawn(text(label, TextRole::Control));
        })),
    )
}

fn items(labels: Vec<String>, selected: usize) -> impl Bundle {
    Children::spawn(SpawnWith(move |c: &mut Spawner| {
        for (i, l) in labels.into_iter().enumerate() {
            c.spawn((navigation_item(l, i == selected), UiSelectable(i)));
        }
    }))
}

fn owned(labels: &[&str]) -> Vec<String> {
    labels.iter().map(|s| (*s).to_string()).collect()
}

/// A bottom navigation bar: the items side by side in a docked bar.
pub fn navigation_bar(labels: &[&str], selected: usize) -> impl Bundle {
    (
        kit(Kit::Toolbar {
            floating: false,
            vibrant: false,
        }),
        NavLayout::Bar,
        UiSelectGroup {
            selected: Some(selected),
        },
        Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceEvenly,
            ..default()
        },
        items(owned(labels), selected),
    )
}

/// A navigation rail: the items stacked in a narrow column.
pub fn navigation_rail(labels: &[&str], selected: usize) -> impl Bundle {
    (
        kit(Kit::Card(CardVariant::Filled)),
        NavLayout::Rail,
        UiSelectGroup {
            selected: Some(selected),
        },
        Node {
            flex_direction: FlexDirection::Column,
            ..default()
        },
        items(owned(labels), selected),
    )
}

/// A navigation drawer: a title above the items.
pub fn navigation_drawer(title: &str, labels: &[&str], selected: usize) -> impl Bundle {
    let (title, labels) = (title.to_string(), owned(labels));
    (
        kit(Kit::Card(CardVariant::Filled)),
        NavLayout::Drawer,
        UiSelectGroup {
            selected: Some(selected),
        },
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            ..default()
        },
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            c.spawn(heading(title));
            for (i, l) in labels.into_iter().enumerate() {
                c.spawn((navigation_item(l, i == selected), UiSelectable(i)));
            }
        })),
    )
}

/// A drawer that sits over the page (a raised card); add a scrim yourself behind it.
pub fn modal_drawer(title: &str, labels: &[&str], selected: usize) -> impl Bundle {
    (
        navigation_drawer(title, labels, selected),
        kit(Kit::Popup),
        ZIndex(100),
    )
}

/// A top app bar: a menu button, the title, then room for actions (add children).
pub fn top_app_bar(title: impl Into<String>) -> impl Bundle {
    let title = title.into();
    (
        kit(Kit::Toolbar {
            floating: false,
            vibrant: false,
        }),
        Node {
            width: Val::Percent(100.0),
            column_gap: Val::Px(12.0),
            ..default()
        },
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            c.spawn(glyph(Glyph::Menu, 20));
            c.spawn((
                heading(title),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ));
        })),
    )
}

/// A bottom app bar: a docked bar of actions; add children (and a [`fab`](crate::components::fab)).
pub fn bottom_app_bar() -> impl Bundle {
    (
        kit(Kit::Toolbar {
            floating: false,
            vibrant: false,
        }),
        Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
    )
}

/// A side sheet: a card docked at the edge with a title; add content with `.with_children`.
pub fn side_sheet(title: impl Into<String>) -> impl Bundle {
    let title = title.into();
    (
        kit(Kit::Card(CardVariant::Elevated)),
        Node {
            flex_direction: FlexDirection::Column,
            width: Val::Px(320.0),
            height: Val::Percent(100.0),
            row_gap: Val::Px(8.0),
            align_items: AlignItems::Stretch,
            ..default()
        },
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            c.spawn(heading(title));
        })),
    )
}

/// The drag handle of a [`bottom_sheet`]; its size is the design's `sheet_handle` token.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct SheetHandle;

pub(crate) fn style_sheet_handle(
    theme: Res<crate::theme::DodaiTheme>,
    mut q: Query<&mut Node, With<SheetHandle>>,
) {
    let (w, h) = theme.sizes().sheet_handle;
    for mut n in &mut q {
        if n.width != Val::Px(w) {
            n.width = Val::Px(w);
        }
        if n.height != Val::Px(h) {
            n.height = Val::Px(h);
        }
    }
}

/// A bottom sheet: a card across the bottom with a drag handle; add content with `.with_children`.
pub fn bottom_sheet() -> impl Bundle {
    (
        kit(Kit::Card(CardVariant::Elevated)),
        Node {
            flex_direction: FlexDirection::Column,
            width: Val::Percent(100.0),
            row_gap: Val::Px(8.0),
            align_items: AlignItems::Stretch,
            ..default()
        },
        Children::spawn(SpawnWith(|c: &mut Spawner| {
            c.spawn((
                kit(Kit::Skeleton),
                SheetHandle,
                Node {
                    align_self: AlignSelf::Center,
                    ..default()
                },
            ));
        })),
    )
}

/// A search field with its magnifier.
pub fn search_bar(placeholder: impl Into<String>) -> impl Bundle {
    let placeholder = placeholder.into();
    (
        kit(Kit::Select),
        wide(row(8.0)),
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            c.spawn(glyph(Glyph::Search, 18));
            c.spawn(crate::widgets::text_input_with(placeholder, |n| {
                n.flex_grow = 1.0;
            }));
        })),
    )
}

/// A search bar with its result list opened below it.
pub fn search_view(placeholder: impl Into<String>, results: &[&str]) -> impl Bundle {
    let (placeholder, results) = (placeholder.into(), owned(results));
    (
        wide(column()),
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            c.spawn(search_bar(placeholder));
            c.spawn((
                kit(Kit::Popup),
                UiSelectGroup::default(),
                wide(column()),
                Children::spawn(SpawnWith(move |c: &mut Spawner| {
                    for (i, r) in results.into_iter().enumerate() {
                        c.spawn((navigation_item(r, false), UiSelectable(i)));
                    }
                })),
            ));
        })),
    )
}

/// A responsive app frame: the sidebar beside the content; the narrow layout hides the sidebar
/// (`UiResponsive::breakpoint`). Spawn the two panes as children in that order.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiResponsive {
    /// Window width below which the first child (the sidebar) is hidden.
    pub breakpoint: f32,
}

/// See [`UiResponsive`].
pub fn responsive_shell(breakpoint: f32) -> impl Bundle {
    (
        UiResponsive { breakpoint },
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
    )
}

/// The icon-only sidebar of a [`UiResponsive`] shell, shown in place of the sidebar while
/// collapsed.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct ShellRail;

/// A shell whose sidebar is collapsed to its rail (wide layout only).
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiShellCollapsed(pub bool);

/// The slide-over state of a [`UiResponsive`] shell on a narrow window: the sidebar shows over
/// the content while open.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiShellDrawer(pub bool);

/// The button of a narrow shell that opens and closes its sidebar drawer.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct ShellMenuButton;

/// The handle of a wide shell that collapses its sidebar to the rail and back.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct ShellCollapseHandle;

pub(crate) fn responsive_shells(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    shells: Query<(
        &UiResponsive,
        &Children,
        Option<&UiShellCollapsed>,
        Option<&UiShellDrawer>,
    )>,
    mut panes: Query<(
        &mut Node,
        Has<ShellRail>,
        Has<ShellMenuButton>,
        Has<ShellCollapseHandle>,
    )>,
) {
    let Ok(w) = windows.single() else { return };
    for (r, kids, collapsed, drawer) in &shells {
        let wide = w.width() >= r.breakpoint;
        let collapsed = collapsed.is_some_and(|c| c.0);
        let open = drawer.is_some_and(|d| d.0);
        for (i, k) in kids.iter().enumerate() {
            let Ok((mut n, is_rail, is_menu, is_handle)) = panes.get_mut(k) else {
                continue;
            };
            let show = if is_menu {
                !wide
            } else if is_handle {
                wide
            } else if is_rail {
                wide && collapsed
            } else if i == 0 {
                (wide && !collapsed) || (!wide && open)
            } else {
                true
            };
            let d = if show { Display::Flex } else { Display::None };
            if n.display != d {
                n.display = d;
            }
            if i == 0 && !is_menu && !is_handle && !is_rail {
                // Narrow and open: the sidebar floats over the content.
                let pos = if wide {
                    PositionType::Relative
                } else {
                    PositionType::Absolute
                };
                if n.position_type != pos {
                    n.position_type = pos;
                    n.left = Val::Px(0.0);
                    n.top = Val::Px(0.0);
                    n.bottom = Val::Px(0.0);
                }
            }
        }
    }
}

/// Pins a shell's menu button to the top-left and its collapse handle to the bottom-left of
/// the shell, over the panes.
pub(crate) fn place_shell_buttons(
    mut menus: Query<&mut Node, (With<ShellMenuButton>, Added<ShellMenuButton>)>,
    mut handles: Query<
        &mut Node,
        (
            With<ShellCollapseHandle>,
            Without<ShellMenuButton>,
            Added<ShellCollapseHandle>,
        ),
    >,
) {
    for mut n in &mut menus {
        n.position_type = PositionType::Absolute;
        n.top = Val::Px(8.0);
        n.left = Val::Px(8.0);
    }
    for mut n in &mut handles {
        n.position_type = PositionType::Absolute;
        n.bottom = Val::Px(8.0);
        n.left = Val::Px(8.0);
    }
}

/// Presses on a shell's menu button and collapse handle. A press counts once, however many
/// frames the button stays held.
pub(crate) fn shell_buttons(
    menus: Query<(Entity, &ControlPointer, &ChildOf), With<ShellMenuButton>>,
    handles: Query<(Entity, &ControlPointer, &ChildOf), With<ShellCollapseHandle>>,
    mut drawers: Query<&mut UiShellDrawer>,
    mut collapsed: Query<&mut UiShellCollapsed>,
    mut out: MessageWriter<ControlEvent>,
    mut held: Local<std::collections::HashSet<Entity>>,
) {
    let mut fresh = |e: Entity, p: &ControlPointer| -> bool {
        if *p == ControlPointer::Pressed {
            held.insert(e)
        } else {
            held.remove(&e);
            false
        }
    };
    for (e, p, parent) in &menus {
        if fresh(e, p) {
            if let Ok(mut d) = drawers.get_mut(parent.parent()) {
                d.0 = !d.0;
            }
        }
    }
    for (e, p, parent) in &handles {
        if fresh(e, p) {
            if let Ok(mut c) = collapsed.get_mut(parent.parent()) {
                c.0 = !c.0;
                out.write(ControlEvent {
                    entity: parent.parent(),
                    kind: ControlKind::Toggle(c.0),
                });
            }
        }
    }
}

/// One item of a tree.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TreeItem {
    /// Label.
    pub label: String,
    /// Children; a node with some is a branch.
    pub children: Vec<TreeItem>,
    /// A branch starts open.
    pub open: bool,
    /// Starts selected.
    pub selected: bool,
    /// Cannot be chosen.
    pub disabled: bool,
    /// An icon before the label.
    pub icon: Option<dodai_icons::IconId>,
}

impl TreeItem {
    /// A leaf.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..default()
        }
    }

    /// A branch holding `children`.
    pub fn branch(label: impl Into<String>, children: Vec<TreeItem>) -> Self {
        Self {
            label: label.into(),
            children,
            ..default()
        }
    }

    /// Starts expanded.
    #[must_use]
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.open = expanded;
        self
    }

    /// Starts selected.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Make the item unchoosable.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Show `icon` before the label.
    #[must_use]
    pub fn icon(mut self, icon: dodai_icons::IconId) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Mark the item at `path` (indices from the top level down) selected, in `items`.
    pub fn select_path(items: &mut [TreeItem], path: &[usize]) {
        let Some((first, rest)) = path.split_first() else {
            return;
        };
        if let Some(item) = items.get_mut(*first) {
            if rest.is_empty() {
                item.selected = true;
            } else {
                Self::select_path(&mut item.children, rest);
            }
        }
    }

    /// How many items there are in this subtree, itself included.
    pub fn count(&self) -> usize {
        1 + self.children.iter().map(TreeItem::count).sum::<usize>()
    }
}

/// A leaf row of a tree navigation: pressing it selects it in the whole tree.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct UiTreeLeaf;

/// The root of a tree navigation: one selected leaf for the whole tree.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct UiTreeNav;

/// One row of a tree at `depth`: a chevron for a branch (`open`), the label. Pressing a branch
/// row opens or closes the [`DisclosureBody`](crate::interact::DisclosureBody) next to it.
pub fn tree_row(
    label: impl Into<String>,
    depth: usize,
    open: Option<bool>,
    selected: bool,
) -> impl Bundle {
    let label = label.into();
    (
        kit_pressable(Kit::Row { selected }),
        NavLayout::TreeRow(depth),
        Node {
            width: Val::Percent(100.0),
            ..default()
        },
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            match open {
                Some(o) => {
                    c.spawn(crate::parts::glyph_slot(
                        if o {
                            Glyph::ChevronDown
                        } else {
                            Glyph::ChevronRight
                        },
                        14,
                    ));
                }
                None => {
                    c.spawn(Node {
                        width: Val::Px(14.0),
                        ..default()
                    });
                }
            }
            c.spawn(text(label, TextRole::Content));
        })),
    )
}

/// Applies an item's `disabled` and `icon` to its row.
fn row_extras(disabled: bool, icon: Option<dodai_icons::IconId>) -> crate::deferred::Deferred {
    crate::deferred::Deferred::new(move |e| {
        if disabled {
            e.insert(crate::disabled::UiDisabled(true));
        }
        if let Some(icon) = icon {
            let kid = e.world_scope(|w| w.spawn(crate::widgets::icon_sm(icon)).id());
            e.insert_children(1, &[kid]);
        }
    })
}

fn tree_branch(c: &mut Spawner, item: TreeItem, depth: usize) {
    let extras = row_extras(item.disabled, item.icon);
    if item.children.is_empty() {
        c.spawn((
            tree_row(item.label, depth, None, item.selected),
            UiTreeLeaf,
            extras,
        ));
        return;
    }
    let (label, open, kids) = (item.label, item.open, item.children);
    c.spawn(wide(column())).with_children(|s| {
        s.spawn((
            tree_row(label, depth, Some(open), false),
            crate::interact::UiDisclosure { open },
            extras,
        ));
        s.spawn((
            crate::interact::DisclosureBody,
            Node {
                display: if open { Display::Flex } else { Display::None },
                ..wide(column())
            },
        ))
        .with_children(|b| {
            for k in kids {
                tree_branch(b, k, depth + 1);
            }
        });
    });
}

/// A tree: branches fold and unfold.
pub fn tree_view(items: Vec<TreeItem>) -> impl Bundle {
    (
        wide(column()),
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            for i in items {
                tree_branch(c, i, 0);
            }
        })),
    )
}

/// A tree that also keeps one selected leaf: a click on a leaf selects it.
pub fn tree_navigation(items: Vec<TreeItem>) -> impl Bundle {
    (UiTreeNav, tree_view(items))
}

pub(crate) fn tree_selection(
    pressed: Query<
        (Entity, &crate::widgets::ControlPointer),
        (Changed<crate::widgets::ControlPointer>, With<UiTreeLeaf>),
    >,
    parents: Query<&ChildOf>,
    roots: Query<(), With<UiTreeNav>>,
    mut leaves: Query<(Entity, &mut crate::kit::UiKit), With<UiTreeLeaf>>,
    mut out: MessageWriter<crate::widgets::ControlEvent>,
) {
    for (entity, p) in &pressed {
        if *p != crate::widgets::ControlPointer::Pressed {
            continue;
        }
        let root_of = |mut e: Entity| {
            while let Ok(c) = parents.get(e) {
                e = c.parent();
                if roots.contains(e) {
                    return Some(e);
                }
            }
            None
        };
        let Some(root) = root_of(entity) else {
            continue;
        };
        for (e, mut k) in &mut leaves {
            if root_of(e) == Some(root) {
                let next = Kit::Row {
                    selected: e == entity,
                };
                if k.0 != next {
                    k.0 = next;
                }
            }
        }
        out.write(crate::widgets::ControlEvent {
            entity,
            kind: crate::widgets::ControlKind::Select,
        });
    }
}

/// Right opens and Left closes the branch row under the pointer (bevy has no focus ring to move).
pub(crate) fn tree_keys(
    mut keys: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut rows: Query<(
        Entity,
        &mut crate::interact::UiDisclosure,
        &crate::widgets::ControlPointer,
        &ChildOf,
    )>,
    kids: Query<&Children>,
    mut bodies: Query<&mut Node, With<crate::interact::DisclosureBody>>,
    mut out: MessageWriter<crate::widgets::ControlEvent>,
) {
    use bevy::input::keyboard::Key;
    for k in keys.read() {
        if !k.state.is_pressed() {
            continue;
        }
        let want = match k.logical_key {
            Key::ArrowRight => true,
            Key::ArrowLeft => false,
            _ => continue,
        };
        for (entity, mut d, p, parent) in &mut rows {
            if *p == crate::widgets::ControlPointer::None || d.open == want {
                continue;
            }
            d.open = want;
            if let Ok(siblings) = kids.get(parent.parent()) {
                for s in siblings.iter() {
                    if let Ok(mut n) = bodies.get_mut(s) {
                        n.display = if want { Display::Flex } else { Display::None };
                    }
                }
            }
            out.write(crate::widgets::ControlEvent {
                entity,
                kind: crate::widgets::ControlKind::Toggle(want),
            });
        }
    }
}

/// The visible, enabled leaves under `root` in reading order (folded branches hide theirs).
fn visible_leaves(
    root: Entity,
    kids: &Query<&Children>,
    leaves: &Query<(), With<UiTreeLeaf>>,
    bodies: &Query<&Node, With<crate::interact::DisclosureBody>>,
    disabled: &Query<&crate::disabled::UiDisabled>,
    out: &mut Vec<Entity>,
) {
    let Ok(children) = kids.get(root) else { return };
    for c in children.iter() {
        if bodies.get(c).is_ok_and(|n| n.display == Display::None) {
            continue;
        }
        if leaves.contains(c) {
            if !disabled.get(c).is_ok_and(|d| d.0) {
                out.push(c);
            }
        } else {
            visible_leaves(c, kids, leaves, bodies, disabled, out);
        }
    }
}

/// Up and Down move the selected leaf of the tree navigation under the pointer to the previous or
/// next visible leaf; Home and End jump to the first and last (the same rule as gpui's tree).
#[allow(clippy::too_many_arguments)]
pub(crate) fn tree_arrows(
    mut keys: MessageReader<bevy::input::keyboard::KeyboardInput>,
    roots: Query<Entity, With<UiTreeNav>>,
    kids: Query<&Children>,
    leaf_marks: Query<(), With<UiTreeLeaf>>,
    pointers: Query<&crate::widgets::ControlPointer>,
    bodies: Query<&Node, With<crate::interact::DisclosureBody>>,
    disabled: Query<&crate::disabled::UiDisabled>,
    mut kits: Query<&mut crate::kit::UiKit>,
    mut out: MessageWriter<crate::widgets::ControlEvent>,
) {
    use bevy::input::keyboard::Key;
    for k in keys.read() {
        if !k.state.is_pressed() {
            continue;
        }
        let name = match k.logical_key {
            Key::ArrowUp => "up",
            Key::ArrowDown => "down",
            Key::Home => "home",
            Key::End => "end",
            _ => continue,
        };
        for root in &roots {
            let mut all = Vec::new();
            collect_rows(root, &kids, &mut all);
            let over = all.iter().any(|e| {
                pointers
                    .get(*e)
                    .is_ok_and(|p| *p != crate::widgets::ControlPointer::None)
            });
            if !over {
                continue;
            }
            let mut shown = Vec::new();
            visible_leaves(root, &kids, &leaf_marks, &bodies, &disabled, &mut shown);
            let at = shown.iter().position(|e| {
                kits.get(*e)
                    .is_ok_and(|k| k.0 == Kit::Row { selected: true })
            });
            let to = match at {
                Some(a) => dodai_core::roving::next(
                    name,
                    dodai_core::roving::Axis::Vertical,
                    a,
                    shown.len(),
                    |_| true,
                ),
                None if matches!(name, "down" | "home") => (!shown.is_empty()).then_some(0),
                None => shown.len().checked_sub(1),
            };
            let Some(to) = to else { continue };
            for (i, e) in shown.iter().enumerate() {
                if let Ok(mut kit) = kits.get_mut(*e) {
                    let next = Kit::Row { selected: i == to };
                    if kit.0 != next {
                        kit.0 = next;
                    }
                }
            }
            out.write(crate::widgets::ControlEvent {
                entity: shown[to],
                kind: crate::widgets::ControlKind::Select,
            });
        }
    }
}

/// Every descendant of `root`, rows first.
fn collect_rows(root: Entity, kids: &Query<&Children>, out: &mut Vec<Entity>) {
    if let Ok(children) = kids.get(root) {
        for c in children.iter() {
            out.push(c);
            collect_rows(c, kids, out);
        }
    }
}

/// Registers the systems above.
pub(crate) fn add(app: &mut App) {
    app.add_systems(
        Update,
        (
            place_shell_buttons,
            responsive_shells,
            shell_buttons,
            tree_selection,
            tree_keys,
            tree_arrows,
        )
            .after(crate::kit::press_input),
    )
    .add_systems(Update, (style_navigation, style_sheet_handle))
    .add_systems(Update, crate::builders_nav::sync_toolbar_selection)
    .add_systems(Update, crate::systems::list_keys);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interact::UiSelectGroup;
    use crate::kit::UiKit;
    use crate::widgets::ControlPointer;

    fn app() -> App {
        crate::testing::component_app()
    }

    #[test]
    fn navigation_sizes_come_from_the_design_tokens() {
        let mut app = app();
        let rail = app.world_mut().spawn(navigation_rail(&["A", "B"], 0)).id();
        let row = app.world_mut().spawn(tree_row("x", 2, None, false)).id();
        app.update();
        let theme = app.world().resource::<crate::theme::DodaiTheme>().clone();
        let k = theme.navigation();
        let n = app.world().get::<Node>(rail).unwrap();
        assert_eq!(n.width, Val::Px(k.rail_width));
        assert_eq!(n.row_gap, Val::Px(k.item_gap));
        let n = app.world().get::<Node>(row).unwrap();
        assert_eq!(n.min_height, Val::Px(k.nested_height));
        let mut pad = UiRect::ZERO;
        NavLayout::TreeRow(2).pad(&theme, &mut pad);
        assert_eq!(pad.left, Val::Px(k.item_padding + 2.0 * k.indent));
    }

    fn press(app: &mut App, key: bevy::input::keyboard::Key) {
        app.world_mut()
            .write_message(bevy::input::keyboard::KeyboardInput {
                key_code: KeyCode::Unidentified(bevy::input::keyboard::NativeKeyCode::Unidentified),
                logical_key: key,
                state: bevy::input::ButtonState::Pressed,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
        app.update();
    }

    #[test]
    fn arrow_keys_rove_a_rail_vertically_and_a_bar_horizontally() {
        use bevy::input::keyboard::Key;
        let mut app = app();
        let rail = app
            .world_mut()
            .spawn(navigation_rail(&["A", "B", "C"], 0))
            .id();
        let bar = app
            .world_mut()
            .spawn(navigation_bar(&["A", "B", "C"], 0))
            .id();
        app.update();
        let kids = |app: &App, e: Entity| -> Vec<Entity> {
            app.world().get::<Children>(e).unwrap().iter().collect()
        };
        let hover = |app: &mut App, e: Entity| {
            let k = kids(app, e)[0];
            *app.world_mut().get_mut::<ControlPointer>(k).unwrap() = ControlPointer::Hovered;
        };
        hover(&mut app, rail);
        press(&mut app, Key::ArrowRight);
        assert_eq!(
            app.world().get::<UiSelectGroup>(rail).unwrap().selected,
            Some(0),
            "a column ignores left and right"
        );
        press(&mut app, Key::ArrowDown);
        assert_eq!(
            app.world().get::<UiSelectGroup>(rail).unwrap().selected,
            Some(1)
        );
        press(&mut app, Key::End);
        assert_eq!(
            app.world().get::<UiSelectGroup>(rail).unwrap().selected,
            Some(2)
        );
        hover(&mut app, bar);
        press(&mut app, Key::ArrowRight);
        assert_eq!(
            app.world().get::<UiSelectGroup>(bar).unwrap().selected,
            Some(1)
        );
    }

    #[test]
    fn arrows_walk_the_visible_leaves_of_a_tree_navigation() {
        use bevy::input::keyboard::Key;
        let leaf = |l: &str| TreeItem::new(l);
        let mut app = app();
        let tree = app
            .world_mut()
            .spawn(tree_navigation(vec![
                TreeItem::branch("A", vec![leaf("a1"), leaf("a2")]).expanded(false),
                leaf("b"),
                leaf("c"),
            ]))
            .id();
        app.update();
        let mut leaves: Vec<(Entity, bool)> = Vec::new();
        let mut q = app
            .world_mut()
            .query_filtered::<(Entity, &UiKit), With<UiTreeLeaf>>();
        for (e, k) in q.iter(app.world()) {
            leaves.push((e, k.0 == Kit::Row { selected: true }));
        }
        assert_eq!(leaves.len(), 4);
        let _ = tree;
        let by_order: Vec<Entity> = leaves.iter().map(|l| l.0).collect();
        let (b, c) = (by_order[2], by_order[3]);
        *app.world_mut().get_mut::<ControlPointer>(b).unwrap() = ControlPointer::Hovered;
        press(&mut app, Key::ArrowDown);
        let sel = |app: &App, e: Entity| {
            app.world().get::<UiKit>(e).unwrap().0 == Kit::Row { selected: true }
        };
        assert!(
            sel(&app, b),
            "nothing selected: Down picks the first visible leaf (a1 and a2 are folded)"
        );
        press(&mut app, Key::ArrowDown);
        assert!(sel(&app, c) && !sel(&app, b));
        press(&mut app, Key::Home);
        assert!(sel(&app, b));
        press(&mut app, Key::End);
        assert!(sel(&app, c));
    }

    #[test]
    fn pressing_a_navigation_item_selects_only_it() {
        let mut app = app();
        let bar = app
            .world_mut()
            .spawn(navigation_bar(&["A", "B", "C"], 0))
            .id();
        app.update();
        let kids: Vec<Entity> = app.world().get::<Children>(bar).unwrap().iter().collect();
        assert_eq!(kids.len(), 3);
        *app.world_mut().get_mut::<ControlPointer>(kids[2]).unwrap() = ControlPointer::Pressed;
        app.update();
        assert_eq!(
            app.world().get::<UiSelectGroup>(bar).unwrap().selected,
            Some(2)
        );
        let sel: Vec<bool> = kids
            .iter()
            .map(|k| {
                matches!(
                    app.world().get::<UiKit>(*k).unwrap().0,
                    Kit::Row { selected: true }
                )
            })
            .collect();
        assert_eq!(sel, vec![false, false, true]);
    }

    #[test]
    fn tree_counts_and_folds() {
        let t = TreeItem::branch(
            "root",
            vec![
                TreeItem::new("a"),
                TreeItem::branch("b", vec![TreeItem::new("c")]),
            ],
        );
        assert_eq!(t.count(), 4);
        let mut app = app();
        let tree = app.world_mut().spawn(tree_view(vec![t])).id();
        app.update();
        // root section: header + body (closed)
        let section = app.world().get::<Children>(tree).unwrap()[0];
        let parts: Vec<Entity> = app
            .world()
            .get::<Children>(section)
            .unwrap()
            .iter()
            .collect();
        let header = parts[0];
        let body = parts[1];
        assert_eq!(
            app.world().get::<Node>(body).unwrap().display,
            Display::None
        );
        *app.world_mut().get_mut::<ControlPointer>(header).unwrap() = ControlPointer::Pressed;
        app.update();
        assert_eq!(
            app.world().get::<Node>(body).unwrap().display,
            Display::Flex
        );
        *app.world_mut().get_mut::<ControlPointer>(header).unwrap() = ControlPointer::Hovered;
        *app.world_mut().get_mut::<ControlPointer>(header).unwrap() = ControlPointer::Pressed;
        app.update();
        assert_eq!(
            app.world().get::<Node>(body).unwrap().display,
            Display::None
        );
    }

    #[test]
    fn tree_arrows_open_and_close_the_branch_under_the_pointer() {
        use bevy::input::keyboard::{Key, KeyboardInput};
        let mut app = app();
        let tree = app
            .world_mut()
            .spawn(tree_view(vec![TreeItem::branch(
                "r",
                vec![TreeItem::new("a")],
            )]))
            .id();
        app.update();
        let section = app.world().get::<Children>(tree).unwrap()[0];
        let parts: Vec<Entity> = app
            .world()
            .get::<Children>(section)
            .unwrap()
            .iter()
            .collect();
        *app.world_mut().get_mut::<ControlPointer>(parts[0]).unwrap() = ControlPointer::Hovered;
        let key = |app: &mut App, k: Key| {
            app.world_mut().write_message(KeyboardInput {
                key_code: KeyCode::Unidentified(bevy::input::keyboard::NativeKeyCode::Unidentified),
                logical_key: k,
                state: bevy::input::ButtonState::Pressed,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        };
        key(&mut app, Key::ArrowRight);
        assert_eq!(
            app.world().get::<Node>(parts[1]).unwrap().display,
            Display::Flex
        );
        key(&mut app, Key::ArrowLeft);
        assert_eq!(
            app.world().get::<Node>(parts[1]).unwrap().display,
            Display::None
        );
    }

    #[test]
    fn tree_navigation_keeps_one_selected_leaf() {
        let mut app = app();
        let tree = app
            .world_mut()
            .spawn(tree_navigation(vec![
                TreeItem::new("x").selected(true),
                TreeItem::new("y"),
            ]))
            .id();
        app.update();
        let kids: Vec<Entity> = app.world().get::<Children>(tree).unwrap().iter().collect();
        *app.world_mut().get_mut::<ControlPointer>(kids[1]).unwrap() = ControlPointer::Pressed;
        app.update();
        let on = |app: &App, e: Entity| {
            matches!(
                app.world().get::<UiKit>(e).unwrap().0,
                Kit::Row { selected: true }
            )
        };
        assert!(!on(&app, kids[0]) && on(&app, kids[1]));
    }
}
