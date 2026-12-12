//! Small-component builders with their spec properties: avatar, chip, rating, list rows, the
//! action buttons and the command list (see `docs/NAMING.md`).

use bevy::prelude::*;
use dodai_core::{ButtonVariant, ControlSize, Tone};
use dodai_icons::IconId;

use crate::deferred::Later;
use crate::kit::{kit, Kit, UiKit};
use crate::widgets::{self, text, TextRole};

// ------------------------------------------------------------------ avatar

/// A round avatar with initials.
pub struct Avatar {
    initials: String,
    size: f32,
    tone: Option<Tone>,
    solid: bool,
    status: Option<Tone>,
}

impl Avatar {
    /// An avatar showing `initials`.
    pub fn new(initials: impl Into<String>) -> Self {
        Self {
            initials: initials.into(),
            size: 32.0,
            tone: None,
            solid: false,
            status: None,
        }
    }
    /// Size in px.
    #[must_use]
    pub fn size(mut self, s: f32) -> Self {
        self.size = s;
        self
    }
    /// Colour by status tone instead of the avatar's own fill.
    #[must_use]
    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = Some(t);
        self
    }
    /// Solid fill (with `tone`) instead of an outline.
    #[must_use]
    pub fn solid(mut self, on: bool) -> Self {
        self.solid = on;
        self
    }
    /// A small presence dot at the bottom-right.
    #[must_use]
    pub fn status(mut self, tone: Tone) -> Self {
        self.status = Some(tone);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        if let Some(t) = self.status {
            let d = (self.size * 0.3).max(8.0);
            later.child((
                kit(Kit::Dot(Some(t))),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    width: Val::Px(d),
                    height: Val::Px(d),
                    ..default()
                },
            ));
        }
        (
            crate::components::avatar(self.initials, self.size),
            crate::kit::UiTint {
                tone: self.tone,
                solid: self.solid,
            },
            later.into_deferred(),
        )
    }
}

// ------------------------------------------------------------------ chip

/// A compact choice, filter or tag.
pub struct Chip {
    disabled: bool,
    label: String,
    selected: bool,
    leading: Option<IconId>,
    filter: bool,
    elevated: bool,
    remove: bool,
}

impl Chip {
    /// A chip labelled `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            disabled: false,
            label: label.into(),
            selected: false,
            leading: None,
            filter: false,
            elevated: false,
            remove: false,
        }
    }
    /// Shown selected.
    #[must_use]
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    /// Ignore the pointer and keyboard.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// A leading icon (assist and input chips).
    #[must_use]
    pub fn leading(mut self, icon: IconId) -> Self {
        self.leading = Some(icon);
        self
    }
    /// A filter chip: a check mark replaces the leading icon while selected.
    #[must_use]
    pub fn filter(mut self, on: bool) -> Self {
        self.filter = on;
        self
    }
    /// A tonal container with a shadow instead of an outline.
    #[must_use]
    pub fn elevated(mut self, on: bool) -> Self {
        self.elevated = on;
        self
    }
    /// Show a cross; pressing it sends `ControlKind::Remove` for the chip (the app removes it).
    #[must_use]
    pub fn remove(mut self, on: bool) -> Self {
        self.remove = on;
        self
    }
    /// Spawn it.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> bevy::ecs::system::EntityCommands<'a> {
        let mut e = commands.spawn((
            crate::components::chip(self.label, self.selected),
            crate::disabled::UiDisabled(self.disabled),
        ));
        let id = e.id();
        if self.elevated && !self.selected {
            e.insert(UiKit(Kit::Elevated));
        }
        let icon = if self.filter && self.selected {
            Some(IconId::Check)
        } else if self.filter {
            None
        } else {
            self.leading
        };
        e.with_children(|c| {
            if self.remove {
                c.spawn((
                    crate::form::icon_button(IconId::Close, ButtonVariant::Ghost),
                    crate::disabled::UiRemoveButton(id),
                ));
            }
        });
        if let Some(icon) = icon {
            e.queue(move |mut w: EntityWorldMut| {
                let kid = w.world_scope(|world| world.spawn(widgets::icon_sm(icon)).id());
                w.insert_children(0, &[kid]);
            });
        }
        e.queue(|mut w: EntityWorldMut| {
            if let Some(mut n) = w.get_mut::<Node>() {
                n.align_items = AlignItems::Center;
                n.column_gap = Val::Px(6.0);
            } else {
                w.insert(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    ..default()
                });
            }
        });
        e
    }
}

