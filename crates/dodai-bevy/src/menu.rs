//! A menu bar: titles across the top, a dropdown under each, items with a shortcut written on
//! them. Press a title to open it, move across the bar to open the next, press an item to choose
//! it (a [`MenuEvent`] says which), press anywhere else or `Esc` to close. A disabled item is
//! drawn as disabled and says nothing.
//!
//! ```no_run
//! use bevy::prelude::*;
//! use dodai_bevy::prelude::*;
//!
//! fn setup(mut c: Commands) {
//!     c.spawn(menu_bar(vec![
//!         MenuSpec::new("File", vec![
//!             MenuItem::new("open", "Open").shortcut("Ctrl+O"),
//!             MenuItem::new("quit", "Quit").separator(),
//!         ]),
//!     ]));
//! }
//! ```
//!
//! The bar and its dropdowns are made of the design's own buttons and panels, so a theme switch
//! restyles them.

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::FocusPolicy;
use dodai_core::{ButtonVariant, ControlSize};

use crate::widgets::{
    divider, text, ButtonSpec, ControlEvent, ControlKind, ControlPointer, TextRole,
};

/// One entry of a dropdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    /// What [`MenuEvent`] says when it is chosen.
    pub id: String,
    /// What it is called.
    pub label: String,
    /// The shortcut written at its right end (`"Ctrl+O"`); empty for none.
    pub shortcut: String,
    /// `false` draws it disabled and makes it say nothing.
    pub enabled: bool,
    /// A line above it.
    pub separator_before: bool,
}

impl MenuItem {
    /// An enabled item.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: String::new(),
            enabled: true,
            separator_before: false,
        }
    }

    /// The shortcut written on it.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = shortcut.into();
        self
    }

    /// Disables the item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.enabled = !disabled;
        self
    }

    /// A line above it.
    pub fn separator(mut self) -> Self {
        self.separator_before = true;
        self
    }
}

/// One menu: its title and its items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuSpec {
    /// Names the menu for [`MenuUpdate`] (the label unless set with [`MenuSpec::id`]).
    pub id: String,
    /// The title on the bar.
    pub label: String,
    /// The items of its dropdown.
    pub items: Vec<MenuItem>,
}

impl MenuSpec {
    /// A menu.
    pub fn new(label: impl Into<String>, items: Vec<MenuItem>) -> Self {
        let label = label.into();
        Self {
            id: label.clone(),
            label,
            items,
        }
    }

    /// Names the menu, so [`MenuUpdate`] finds it when its label changes (a translated title).
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }
}

/// The bar. Spawn it with [`menu_bar`]; its titles are made the frame after.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct UiMenuBar {
    /// The menus, left to right.
    pub menus: Vec<MenuSpec>,
    /// Which dropdown is open. The index one past the last menu is the overflow menu.
    pub open: Option<usize>,
    /// How wide the bar may be in px; `None` takes the width of the bar's own node when that
    /// is not `auto`, and shows every title otherwise.
    pub width: Option<f32>,
    /// How many titles are shown; the rest are in the overflow menu (kept by the `fit_titles` system).
    pub shown: usize,
}

impl UiMenuBar {
    /// What an open dropdown holds, each item with the index of the menu it belongs to. The
    /// index one past the last menu is the overflow menu: every hidden menu under a disabled
    /// heading, divided by rules.
    pub fn entries(&self, at: usize) -> Vec<(MenuItem, usize)> {
        if let Some(m) = self.menus.get(at) {
            return m.items.iter().map(|i| (i.clone(), at)).collect();
        }
        let rows: Vec<(String, Vec<dodai_core::menu::MenuRow>)> = self
            .menus
            .iter()
            .map(|m| (m.label.clone(), rows(&m.items)))
            .collect();
        let (flat, map) = dodai_core::menubar::overflow_rows(&rows, self.shown);
        // A rule is not an item: it is a line above the next one.
        let mut out: Vec<(MenuItem, usize)> = Vec::new();
        let mut rule = false;
        for (r, at) in flat.iter().zip(&map) {
            let (mut item, m) = match at {
                Some((m, i)) => (self.menus[*m].items[*i].clone(), *m),
                None if r.separator => {
                    rule = true;
                    continue;
                }
                None => (
                    MenuItem::new("", r.label.clone()).disabled(true),
                    self.shown,
                ),
            };
            if rule {
                item.separator_before = true;
                rule = false;
            }
            out.push((item, m));
        }
        out
    }
}

