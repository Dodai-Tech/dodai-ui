//! Navigation and overlay builders with their spec properties (see `docs/NAMING.md`).

use bevy::ecs::spawn::SpawnWith;
use bevy::prelude::*;
use dodai_core::{ButtonVariant, CardVariant, SheetEdge, Tone};
use dodai_icons::IconId;

use crate::deferred::Later;
use crate::interact::{UiSelectGroup, UiSelectable};
use crate::kit::{kit, Kit};
use crate::parts::{glyph, Glyph};
use crate::widgets::{self, heading, text, TextRole};

type Spawner<'a> = ChildSpawner<'a>;

// ------------------------------------------------------------------ navigation item

/// One destination of a rail or drawer.
#[derive(Clone)]
pub struct NavigationItem {
    label: String,
    selected: bool,
    depth: usize,
    expanded: Option<bool>,
    icon: Option<IconId>,
    badge: Option<String>,
    chevron: bool,
}

impl NavigationItem {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            selected: false,
            depth: 0,
            expanded: None,
            icon: None,
            badge: None,
            chevron: true,
        }
    }
    /// The active destination.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// Nest the row this many levels deep: indented.
    #[must_use]
    pub fn depth(mut self, levels: usize) -> Self {
        self.depth = levels;
        self
    }
    /// Make the row a branch of a tree: a chevron at the end points down while open and right
    /// while closed. The app owns the state.
    #[must_use]
    pub fn expanded(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }
    /// Whether a branch (see [`expanded`](Self::expanded)) shows its chevron; on by default.
    #[must_use]
    pub fn chevron(mut self, shown: bool) -> Self {
        self.chevron = shown;
        self
    }
    /// Leading icon.
    #[must_use]
    pub fn icon(mut self, icon: IconId) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Count or short text at the end of the row.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        if let Some(icon) = self.icon {
            later.child_at(0, widgets::icon_sm(icon));
        }
        if let Some(badge) = self.badge {
            later.child(text(badge, TextRole::ControlSmall));
        }
        if let Some(open) = self.expanded.filter(|_| self.chevron) {
            later.child(glyph(
                if open {
                    Glyph::ChevronDown
                } else {
                    Glyph::ChevronRight
                },
                16,
            ));
        }
        let depth = self.depth;
        later.node(move |n| n.margin.left = Val::Px(16.0 * depth as f32));
        (
            crate::nav::navigation_item(self.label, self.selected),
            later.into_deferred(),
        )
    }
}

impl From<&str> for NavigationItem {
    fn from(label: &str) -> Self {
        Self::new(label)
    }
}

impl From<String> for NavigationItem {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}

/// An entry of a drawer.
enum Entry {
    Item(NavigationItem),
    Headline(String),
    Divider,
}

fn entries(list: Vec<Entry>, selected: usize) -> impl Bundle {
    Children::spawn(SpawnWith(move |c: &mut Spawner| {
        let mut index = 0;
        for e in list {
            match e {
                Entry::Item(mut item) => {
                    item.selected = item.selected || index == selected;
                    c.spawn((item.bundle(), UiSelectable(index)));
                    index += 1;
                }
                Entry::Headline(h) => {
                    c.spawn(text(h, TextRole::Caption));
                }
                Entry::Divider => {
                    c.spawn(widgets::divider());
                }
            }
        }
    }))
}

// ------------------------------------------------------------------ rail and drawers

/// Destinations along the side.
pub struct NavigationRail {
    items: Vec<NavigationItem>,
    selected: usize,
    later: Later,
}

impl NavigationRail {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            selected: 0,
            later: Later::default(),
        }
    }
    /// One destination.
    #[must_use]
    pub fn item(mut self, item: impl Into<NavigationItem>) -> Self {
        self.items.push(item.into());
        self
    }
    /// Index of the active destination.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// Something above the destinations (a menu button, a FAB).
    #[must_use]
    pub fn header(mut self, header: impl Bundle) -> Self {
        self.later.child_at(0, header);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let list = self.items.into_iter().map(Entry::Item).collect();
        (
            kit(Kit::Card(CardVariant::Filled)),
            crate::nav::NavLayout::Rail,
            UiSelectGroup {
                selected: Some(self.selected),
            },
            Node {
                flex_direction: FlexDirection::Column,
                ..default()
            },
            entries(list, self.selected),
            self.later.into_deferred(),
        )
    }
}