// ------------------------------------------------------------------ rating

/// A row of stars.
pub struct Rating {
    value: f32,
    max: u8,
    half: bool,
}

impl Rating {
    /// `value` stars of five.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            max: 5,
            half: false,
        }
    }
    /// Allow half stars: the left half of a star is `n - 0.5`, the right half `n`.
    #[must_use]
    pub fn half(mut self, on: bool) -> Self {
        self.half = on;
        self
    }
    /// Number of stars.
    #[must_use]
    pub fn max(mut self, m: u8) -> Self {
        self.max = m;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::form::rating_with(self.value, self.max, self.half)
    }
}

// ------------------------------------------------------------------ list item

type Part = Box<dyn FnOnce(&mut Later) + Send + Sync>;

/// A row of a list.
pub struct ListItem {
    label: String,
    selected: bool,
    collapsed: bool,
    depth: usize,
    corners: Option<dodai_core::Corners>,
    disabled: bool,
    overline: Option<String>,
    supporting: Option<String>,
    trailing: Option<String>,
    badge: Option<Part>,
    leading: Option<Part>,
    icon: Option<IconId>,
}

impl ListItem {
    /// A row reading `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            selected: false,
            collapsed: false,
            depth: 0,
            corners: None,
            disabled: false,
            overline: None,
            supporting: None,
            trailing: None,
            badge: None,
            leading: None,
            icon: None,
        }
    }
    /// The selected row.
    #[must_use]
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    /// Rail form: only the icon, or the label's first letter without one.
    #[must_use]
    pub fn collapsed(mut self, on: bool) -> Self {
        self.collapsed = on;
        self
    }
    /// Nest the row this many levels deep: indented.
    #[must_use]
    pub fn depth(mut self, levels: usize) -> Self {
        self.depth = levels;
        self
    }
    /// Cut (or round) only these corners instead of the design's.
    #[must_use]
    pub fn corners(mut self, c: dodai_core::Corners) -> Self {
        self.corners = Some(c);
        self
    }
    /// Dimmed and not clickable.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// Small text above the headline.
    #[must_use]
    pub fn overline(mut self, t: impl Into<String>) -> Self {
        self.overline = Some(t.into());
        self
    }
    /// Supporting text below the headline.
    #[must_use]
    pub fn supporting(mut self, t: impl Into<String>) -> Self {
        self.supporting = Some(t.into());
        self
    }
    /// Text at the end of the row (a time, a count, a shortcut).
    #[must_use]
    pub fn trailing(mut self, t: impl Into<String>) -> Self {
        self.trailing = Some(t.into());
        self
    }
    /// An element at the row end (a badge).
    #[must_use]
    pub fn badge(mut self, element: impl Bundle) -> Self {
        self.badge = Some(Box::new(move |l: &mut Later| l.child(element)));
        self
    }
    /// An element at the row start (an avatar, an image, a checkbox).
    #[must_use]
    pub fn leading(mut self, element: impl Bundle) -> Self {
        self.leading = Some(Box::new(move |l: &mut Later| l.child_at(0, element)));
        self
    }
    /// A vector icon at the row start.
    #[must_use]
    pub fn icon(mut self, icon: IconId) -> Self {
        self.icon = Some(icon);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        let first = self
            .label
            .chars()
            .next()
            .map(String::from)
            .unwrap_or_default();
        if self.collapsed {
            // Only the icon, or the first letter.
            let (icon, first) = (self.icon, first);
            later.then(move |e| {
                let kids: Vec<Entity> = e
                    .get::<Children>()
                    .map(|c| c.iter().collect())
                    .unwrap_or_default();
                e.world_scope(|w| {
                    for k in kids {
                        if let Some(mut t) = w.get_mut::<widgets::UiText>(k) {
                            t.raw = if icon.is_some() {
                                String::new()
                            } else {
                                first.clone()
                            };
                        }
                    }
                });
                if let Some(icon) = icon {
                    let kid = e.world_scope(|w| w.spawn(widgets::icon_sm(icon)).id());
                    e.insert_children(0, &[kid]);
                }
            });
        } else {
            if let Some(icon) = self.icon {
                later.child_at(0, widgets::icon_sm(icon));
            }
            if let Some(f) = self.leading {
                f(&mut later);
            }
            let mut lines = Vec::new();
            if let Some(o) = self.overline {
                lines.push((o, TextRole::Caption, true));
            }
            if let Some(s) = self.supporting {
                lines.push((s, TextRole::Muted, false));
            }
            if !lines.is_empty() {
                later.then(move |e| {
                    for (t, role, above) in lines {
                        let kid = e.world_scope(|w| w.spawn(text(t, role)).id());
                        let at = usize::from(!above);
                        e.insert_children(at, &[kid]);
                    }
                });
                later.node(|n| {
                    n.flex_direction = FlexDirection::Column;
                    n.align_items = AlignItems::FlexStart;
                });
            }
            if let Some(t) = self.trailing {
                later.child((
                    text(t, TextRole::Caption),
                    Node {
                        margin: UiRect::left(Val::Auto),
                        ..default()
                    },
                ));
            }
            if let Some(f) = self.badge {
                f(&mut later);
            }
        }
        let depth = self.depth;
        later.node(move |n| n.padding.left = Val::Px(16.0 * depth as f32));
        let corners = self.corners;
        later.then(move |e| {
            if let Some(c) = corners {
                e.insert(crate::surface::SurfaceShape {
                    corners: Some(c),
                    radii: None,
                });
            }
        });
        (
            widgets::list_item(self.label, self.selected),
            crate::disabled::UiDisabled(self.disabled),
            later.into_deferred(),
        )
    }
}

