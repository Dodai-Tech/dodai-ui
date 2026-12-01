//! Builders named after the spec (`dist/design/spec`): the same component, property and event
//! names as every other toolkit. Each builder turns into a bundle; the free functions
//! (`badge`, `avatar`, ...) stay for existing callers.

use bevy::prelude::*;
use dodai_core::Tone;

pub use crate::builders_more::*;
pub use crate::builders_props::*;

use crate::components::{avatar, breadcrumb, chip};
use crate::overlay::accordion;
use crate::widgets::{self, ButtonSpec, TextRole};
use dodai_core::{ButtonVariant, ControlSize, Crop};

/// A round avatar with initials.
pub struct Avatar {
    initials: String,
    size: f32,
    tone: Option<Tone>,
    solid: bool,
}

impl Avatar {
    /// An avatar showing `initials`.
    pub fn new(initials: impl Into<String>) -> Self {
        Self {
            initials: initials.into(),
            size: 32.0,
            tone: None,
            solid: false,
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
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            avatar(self.initials, self.size),
            crate::kit::UiTint {
                tone: self.tone,
                solid: self.solid,
            },
        )
    }
}

/// A trail of places, the last one current.
pub struct Breadcrumb {
    items: Vec<String>,
}

impl Breadcrumb {
    /// A breadcrumb over `items`.
    pub fn new<S: Into<String>>(items: impl IntoIterator<Item = S>) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
        }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let items: Vec<&str> = self.items.iter().map(String::as_str).collect();
        breadcrumb(&items)
    }
}

/// Sections that fold: a header over a body.
#[derive(Default)]
pub struct Accordion {
    items: Vec<(String, String)>,
    expanded: Option<usize>,
    motion: Option<dodai_core::motion::Motion>,
}

impl Accordion {
    /// An empty accordion.
    pub fn new() -> Self {
        Self::default()
    }
    /// Add an item.
    #[must_use]
    pub fn item(mut self, title: impl Into<String>, body: impl Into<String>) -> Self {
        self.items.push((title.into(), body.into()));
        self
    }
    /// The item shown open at the start.
    #[must_use]
    pub fn expanded(mut self, open: usize) -> Self {
        self.expanded = Some(open);
        self
    }
    /// Pace and easing of the sections' colour changes.
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.motion = Some(m);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            accordion(self.items, self.expanded),
            crate::pace::UiMotion(self.motion),
        )
    }
}

/// A button. Not in the prelude: bevy has its own `Button`; use `builders::Button`.
pub struct Button {
    spec: ButtonSpec,
    variant: ButtonVariant,
    elevated: bool,
    corners: Option<dodai_core::Corners>,
    radii: Option<[f32; 4]>,
    cut_gap: Option<f32>,
    shimmer: bool,
}

impl Button {
    /// A button labelled `label` (empty for an icon-only button).
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            spec: ButtonSpec::new(label, ButtonVariant::Primary),
            variant: ButtonVariant::Primary,
            elevated: false,
            corners: None,
            radii: None,
            cut_gap: None,
            shimmer: false,
        }
    }
    /// The emphasis variant (default `Primary`).
    #[must_use]
    pub fn variant(mut self, v: ButtonVariant) -> Self {
        self.spec = ButtonSpec::from_parts(self.spec, v);
        self.variant = v;
        self
    }
    /// Ignore input and use the disabled tokens.
    #[must_use]
    pub fn disabled(mut self, d: bool) -> Self {
        self.spec = self.spec.disabled(d);
        self
    }
    /// Size step.
    #[must_use]
    pub fn size(mut self, s: ControlSize) -> Self {
        self.spec = self.spec.size(s);
        self
    }
    /// Square corners instead of the pill, on rounded designs.
    #[must_use]
    pub fn square(mut self, on: bool) -> Self {
        self.spec = self.spec.square(on);
        self
    }
    /// Crop one end the way the design crops buttons.
    #[must_use]
    pub fn crop(mut self, c: Crop) -> Self {
        self.spec = self.spec.crop(c);
        self
    }
    /// A raised button: tonal and lifted where the design has soft elevation, else `Secondary`.
    #[must_use]
    pub fn elevated(mut self, on: bool) -> Self {
        self.elevated = on;
        self
    }
    /// Cut (or round) only these corners instead of the design's.
    #[must_use]
    pub fn corners(mut self, c: dodai_core::Corners) -> Self {
        self.corners = Some(c);
        self
    }
    /// Radius of each corner `[top-left, top-right, bottom-right, bottom-left]` in px, on
    /// rounded designs (connected button groups).
    #[must_use]
    pub fn radii(mut self, r: [f32; 4]) -> Self {
        self.radii = Some(r);
        self
    }
    /// Space in px between the two bars of a cropped button's tick (`0.0` draws one).
    #[must_use]
    pub fn cut_gap(mut self, px: f32) -> Self {
        self.cut_gap = Some(px);
        self
    }
    /// Sweep a shimmer over the button (while busy).
    #[must_use]
    pub fn shimmer(mut self, on: bool) -> Self {
        self.shimmer = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let (elevated, corners, radii, gap, shimmer, variant) = (
            self.elevated,
            self.corners,
            self.radii,
            self.cut_gap,
            self.shimmer,
            self.variant,
        );
        (
            self.spec.bundle(),
            crate::deferred::Deferred::new(move |e| {
                if elevated {
                    e.insert(widgets::UiElevated);
                }
                if corners.is_some() || radii.is_some() {
                    e.insert(crate::surface::SurfaceShape { corners, radii });
                }
                if let Some(g) = gap {
                    e.insert(widgets::UiCutGap(g));
                }
                if shimmer {
                    e.insert(crate::shimmer::Shimmer(variant));
                }
            }),
        )
    }
}

