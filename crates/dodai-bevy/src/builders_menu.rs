//! Menus, selects and popovers with their spec properties (see `docs/NAMING.md`).

use bevy::ecs::relationship::RelatedSpawner;
use bevy::ecs::spawn::SpawnWith;
use bevy::prelude::*;
use dodai_core::{ButtonVariant, PopoverPlacement};
use dodai_icons::IconId;

use crate::deferred::Later;
use crate::interact::{DisclosureBody, UiDisclosure, UiSelectGroup, UiSelectable};
use crate::kit::{kit, Kit};
use crate::widgets::{self, ControlPointer};

type Spawner<'a> = RelatedSpawner<'a, ChildOf>;

// ------------------------------------------------------------------ menu items

/// One entry of a menu.
#[derive(Clone)]
pub struct MenuItem {
    label: String,
    icon: Option<IconId>,
    disabled: bool,
    danger: bool,
    checked: bool,
    sub: Vec<MenuItem>,
}

impl MenuItem {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            disabled: false,
            danger: false,
            checked: false,
            sub: Vec::new(),
        }
    }
    /// A leading icon (replaces the check column).
    #[must_use]
    pub fn icon(mut self, icon: IconId) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Not choosable.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// A destructive action, in the danger colour.
    #[must_use]
    pub fn danger(mut self, on: bool) -> Self {
        self.danger = on;
        self
    }
    /// Show a check mark before the label.
    #[must_use]
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = on;
        self
    }
    /// Nested items, shown in a sub-menu to the right while the row is hovered. Choosing one
    /// sends `ControlKind::SelectSub(row, item)`.
    #[must_use]
    pub fn submenu<I: Into<MenuItem>>(mut self, items: impl IntoIterator<Item = I>) -> Self {
        self.sub = items.into_iter().map(Into::into).collect();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        if let Some(icon) = self.icon {
            later.child_at(0, widgets::icon_sm(icon));
        } else if self.checked {
            later.child_at(0, widgets::icon_sm(IconId::Check));
        }
        if !self.sub.is_empty() {
            later.child(widgets::icon_sm(IconId::ChevronRight));
            let items = self.sub;
            later.child((
                UiSubmenu,
                kit(Kit::Popup),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(100.0),
                    top: Val::Px(0.0),
                    min_width: Val::Px(160.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    display: Display::None,
                    ..default()
                },
                Children::spawn(SpawnWith(move |c: &mut Spawner| {
                    for (i, item) in items.into_iter().enumerate() {
                        c.spawn((item.bundle(), UiSubItem(i)));
                    }
                })),
            ));
        }
        (
            crate::nav::navigation_item(self.label, false),
            crate::disabled::UiDisabled(self.disabled),
            UiDanger(self.danger),
            later.into_deferred(),
        )
    }
}

impl From<&str> for MenuItem {
    fn from(label: &str) -> Self {
        Self::new(label)
    }
}

impl From<String> for MenuItem {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}

/// The sub-menu panel of a row that has nested items.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct UiSubmenu;

/// One item of a row's sub-menu, by its position.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiSubItem(pub usize);