// ------------------------------------------------------------------ list

/// A list of rows separated by dividers.
pub struct List {
    items: Vec<crate::data::ListRow>,
    selected: Option<usize>,
}

impl List {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            selected: None,
        }
    }
    /// The rows.
    #[must_use]
    pub fn items(mut self, items: Vec<crate::data::ListRow>) -> Self {
        self.items = items;
        self
    }
    /// The selected row (default the first marked selected).
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = Some(i);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(mut self) -> impl Bundle {
        if let Some(i) = self.selected {
            for (n, r) in self.items.iter_mut().enumerate() {
                r.selected = n == i;
            }
        }
        crate::data::list(self.items)
    }
}

impl Default for List {
    fn default() -> Self {
        Self::new()
    }
}

// ------------------------------------------------------------------ actions

/// A floating action button.
pub struct Fab {
    glyph: String,
    extended: bool,
    icon: Option<IconId>,
    size: dodai_core::FabSize,
    variant: Option<ButtonVariant>,
}

impl Fab {
    /// A new one. Content: glyph (text shown inside).
    pub fn new(glyph: impl Into<String>) -> Self {
        Self {
            glyph: glyph.into(),
            extended: false,
            icon: None,
            size: dodai_core::FabSize::Regular,
            variant: None,
        }
    }
    /// Take the colours of this button variant instead of the design's FAB colours.
    #[must_use]
    pub fn variant(mut self, v: ButtonVariant) -> Self {
        self.variant = Some(v);
        self
    }
    /// Show the label next to the icon (wider).
    #[must_use]
    pub fn extended(mut self, extended: bool) -> Self {
        self.extended = extended;
        self
    }
    /// A vector icon instead of the text glyph.
    #[must_use]
    pub fn icon(mut self, icon: IconId) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Size step.
    #[must_use]
    pub fn size(mut self, size: dodai_core::FabSize) -> Self {
        self.size = size;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        match self.icon {
            Some(i) => later.child(widgets::icon_std(i)),
            None => later.child(text(self.glyph, TextRole::Control)),
        }
        let variant = self.variant;
        later.then(move |e| {
            if let Some(v) = variant {
                e.insert(crate::builders_misc::UiFabVariant(v));
            }
        });
        (
            crate::components::fab(self.extended),
            crate::systems::UiFabSize(self.size),
            later.into_deferred(),
        )
    }
}