/// A rule between content.
#[derive(Default)]
pub struct Divider {
    vertical: bool,
}

impl Divider {
    /// A horizontal divider.
    pub fn new() -> Self {
        Self::default()
    }
    /// Vertical (needs a parent with a height).
    #[must_use]
    pub fn vertical(mut self, on: bool) -> Self {
        self.vertical = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let node = if self.vertical {
            Node {
                width: Val::Px(1.0),
                align_self: AlignSelf::Stretch,
                ..default()
            }
        } else {
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(1.0),
                ..default()
            }
        };
        (
            widgets::UiDivider {
                vertical: self.vertical,
            },
            node,
            BackgroundColor::default(),
        )
    }
}

/// Themed text in a role. Not in the prelude: bevy has its own `Text`; use `builders::Text`.
pub struct Text {
    role: TextRole,
    text: String,
    muted: bool,
}

impl Text {
    /// `text` in `role`.
    pub fn new(role: TextRole, text: impl Into<String>) -> Self {
        Self {
            role,
            text: text.into(),
            muted: false,
        }
    }
    /// The secondary text colour.
    #[must_use]
    pub fn muted(mut self, on: bool) -> Self {
        self.muted = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        widgets::text(
            self.text,
            if self.muted {
                TextRole::Muted
            } else {
                self.role
            },
        )
    }
}

/// A small tinted label.
pub struct Tag {
    text: String,
    tone: Tone,
    solid: bool,
}

impl Tag {
    /// A tag reading `text` in `tone`.
    pub fn new(text: impl Into<String>, tone: Tone) -> Self {
        Self {
            text: text.into(),
            tone,
            solid: false,
        }
    }
    /// Solid fill (default is a tinted background).
    #[must_use]
    pub fn solid(mut self, on: bool) -> Self {
        self.solid = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        widgets::tag(self.text, self.tone, self.solid)
    }
}

/// A spinning ring.
pub struct Spinner {
    size: f32,
    style: Option<dodai_core::SpinnerStyle>,
    playback: dodai_core::motion::Playback,
    cycle: Option<f32>,
}

impl Default for Spinner {
    fn default() -> Self {
        Self {
            size: 24.0,
            style: None,
            playback: dodai_core::motion::Playback::Loop,
            cycle: None,
        }
    }
}

impl Spinner {
    /// A 24 px spinner in the design's own style.
    pub fn new() -> Self {
        Self::default()
    }
    /// Side in px.
    #[must_use]
    pub fn size(mut self, px: f32) -> Self {
        self.size = px;
        self
    }
    /// Draw this style instead of the design's own.
    #[must_use]
    pub fn style(mut self, s: dodai_core::SpinnerStyle) -> Self {
        self.style = Some(s);
        self
    }
    /// Loop (default), run one cycle, or hold still.
    #[must_use]
    pub fn playback(mut self, p: dodai_core::motion::Playback) -> Self {
        self.playback = p;
        self
    }
    /// Override the cycle duration (its length sets how fast it turns).
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.cycle = Some(m.duration.as_secs_f32());
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::spinner::spinner_with(self.size, self.style),
            crate::pace::UiPace::new(self.playback, self.cycle),
        )
    }
}