/// Replaces the items of the menu named `menu` (its [`MenuSpec::id`]) on `bar`. When that menu
/// is open its dropdown is rebuilt in place and the keyboard highlight stays on the same item
/// id (or goes, when the item is gone), so a menu can follow the app's state (Undo greys out,
/// a recent-files list grows) without closing under the user.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct MenuUpdate {
    /// The bar.
    pub bar: Entity,
    /// The menu's id.
    pub menu: String,
    /// Its new items.
    pub items: Vec<MenuItem>,
}

/// A title on the bar.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiMenuTitle(pub usize);

/// An open dropdown.
#[derive(Component, Debug, Clone, Copy)]
pub struct UiMenuPanel;

/// The item the keyboard has highlighted in an open dropdown (an index into the menu's items).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MenuCursor(pub Option<usize>);

/// An item of an open dropdown.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct UiMenuEntry {
    /// The item's id.
    pub id: String,
    /// The menu it is in.
    pub menu: usize,
}

/// An item was chosen.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct MenuEvent {
    /// The item's id.
    pub id: String,
    /// The index of the menu it is in.
    pub menu: usize,
}

/// A menu bar for `menus`.
pub fn menu_bar(menus: Vec<MenuSpec>) -> impl Bundle {
    menu_bar_within(menus, None)
}

/// A menu bar for `menus` that is at most `width` px wide: the titles that do not fit fold
/// into a `⋯` menu (the rule is `dodai_core::menubar::fit`, the one gpui and topcoat use).
pub fn menu_bar_within(menus: Vec<MenuSpec>, width: Option<f32>) -> impl Bundle {
    let shown = menus.len();
    (
        UiMenuBar {
            menus,
            open: None,
            width,
            shown,
        },
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(2.0),
            width: width.map_or(Val::Auto, Val::Px),
            ..default()
        },
        FocusPolicy::Pass,
    )
}

/// What opens when `pressed` (a title just pressed) or `hovered` (a title under the pointer)
/// happens while `open` is open: pressing the open title closes it, pressing another opens it,
/// moving over another title switches only while one is open.
#[must_use]
pub fn next_open(
    open: Option<usize>,
    pressed: Option<usize>,
    hovered: Option<usize>,
) -> Option<usize> {
    match (pressed, hovered) {
        (Some(p), _) if open == Some(p) => None,
        (Some(p), _) => Some(p),
        (None, Some(h)) if open.is_some() => Some(h),
        _ => open,
    }
}

/// Spawns the titles of bars that were just added.
pub(crate) fn build_bars(
    mut commands: Commands,
    bars: Query<(Entity, &UiMenuBar), Added<UiMenuBar>>,
) {
    for (bar, spec) in &bars {
        for (i, m) in spec.menus.iter().enumerate() {
            let title = commands
                .spawn((
                    ButtonSpec::new(m.label.clone(), ButtonVariant::Ghost)
                        .square(true)
                        .size(ControlSize::XSmall)
                        .bundle(),
                    UiMenuTitle(i),
                ))
                .id();
            commands.entity(bar).add_child(title);
        }
        let overflow = commands
            .spawn((
                ButtonSpec::new("⋯", ButtonVariant::Ghost)
                    .square(true)
                    .size(ControlSize::XSmall)
                    .bundle(),
                UiMenuTitle(spec.menus.len()),
            ))
            .id();
        commands.entity(bar).add_child(overflow);
    }
}