impl Default for NavigationRail {
    fn default() -> Self {
        Self::new()
    }
}

/// A list of destinations with section headlines.
pub struct NavigationDrawer {
    entries: Vec<Entry>,
    selected: usize,
    width: Option<f32>,
    max_width: Option<f32>,
    modal: bool,
    title: String,
}

impl NavigationDrawer {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            selected: 0,
            width: None,
            max_width: None,
            modal: false,
            title: String::new(),
        }
    }
    /// A section headline above the items that follow.
    #[must_use]
    pub fn headline(mut self, headline: impl Into<String>) -> Self {
        self.entries.push(Entry::Headline(headline.into()));
        self
    }
    /// One destination.
    #[must_use]
    pub fn item(mut self, item: impl Into<NavigationItem>) -> Self {
        self.entries.push(Entry::Item(item.into()));
        self
    }
    /// A rule between groups.
    #[must_use]
    pub fn divider(mut self, on: bool) -> Self {
        if on {
            self.entries.push(Entry::Divider);
        }
        self
    }
    /// Index of the active destination.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// Width cap in px (the drawer fills its parent up to it).
    #[must_use]
    pub fn max_width(mut self, px: f32) -> Self {
        self.max_width = Some(px);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let _ = (&self.modal, &self.title);
        (
            kit(Kit::Card(CardVariant::Filled)),
            crate::nav::NavLayout::Drawer,
            UiSelectGroup {
                selected: Some(self.selected),
            },
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                width: self.width.map_or(Val::Auto, Val::Px),
                max_width: self.max_width.map_or(Val::Auto, Val::Px),
                ..default()
            },
            entries(self.entries, self.selected),
        )
    }
}

impl Default for NavigationDrawer {
    fn default() -> Self {
        Self::new()
    }
}

/// A navigation drawer over the page; add a scrim yourself behind it.
pub struct ModalDrawer {
    items: Vec<NavigationItem>,
    headline: String,
    selected: usize,
}

impl ModalDrawer {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            headline: String::new(),
            selected: 0,
        }
    }
    /// The destinations.
    #[must_use]
    pub fn items<I: Into<NavigationItem>>(mut self, items: impl IntoIterator<Item = I>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// Title above the destinations.
    #[must_use]
    pub fn headline(mut self, headline: impl Into<String>) -> Self {
        self.headline = headline.into();
        self
    }
    /// Index of the active destination.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// The bundle to spawn. Escape sends `ControlKind::Dismiss` and closes it.
    pub fn bundle(self) -> impl Bundle {
        let mut list = vec![];
        if !self.headline.is_empty() {
            list.push(Entry::Headline(self.headline));
        }
        list.extend(self.items.into_iter().map(Entry::Item));
        (
            kit(Kit::Popup),
            crate::nav::NavLayout::Drawer,
            UiSelectGroup {
                selected: Some(self.selected),
            },
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                ..default()
            },
            ZIndex(100),
            entries(list, self.selected),
            crate::disabled::UiDismiss,
        )
    }
}

impl Default for ModalDrawer {
    fn default() -> Self {
        Self::new()
    }
}

// ------------------------------------------------------------------ bars

/// A title bar.
pub struct TopAppBar {
    title: String,
    leading: Option<String>,
    size: dodai_core::AppBarSize,
    scrolled: bool,
    collapse: f32,
}

