//! Builders whose properties change which components are inserted. They end in
//! `.spawn(&mut commands)` instead of `.bundle()`, because the result is not one fixed bundle
//! type. Names follow the spec (`docs/NAMING.md`).

use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use dodai_core::{CardVariant, ProgressStyle, Tone};

use crate::components::{alert, badge, banner, card, dot};
use crate::spinner::{circular_progress, styled_progress, wavy_progress};
use crate::widgets::{self, text, TextRole};

/// Direction a control runs in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    /// Left to right, full width.
    #[default]
    Horizontal,
    /// Bottom to top, a fixed length.
    Vertical,
}

/// A count or short label in a tone.
pub struct Badge {
    text: String,
    tone: Tone,
    dot: bool,
}

impl Badge {
    /// A badge showing `text` in `tone`.
    pub fn new(text: impl Into<String>, tone: Tone) -> Self {
        Self {
            text: text.into(),
            tone,
            dot: false,
        }
    }
    /// Label-less status dot.
    #[must_use]
    pub fn dot(mut self, on: bool) -> Self {
        self.dot = on;
        self
    }
    /// Spawn it.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> EntityCommands<'a> {
        if self.dot {
            commands.spawn(dot(Some(self.tone)))
        } else {
            commands.spawn(badge(self.text, self.tone))
        }
    }
}

/// A message bar in a tone.
pub struct Alert {
    tone: Tone,
    message: String,
    banner: bool,
}

impl Alert {
    /// An alert of `tone`.
    pub fn new(tone: Tone) -> Self {
        Self {
            tone,
            message: String::new(),
            banner: false,
        }
    }
    /// Message text.
    #[must_use]
    pub fn message(mut self, m: impl Into<String>) -> Self {
        self.message = m.into();
        self
    }
    /// Solid full-width banner instead of a tinted bar.
    #[must_use]
    pub fn banner(mut self, on: bool) -> Self {
        self.banner = on;
        self
    }
    /// Spawn it.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> EntityCommands<'a> {
        if self.banner {
            commands.spawn(banner(self.tone, self.message))
        } else {
            commands.spawn(alert(self.tone, self.message))
        }
    }
}

/// Heading text.
pub struct Heading {
    text: String,
    level: u8,
}

impl Heading {
    /// A heading reading `text`, level 1.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            level: 1,
        }
    }
    /// Level 1 (largest) to 4 (smallest).
    #[must_use]
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 4);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let role = match self.level {
            1 => TextRole::Heading,
            2 => TextRole::Subheading,
            3 => TextRole::Body,
            _ => TextRole::Label,
        };
        text(self.text, role)
    }
}

/// A draggable value in a range.
pub struct Slider {
    disabled: bool,
    value: f32,
    min: f32,
    max: f32,
    orientation: Orientation,
    length: f32,
    step: Option<f32>,
    ticks: bool,
    centered: bool,
    icon: Option<dodai_icons::IconId>,
    value_label: bool,
    bubble: Option<dodai_core::BubblePlacement>,
    format: Option<crate::slider_extra::SliderFormat>,
}