/// How many titles fit, from the bar's width; hides the rest and shows the `⋯` title when some
/// are hidden. A dropdown of a title that just got hidden closes.
pub(crate) fn fit_titles(
    theme: Res<crate::theme::DodaiTheme>,
    mut commands: Commands,
    mut bars: Query<(&mut UiMenuBar, &Node, &ComputedNode, &Children)>,
    mut titles: Query<(&UiMenuTitle, &mut Node), Without<UiMenuBar>>,
    panels: Query<Entity, With<UiMenuPanel>>,
) {
    for (mut spec, node, computed, kids) in &mut bars {
        let available = spec.width.or_else(|| {
            (node.width != Val::Auto && computed.size().x > 0.0)
                .then(|| computed.size().x * computed.inverse_scale_factor())
        });
        let n = spec.menus.len();
        let shown = available.map_or(n, |w| {
            let widths: Vec<f32> = spec
                .menus
                .iter()
                .map(|m| {
                    dodai_core::menubar::title_width(
                        &m.label,
                        theme.typography.size_sm,
                        theme.spacing.lg,
                    )
                })
                .collect();
            let gap = match node.column_gap {
                Val::Px(g) => g,
                _ => 0.0,
            };
            let overflow =
                dodai_core::menubar::title_width("⋯", theme.typography.size_sm, theme.spacing.lg);
            dodai_core::menubar::fit(&widths, gap, w, overflow)
        });
        if shown != spec.shown {
            spec.shown = shown;
            if spec.open.is_some_and(|o| o >= shown) {
                spec.open = None;
                for p in &panels {
                    commands.entity(p).despawn();
                }
            }
        }
        for k in kids.iter() {
            let Ok((t, mut n_)) = titles.get_mut(k) else {
                continue;
            };
            let visible = if t.0 == n { shown < n } else { t.0 < shown };
            let want = if visible {
                Display::Flex
            } else {
                Display::None
            };
            if n_.display != want {
                n_.display = want;
            }
        }
    }
}

/// Applies [`MenuUpdate`]s, rebuilding an open dropdown in place.
pub(crate) fn update_menus(
    mut commands: Commands,
    mut updates: MessageReader<MenuUpdate>,
    mut bars: Query<&mut UiMenuBar>,
    titles: Query<(Entity, &UiMenuTitle, &ChildOf)>,
    panels: Query<(Entity, &MenuCursor, &Children), With<UiMenuPanel>>,
    entries: Query<&UiMenuEntry>,
) {
    for u in updates.read() {
        let Ok(mut spec) = bars.get_mut(u.bar) else {
            continue;
        };
        let Some(at) = spec.menus.iter().position(|m| m.id == u.menu) else {
            continue;
        };
        // The highlighted item's id, before the old items go.
        let was_open = spec.open;
        let keep = (was_open == Some(at))
            .then(|| {
                panels.iter().find_map(|(_, cur, kids)| {
                    let i = cur.0?;
                    let ids: Vec<&str> = kids
                        .iter()
                        .filter_map(|k| entries.get(k).ok().map(|e| e.id.as_str()))
                        .collect();
                    ids.get(i).map(|s| (*s).to_string())
                })
            })
            .flatten();
        spec.menus[at].items = u.items.clone();
        // Rebuild the open dropdown: the one of this menu, or the overflow when it lists it.
        if let Some(open) = was_open {
            if open == at || (open == spec.menus.len() && at >= spec.shown) {
                for (p, _, _) in &panels {
                    commands.entity(p).despawn();
                }
                if let Some((title, _, _)) = titles
                    .iter()
                    .find(|(_, t, parent)| t.0 == open && parent.parent() == u.bar)
                {
                    let items = spec.entries(open);
                    let cursor = keep.and_then(|id| {
                        items.iter().position(|(i, _)| !id.is_empty() && i.id == id)
                    });
                    spawn_panel(&mut commands, title, open, &items, cursor);
                }
            }
        }
    }
}