/// Opens a row's sub-menu while the row or the sub-menu is hovered.
pub(crate) fn submenu_visibility(
    mut panels: Query<(&mut Node, &ChildOf, &Children), With<UiSubmenu>>,
    pointers: Query<&widgets::ControlPointer>,
) {
    for (mut n, row, items) in &mut panels {
        let over = |e: Entity| {
            pointers
                .get(e)
                .is_ok_and(|p| *p != widgets::ControlPointer::None)
        };
        let open = over(row.parent()) || items.iter().any(over);
        let d = if open { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
}

/// A press on a sub-menu item: `SelectSub(row, item)` from the menu.
pub(crate) fn submenu_select(
    items: Query<
        (
            &UiSubItem,
            &widgets::ControlPointer,
            &ChildOf,
            Option<&crate::disabled::UiDisabled>,
        ),
        Changed<widgets::ControlPointer>,
    >,
    panels: Query<&ChildOf, With<UiSubmenu>>,
    rows: Query<(&UiSelectable, &ChildOf)>,
    mut out: MessageWriter<widgets::ControlEvent>,
) {
    for (item, p, panel, disabled) in &items {
        if *p != widgets::ControlPointer::Pressed || disabled.is_some_and(|d| d.0) {
            continue;
        }
        let Ok(row) = panels.get(panel.parent()) else {
            continue;
        };
        let Ok((sel, menu)) = rows.get(row.parent()) else {
            continue;
        };
        out.write(widgets::ControlEvent {
            entity: menu.parent(),
            kind: widgets::ControlKind::SelectSub(sel.0, item.0),
        });
    }
}

/// Draws a row's text in the danger colour.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiDanger(pub bool);

/// Paints the text of danger rows.
pub(crate) fn style_danger(
    theme: Res<crate::theme::DodaiTheme>,
    rows: Query<(&UiDanger, &Children)>,
    mut fg: Query<&mut widgets::Foreground, With<widgets::UiText>>,
) {
    for (d, kids) in &rows {
        if !d.0 {
            continue;
        }
        for k in kids.iter() {
            if let Ok(mut f) = fg.get_mut(k) {
                if f.0 != theme.palette.danger {
                    f.0 = theme.palette.danger;
                }
            }
        }
    }
}

fn menu_rows(items: Vec<MenuItem>, active: Option<usize>) -> impl Bundle {
    Children::spawn(SpawnWith(move |c: &mut Spawner| {
        for (i, mut item) in items.into_iter().enumerate() {
            item.checked = item.checked || active == Some(i);
            c.spawn((item.bundle(), UiSelectable(i)));
        }
    }))
}

// ------------------------------------------------------------------ menu

/// A list of entries shown as it is.
pub struct Menu {
    items: Vec<MenuItem>,
    width: Option<f32>,
    active: Option<usize>,
}

impl Menu {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            width: None,
            active: None,
        }
    }
    /// The entries.
    #[must_use]
    pub fn items<I: Into<MenuItem>>(mut self, items: impl IntoIterator<Item = I>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// Mark the entry at `i` as the current one (a check before it).
    #[must_use]
    pub fn active(mut self, i: usize) -> Self {
        self.active = Some(i);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            kit(Kit::Popup),
            UiSelectGroup::default(),
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                min_width: Val::Px(160.0),
                width: self.width.map_or(Val::Auto, Val::Px),
                ..default()
            },
            menu_rows(self.items, self.active),
        )
    }
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

/// A menu that appears at the pointer on a right click; spawn it as a child of an area with
/// `UiContextArea`.
pub struct ContextMenu {
    items: Vec<MenuItem>,
    width: Option<f32>,
}

impl ContextMenu {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            width: None,
        }
    }
    /// The entries.
    #[must_use]
    pub fn items<I: Into<MenuItem>>(mut self, items: impl IntoIterator<Item = I>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let labels: Vec<&str> = Vec::new();
        (
            crate::overlay::context_menu(&labels),
            Children::spawn(SpawnWith(move |c: &mut Spawner| {
                for (i, item) in self.items.into_iter().enumerate() {
                    c.spawn((item.bundle(), UiSelectable(i)));
                }
            })),
            crate::deferred::Deferred::new(move |e| {
                if let (Some(w), Some(mut n)) = (self.width, e.get_mut::<Node>()) {
                    n.width = Val::Px(w);
                }
            }),
        )
    }
}

impl Default for ContextMenu {
    fn default() -> Self {
        Self::new()
    }
}

/// A button that opens a list of entries below it.
pub struct DropdownMenu {
    label: String,
    items: Vec<String>,
    width: Option<f32>,
}

impl DropdownMenu {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            items: Vec::new(),
            width: None,
        }
    }
    /// The entries.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// Width of the open list in px.
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let width = self.width;
        let o: Vec<&str> = self.items.iter().map(String::as_str).collect();
        (
            crate::overlay::dropdown_menu(self.label, &o),
            body_width(width),
        )
    }
}

/// Sets the width of the popup body of the entity once it has one.
fn body_width(width: Option<f32>) -> crate::deferred::Deferred {
    crate::deferred::Deferred::new(move |e| {
        let Some(w) = width else { return };
        let kids: Vec<Entity> = e
            .get::<Children>()
            .map(|c| c.iter().collect())
            .unwrap_or_default();
        e.world_scope(|world| {
            for k in kids {
                if world.get::<DisclosureBody>(k).is_some() {
                    if let Some(mut n) = world.get_mut::<Node>(k) {
                        n.width = Val::Px(w);
                    }
                }
            }
        });
    })
}