/// A button with only an icon.
pub struct IconButton {
    disabled: bool,
    glyph: IconId,
    variant: ButtonVariant,
    size: Option<ControlSize>,
    square: bool,
    width: dodai_core::IconWidth,
    selected: Option<bool>,
}

impl IconButton {
    /// A new one. Content: glyph.
    pub fn new(glyph: IconId) -> Self {
        Self {
            disabled: false,
            glyph,
            variant: ButtonVariant::Primary,
            size: None,
            square: false,
            width: dodai_core::IconWidth::Default,
            selected: None,
        }
    }
    /// Draw this icon instead (the content is only the default).
    #[must_use]
    pub fn icon(mut self, icon: IconId) -> Self {
        self.glyph = icon;
        self
    }
    /// Emphasis variant.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
    /// Ignore the pointer and keyboard.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// Size step.
    #[must_use]
    pub fn size(mut self, s: ControlSize) -> Self {
        self.size = Some(s);
        self
    }
    /// A square instead of a circle, on rounded designs.
    #[must_use]
    pub fn square(mut self, on: bool) -> Self {
        self.square = on;
        self
    }
    /// Narrow, default or wide (0.8 / 1 / 1.3 × the height).
    #[must_use]
    pub fn icon_width(mut self, w: dodai_core::IconWidth) -> Self {
        self.width = w;
        self
    }
    /// A toggle button; `true` draws the filled (primary) state.
    #[must_use]
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = Some(on);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let variant = match self.selected {
            Some(true) => ButtonVariant::Primary,
            Some(false) => ButtonVariant::Ghost,
            None => self.variant,
        };
        let mut spec = widgets::ButtonSpec::new("", variant)
            .icon(self.glyph)
            .square(self.square);
        if let Some(s) = self.size {
            spec = spec.size(s);
        }
        (
            spec.bundle(),
            crate::disabled::UiDisabled(self.disabled),
            crate::systems::UiIconWidth(self.width),
        )
    }
}

/// An icon with a count or a dot.
pub struct IconBadge {
    icon: IconId,
    count: String,
    tone: Tone,
    dot: bool,
    hidden: bool,
}

impl IconBadge {
    /// A new one. Content: icon, count.
    pub fn new(icon: IconId, count: impl Into<String>) -> Self {
        Self {
            icon,
            count: count.into(),
            tone: Tone::Info,
            dot: false,
            hidden: false,
        }
    }
    /// Colour by status tone.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// The count as a number: `99+` past 99, no badge at zero.
    #[must_use]
    pub fn count(mut self, n: u32) -> Self {
        self.hidden = n == 0;
        self.count = crate::builders_misc::count_text(n);
        self
    }
    /// A status dot instead of the count.
    #[must_use]
    pub fn dot(mut self, on: bool) -> Self {
        self.dot = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        if self.hidden && !self.dot {
            later.then(|e| {
                let last = e.get::<Children>().and_then(|c| c.last().copied());
                if let Some(last) = last {
                    e.world_scope(|w| w.despawn(last));
                }
            });
        }
        if self.dot {
            let tone = self.tone;
            later.then(move |e| {
                let kids: Vec<Entity> = e
                    .get::<Children>()
                    .map(|c| c.iter().collect())
                    .unwrap_or_default();
                // Replace the count badge (the last child) with a dot.
                if let Some(last) = kids.last().copied() {
                    e.world_scope(|w| w.despawn(last));
                }
                let dot = e.world_scope(|w| {
                    w.spawn((
                        kit(Kit::Dot(Some(tone))),
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(-2.0),
                            right: Val::Px(-2.0),
                            width: Val::Px(10.0),
                            height: Val::Px(10.0),
                            ..default()
                        },
                    ))
                    .id()
                });
                e.add_child(dot);
            });
        }
        (
            crate::form::icon_badge(self.icon, self.count, self.tone),
            later.into_deferred(),
        )
    }
}