fn spawn_panel(
    commands: &mut Commands,
    title: Entity,
    _open: usize,
    items: &[(MenuItem, usize)],
    cursor: Option<usize>,
) {
    let panel = commands
        .spawn((
            crate::widgets::panel_untitled(),
            UiMenuPanel,
            MenuCursor(cursor),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(100.0),
                left: Val::Px(0.0),
                min_width: Val::Px(240.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(4.0)),
                row_gap: Val::Px(1.0),
                ..default()
            },
            GlobalZIndex(1000),
            FocusPolicy::Block,
        ))
        .id();
    commands.entity(title).add_child(panel);
    for (item, menu) in items.iter().map(|(i, m)| (i, *m)) {
        if item.separator_before {
            let d = commands.spawn(divider()).id();
            commands.entity(panel).add_child(d);
        }
        let row = Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::axes(Val::Px(10.0), Val::Px(0.0)),
            column_gap: Val::Px(24.0),
            ..default()
        };
        let spec = ButtonSpec::new(item.label.clone(), ButtonVariant::Ghost)
            .square(true)
            .size(ControlSize::XSmall)
            .disabled(!item.enabled);
        let entry = commands
            .spawn(spec.bundle())
            .insert((
                UiMenuEntry {
                    id: item.id.clone(),
                    menu,
                },
                row,
            ))
            .id();
        if !item.shortcut.is_empty() {
            let s = commands
                .spawn(text(item.shortcut.clone(), TextRole::Caption))
                .id();
            commands.entity(entry).add_child(s);
        }
        commands.entity(panel).add_child(entry);
    }
}

/// The rows of a menu for the shared keyboard rule: separators are not items, so they are left
/// out; a disabled item is skipped.
fn rows(items: &[MenuItem]) -> Vec<dodai_core::menu::MenuRow> {
    items
        .iter()
        .map(|i| {
            let r = dodai_core::menu::MenuRow::new(i.label.clone());
            if i.enabled {
                r
            } else {
                r.disabled()
            }
        })
        .collect()
}

/// Arrows, Home and End move the highlight of an open dropdown; Enter and Space choose it (the
/// rule is `dodai_core::menu::step`, the one gpui uses).
pub(crate) fn menu_keys(
    mut keys: MessageReader<KeyboardInput>,
    bars: Query<&UiMenuBar>,
    mut panels: Query<(&mut MenuCursor, &Children), With<UiMenuPanel>>,
    entries: Query<(Entity, &UiMenuEntry)>,
    mut out: MessageWriter<ControlEvent>,
) {
    let Some(open) = bars.iter().find_map(|b| b.open.map(|o| (b, o))) else {
        keys.clear();
        return;
    };
    let (bar, at) = open;
    let items: Vec<MenuItem> = bar.entries(at).into_iter().map(|(i, _)| i).collect();
    let rows = rows(&items);
    for k in keys.read() {
        if !k.state.is_pressed() {
            continue;
        }
        let name = match &k.logical_key {
            Key::ArrowUp => "up",
            Key::ArrowDown => "down",
            Key::Home => "home",
            Key::End => "end",
            Key::Enter => "enter",
            Key::Space => "space",
            _ => continue,
        };
        for (mut cur, kids) in &mut panels {
            let step = match cur.0 {
                Some(a) => dodai_core::menu::step(name, &rows, a),
                None => dodai_core::menu::first(&rows)
                    .map(dodai_core::menu::Step::Move)
                    .filter(|_| matches!(name, "down" | "home" | "up" | "end")),
            };
            match step {
                Some(dodai_core::menu::Step::Move(to)) => cur.0 = Some(to),
                Some(dodai_core::menu::Step::Pick(i)) => {
                    let id = &items[i].id;
                    if let Some(e) = kids
                        .iter()
                        .find(|c| entries.get(*c).is_ok_and(|(_, e)| &e.id == id))
                    {
                        out.write(ControlEvent {
                            entity: e,
                            kind: ControlKind::Click,
                        });
                    }
                }
                None => {}
            }
        }
    }
}

/// Lights the keyboard's item like a hovered one and clears the others, when the highlight moved.
pub(crate) fn show_menu_cursor(
    bars: Query<&UiMenuBar>,
    panels: Query<(&MenuCursor, &Children), Changed<MenuCursor>>,
    entries: Query<&UiMenuEntry>,
    mut pointers: Query<&mut ControlPointer>,
) {
    for bar in &bars {
        let Some(open) = bar.open else { continue };
        for (cur, kids) in &panels {
            let Some(at) = cur.0 else { continue };
            let id = bar.entries(open)[at].0.id.clone();
            for c in kids.iter() {
                let Ok(e) = entries.get(c) else { continue };
                if let Ok(mut p) = pointers.get_mut(c) {
                    let want = if e.id == id {
                        ControlPointer::Hovered
                    } else {
                        ControlPointer::None
                    };
                    if *p != want {
                        *p = want;
                    }
                }
            }
        }
    }
}