/// A selectable pill.
pub struct Chip {
    disabled: bool,
    label: String,
    selected: bool,
}

impl Chip {
    /// A chip labelled `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            disabled: false,
            label: label.into(),
            selected: false,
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
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            chip(self.label, self.selected),
            crate::disabled::UiDisabled(self.disabled),
        )
    }
}

macro_rules! choice {
    ($(#[$m:meta])* $name:ident, $kind:expr) => {
        $(#[$m])*
        pub struct $name {
            on: bool,
            disabled: bool,
            look: widgets::UiToggleLook,
            motion: Option<dodai_core::motion::Motion>,
        }
        impl $name {
            /// `on` is the current value.
            pub fn new(on: bool) -> Self {
                Self {
                    on,
                    disabled: false,
                    look: widgets::UiToggleLook::default(),
                    motion: None,
                }
            }
            /// Disable interaction.
            #[must_use]
            pub fn disabled(mut self, d: bool) -> Self {
                self.disabled = d;
                self
            }
            /// Half-checked ("some children selected"), drawn as a dash.
            #[must_use]
            pub fn indeterminate(mut self, on: bool) -> Self {
                self.look.mixed = on;
                self
            }
            /// Size and look under a rounded design (`Large` is bigger, `Round` a circle,
            /// `Tonal` fills with the secondary container).
            #[must_use]
            pub fn variant(mut self, v: dodai_core::CheckboxVariant) -> Self {
                self.look.variant = v;
                self
            }
            /// Show a tick or cross in the thumb (a switch only).
            #[must_use]
            pub fn icons(mut self, on: bool) -> Self {
                self.look.icons = on;
                self
            }
            /// How a switch thumb travels: `Slide` and `Stretch` glide, `Glitch` and `Lift` jump.
            #[must_use]
            pub fn animation(mut self, a: dodai_core::motion::SelectionMotion) -> Self {
                self.look.animation = Some(a);
                self
            }
            /// Pace of the colour and thumb transitions; the design's own by default.
            #[must_use]
            pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
                self.motion = Some(m);
                self
            }
            /// The bundle to spawn.
            pub fn bundle(self) -> impl Bundle {
                (
                    widgets::toggle($kind, self.on, self.disabled),
                    self.look,
                    crate::disabled::UiDisabled(self.disabled),
                    crate::pace::UiMotion(self.motion),
                )
            }
        }
    };
}

choice!(
    /// On/off switch.
    Toggle,
    widgets::ToggleKind::Switch
);
choice!(
    /// Checkbox with a tick.
    Checkbox,
    widgets::ToggleKind::Checkbox
);
choice!(
    /// Radio button, exclusive among its siblings.
    Radio,
    widgets::ToggleKind::Radio
);

/// A full-width message in a tone.
pub struct Banner {
    tone: Tone,
    message: String,
    dismissible: bool,
}

impl Banner {
    /// A banner of `tone`.
    pub fn new(tone: Tone) -> Self {
        Self {
            tone,
            message: String::new(),
            dismissible: false,
        }
    }
    /// Message text.
    #[must_use]
    pub fn message(mut self, m: impl Into<String>) -> Self {
        self.message = m.into();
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
        if self.dismissible {
            let id = e.id();
            e.queue(|mut w: EntityWorldMut| {
                if let Some(mut n) = w.get_mut::<Node>() {
                    n.justify_content = JustifyContent::SpaceBetween;
                    n.align_items = AlignItems::Center;
                }
            });
            e.with_children(|c| {
                c.spawn((
                    crate::form::icon_button(dodai_icons::IconId::Close, ButtonVariant::Ghost),
                    crate::disabled::UiDismissButton(id),
                ));
            });
        }
        e
    }
}

/// A brief message at the screen edge.
pub struct Snackbar(String);

impl Snackbar {
    /// A snackbar reading `message`.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::components::snackbar(self.0)
    }
}

/// A modal dialog.
pub struct Dialog(String);