impl TopAppBar {
    /// A new one. Content: title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            leading: None,
            size: dodai_core::AppBarSize::Small,
            scrolled: false,
            collapse: 0.0,
        }
    }
    /// Text of the leading control (the menu icon when unset).
    #[must_use]
    pub fn leading(mut self, text: impl Into<String>) -> Self {
        self.leading = Some(text.into());
        self
    }
    /// Size step: centre-aligned, small, or medium and large with the title below the icons.
    #[must_use]
    pub fn size(mut self, size: dodai_core::AppBarSize) -> Self {
        self.size = size;
        self
    }
    /// Content is scrolled beneath the bar: a tonal container.
    #[must_use]
    pub fn scrolled(mut self, on: bool) -> Self {
        self.scrolled = on;
        self
    }
    /// Collapse progress of a medium or large bar, `0.0` expanded to `1.0` one row.
    #[must_use]
    pub fn collapse(mut self, progress: f32) -> Self {
        self.collapse = progress.clamp(0.0, 1.0);
        self
    }
    /// The bundle to spawn; add actions as children.
    pub fn bundle(self) -> impl Bundle {
        use dodai_core::AppBarSize as S;
        let stacked = matches!(self.size, S::Medium | S::Large);
        let full = match self.size {
            S::Medium => 112.0,
            S::Large => 152.0,
            _ => 64.0,
        };
        let height = full + (64.0 - full) * self.collapse;
        let (title, leading, size) = (self.title, self.leading, self.size);
        (
            if self.scrolled {
                kit(Kit::Card(CardVariant::Filled))
            } else {
                kit(Kit::Toolbar {
                    floating: false,
                    vibrant: false,
                })
            },
            Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(12.0),
                min_height: Val::Px(height),
                flex_direction: if stacked {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                justify_content: if stacked {
                    JustifyContent::SpaceBetween
                } else {
                    JustifyContent::FlexStart
                },
                align_items: if stacked {
                    AlignItems::FlexStart
                } else {
                    AlignItems::Center
                },
                ..default()
            },
            Children::spawn(SpawnWith(move |c: &mut Spawner| {
                match leading {
                    Some(t) => c.spawn(text(t, TextRole::Control)),
                    None => c.spawn(glyph(Glyph::Menu, 20)),
                };
                c.spawn((
                    text(title, TextRole::Heading),
                    Node {
                        flex_grow: 1.0,
                        justify_content: if size == S::CenterAligned {
                            JustifyContent::Center
                        } else {
                            JustifyContent::FlexStart
                        },
                        ..default()
                    },
                ));
            })),
        )
    }
}

/// A bar of actions at the bottom edge.
pub struct BottomAppBar {
    later: Later,
}

impl BottomAppBar {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            later: Later::default(),
        }
    }
    /// Something pinned to the end (a FAB).
    #[must_use]
    pub fn trailing(mut self, trailing: impl Bundle) -> Self {
        self.later.child(trailing);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (crate::nav::bottom_app_bar(), self.later.into_deferred())
    }
}

impl Default for BottomAppBar {
    fn default() -> Self {
        Self::new()
    }
}

/// One action of a [`Toolbar`]: an icon button with a tooltip.
/// Names a [`Toolbar`] button, so a handler reading the click can tell which action it was
/// (set with [`ToolbarItem::id`]; empty for an unnamed item).
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct UiToolbarId(pub String);

/// On a [`Toolbar`]: the id of the one item shown pressed in (a tool palette's active tool).
/// Change it at runtime and the items follow; the rail is not rebuilt. `None` clears all.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct UiToolbarSelected(pub Option<String>);

/// Makes the items of a toolbar whose [`UiToolbarSelected`] changed match it.
pub(crate) fn sync_toolbar_selection(
    bars: Query<(&UiToolbarSelected, &Children), Changed<UiToolbarSelected>>,
    mut items: Query<(&UiToolbarId, &mut crate::widgets::UiButton)>,
) {
    for (sel, kids) in &bars {
        for k in kids.iter() {
            let Ok((id, mut b)) = items.get_mut(k) else {
                continue;
            };
            let on = sel.0.as_deref().is_some_and(|s| s == id.0);
            let v = if on {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            };
            if b.variant != v {
                b.variant = v;
            }
        }
    }
}

pub struct ToolbarItem {
    icon: IconId,
    tooltip: String,
    selected: bool,
    disabled: bool,
    id: Option<String>,
}