/// A button with a second part that opens a list of related actions.
pub struct SplitButton {
    label: String,
    items: Vec<String>,
    variant: ButtonVariant,
    disabled: bool,
    open: bool,
}

impl SplitButton {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            items: Vec::new(),
            variant: ButtonVariant::Primary,
            disabled: false,
            open: false,
        }
    }
    /// The entries.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// Emphasis variant of the main button.
    #[must_use]
    pub fn variant(mut self, v: ButtonVariant) -> Self {
        self.variant = v;
        self
    }
    /// Ignore the pointer.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// Draw the toggle as open (the list shown).
    #[must_use]
    pub fn open(mut self, on: bool) -> Self {
        self.open = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let (variant, open) = (self.variant, self.open);
        let o: Vec<&str> = self.items.iter().map(String::as_str).collect();
        let mut later = Later::default();
        later.then(move |e| {
            let kids: Vec<Entity> = e
                .get::<Children>()
                .map(|c| c.iter().collect())
                .unwrap_or_default();
            e.world_scope(|w| {
                if let Some(first) = kids.first() {
                    if let Some(mut b) = w.get_mut::<widgets::UiButton>(*first) {
                        b.variant = variant;
                    }
                }
                for k in &kids {
                    if let Some(mut d) = w.get_mut::<UiDisclosure>(*k) {
                        d.open = open;
                    }
                    if open && w.get::<DisclosureBody>(*k).is_some() {
                        if let Some(mut n) = w.get_mut::<Node>(*k) {
                            n.display = Display::Flex;
                        }
                    }
                }
            });
        });
        (
            crate::overlay::split_button(self.label, &o),
            crate::disabled::UiDisabled(self.disabled),
            later.into_deferred(),
        )
    }
}

// ------------------------------------------------------------------ select

/// A closed field that opens a list of options and shows the chosen one.
pub struct Select {
    options: Vec<String>,
    selected: Option<usize>,
    placeholder: String,
    disabled: bool,
    list_height: Option<f32>,
    popup_surface: Option<dodai_core::Surface>,
}

impl Select {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            options: Vec::new(),
            selected: None,
            placeholder: "Select…".into(),
            disabled: false,
            list_height: None,
            popup_surface: None,
        }
    }
    /// The options to offer.
    #[must_use]
    pub fn options<S: Into<String>>(mut self, options: impl IntoIterator<Item = S>) -> Self {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }
    /// The option chosen at first.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = Some(i);
        self
    }
    /// Text shown while nothing is chosen.
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }
    /// Ignore the pointer.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// Let the open list grow to this many times a row (36 px) before it scrolls.
    #[must_use]
    pub fn list_height(mut self, rows: f32) -> Self {
        self.list_height = Some(rows);
        self
    }
    /// Frost and opacity of the open list.
    #[must_use]
    pub fn popup_surface(mut self, s: dodai_core::Surface) -> Self {
        self.popup_surface = Some(s);
        self
    }
    /// The bundle to spawn. Picking an option sends `ControlKind::Select` from the option
    /// (its place in the list is its `UiSelectable`).
    pub fn bundle(self) -> impl Bundle {
        let first = self
            .selected
            .and_then(|i| self.options.get(i).cloned())
            .unwrap_or_else(|| self.placeholder.clone());
        let o: Vec<&str> = self.options.iter().map(String::as_str).collect();
        let (selected, list_height, surface) =
            (self.selected, self.list_height, self.popup_surface);
        let mut later = Later::default();
        later.then(move |e| {
            let kids: Vec<Entity> = e
                .get::<Children>()
                .map(|c| c.iter().collect())
                .unwrap_or_default();
            e.world_scope(|w| {
                for k in kids {
                    if w.get::<DisclosureBody>(k).is_none() {
                        continue;
                    }
                    if let Some(mut g) = w.get_mut::<UiSelectGroup>(k) {
                        g.selected = selected;
                    }
                    if let Some(rows) = list_height {
                        if let Some(mut n) = w.get_mut::<Node>(k) {
                            n.max_height = Val::Px(36.0 * rows);
                            n.overflow = Overflow::scroll_y();
                        }
                        w.entity_mut(k).insert(crate::data::UiScrollArea);
                    }
                    if let Some(over) = surface {
                        w.entity_mut(k).insert(crate::glass::UiGlass {
                            class: Some(dodai_core::SurfaceClass::Panel),
                            over,
                            floating: true,
                        });
                    }
                }
            });
        });
        (
            crate::overlay::dropdown_menu(first, &o),
            UiSelectLabel {
                options: self.options,
                placeholder: self.placeholder,
            },
            crate::disabled::UiDisabled(self.disabled),
            later.into_deferred(),
        )
    }
}