impl Dialog {
    /// A dialog titled `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self(title.into())
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::components::dialog(self.0),
            crate::disabled::UiDismiss,
        )
    }
}

/// A row of exclusive choices.
pub struct Segmented {
    disabled: bool,
    labels: Vec<String>,
    selected: usize,
    animation: Option<dodai_core::motion::SelectionMotion>,
    motion: Option<dodai_core::motion::Motion>,
}

impl Segmented {
    /// A segmented control over `labels`.
    pub fn new<S: Into<String>>(labels: impl IntoIterator<Item = S>) -> Self {
        Self {
            disabled: false,
            labels: labels.into_iter().map(Into::into).collect(),
            selected: 0,
            animation: None,
            motion: None,
        }
    }
    /// How the selection changes: `Glitch` and `Lift` jump, the others fade.
    #[must_use]
    pub fn animation(mut self, a: dodai_core::motion::SelectionMotion) -> Self {
        self.animation = Some(a);
        self
    }
    /// Pace and easing of the selection change.
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.motion = Some(m);
        self
    }
    /// Index of the chosen segment.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }
    /// Ignore the pointer and keyboard.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let l: Vec<&str> = self.labels.iter().map(String::as_str).collect();
        (
            crate::components::segmented(&l, self.selected),
            crate::disabled::UiDisabled(self.disabled),
            crate::pace::UiMotion(self.motion),
            crate::pace::UiAnimation(self.animation),
        )
    }
}

/// Page numbers with a current page.
pub struct Pagination {
    page: usize,
    total: usize,
}

impl Pagination {
    /// Page `page` (1-based) of `total`.
    pub fn new(page: usize, total: usize) -> Self {
        Self { page, total }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::components::pagination(self.total, self.page.saturating_sub(1))
    }
}

/// Steps of a process with a current one.
pub struct Stepper {
    labels: Vec<String>,
    current: usize,
}

impl Stepper {
    /// A stepper over `labels`.
    pub fn new<S: Into<String>>(labels: impl IntoIterator<Item = S>) -> Self {
        Self {
            labels: labels.into_iter().map(Into::into).collect(),
            current: 0,
        }
    }
    /// Index of the current step.
    #[must_use]
    pub fn current(mut self, i: usize) -> Self {
        self.current = i;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let l: Vec<&str> = self.labels.iter().map(String::as_str).collect();
        crate::components::stepper(&l, self.current)
    }
}

/// Star rating.
pub struct Rating {
    value: u8,
    max: u8,
}

impl Rating {
    /// `value` stars of five.
    pub fn new(value: u8) -> Self {
        Self { value, max: 5 }
    }
    /// Number of stars.
    #[must_use]
    pub fn max(mut self, m: u8) -> Self {
        self.max = m;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::form::rating(self.value, self.max)
    }
}

/// A row of a list.
pub struct ListItem {
    label: String,
    selected: bool,
}

impl ListItem {
    /// A row reading `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            selected: false,
        }
    }
    /// The selected row.
    #[must_use]
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        widgets::list_item(self.label, self.selected)
    }
}

/// A tab strip.
pub struct Tabs {
    disabled: Vec<usize>,
    labels: Vec<String>,
    selected: usize,
    closable: bool,
    add: bool,
    icons: Vec<dodai_icons::IconId>,
    secondary: bool,
    scrollable: bool,
    animation: Option<dodai_core::motion::SelectionMotion>,
    motion: Option<dodai_core::motion::Motion>,
}