impl ToolbarItem {
    /// An icon button; `tooltip` is what hovering it says (label and shortcut).
    pub fn new(icon: IconId, tooltip: impl Into<String>) -> Self {
        Self {
            icon,
            tooltip: tooltip.into(),
            selected: false,
            disabled: false,
            id: None,
        }
    }
    /// Names the button: it carries a [`UiToolbarId`] a click handler can read.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
    /// Shown pressed in, for a tool that is on (a toggle).
    #[must_use]
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    /// Ignore input and use the disabled tokens.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// The bundle to spawn: a square ghost button (a toggled-on one is filled), as tall as the
    /// design's controls.
    pub fn bundle(self) -> impl Bundle {
        let variant = if self.selected {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Ghost
        };
        (
            widgets::ButtonSpec::new("", variant)
                .icon(self.icon)
                .square(true)
                .disabled(self.disabled)
                .bundle(),
            widgets::UiTooltip(self.tooltip),
            UiToolbarId(self.id.unwrap_or_default()),
        )
    }
}

/// A row of actions. Add icon buttons with [`item`](Self::item) and rules between groups with
/// [`divider`](Self::divider): the bar is as tall as its buttons plus a little air, so a hovered
/// button's highlight and its tooltip always stay inside it.
pub struct Toolbar {
    floating: bool,
    vibrant: bool,
    docked: bool,
    vertical: bool,
    selected: Option<String>,
    later: Later,
}

impl Toolbar {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            floating: false,
            vibrant: false,
            docked: false,
            vertical: false,
            selected: None,
            later: Later::default(),
        }
    }
    /// Stack the items top to bottom (a tool rail down a window edge). Rules between groups
    /// turn horizontal.
    #[must_use]
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }
    /// The item with this id is pressed in and the rest are not; change the bar's
    /// [`UiToolbarSelected`] later to move it.
    #[must_use]
    pub fn selected_id(mut self, id: impl Into<String>) -> Self {
        self.selected = Some(id.into());
        self
    }
    /// A lifted pill that hugs its content, not the docked full-width bar.
    #[must_use]
    pub fn floating(mut self, floating: bool) -> Self {
        self.floating = floating;
        self
    }
    /// The vibrant colours (primary container).
    #[must_use]
    pub fn vibrant(mut self, vibrant: bool) -> Self {
        self.vibrant = vibrant;
        self
    }
    /// Fastened to a window edge: square corners whatever the design's radius, so no cut-outs
    /// show at the window's corners.
    #[must_use]
    pub fn docked(mut self, docked: bool) -> Self {
        self.docked = docked;
        self
    }
    /// An icon button with a tooltip.
    #[must_use]
    pub fn item(mut self, item: ToolbarItem) -> Self {
        self.later.child(item.bundle());
        self
    }
    /// Like [`item`](Self::item) for a whole list.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = ToolbarItem>) -> Self {
        for i in items {
            self.later.child(i.bundle());
        }
        self
    }
    /// A thin rule between groups of buttons.
    #[must_use]
    pub fn divider(mut self) -> Self {
        let vertical = self.vertical;
        self.later.child((
            widgets::UiDivider {
                vertical: !vertical,
            },
            BackgroundColor::default(),
            if vertical {
                Node {
                    width: Val::Px(20.0),
                    height: Val::Px(1.0),
                    margin: UiRect::vertical(Val::Px(6.0)),
                    ..default()
                }
            } else {
                Node {
                    width: Val::Px(1.0),
                    height: Val::Px(20.0),
                    margin: UiRect::horizontal(Val::Px(6.0)),
                    ..default()
                }
            },
        ));
        self
    }
    /// Something pinned to the right end (a FAB).
    #[must_use]
    pub fn trailing(mut self, trailing: impl Bundle) -> Self {
        self.later.child((
            Node {
                margin: UiRect::left(Val::Auto),
                ..default()
            },
            children![trailing],
        ));
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let docked = self.docked;
        let vertical = self.vertical;
        let selected = self.selected;
        let mut later = self.later;
        later.then(move |e| {
            if let Some(mut n) = e.get_mut::<Node>() {
                n.align_items = AlignItems::Center;
                if vertical {
                    n.flex_direction = FlexDirection::Column;
                    n.align_self = AlignSelf::FlexStart;
                    n.padding = UiRect::axes(Val::Px(2.0), Val::Px(8.0));
                    n.row_gap = Val::Px(2.0);
                } else {
                    n.padding = UiRect::axes(Val::Px(8.0), Val::Px(2.0));
                    n.column_gap = Val::Px(2.0);
                }
            }
            if let Some(id) = selected {
                e.insert(UiToolbarSelected(Some(id)));
            }
            if docked {
                e.insert(crate::surface::SurfaceShape {
                    radii: Some([0.0; 4]),
                    ..default()
                });
            }
        });
        (
            crate::components::toolbar(self.floating, self.vibrant),
            later.into_deferred(),
        )
    }
}