impl Default for Select {
    fn default() -> Self {
        Self::new()
    }
}

/// What a [`Select`] writes in its closed field.
#[derive(Component, Debug, Clone)]
pub struct UiSelectLabel {
    pub(crate) options: Vec<String>,
    pub(crate) placeholder: String,
}

/// Shows the chosen option in the closed field of every [`Select`].
pub(crate) fn select_labels(
    roots: Query<(&UiSelectLabel, &Children)>,
    groups: Query<&UiSelectGroup, Changed<UiSelectGroup>>,
    headers: Query<&Children, With<UiDisclosure>>,
    mut texts: Query<&mut widgets::UiText>,
) {
    for (label, kids) in &roots {
        let Some(chosen) = kids.iter().find_map(|k| groups.get(k).ok()) else {
            continue;
        };
        let shown = chosen
            .selected
            .and_then(|i| label.options.get(i))
            .unwrap_or(&label.placeholder);
        for k in kids.iter() {
            let Ok(inside) = headers.get(k) else { continue };
            for i in inside.iter() {
                if let Ok(mut t) = texts.get_mut(i) {
                    if &t.raw != shown {
                        t.raw = shown.clone();
                    }
                }
            }
        }
    }
}

// ------------------------------------------------------------------ popover

type Part = Box<dyn FnOnce(&mut Spawner) + Send + Sync>;

/// A panel that a trigger opens and closes.
pub struct Popover {
    trigger: Option<Part>,
    content: Option<Part>,
    placement: PopoverPlacement,
    width: Option<f32>,
    close_on_click: bool,
    bare: bool,
}