impl Tabs {
    /// Tabs labelled `labels`.
    pub fn new<S: Into<String>>(labels: impl IntoIterator<Item = S>) -> Self {
        Self {
            disabled: Vec::new(),
            labels: labels.into_iter().map(Into::into).collect(),
            selected: 0,
            closable: false,
            add: false,
            icons: Vec::new(),
            secondary: false,
            scrollable: false,
            animation: None,
            motion: None,
        }
    }
    /// Tab labels in order.
    #[must_use]
    pub fn labels<S: Into<String>>(mut self, labels: impl IntoIterator<Item = S>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }
    /// Give every tab a close cross; the app despawns the tab on the `Close` event.
    #[must_use]
    pub fn closable(mut self, on: bool) -> Self {
        self.closable = on;
        self
    }
    /// Append a "+" tab; the app spawns the tab on the `Add` event.
    #[must_use]
    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, on: bool) -> Self {
        self.add = on;
        self
    }
    /// Index of the active tab.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }
    /// The tabs (by index) that cannot be picked: dimmed, ignoring the pointer.
    #[must_use]
    pub fn disabled(mut self, tabs: impl IntoIterator<Item = usize>) -> Self {
        self.disabled = tabs.into_iter().collect();
        self
    }
    /// One icon per tab, above its label.
    #[must_use]
    pub fn icons(mut self, icons: impl IntoIterator<Item = dodai_icons::IconId>) -> Self {
        self.icons = icons.into_iter().collect();
        self
    }
    /// Secondary tabs: an underline in the primary colour, for sub-navigation.
    #[must_use]
    pub fn secondary(mut self, on: bool) -> Self {
        self.secondary = on;
        self
    }
    /// Keep every tab at its natural width and scroll the strip sideways when it overflows.
    #[must_use]
    pub fn scrollable(mut self, on: bool) -> Self {
        self.scrollable = on;
        self
    }
    /// How the selection changes between tabs: `Glitch` and `Lift` jump, the others fade.
    #[must_use]
    pub fn animation(mut self, a: dodai_core::motion::SelectionMotion) -> Self {
        self.animation = Some(a);
        self
    }
    /// Pace and easing of the tab transitions.
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.motion = Some(m);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let l: Vec<&str> = self.labels.iter().map(String::as_str).collect();
        (
            widgets::tabs_editable(&l, self.selected, self.closable, self.add),
            crate::tabs_extra::UiTabsExtra {
                disabled: self.disabled,
                icons: self.icons,
                secondary: self.secondary,
                scrollable: self.scrollable,
            },
            crate::pace::UiMotion(self.motion),
            crate::pace::UiAnimation(self.animation),
        )
    }
}

/// A single-line text field.
pub struct TextInput {
    placeholder: String,
    lines: u8,
    password: bool,
}

impl TextInput {
    /// An empty single-line field.
    pub fn new() -> Self {
        Self {
            placeholder: String::new(),
            lines: 1,
            password: false,
        }
    }
    /// Dimmed hint shown while empty.
    #[must_use]
    pub fn placeholder(mut self, p: impl Into<String>) -> Self {
        self.placeholder = p.into();
        self
    }
    /// Show a bullet per character.
    #[must_use]
    pub fn password(mut self, on: bool) -> Self {
        self.password = on;
        self
    }
    /// Textarea of `rows` lines.
    #[must_use]
    pub fn multiline(mut self, rows: u8) -> Self {
        self.lines = rows;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        widgets::text_field(self.placeholder, self.password, self.lines)
    }
}

impl Default for TextInput {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builders_make_bundles() {
        fn is_bundle(_: impl Bundle) {}
        is_bundle(Avatar::new("AB").size(40.0).bundle());
        is_bundle(Breadcrumb::new(["Home", "Docs"]).bundle());
        is_bundle(Accordion::new().item("a", "b").expanded(0).bundle());
        is_bundle(
            Button::new("Go")
                .variant(ButtonVariant::Ghost)
                .disabled(true)
                .bundle(),
        );
        is_bundle(Divider::new().vertical(true).bundle());
        is_bundle(Text::new(TextRole::Content, "t").muted(true).bundle());
        is_bundle(Tag::new("x", Tone::Info).solid(true).bundle());
        is_bundle(Spinner::new().size(16.0).bundle());
        is_bundle(Chip::new("c").selected(true).bundle());
        is_bundle(Snackbar::new("s").bundle());
        is_bundle(Dialog::new("d").bundle());
        is_bundle(Segmented::new(["a", "b"]).selected(1).bundle());
        is_bundle(Pagination::new(3, 5).bundle());
        is_bundle(Stepper::new(["a", "b"]).current(1).bundle());
        is_bundle(Rating::new(3).max(5).bundle());
        is_bundle(ListItem::new("x").selected(true).bundle());
        is_bundle(
            Tabs::new(["a", "b"])
                .selected(1)
                .closable(true)
                .add(true)
                .bundle(),
        );
        is_bundle(TextInput::new().placeholder("p").multiline(3).bundle());
        is_bundle(Toggle::new(true).disabled(true).bundle());
        is_bundle(Checkbox::new(false).bundle());
        is_bundle(Radio::new(true).bundle());
    }
}