impl Slider {
    /// A slider at `value`, over 0..=1 until `range` says otherwise.
    pub fn new(value: f32) -> Self {
        Self {
            disabled: false,
            value,
            min: 0.0,
            max: 1.0,
            orientation: Orientation::Horizontal,
            length: 160.0,
            step: None,
            ticks: false,
            centered: false,
            icon: None,
            value_label: false,
            bubble: None,
            format: None,
        }
    }
    /// Value range.
    #[must_use]
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }
    /// Horizontal (full width) or vertical (fixed `length`).
    #[must_use]
    pub fn orientation(mut self, o: Orientation) -> Self {
        self.orientation = o;
        self
    }
    /// Height in px of a vertical slider.
    #[must_use]
    pub fn length(mut self, px: f32) -> Self {
        self.length = px;
        self
    }
    /// Ignore the pointer and keyboard.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// Snap to multiples of `step` from the minimum.
    #[must_use]
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }
    /// Draw a tick mark at every `step` (needs `step`).
    #[must_use]
    pub fn ticks(mut self, on: bool) -> Self {
        self.ticks = on;
        self
    }
    /// The active track grows from the middle of the range towards the handle (a balance).
    #[must_use]
    pub fn centered(mut self, on: bool) -> Self {
        self.centered = on;
        self
    }
    /// An icon inset at the start of the track (horizontal only).
    #[must_use]
    pub fn icon(mut self, icon: dodai_icons::IconId) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Show the current value after the track (leave room for it; horizontal only).
    #[must_use]
    pub fn value_label(mut self, on: bool) -> Self {
        self.value_label = on;
        self
    }
    /// A value bubble that follows the thumb, above or below it (horizontal only; leave room).
    #[must_use]
    pub fn bubble(mut self, placement: dodai_core::BubblePlacement) -> Self {
        self.bubble = Some(placement);
        self
    }
    /// How the value is written in the label and the bubble.
    #[must_use]
    pub fn format(mut self, f: impl Fn(f32) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(crate::slider_extra::SliderFormat(std::sync::Arc::new(f)));
        self
    }
    /// Spawn it.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> EntityCommands<'a> {
        let mut e = match self.orientation {
            Orientation::Horizontal => {
                commands.spawn(widgets::slider(self.value, self.min, self.max))
            }
            Orientation::Vertical => commands.spawn(widgets::vertical_slider(
                self.value,
                self.min,
                self.max,
                self.length,
            )),
        };
        e.insert(crate::disabled::UiDisabled(self.disabled));
        if self.centered {
            e.insert(widgets::SliderCentred);
        }
        if let Some(f) = self.format {
            e.insert(f);
        }
        if let Some(step) = self.step {
            e.insert(crate::slider_extra::SliderStep(step));
            if self.ticks && step > 0.0 && self.max > self.min {
                let n = ((self.max - self.min) / step).round() as usize;
                e.with_children(|c| {
                    for i in 0..=n {
                        c.spawn(widgets::slider_tick(i as f32 / n.max(1) as f32));
                    }
                });
            }
        }
        extras(&mut e, self.icon, self.value_label, self.bubble);
        e
    }
}

/// The inset icon, the value label and the bubble a slider asks for.
fn extras(
    e: &mut EntityCommands,
    icon: Option<dodai_icons::IconId>,
    label: bool,
    bubble: Option<dodai_core::BubblePlacement>,
) {
    e.with_children(|c| {
        if let Some(icon) = icon {
            c.spawn((
                widgets::icon_sm(icon),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(8.0),
                    ..default()
                },
                ZIndex(2),
                Pickable::IGNORE,
            ));
        }
        if label {
            c.spawn((
                widgets::text("", widgets::TextRole::Caption),
                crate::slider_extra::SliderReadout,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(100.0),
                    margin: UiRect::left(Val::Px(10.0)),
                    ..default()
                },
            ));
        }
        if let Some(p) = bubble {
            c.spawn(widgets::slider_bubble(
                "",
                p == dodai_core::BubblePlacement::Above,
            ));
        }
    });
}

/// A slider with two thumbs.
pub struct RangeSlider {
    disabled: bool,
    low: f32,
    high: f32,
    min: f32,
    max: f32,
    orientation: Orientation,
    length: f32,
    step: Option<f32>,
    ticks: bool,
    value_label: bool,
}