impl Popover {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            trigger: None,
            content: None,
            placement: PopoverPlacement::Below,
            width: None,
            close_on_click: false,
            bare: false,
        }
    }
    /// The element that toggles the popover.
    #[must_use]
    pub fn trigger(mut self, trigger: impl Bundle) -> Self {
        self.trigger = Some(Box::new(move |c: &mut Spawner| {
            c.spawn(trigger);
        }));
        self
    }
    /// What the popover shows.
    #[must_use]
    pub fn content(mut self, content: impl Bundle) -> Self {
        self.content = Some(Box::new(move |c: &mut Spawner| {
            c.spawn(content);
        }));
        self
    }
    /// Where the panel sits relative to its trigger.
    #[must_use]
    pub fn placement(mut self, p: PopoverPlacement) -> Self {
        self.placement = p;
        self
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// Close after any click inside the content (menus).
    #[must_use]
    pub fn close_on_click(mut self, on: bool) -> Self {
        self.close_on_click = on;
        self
    }
    /// No frame or padding: the content already is a popup.
    #[must_use]
    pub fn bare(mut self, on: bool) -> Self {
        self.bare = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let (placement, width, close, bare) =
            (self.placement, self.width, self.close_on_click, self.bare);
        let (trigger, content) = (self.trigger, self.content);
        (
            Node {
                align_self: AlignSelf::FlexStart,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Children::spawn(SpawnWith(move |c: &mut Spawner| {
                let mut t = c.spawn((
                    UiDisclosure { open: false },
                    ControlPointer::default(),
                    Node::default(),
                ));
                if let Some(trigger) = trigger {
                    t.with_children(|t| trigger(t));
                }
                let mut body = c.spawn((DisclosureBody, placed(placement, width), ZIndex(50)));
                if !bare {
                    body.insert((
                        kit(Kit::Popup),
                        Node {
                            padding: UiRect::all(Val::Px(12.0)),
                            ..placed(placement, width)
                        },
                    ));
                }
                if close {
                    body.insert(UiCloseOnClick);
                }
                if let Some(content) = content {
                    body.with_children(|b| content(b));
                }
            })),
        )
    }
}

impl Default for Popover {
    fn default() -> Self {
        Self::new()
    }
}

/// The node of a popup body placed on `side` of its trigger, hidden until opened.
fn placed(side: PopoverPlacement, width: Option<f32>) -> Node {
    let mut n = Node {
        position_type: PositionType::Absolute,
        display: Display::None,
        flex_direction: FlexDirection::Column,
        width: width.map_or(Val::Auto, Val::Px),
        ..default()
    };
    match side {
        PopoverPlacement::Below => {
            n.top = Val::Percent(100.0);
            n.left = Val::Px(0.0);
            n.margin.top = Val::Px(6.0);
        }
        PopoverPlacement::Above => {
            n.bottom = Val::Percent(100.0);
            n.left = Val::Px(0.0);
            n.margin.bottom = Val::Px(6.0);
        }
        PopoverPlacement::Right => {
            n.left = Val::Percent(100.0);
            n.top = Val::Px(0.0);
            n.margin.left = Val::Px(6.0);
        }
        PopoverPlacement::Left => {
            n.right = Val::Percent(100.0);
            n.top = Val::Px(0.0);
            n.margin.right = Val::Px(6.0);
        }
    }
    n
}

/// A popover body that closes when something inside it is clicked.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct UiCloseOnClick;

/// Closes the popover a click landed in.
pub(crate) fn close_on_click(
    messages: Res<Messages<widgets::ControlEvent>>,
    mut cursor: Local<bevy::ecs::message::MessageCursor<widgets::ControlEvent>>,
    parents: Query<&ChildOf>,
    bodies: Query<(), With<UiCloseOnClick>>,
    mut nodes: Query<&mut Node>,
    kids: Query<&Children>,
    mut headers: Query<&mut UiDisclosure>,
) {
    for ev in cursor.read(&messages) {
        if ev.kind != widgets::ControlKind::Click {
            continue;
        }
        let mut at = ev.entity;
        for _ in 0..8 {
            if bodies.contains(at) {
                if let Ok(mut n) = nodes.get_mut(at) {
                    n.display = Display::None;
                }
                if let Ok(p) = parents.get(at) {
                    if let Ok(sibs) = kids.get(p.parent()) {
                        for s in sibs.iter() {
                            if let Ok(mut h) = headers.get_mut(s) {
                                h.open = false;
                            }
                        }
                    }
                }
                break;
            }
            match parents.get(at) {
                Ok(p) => at = p.parent(),
                Err(_) => break,
            }
        }
    }
}

/// A trigger that shows a card while hovered.
pub struct HoverCard {
    trigger: String,
    title: String,
    content: String,
    placement: PopoverPlacement,
    width: Option<f32>,
}

impl HoverCard {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            trigger: String::new(),
            title: String::new(),
            content: String::new(),
            placement: PopoverPlacement::Below,
            width: None,
        }
    }
    /// Text of the trigger.
    #[must_use]
    pub fn trigger(mut self, trigger: impl Into<String>) -> Self {
        self.trigger = trigger.into();
        self
    }
    /// Title of the card.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }
    /// Body of the card.
    #[must_use]
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = content.into();
        self
    }
    /// Where the card sits relative to its trigger.
    #[must_use]
    pub fn placement(mut self, p: PopoverPlacement) -> Self {
        self.placement = p;
        self
    }
    /// Width of the card in px.
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let (placement, width) = (self.placement, self.width);
        (
            crate::overlay::hover_card(self.trigger, self.title, self.content),
            crate::deferred::Deferred::new(move |e| {
                let kids: Vec<Entity> = e
                    .get::<Children>()
                    .map(|c| c.iter().collect())
                    .unwrap_or_default();
                e.world_scope(|w| {
                    for k in kids {
                        if w.get::<DisclosureBody>(k).is_none() {
                            continue;
                        }
                        if let Some(mut n) = w.get_mut::<Node>(k) {
                            let p = placed(placement, width);
                            n.top = p.top;
                            n.bottom = p.bottom;
                            n.left = p.left;
                            n.right = p.right;
                            n.margin = p.margin;
                            if width.is_some() {
                                n.width = p.width;
                            }
                        }
                    }
                });
            }),
        )
    }
}

impl Default for HoverCard {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labelled(app: &mut App, select: Entity) -> String {
        let header = app
            .world()
            .get::<Children>(select)
            .unwrap()
            .iter()
            .find(|k| app.world().get::<UiDisclosure>(*k).is_some())
            .unwrap();
        let text = app.world().get::<Children>(header).unwrap()[0];
        app.world()
            .get::<widgets::UiText>(text)
            .unwrap()
            .raw
            .clone()
    }