impl Default for Toolbar {
    fn default() -> Self {
        Self::new()
    }
}

// ------------------------------------------------------------------ sheets

/// A sheet rising from the bottom edge.
pub struct BottomSheet {
    title: Option<String>,
    height: Option<f32>,
}

impl BottomSheet {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            title: None,
            height: None,
        }
    }
    /// Title text under the handle.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
    /// Height in px.
    #[must_use]
    pub fn height(mut self, px: f32) -> Self {
        self.height = Some(px);
        self
    }
    /// The bundle to spawn. Escape sends `ControlKind::Dismiss` and closes it.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        if let Some(t) = self.title {
            later.child(heading(t));
        }
        if let Some(h) = self.height {
            later.node(move |n| n.height = Val::Px(h));
        }
        (
            crate::nav::bottom_sheet(),
            crate::disabled::UiDismiss,
            later.into_deferred(),
        )
    }
}

impl Default for BottomSheet {
    fn default() -> Self {
        Self::new()
    }
}

/// A sheet at the side.
pub struct SideSheet {
    title: String,
    edge: SheetEdge,
    width: f32,
    modal: bool,
}

impl SideSheet {
    /// A new one. Content: title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            edge: SheetEdge::Right,
            width: 320.0,
            modal: true,
        }
    }
    /// The screen edge it sits on.
    #[must_use]
    pub fn edge(mut self, edge: SheetEdge) -> Self {
        self.edge = edge;
        self
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = px;
        self
    }
    /// A modal sheet dims the page behind it; a non-modal one does not.
    #[must_use]
    pub fn modal(mut self, on: bool) -> Self {
        self.modal = on;
        self
    }
    /// The bundle to spawn: a full-window layer holding the sheet. Escape sends
    /// `ControlKind::Dismiss` and closes it.
    pub fn bundle(self) -> impl Bundle {
        let (modal, width) = (self.modal, self.width);
        let sheet = crate::nav::side_sheet(self.title);
        (
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: if self.edge == SheetEdge::Left {
                    JustifyContent::FlexStart
                } else {
                    JustifyContent::FlexEnd
                },
                ..default()
            },
            BackgroundColor(if modal {
                Color::srgba(0.0, 0.0, 0.0, 0.4)
            } else {
                Color::NONE
            }),
            if modal {
                Pickable::default()
            } else {
                Pickable::IGNORE
            },
            ZIndex(100),
            crate::disabled::UiDismiss,
            children![(
                sheet,
                Node {
                    width: Val::Px(width),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    align_items: AlignItems::Stretch,
                    ..default()
                },
                Pickable::default(),
            )],
        )
    }
}

// ------------------------------------------------------------------ messages

/// A full-width message in a tone.
pub struct Banner {
    tone: Tone,
    message: String,
    dismissible: bool,
    action: Option<String>,
}

impl Banner {
    /// A banner of `tone`.
    pub fn new(tone: Tone) -> Self {
        Self {
            tone,
            message: String::new(),
            dismissible: false,
            action: None,
        }
    }
    /// Message text.
    #[must_use]
    pub fn message(mut self, m: impl Into<String>) -> Self {
        self.message = m.into();
        self
    }
    /// A text button on the right (e.g. "Undo"); it reports `Click`.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.action = Some(label.into());
        self
    }
    /// Show a close button; pressing it sends `Dismiss` and despawns the banner.
    #[must_use]
    pub fn dismissible(mut self, on: bool) -> Self {
        self.dismissible = on;
        self
    }
    /// Spawn it.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> bevy::ecs::system::EntityCommands<'a> {
        let mut e = commands.spawn(crate::components::banner(self.tone, self.message));
        let id = e.id();
        if self.dismissible || self.action.is_some() {
            e.queue(|mut w: EntityWorldMut| {
                if let Some(mut n) = w.get_mut::<Node>() {
                    n.justify_content = JustifyContent::SpaceBetween;
                    n.align_items = AlignItems::Center;
                }
            });
        }
        e.with_children(|c| {
            if let Some(a) = self.action {
                c.spawn(widgets::button(a, ButtonVariant::Ghost));
            }
            if self.dismissible {
                c.spawn((
                    widgets::ButtonSpec::new("", ButtonVariant::Ghost)
                        .icon(IconId::Close)
                        .size(dodai_core::ControlSize::Small)
                        .bundle(),
                    crate::disabled::UiDismissButton(id),
                    // The button is taller than the banner's text; let it overhang the padding.
                    {
                        let mut l = Later::default();
                        l.node(|n| n.margin = UiRect::vertical(Val::Px(-17.0)));
                        l.into_deferred()
                    },
                ));
            }
        });
        e
    }
}