impl RangeSlider {
    /// Thumbs at `low` and `high`, over 0..=1 until `range` says otherwise.
    pub fn new(low: f32, high: f32) -> Self {
        Self {
            disabled: false,
            low,
            high,
            min: 0.0,
            max: 1.0,
            orientation: Orientation::Horizontal,
            length: 160.0,
            step: None,
            ticks: false,
            value_label: false,
        }
    }
    /// Value range.
    #[must_use]
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }
    /// Horizontal (full width) or vertical (fixed `length`).
    #[must_use]
    pub fn orientation(mut self, o: Orientation) -> Self {
        self.orientation = o;
        self
    }
    /// Height in px of a vertical slider.
    #[must_use]
    pub fn length(mut self, px: f32) -> Self {
        self.length = px;
        self
    }
    /// Ignore the pointer and keyboard.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// Snap both thumbs to multiples of `step` from the minimum.
    #[must_use]
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }
    /// Draw a tick mark at every `step` (needs `step`).
    #[must_use]
    pub fn ticks(mut self, on: bool) -> Self {
        self.ticks = on;
        self
    }
    /// Show `lo – hi` after the track (leave room for it; horizontal only).
    #[must_use]
    pub fn value_label(mut self, on: bool) -> Self {
        self.value_label = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let vertical = (self.orientation == Orientation::Vertical).then_some(self.length);
        let mut later = crate::deferred::Later::default();
        let (min, max, step) = (self.min, self.max, self.step);
        if let Some(step) = step {
            later.then(move |e| {
                e.insert(crate::slider_extra::SliderStep(step));
            });
            if self.ticks && step > 0.0 && max > min {
                let n = ((max - min) / step).round() as usize;
                later.then(move |e| {
                    e.with_children(|c| {
                        for i in 0..=n {
                            c.spawn(widgets::slider_tick(i as f32 / n.max(1) as f32));
                        }
                    });
                });
            }
        }
        if self.value_label {
            later.then(|e| {
                e.with_children(|c| {
                    c.spawn((
                        widgets::text("", widgets::TextRole::Caption),
                        crate::slider_extra::SliderReadout,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(100.0),
                            margin: UiRect::left(Val::Px(10.0)),
                            ..default()
                        },
                    ));
                });
            });
        }
        (
            widgets::range_slider(self.low, self.high, self.min, self.max, vertical),
            crate::disabled::UiDisabled(self.disabled),
            later.into_deferred(),
        )
    }
}

/// A bar filled to a fraction.
pub struct ProgressBar {
    value: f32,
    tone: Option<Tone>,
    style: Option<ProgressStyle>,
    wavy: bool,
}

impl ProgressBar {
    /// A bar filled to `value` (0..=1).
    pub fn new(value: f32) -> Self {
        Self {
            value,
            tone: None,
            style: None,
            wavy: false,
        }
    }
    /// Colour by status tone (default: the brand colour); the plain bar only.
    #[must_use]
    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = Some(t);
        self
    }
    /// Draw this style instead of the plain bar.
    #[must_use]
    pub fn style(mut self, s: ProgressStyle) -> Self {
        self.style = Some(s);
        self
    }
    /// Material 3 Expressive wavy bar.
    #[must_use]
    pub fn wavy(mut self, on: bool) -> Self {
        self.wavy = on;
        self
    }
    /// Spawn it.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> EntityCommands<'a> {
        match (self.style, self.wavy) {
            (Some(s), _) => commands.spawn(styled_progress(s, Some(self.value))),
            (None, true) => commands.spawn(wavy_progress(Some(self.value))),
            (None, false) => commands.spawn(widgets::progress(self.value, self.tone)),
        }
    }
}

/// A bar for work of unknown length.
pub struct IndeterminateBar {
    style: Option<ProgressStyle>,
    wavy: bool,
    playback: dodai_core::motion::Playback,
    cycle: Option<f32>,
}

impl IndeterminateBar {
    /// A plain indeterminate bar.
    pub fn new() -> Self {
        Self {
            style: None,
            wavy: false,
            playback: dodai_core::motion::Playback::Loop,
            cycle: None,
        }
    }
    /// Loop (default), run one cycle, or hold still.
    #[must_use]
    pub fn playback(mut self, p: dodai_core::motion::Playback) -> Self {
        self.playback = p;
        self
    }
    /// Override the cycle duration.
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.cycle = Some(m.duration.as_secs_f32());
        self
    }
    /// Draw this style instead of the plain bar.
    #[must_use]
    pub fn style(mut self, s: ProgressStyle) -> Self {
        self.style = Some(s);
        self
    }
    /// Material 3 Expressive wavy bar.
    #[must_use]
    pub fn wavy(mut self, on: bool) -> Self {
        self.wavy = on;
        self
    }
    /// Spawn it.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> EntityCommands<'a> {
        let pace = crate::pace::UiPace::new(self.playback, self.cycle);
        let mut e = match (self.style, self.wavy) {
            (Some(s), _) => commands.spawn(styled_progress(s, None)),
            (None, true) => commands.spawn(wavy_progress(None)),
            (None, false) => commands.spawn(crate::form::indeterminate_bar()),
        };
        e.insert(pace);
        e
    }
}