/// Opens, switches, chooses and closes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn drive_menus(
    mut commands: Commands,
    mut events: MessageReader<ControlEvent>,
    mut chosen: MessageWriter<MenuEvent>,
    mut bars: Query<(Entity, &mut UiMenuBar)>,
    titles: Query<(Entity, &UiMenuTitle, &ControlPointer, &ChildOf)>,
    entries: Query<(&UiMenuEntry, &ControlPointer)>,
    panels: Query<Entity, With<UiMenuPanel>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
) {
    let mut pressed_title: Option<(Entity, usize)> = None;
    let mut closing = false;
    for e in events.read() {
        if e.kind != ControlKind::Click {
            continue;
        }
        if let Ok((_, t, _, _)) = titles.get(e.entity) {
            pressed_title = Some((e.entity, t.0));
        } else if let Ok((entry, _)) = entries.get(e.entity) {
            chosen.write(MenuEvent {
                id: entry.id.clone(),
                menu: entry.menu,
            });
            closing = true;
        }
    }
    for (bar, mut spec) in &mut bars {
        let in_bar = |e: Entity| titles.get(e).is_ok_and(|(_, _, _, p)| p.parent() == bar);
        let hovered = titles
            .iter()
            .find(|(e, _, p, _)| in_bar(*e) && **p == ControlPointer::Hovered)
            .map(|(_, t, _, _)| t.0);
        let over_menu = titles
            .iter()
            .any(|(e, _, p, _)| in_bar(e) && *p != ControlPointer::None)
            || entries.iter().any(|(_, p)| *p != ControlPointer::None);
        let outside = mouse
            .as_ref()
            .is_some_and(|m| m.just_pressed(MouseButton::Left))
            && !over_menu;
        let escape = keys
            .as_ref()
            .is_some_and(|k| k.just_pressed(KeyCode::Escape));
        let mut next = next_open(
            spec.open,
            pressed_title.filter(|(e, _)| in_bar(*e)).map(|(_, i)| i),
            hovered,
        );
        if closing || outside || escape {
            next = None;
        }
        if next != spec.open {
            spec.open = next;
            for p in &panels {
                commands.entity(p).despawn();
            }
            if let Some(i) = next {
                if let Some((title, _, _, _)) =
                    titles.iter().find(|(e, t, _, _)| in_bar(*e) && t.0 == i)
                {
                    let items = spec.entries(i);
                    spawn_panel(&mut commands, title, i, &items, None);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::DodaiTheme;

    #[test]
    fn pressing_opens_pressing_again_closes_hovering_switches_only_when_open() {
        assert_eq!(next_open(None, Some(1), None), Some(1));
        assert_eq!(next_open(Some(1), Some(1), None), None);
        assert_eq!(next_open(Some(1), Some(2), None), Some(2));
        assert_eq!(next_open(None, None, Some(2)), None);
        assert_eq!(next_open(Some(1), None, Some(2)), Some(2));
        assert_eq!(next_open(Some(1), None, None), Some(1));
    }

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(DodaiTheme::new())
            .add_message::<ControlEvent>()
            .add_message::<MenuEvent>()
            .add_message::<MenuUpdate>()
            .add_message::<KeyboardInput>()
            .add_systems(
                Update,
                (
                    build_bars,
                    fit_titles,
                    update_menus,
                    menu_keys,
                    show_menu_cursor,
                    drive_menus,
                )
                    .chain(),
            );
        app
    }

    fn bar() -> impl Bundle {
        menu_bar(vec![
            MenuSpec::new(
                "File",
                vec![
                    MenuItem::new("open", "Open").shortcut("Ctrl+O"),
                    MenuItem::new("quit", "Quit").separator().disabled(true),
                ],
            ),
            MenuSpec::new("View", vec![MenuItem::new("home", "Home")]),
        ])
    }

    fn press(app: &mut App, e: Entity) {
        app.world_mut().write_message(ControlEvent {
            entity: e,
            kind: ControlKind::Click,
        });
        app.update();
    }

    fn title(app: &mut App, i: usize) -> Entity {
        app.world_mut()
            .query::<(Entity, &UiMenuTitle)>()
            .iter(app.world())
            .find(|(_, t)| t.0 == i)
            .expect("title")
            .0
    }

    fn entry(app: &mut App, id: &str) -> Entity {
        app.world_mut()
            .query::<(Entity, &UiMenuEntry)>()
            .iter(app.world())
            .find(|(_, e)| e.id == id)
            .expect("entry")
            .0
    }

    fn messages(app: &mut App) -> Vec<MenuEvent> {
        let mut v = Vec::new();
        let mut cursor = app.world_mut().resource_mut::<Messages<MenuEvent>>();
        v.extend(cursor.drain());
        v
    }

    #[test]
    fn arrows_walk_an_open_dropdown_and_enter_chooses() {
        let mut app = app();
        app.world_mut().spawn(menu_bar(vec![MenuSpec::new(
            "File",
            vec![
                MenuItem::new("a", "A"),
                MenuItem::new("b", "B").disabled(true),
                MenuItem::new("c", "C"),
            ],
        )]));
        app.update();
        let file = title(&mut app, 0);
        press(&mut app, file);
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
        key(&mut app, Key::ArrowDown);
        key(&mut app, Key::ArrowDown);
        let cursor = app
            .world_mut()
            .query::<&MenuCursor>()
            .single(app.world())
            .unwrap()
            .0;
        assert_eq!(cursor, Some(2), "skipped the disabled B");
        let c = entry(&mut app, "c");
        assert_eq!(
            *app.world().get::<ControlPointer>(c).unwrap(),
            ControlPointer::Hovered
        );
        key(&mut app, Key::Enter);
        app.update();
        let got = messages(&mut app);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].id, "c");
        assert_eq!(
            app.world_mut()
                .query::<&UiMenuPanel>()
                .iter(app.world())
                .count(),
            0,
            "choosing closes it"
        );
    }

    #[test]
    fn a_bar_makes_its_titles_and_a_press_opens_a_dropdown_with_the_items() {
        let mut app = app();
        app.world_mut().spawn(bar());
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&UiMenuTitle>()
                .iter(app.world())
                .count(),
            3,
            "two menus and the (hidden) overflow title"
        );
        assert_eq!(
            app.world_mut()
                .query::<&UiMenuPanel>()
                .iter(app.world())
                .count(),
            0
        );
        let file = title(&mut app, 0);
        press(&mut app, file);
        assert_eq!(
            app.world_mut()
                .query::<&UiMenuPanel>()
                .iter(app.world())
                .count(),
            1
        );
        assert_eq!(
            app.world_mut()
                .query::<&UiMenuEntry>()
                .iter(app.world())
                .count(),
            2
        );
        // the other title opens its own, and only one dropdown is ever open
        let view = title(&mut app, 1);
        press(&mut app, view);
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&UiMenuPanel>()
                .iter(app.world())
                .count(),
            1
        );
        assert_eq!(
            app.world_mut()
                .query::<&UiMenuEntry>()
                .iter(app.world())
                .count(),
            1
        );
        // pressing the open title again closes it
        let view = title(&mut app, 1);
        press(&mut app, view);
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&UiMenuPanel>()
                .iter(app.world())
                .count(),
            0
        );
    }

    #[test]
    fn choosing_an_item_says_which_and_closes_the_menu() {
        let mut app = app();
        app.world_mut().spawn(bar());
        app.update();
        let file = title(&mut app, 0);
        press(&mut app, file);
        let open = entry(&mut app, "open");
        press(&mut app, open);
        assert_eq!(
            messages(&mut app),
            vec![MenuEvent {
                id: "open".into(),
                menu: 0
            }]
        );
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&UiMenuPanel>()
                .iter(app.world())
                .count(),
            0
        );
    }

    fn five_menus() -> Vec<MenuSpec> {
        ["File", "Edit", "View", "Window", "Help"]
            .into_iter()
            .map(|t| {
                MenuSpec::new(
                    t,
                    vec![
                        MenuItem::new(format!("{t}-a"), "A"),
                        MenuItem::new(format!("{t}-b"), "B"),
                    ],
                )
            })
            .collect()
    }

    fn display(app: &App, e: Entity) -> Display {
        app.world().get::<Node>(e).unwrap().display
    }

    #[test]
    fn a_narrow_bar_folds_the_last_titles_into_an_overflow_menu_that_reports_the_real_menu() {
        let mut app = app();
        let bar = app
            .world_mut()
            .spawn(menu_bar_within(five_menus(), Some(150.0)))
            .id();
        app.update();
        app.update();
        let shown = app.world().get::<UiMenuBar>(bar).unwrap().shown;
        assert!(
            (1..5).contains(&shown),
            "some titles stay, some fold: {shown}"
        );
        let t = |app: &mut App, i| title(app, i);
        let first = t(&mut app, 0);
        let last = t(&mut app, 4);
        let overflow = t(&mut app, 5);
        assert_eq!(display(&app, first), Display::Flex);
        assert_eq!(display(&app, last), Display::None);
        assert_eq!(display(&app, overflow), Display::Flex);
        press(&mut app, overflow);
        // Hidden menus' items, each reporting the menu it belongs to.
        let help = entry(&mut app, "Help-b");
        press(&mut app, help);
        assert_eq!(
            messages(&mut app),
            vec![MenuEvent {
                id: "Help-b".into(),
                menu: 4
            }]
        );
    }

    #[test]
    fn a_wide_bar_shows_every_title_and_hides_the_overflow() {
        let mut app = app();
        let bar = app
            .world_mut()
            .spawn(menu_bar_within(five_menus(), Some(2000.0)))
            .id();
        app.update();
        app.update();
        assert_eq!(app.world().get::<UiMenuBar>(bar).unwrap().shown, 5);
        let overflow = title(&mut app, 5);
        assert_eq!(display(&app, overflow), Display::None);
    }

    #[test]
    fn updating_an_open_menu_rebuilds_it_in_place_and_keeps_the_highlighted_item() {
        let mut app = app();
        let bar = app
            .world_mut()
            .spawn(menu_bar(vec![MenuSpec::new(
                "Edit",
                vec![MenuItem::new("undo", "Undo"), MenuItem::new("redo", "Redo")],
            )]))
            .id();
        app.update();
        let edit = title(&mut app, 0);
        press(&mut app, edit);
        app.world_mut()
            .query::<&mut MenuCursor>()
            .single_mut(app.world_mut())
            .unwrap()
            .0 = Some(1);
        app.world_mut().write_message(MenuUpdate {
            bar,
            menu: "Edit".into(),
            items: vec![
                MenuItem::new("copy", "Copy"),
                MenuItem::new("undo", "Undo").disabled(true),
                MenuItem::new("redo", "Redo"),
            ],
        });
        app.update();
        app.update();
        let panels = app
            .world_mut()
            .query::<&UiMenuPanel>()
            .iter(app.world())
            .count();
        assert_eq!(panels, 1, "still open");
        let ids: Vec<String> = app
            .world_mut()
            .query::<&UiMenuEntry>()
            .iter(app.world())
            .map(|e| e.id.clone())
            .collect();
        assert_eq!(ids.len(), 3);
        assert!(ids.contains(&"copy".to_string()));
        let cur = app
            .world_mut()
            .query::<&MenuCursor>()
            .single(app.world())
            .unwrap()
            .0;
        assert_eq!(cur, Some(2), "the highlight follows Redo to its new place");
    }

    #[test]
    fn escape_closes_an_open_menu() {
        let mut app = app();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.world_mut().spawn(bar());
        app.update();
        let file = title(&mut app, 0);
        press(&mut app, file);
        assert_eq!(
            app.world_mut()
                .query::<&UiMenuPanel>()
                .iter(app.world())
                .count(),
            1
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&UiMenuPanel>()
                .iter(app.world())
                .count(),
            0
        );
    }
}