/// A brief message at the screen edge.
pub struct Snackbar {
    message: String,
    action: Option<String>,
}

impl Snackbar {
    /// A snackbar reading `message`.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            action: None,
        }
    }
    /// A text button after the message (e.g. "Undo"); it reports `Click`.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.action = Some(label.into());
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        if let Some(a) = self.action {
            later.child(widgets::button(a, ButtonVariant::Ghost));
        }
        (
            crate::components::snackbar(self.message),
            later.into_deferred(),
        )
    }
}

/// A card asking for a decision.
pub struct DialogCard {
    title: String,
    message: String,
    icon: Option<IconId>,
    actions: Vec<String>,
    width: Option<f32>,
}

impl DialogCard {
    /// A new one. Content: title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            message: String::new(),
            icon: None,
            actions: Vec::new(),
            width: None,
        }
    }
    /// Body text.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }
    /// A secondary-coloured icon above the title.
    #[must_use]
    pub fn icon(mut self, icon: IconId) -> Self {
        self.icon = Some(icon);
        self
    }
    /// A footer button, left to right; the last is the primary one.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.actions.push(label.into());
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
        let mut later = Later::default();
        if let Some(icon) = self.icon {
            later.child_at(
                0,
                (
                    widgets::icon_std(icon),
                    Node {
                        align_self: AlignSelf::Center,
                        ..default()
                    },
                ),
            );
        }
        if let Some(w) = self.width {
            later.node(move |n| {
                n.width = Val::Px(w);
                n.min_width = Val::Px(w);
                n.max_width = Val::Px(w);
            });
        }
        let labels: Vec<&str> = self.actions.iter().map(String::as_str).collect();
        (
            crate::overlay::dialog_card(self.title, self.message, &labels),
            later.into_deferred(),
        )
    }
}

/// A dialog that fills the window.
pub struct FullScreenDialog {
    title: String,
    action: String,
}

impl FullScreenDialog {
    /// A new one. Content: title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            action: "Save".into(),
        }
    }
    /// Label of the header action button (default "Save").
    #[must_use]
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.action = label.into();
        self
    }
    /// The bundle to spawn. Escape sends `ControlKind::Dismiss` and closes it.
    pub fn bundle(self) -> impl Bundle {
        let label = self.action;
        let mut later = Later::default();
        later.then(move |e| {
            // The header row's button reads `label`.
            let Some(first) = e.get::<Children>().and_then(|c| c.first().copied()) else {
                return;
            };
            let header: Vec<Entity> = e
                .world()
                .get::<Children>(first)
                .map(|c| c.iter().collect())
                .unwrap_or_default();
            e.world_scope(|w| {
                for h in header {
                    let kids: Vec<Entity> = w
                        .get::<Children>(h)
                        .map(|c| c.iter().collect())
                        .unwrap_or_default();
                    for k in kids {
                        if let Some(mut t) = w.get_mut::<widgets::UiText>(k) {
                            if t.raw == "Save" {
                                t.raw = label.clone();
                            }
                        }
                    }
                }
            });
        });
        (
            crate::overlay::full_screen_dialog(self.title),
            crate::disabled::UiDismiss,
            later.into_deferred(),
        )
    }
}

#[cfg(test)]
mod toolbar_tests {
    use super::*;
    use crate::widgets::{UiButton, UiDivider, UiTooltip};