impl Default for IndeterminateBar {
    fn default() -> Self {
        Self::new()
    }
}

/// A ring of progress.
pub struct CircularProgress {
    value: f32,
    indeterminate: bool,
    size: f32,
    wavy: bool,
    tone: Option<Tone>,
    thickness: Option<f32>,
    label: bool,
}

impl CircularProgress {
    /// A ring filled to `value` (0..=1).
    pub fn new(value: f32) -> Self {
        Self {
            value,
            indeterminate: false,
            size: 48.0,
            wavy: false,
            tone: None,
            thickness: None,
            label: true,
        }
    }
    /// Colour the fill by a status tone.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }
    /// Stroke thickness in px.
    #[must_use]
    pub fn thickness(mut self, px: f32) -> Self {
        self.thickness = Some(px);
        self
    }
    /// Show the percentage in the middle (on by default for a determinate ring).
    #[must_use]
    pub fn label(mut self, on: bool) -> Self {
        self.label = on;
        self
    }
    /// Show the indeterminate state.
    #[must_use]
    pub fn indeterminate(mut self, on: bool) -> Self {
        self.indeterminate = on;
        self
    }
    /// Size in px.
    #[must_use]
    pub fn size(mut self, px: f32) -> Self {
        self.size = px;
        self
    }
    /// Material 3 Expressive wavy ring.
    #[must_use]
    pub fn wavy(mut self, on: bool) -> Self {
        self.wavy = on;
        self
    }
    /// Spawn it. The returned entity is the ring, or the box around it and its percentage.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> EntityCommands<'a> {
        let value = (!self.indeterminate).then_some(self.value);
        let ring = (
            circular_progress(value, self.wavy),
            crate::pace::UiPace::new(dodai_core::motion::Playback::Loop, None),
        );
        let (tone, dot) = (self.tone, self.thickness.unwrap_or(4.0));
        let size = Node {
            width: Val::Px(self.size),
            height: Val::Px(self.size),
            ..default()
        };
        let mut ring = commands.spawn(ring);
        ring.insert(size.clone());
        ring.queue(move |mut w: EntityWorldMut| {
            if let Some(mut u) = w.get_mut::<crate::spinner::UiWavy>() {
                u.tone = tone;
                u.dot = dot;
            }
        });
        let ring_id = ring.id();
        let Some(v) = value.filter(|_| self.label) else {
            return commands.entity(ring_id);
        };
        commands.entity(ring_id).insert(Node {
            position_type: PositionType::Absolute,
            ..size.clone()
        });
        let label = commands
            .spawn(widgets::text(
                format!("{}%", (v.clamp(0.0, 1.0) * 100.0).round()),
                widgets::TextRole::ControlSmall,
            ))
            .id();
        let mut e = commands.spawn(Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..size
        });
        e.add_children(&[ring_id, label]);
        e
    }
}

/// A placeholder shape while content loads.
pub struct Skeleton {
    width: Option<f32>,
    height: f32,
    circle: bool,
    playback: dodai_core::motion::Playback,
    cycle: Option<f32>,
}