    #[test]
    fn a_select_shows_its_placeholder_then_the_chosen_option() {
        let mut app = crate::testing::component_app();
        app.add_systems(
            Update,
            (crate::deferred::run_deferred, select_labels).chain(),
        );
        let s = app
            .world_mut()
            .spawn(
                Select::new()
                    .options(["a", "b"])
                    .placeholder("pick")
                    .bundle(),
            )
            .id();
        app.update();
        app.update();
        assert_eq!(labelled(&mut app, s), "pick");
        let list = app
            .world()
            .get::<Children>(s)
            .unwrap()
            .iter()
            .find(|k| app.world().get::<UiSelectGroup>(*k).is_some())
            .unwrap();
        app.world_mut()
            .get_mut::<UiSelectGroup>(list)
            .unwrap()
            .selected = Some(1);
        app.update();
        assert_eq!(labelled(&mut app, s), "b");
    }

    #[test]
    fn a_popover_starts_closed_and_clicking_inside_closes_it() {
        let mut app = crate::testing::component_app();
        app.add_systems(Update, close_on_click);
        let p = app
            .world_mut()
            .spawn(
                Popover::new()
                    .placement(PopoverPlacement::Above)
                    .close_on_click(true)
                    .bundle(),
            )
            .id();
        app.update();
        let body = app
            .world()
            .get::<Children>(p)
            .unwrap()
            .iter()
            .find(|k| app.world().get::<DisclosureBody>(*k).is_some())
            .unwrap();
        assert_eq!(
            app.world().get::<Node>(body).unwrap().display,
            Display::None
        );
        app.world_mut().get_mut::<Node>(body).unwrap().display = Display::Flex;
        app.world_mut().write_message(widgets::ControlEvent {
            entity: body,
            kind: widgets::ControlKind::Click,
        });
        app.update();
        assert_eq!(
            app.world().get::<Node>(body).unwrap().display,
            Display::None
        );
    }
}

#[cfg(test)]
mod submenu_tests {
    use super::*;
    use crate::testing::component_app;
    use crate::widgets::{ControlEvent, ControlKind, ControlPointer};

    fn menu_app() -> (App, Entity, Entity, Vec<Entity>) {
        let mut app = component_app();
        app.add_systems(Update, (submenu_visibility, submenu_select));
        let menu = app
            .world_mut()
            .spawn(
                Menu::new()
                    .items([
                        MenuItem::new("Plain"),
                        MenuItem::new("More").submenu(["One", "Two"]),
                    ])
                    .bundle(),
            )
            .id();
        for _ in 0..3 {
            app.update();
        }
        let rows: Vec<Entity> = app.world().get::<Children>(menu).unwrap().iter().collect();
        let row = rows[1];
        let panel = app
            .world()
            .get::<Children>(row)
            .unwrap()
            .iter()
            .find(|k| app.world().get::<UiSubmenu>(*k).is_some())
            .unwrap();
        let subs: Vec<Entity> = app.world().get::<Children>(panel).unwrap().iter().collect();
        (app, menu, panel, subs)
    }

    #[test]
    fn a_plain_row_has_no_submenu_and_a_nested_one_opens_on_hover() {
        let (mut app, menu, panel, _) = menu_app();
        let rows: Vec<Entity> = app.world().get::<Children>(menu).unwrap().iter().collect();
        assert!(app
            .world()
            .get::<Children>(rows[0])
            .is_none_or(|k| k.iter().all(|e| app.world().get::<UiSubmenu>(e).is_none())));
        let shown = |app: &App| app.world().get::<Node>(panel).unwrap().display;
        assert_eq!(shown(&app), Display::None);
        app.world_mut()
            .entity_mut(rows[1])
            .insert(ControlPointer::Hovered);
        app.update();
        assert_eq!(shown(&app), Display::Flex);
        app.world_mut()
            .entity_mut(rows[1])
            .insert(ControlPointer::None);
        app.update();
        assert_eq!(shown(&app), Display::None);
    }

    #[test]
    fn choosing_a_nested_item_sends_the_row_and_the_item() {
        let (mut app, menu, _, subs) = menu_app();
        app.world_mut()
            .entity_mut(subs[1])
            .insert(ControlPointer::Pressed);
        app.update();
        let sent = app.world().resource::<Messages<ControlEvent>>();
        assert!(sent
            .iter_current_update_messages()
            .any(|m| m.entity == menu && m.kind == ControlKind::SelectSub(1, 1)));
    }
}