    #[test]
    fn a_vertical_toolbar_stacks_and_moves_its_selection_by_id() {
        let mut app = crate::testing::component_app();
        let bar = app
            .world_mut()
            .spawn(
                Toolbar::new()
                    .vertical(true)
                    .selected_id("line")
                    .items([
                        ToolbarItem::new(IconId::Home, "Select").id("select"),
                        ToolbarItem::new(IconId::Close, "Line").id("line"),
                    ])
                    .divider()
                    .bundle(),
            )
            .id();
        app.update();
        app.update();
        assert_eq!(
            app.world().get::<Node>(bar).unwrap().flex_direction,
            FlexDirection::Column
        );
        let kids: Vec<Entity> = app.world().get::<Children>(bar).unwrap().iter().collect();
        let variant = |app: &App, e: Entity| app.world().get::<UiButton>(e).unwrap().variant;
        assert_eq!(variant(&app, kids[0]), ButtonVariant::Ghost);
        assert_eq!(variant(&app, kids[1]), ButtonVariant::Secondary);
        assert!(!app.world().get::<UiDivider>(kids[2]).unwrap().vertical);
        app.world_mut().get_mut::<UiToolbarSelected>(bar).unwrap().0 = Some("select".into());
        app.update();
        assert_eq!(variant(&app, kids[0]), ButtonVariant::Secondary);
        assert_eq!(variant(&app, kids[1]), ButtonVariant::Ghost);
    }

    #[test]
    fn a_toolbar_spawns_tooltipped_buttons_and_rules_in_order() {
        let mut app = crate::testing::component_app();
        let bar = app
            .world_mut()
            .spawn(
                Toolbar::new()
                    .docked(true)
                    .item(ToolbarItem::new(IconId::Home, "Home view  (H)").id("home"))
                    .item(ToolbarItem::new(IconId::Close, "Close").selected(true))
                    .divider()
                    .item(ToolbarItem::new(IconId::Check, "Done").disabled(true))
                    .bundle(),
            )
            .id();
        app.update();
        let kids: Vec<Entity> = app.world().get::<Children>(bar).unwrap().iter().collect();
        assert_eq!(kids.len(), 4);
        let tip = |e: Entity| app.world().get::<UiTooltip>(e).map(|t| t.0.clone());
        assert_eq!(tip(kids[0]).as_deref(), Some("Home view  (H)"));
        let id = |e: Entity| app.world().get::<UiToolbarId>(e).map(|i| i.0.clone());
        assert_eq!(id(kids[0]).as_deref(), Some("home"));
        assert_eq!(
            id(kids[1]).as_deref(),
            Some(""),
            "an unnamed item has an empty id"
        );
        assert_eq!(tip(kids[1]).as_deref(), Some("Close"));
        assert!(app.world().get::<UiDivider>(kids[2]).is_some());
        assert!(tip(kids[2]).is_none(), "a rule has no tooltip");
        assert_eq!(tip(kids[3]).as_deref(), Some("Done"));
        for k in [kids[0], kids[1], kids[3]] {
            assert!(app.world().get::<UiButton>(k).is_some());
        }
        // A toggle that is on is filled, the others are ghosts.
        let variant = |e: Entity| app.world().get::<UiButton>(e).unwrap().variant;
        assert_eq!(variant(kids[0]), ButtonVariant::Ghost);
        assert_eq!(variant(kids[1]), ButtonVariant::Secondary);
        // Centred with air, no fixed height (so it is as tall as its buttons), docked is square.
        let n = app.world().get::<Node>(bar).unwrap();
        assert_eq!(n.align_items, AlignItems::Center);
        assert_eq!(n.height, Val::Auto, "the bar grows with its buttons");
        assert!(matches!(n.padding.top, Val::Px(p) if p > 0.0));
        let shape = app
            .world()
            .get::<crate::surface::SurfaceShape>(bar)
            .unwrap();
        assert_eq!(shape.radii, Some([0.0; 4]));
    }

    #[test]
    fn an_undocked_toolbar_keeps_the_designs_corners() {
        let mut app = crate::testing::component_app();
        let bar = app.world_mut().spawn(Toolbar::new().bundle()).id();
        app.update();
        assert!(app
            .world()
            .get::<crate::surface::SurfaceShape>(bar)
            .is_none());
    }
}