impl Skeleton {
    /// A skeleton filling the parent's width, 16 px tall.
    pub fn new() -> Self {
        Self {
            width: None,
            height: 16.0,
            circle: false,
            playback: dodai_core::motion::Playback::Loop,
            cycle: None,
        }
    }
    /// A circle (an avatar placeholder) of `height` px.
    #[must_use]
    pub fn circle(mut self, on: bool) -> Self {
        self.circle = on;
        self
    }
    /// Loop (default), run one sweep, or hold still.
    #[must_use]
    pub fn playback(mut self, p: dodai_core::motion::Playback) -> Self {
        self.playback = p;
        self
    }
    /// Override the sweep duration.
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.cycle = Some(m.duration.as_secs_f32());
        self
    }
    /// Fixed width in px (default: fill the parent).
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// Height in px.
    #[must_use]
    pub fn height(mut self, px: f32) -> Self {
        self.height = px;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let width = if self.circle {
            Val::Px(self.height)
        } else {
            self.width.map_or(Val::Percent(100.0), Val::Px)
        };
        (
            crate::kit::kit(crate::kit::Kit::Skeleton),
            crate::pace::UiPace::new(self.playback, self.cycle),
            Node {
                width,
                height: Val::Px(self.height),
                overflow: Overflow::clip(),
                ..default()
            },
            crate::kit::UiRound(self.circle),
            children![crate::pace::sweep_bar()],
        )
    }
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

/// A region that scrolls vertically.
pub struct ScrollArea {
    height: f32,
    max_height: Option<f32>,
}

impl ScrollArea {
    /// A scroll area 240 px tall.
    pub fn new() -> Self {
        Self {
            height: 240.0,
            max_height: None,
        }
    }
    /// Viewport height in px.
    #[must_use]
    pub fn height(mut self, px: f32) -> Self {
        self.height = px;
        self
    }
    /// Grow with the content up to `px`, then scroll.
    #[must_use]
    pub fn max_height(mut self, px: f32) -> Self {
        self.max_height = Some(px);
        self
    }
    /// Spawn it.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> EntityCommands<'a> {
        let mut e = commands.spawn(crate::data::scroll_area(self.height));
        if let Some(m) = self.max_height {
            e.insert(Node {
                width: Val::Percent(100.0),
                max_height: Val::Px(m),
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                ..default()
            });
        }
        e
    }
}

impl Default for ScrollArea {
    fn default() -> Self {
        Self::new()
    }
}

/// A surface that groups content.
pub struct Card {
    variant: CardVariant,
    width: Option<f32>,
    headline: Option<String>,
    supporting: Option<String>,
    accent: bool,
    corners: Option<dodai_core::Corners>,
}

impl Card {
    /// A card of `variant`.
    pub fn new(variant: CardVariant) -> Self {
        Self {
            variant,
            width: None,
            headline: None,
            supporting: None,
            accent: false,
            corners: None,
        }
    }
    /// Fill the card with the accent colour and switch its text to the on-accent colour.
    #[must_use]
    pub fn accent(mut self, on: bool) -> Self {
        self.accent = on;
        self
    }
    /// Cut (or round) only these corners instead of the design's.
    #[must_use]
    pub fn corners(mut self, c: dodai_core::Corners) -> Self {
        self.corners = Some(c);
        self
    }
    /// Fixed width in px (default: fill the parent).
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// Headline text.
    #[must_use]
    pub fn headline(mut self, t: impl Into<String>) -> Self {
        self.headline = Some(t.into());
        self
    }
    /// Supporting text.
    #[must_use]
    pub fn supporting(mut self, t: impl Into<String>) -> Self {
        self.supporting = Some(t.into());
        self
    }
    /// Spawn it.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> EntityCommands<'a> {
        let mut e = commands.spawn(card(self.variant));
        if let Some(w) = self.width {
            e.insert(Node {
                width: Val::Px(w),
                flex_direction: FlexDirection::Column,
                ..default()
            });
        }
        if self.accent {
            e.insert(widgets::UiAccent);
        }
        if let Some(c) = self.corners {
            e.insert(crate::surface::SurfaceShape {
                corners: Some(c),
                radii: None,
            });
        }
        e.with_children(|c| {
            if let Some(h) = self.headline {
                c.spawn(text(h, TextRole::Subheading));
            }
            if let Some(s) = self.supporting {
                c.spawn(text(s, TextRole::Muted));
            }
        });
        e
    }
}

/// A framed region with an optional title.
pub struct Panel {
    title: Option<String>,
    subheader: Option<String>,
    scope: Option<dodai_core::motion::EntrySet>,
    scope_key: u64,
    corners: Option<dodai_core::Corners>,
    border: Option<dodai_core::BorderStyle>,
    accent: bool,
    focused: bool,
}