// ------------------------------------------------------------------ commands

/// One command of a palette: a label with an optional hint at the end.
#[derive(Clone, Debug)]
pub struct Command {
    label: String,
    hint: Option<String>,
    id: Option<String>,
}

impl Command {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            hint: None,
            id: None,
        }
    }
    /// A stable id the app chose: the row carries a `UiCommandId`, so a handler reading a
    /// `ControlKind::Run` can tell which command it was whatever the order of the rows.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
    pub(crate) fn row(&self) -> crate::overlay::ComboRow {
        crate::overlay::ComboRow {
            label: self.label.clone(),
            hint: self.hint.clone(),
            id: self.id.clone(),
        }
    }
    /// Secondary text at the end (a shortcut).
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
    /// The bundle to spawn: the row on its own.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        if let Some(h) = self.hint {
            later.child((
                text(h, TextRole::Caption),
                Node {
                    margin: UiRect::left(Val::Auto),
                    ..default()
                },
            ));
        }
        (
            crate::nav::navigation_item(self.label, false),
            later.into_deferred(),
        )
    }
}

impl From<&str> for Command {
    fn from(label: &str) -> Self {
        Self::new(label)
    }
}

/// A command list in a centred floating panel with a search field on top.
pub struct CommandPalette {
    commands: Vec<Command>,
    max_rows: Option<usize>,
    ranked: bool,
}

impl CommandPalette {
    /// A new one. Content: none (it has its own search field).
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
            max_rows: None,
            ranked: false,
        }
    }
    /// The app ranks and filters the results itself (its own search, recents first): the
    /// typed text hides no row. Send a `CommandResults` message to replace the rows as the
    /// text changes.
    #[must_use]
    pub fn ranked(mut self, on: bool) -> Self {
        self.ranked = on;
        self
    }
    /// The commands to offer.
    #[must_use]
    pub fn commands<C: Into<Command>>(mut self, commands: impl IntoIterator<Item = C>) -> Self {
        self.commands = commands.into_iter().map(Into::into).collect();
        self
    }
    /// Most rows shown before scrolling.
    #[must_use]
    pub fn max_rows(mut self, n: usize) -> Self {
        self.max_rows = Some(n);
        self
    }
    /// The bundle to spawn. Pressing a row (or Enter) sends `ControlKind::Run(index)`;
    /// Escape sends `ControlKind::Dismiss` and closes it.
    pub fn bundle(self) -> impl Bundle {
        let items = self.commands.iter().map(Command::row).collect();
        (
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(15.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            ZIndex(200),
            crate::disabled::UiDismiss,
            children![(
                kit(Kit::Popup),
                Node {
                    width: Val::Px(480.0),
                    padding: UiRect::all(Val::Px(8.0)),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                children![crate::overlay::combo_with(
                    items,
                    "Type a command…".into(),
                    true,
                    true,
                    self.max_rows,
                    self.ranked,
                )],
            )],
        )
    }
}

impl Default for CommandPalette {
    fn default() -> Self {
        Self::new()
    }
}

/// An input with a dropdown of options filtered by what is typed.
pub struct Combobox {
    options: Vec<String>,
    placeholder: String,
    open: bool,
}

impl Combobox {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            options: Vec::new(),
            placeholder: String::new(),
            open: false,
        }
    }
    /// The options to offer.
    #[must_use]
    pub fn options<S: Into<String>>(mut self, options: impl IntoIterator<Item = S>) -> Self {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }
    /// Dimmed hint shown while empty.
    #[must_use]
    pub fn placeholder(mut self, p: impl Into<String>) -> Self {
        self.placeholder = p.into();
        self
    }
    /// Start with the popup open.
    #[must_use]
    pub fn open(mut self, on: bool) -> Self {
        self.open = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::overlay::combo_with(
            self.options
                .into_iter()
                .map(|label| crate::overlay::ComboRow {
                    label,
                    ..Default::default()
                })
                .collect(),
            self.placeholder,
            false,
            self.open,
            None,
            false,
        )
    }
}

impl Default for Combobox {
    fn default() -> Self {
        Self::new()
    }
}