impl Panel {
    /// An untitled panel.
    pub fn new() -> Self {
        Self {
            title: None,
            subheader: None,
            scope: None,
            scope_key: 0,
            corners: None,
            border: None,
            accent: false,
            focused: false,
        }
    }
    /// Title text.
    #[must_use]
    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.title = Some(t.into());
        self
    }
    /// Text shown directly below the title.
    #[must_use]
    pub fn subheader(mut self, t: impl Into<String>) -> Self {
        self.subheader = Some(t.into());
        self
    }
    /// Entry effects for what is inside the panel.
    #[must_use]
    pub fn scope(mut self, set: dodai_core::motion::EntrySet) -> Self {
        self.scope = Some(set);
        self
    }
    /// Changing this restarts the inner entry animations.
    #[must_use]
    pub fn scope_key(mut self, key: u64) -> Self {
        self.scope_key = key;
        self
    }
    /// Cut (or round) only these corners instead of the design's.
    #[must_use]
    pub fn corners(mut self, c: dodai_core::Corners) -> Self {
        self.corners = Some(c);
        self
    }
    /// Border thickness and strength (default: the design's panel border).
    #[must_use]
    pub fn border(mut self, b: dodai_core::BorderStyle) -> Self {
        self.border = Some(b);
        self
    }
    /// Fill with the accent colour and switch the text to the on-accent colour.
    #[must_use]
    pub fn accent(mut self, on: bool) -> Self {
        self.accent = on;
        self
    }
    /// Highlight the border (and glow where the design has one).
    #[must_use]
    pub fn focused(mut self, on: bool) -> Self {
        self.focused = on;
        self
    }
    /// Spawn it; add the content as children.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> EntityCommands<'a> {
        let mut e = commands.spawn((
            widgets::UiPanel {
                focused: self.focused,
            },
            crate::surface::SurfaceFramed(self.border),
            crate::glass::UiGlass::of(dodai_core::SurfaceClass::Panel),
        ));
        if self.accent {
            e.insert(widgets::UiAccent);
        }
        if let Some(c) = self.corners {
            e.insert(crate::surface::SurfaceShape {
                corners: Some(c),
                radii: None,
            });
        }
        let (title, sub) = (self.title, self.subheader);
        e.with_children(|c| {
            if let Some(t) = title {
                c.spawn(text(t, TextRole::Control));
            }
            if let Some(s) = sub {
                c.spawn(text(s, TextRole::Muted));
            }
        });
        if let Some(set) = self.scope {
            e.insert(crate::effects::UiEntryScope(set));
            e.insert(crate::effects::UiScopeKey(self.scope_key));
        }
        e
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawning_builders_make_entities() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let w = app.world_mut();
        let mut q = bevy::ecs::world::CommandQueue::default();
        let mut c = Commands::new(&mut q, w);
        Badge::new("1", Tone::Info).dot(true).spawn(&mut c);
        Alert::new(Tone::Info)
            .message("m")
            .banner(true)
            .spawn(&mut c);
        Slider::new(0.5)
            .orientation(Orientation::Vertical)
            .length(90.0)
            .spawn(&mut c);
        ProgressBar::new(0.2).wavy(true).spawn(&mut c);
        ProgressBar::new(0.2)
            .style(ProgressStyle::Hud)
            .spawn(&mut c);
        IndeterminateBar::new().wavy(true).spawn(&mut c);
        CircularProgress::new(0.4)
            .size(24.0)
            .indeterminate(true)
            .spawn(&mut c);
        ScrollArea::new().max_height(100.0).spawn(&mut c);
        Card::new(CardVariant::Filled)
            .width(200.0)
            .headline("h")
            .supporting("s")
            .spawn(&mut c);
        q.apply(app.world_mut());
        let _ = Heading::new("t").level(3).bundle();
        let _ = RangeSlider::new(0.2, 0.8)
            .orientation(Orientation::Vertical)
            .bundle();
        let _ = Skeleton::new().width(10.0).height(4.0).bundle();
    }
}
