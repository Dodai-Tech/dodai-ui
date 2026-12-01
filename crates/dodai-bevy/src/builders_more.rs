//! More spec-named builders (see `builders.rs` and `docs/NAMING.md`).

#![allow(clippy::new_without_default)]

use bevy::prelude::{Bundle, Color, Handle};
use dodai_core::{ButtonVariant, Tone};

/// An orientation gizmo.
pub struct AxisGizmo {
    size: f32,
}

impl AxisGizmo {
    /// A new one. Content: size.
    pub fn new(size: f32) -> Self {
        Self { size }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::gizmo::axis_gizmo(self.size)
    }
}

/// A bar of actions at the bottom edge.
pub struct BottomAppBar {}

impl BottomAppBar {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {}
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::nav::bottom_app_bar()
    }
}

/// A sheet rising from the bottom edge.
pub struct BottomSheet {}

impl BottomSheet {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {}
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (crate::nav::bottom_sheet(), crate::disabled::UiDismiss)
    }
}

/// A sheet at the side.
pub struct SideSheet {
    title: String,
}

impl SideSheet {
    /// A new one. Content: title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
        }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::nav::side_sheet(self.title),
            crate::disabled::UiDismiss,
        )
    }
}

/// Items scrolled horizontally.
pub struct Carousel {
    items: Vec<String>,
    visible: usize,
    disabled: bool,
    selected: usize,
    layout: dodai_core::paging::CarouselLayout,
    item_width: Option<f32>,
    item_height: Option<f32>,
    width: Option<f32>,
    fill: bool,
    motion: Option<dodai_core::motion::Motion>,
}

impl Carousel {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            visible: 3,
            disabled: false,
            selected: 0,
            layout: dodai_core::paging::CarouselLayout::Uncontained,
            item_width: None,
            item_height: None,
            width: None,
            fill: false,
            motion: None,
        }
    }
    /// One item of the carousel.
    #[must_use]
    pub fn item(mut self, item: impl Into<String>) -> Self {
        self.items.push(item.into());
        self
    }
    /// How many items show at once.
    #[must_use]
    pub fn visible(mut self, visible: usize) -> Self {
        self.visible = visible;
        self
    }
    /// Disable paging.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// The first item shown.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }
    /// Item arrangement; the contained layouts ignore `visible` and `item_width`.
    #[must_use]
    pub fn layout(mut self, l: dodai_core::paging::CarouselLayout) -> Self {
        self.layout = l;
        self
    }
    /// Width of each item in px.
    #[must_use]
    pub fn item_width(mut self, px: f32) -> Self {
        self.item_width = Some(px);
        self
    }
    /// Item height in px.
    #[must_use]
    pub fn item_height(mut self, px: f32) -> Self {
        self.item_height = Some(px);
        self
    }
    /// Total width of the row in px.
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// Items share the width of the row, ignoring `item_width`.
    #[must_use]
    pub fn fill(mut self, on: bool) -> Self {
        self.fill = on;
        self
    }
    /// Pace and easing of paging.
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.motion = Some(m);
        self
    }
    /// The bundle to spawn. Listen for `ControlKind::Select` when the arrows page it.
    pub fn bundle(self) -> impl Bundle {
        let labels = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
        let carousel = crate::data::carousel(&labels, self.visible);
        let (selected, width) = (self.selected, self.width);
        (
            carousel,
            crate::data::UiCarouselLayout {
                layout: self.layout,
                item_width: self.item_width,
                width: self.width,
                fill: self.fill,
                item_height: self.item_height,
            },
            crate::disabled::UiDisabled(self.disabled),
            crate::pace::UiMotion(self.motion),
            crate::deferred::Deferred::new(move |e| {
                if let Some(mut c) = e.get_mut::<crate::data::UiCarousel>() {
                    c.start = selected.min(c.len.saturating_sub(c.visible));
                }
                if let (Some(w), Some(mut n)) = (width, e.get_mut::<bevy::prelude::Node>()) {
                    n.width = bevy::prelude::Val::Px(w);
                }
            }),
        )
    }
}

/// A live clock: an analogue dial or a digital readout.
pub struct Clock {
    size: f32,
    face: dodai_core::clock_math::ClockFace,
    seconds: bool,
    digital: bool,
    offset: i32,
}

impl Clock {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            size: 160.0,
            face: dodai_core::clock_math::ClockFace::Analog,
            seconds: true,
            digital: true,
            offset: 0,
        }
    }
    /// Side in px.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    /// The face: `Analog` a dial, `Digital` the readout alone, `Auto` follows the design.
    #[must_use]
    pub fn face(mut self, face: dodai_core::clock_math::ClockFace) -> Self {
        self.face = face;
        self
    }
    /// Show the second hand (default on).
    #[must_use]
    pub fn seconds(mut self, on: bool) -> Self {
        self.seconds = on;
        self
    }
    /// Show `HH:MM:SS` under the dial (default on).
    #[must_use]
    pub fn digital(mut self, on: bool) -> Self {
        self.digital = on;
        self
    }
    /// Offset from UTC in minutes (default 0 = UTC).
    #[must_use]
    pub fn utc_offset_minutes(mut self, minutes: i32) -> Self {
        self.offset = minutes;
        self
    }
    /// Use this machine's time zone.
    #[must_use]
    pub fn local(mut self) -> Self {
        self.offset = crate::time::local_utc_offset_minutes();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::time::clock(self.size),
            crate::time::ClockSettings {
                face: self.face,
                seconds: self.seconds,
                digital: self.digital,
                offset: self.offset,
            },
        )
    }
}

/// Monospace source text.
pub struct CodeBlock {
    code: String,
}

impl CodeBlock {
    /// A new one. Content: code.
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::components::code_block(self.code)
    }
}

/// A palette of swatches.
pub struct ColorPicker {
    colors: Vec<Color>,
    selected: usize,
}

impl ColorPicker {
    /// A new one. Content: colors.
    pub fn new(colors: Vec<Color>) -> Self {
        Self {
            colors,
            selected: 0,
        }
    }
    /// Index of the chosen swatch.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::form::color_picker(&self.colors, self.selected)
    }
}

/// A text field with suggestions.
pub struct Combobox {
    options: Vec<String>,
    placeholder: String,
}

impl Combobox {
    /// A new one. Content: options.
    pub fn new(options: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            options: options.into_iter().map(Into::into).collect(),
            placeholder: String::new(),
        }
    }
    /// Dimmed hint shown while empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self
                .options
                .iter()
                .map(String::as_str)
                .collect::<Vec<&str>>();
            crate::overlay::combobox(&o, self.placeholder)
        }
    }
}

/// A list of commands.
pub struct Command {
    items: Vec<String>,
}

impl Command {
    /// A new one. Content: items.
    pub fn new(items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
        }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::overlay::command(&o)
        }
    }
}

/// A searchable command list in a dialog.
pub struct CommandPalette {
    items: Vec<String>,
}

impl CommandPalette {
    /// A new one. Content: items.
    pub fn new(items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
        }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            (
                crate::overlay::command_palette(&o),
                crate::disabled::UiDismiss,
            )
        }
    }
}

/// A menu opened by secondary click.
pub struct ContextMenu {
    items: Vec<String>,
}

impl ContextMenu {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }
    /// The entries.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::overlay::context_menu(&o)
        }
    }
}

/// A list of choices.
pub struct Menu {
    items: Vec<String>,
}

impl Menu {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }
    /// The entries.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::overlay::menu(&o)
        }
    }
}

/// A button that opens a menu.
pub struct DropdownMenu {
    label: String,
    items: Vec<String>,
}

impl DropdownMenu {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            items: Vec::new(),
        }
    }
    /// The entries.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::overlay::dropdown_menu(self.label, &o)
        }
    }
}

/// A button with a menu beside it.
pub struct SplitButton {
    label: String,
    items: Vec<String>,
}

impl SplitButton {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            items: Vec::new(),
        }
    }
    /// The entries.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::overlay::split_button(self.label, &o)
        }
    }
}

/// A floating button that fans out actions.
pub struct FabMenu {
    items: Vec<String>,
}

impl FabMenu {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }
    /// The actions.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::overlay::fab_menu(&o)
        }
    }
}

/// A floating action button.
pub struct Fab {
    extended: bool,
}

impl Fab {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { extended: false }
    }
    /// Show the label next to the icon.
    #[must_use]
    pub fn extended(mut self, extended: bool) -> Self {
        self.extended = extended;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::components::fab(self.extended)
    }
}

/// A number that counts up to a target.
pub struct CountUp {
    value: f32,
    prefix: String,
    suffix: String,
    decimals: Option<usize>,
    size: Option<f32>,
}

impl CountUp {
    /// A new one. Content: value.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            prefix: String::new(),
            suffix: String::new(),
            decimals: None,
            size: None,
        }
    }
    /// Text before the number.
    #[must_use]
    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.prefix = text.into();
        self
    }
    /// Text after the number.
    #[must_use]
    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.suffix = text.into();
        self
    }
    /// Digits after the decimal point.
    #[must_use]
    pub fn decimals(mut self, digits: usize) -> Self {
        self.decimals = Some(digits);
        self
    }
    /// Font size in px (default: the theme's large size).
    #[must_use]
    pub fn size(mut self, px: f32) -> Self {
        self.size = Some(px);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut count = crate::time::UiCountUp::to(self.value);
        count.prefix = self.prefix;
        count.suffix = self.suffix;
        count.decimals = self.decimals;
        (
            crate::time::count_up_with(count),
            crate::time::CountSize(self.size),
        )
    }
}

/// Typed date entry.
pub struct DateInput {}

impl DateInput {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {}
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::time::date_input()
    }
}

/// Typed time entry.
pub struct TimeInput {}

impl TimeInput {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {}
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::time::time_input()
    }
}

/// A month calendar.
pub struct DatePicker {
    year: i32,
    month: u32,
}

impl DatePicker {
    /// A new one. Content: year, month.
    pub fn new(year: i32, month: u32) -> Self {
        Self { year, month }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::time::date_picker(dodai_core::calendar::Date::new(self.year, self.month, 1))
    }
}

/// Pick a range of dates.
pub struct DateTimeRangePicker {
    year: i32,
    month: u32,
}

impl DateTimeRangePicker {
    /// A new one. Content: year, month.
    pub fn new(year: i32, month: u32) -> Self {
        Self { year, month }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::time::date_time_range_picker(dodai_core::calendar::Date::new(
            self.year, self.month, 1,
        ))
    }
}

/// Pick a time of day.
pub struct TimePicker {
    hour: u32,
    minute: u32,
}

impl TimePicker {
    /// A new one. Content: hour, minute.
    pub fn new(hour: u32, minute: u32) -> Self {
        Self { hour, minute }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::time::time_picker(self.hour, self.minute)
    }
}

/// Pick a date and a time.
pub struct DateTimePicker {
    year: i32,
    month: u32,
    hour: u32,
    minute: u32,
}

impl DateTimePicker {
    /// A new one. Content: year, month.
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month,
            hour: 0,
            minute: 0,
        }
    }
    /// Initial hour (0..24).
    #[must_use]
    pub fn hour(mut self, hour: u32) -> Self {
        self.hour = hour;
        self
    }
    /// Initial minute.
    #[must_use]
    pub fn minute(mut self, minute: u32) -> Self {
        self.minute = minute;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::time::date_time_picker(
            dodai_core::calendar::Date::new(self.year, self.month, 1),
            self.hour,
            self.minute,
        )
    }
}

/// Counts up with laps.
pub struct Stopwatch {
    max_laps: usize,
}

impl Stopwatch {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { max_laps: 5 }
    }
    /// How many of the newest laps to list (default 5).
    #[must_use]
    pub fn max_laps(mut self, n: usize) -> Self {
        self.max_laps = n;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::time::stopwatch(),
            crate::time::StopwatchSettings(self.max_laps),
        )
    }
}

/// Counts down.
pub struct Timer {
    total_ms: u64,
    size: Option<f32>,
}

impl Timer {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            total_ms: 5 * 60_000,
            size: None,
        }
    }
    /// Duration in seconds.
    #[must_use]
    pub fn seconds(mut self, seconds: u64) -> Self {
        self.total_ms = seconds * 1000;
        self
    }
    /// Duration in minutes.
    #[must_use]
    pub fn minutes(mut self, minutes: u64) -> Self {
        self.total_ms = minutes * 60_000;
        self
    }
    /// Width in px.
    #[must_use]
    pub fn size(mut self, px: f32) -> Self {
        self.size = Some(px);
        self
    }
    /// The bundle to spawn. Listen for `ControlKind::Finish` when it reaches zero.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::time::timer_ms(self.total_ms),
            crate::time::TimerWidth(self.size),
        )
    }
}

/// Tap to measure a tempo.
pub struct TapTempo {
    beats: usize,
}

impl TapTempo {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { beats: 4 }
    }
    /// Beats per bar in the metronome lights (default 4).
    #[must_use]
    pub fn beats(mut self, beats: usize) -> Self {
        self.beats = beats;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::time::tap_tempo_beats(self.beats)
    }
}

/// A target for dropped files.
pub struct FileDropZone {
    title: String,
}

impl FileDropZone {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            title: String::new(),
        }
    }
    /// Text of the zone.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::form::file_drop_zone(self.title)
    }
}

/// A labelled control with a message.
pub struct FormField {
    label: String,
}

impl FormField {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
        }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::form::form_field(self.label, crate::widgets::text_input(""), None)
    }
}

/// A scene to frost behind.
pub struct FrostedScene {
    width: f32,
    height: f32,
}

impl FrostedScene {
    /// A new one. Content: width, height.
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::effects::frosted_scene(self.width, self.height)
    }
}

/// A dialog filling the screen.
pub struct FullScreenDialog {
    title: String,
}

impl FullScreenDialog {
    /// A new one. Content: title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
        }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::overlay::full_screen_dialog(self.title),
            crate::disabled::UiDismiss,
        )
    }
}

/// A card shown while hovering a trigger.
pub struct HoverCard {
    trigger: String,
    title: String,
    content: String,
}

impl HoverCard {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            trigger: String::new(),
            title: String::new(),
            content: String::new(),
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
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::overlay::hover_card(self.trigger, self.title, self.content)
    }
}

/// An icon with a count.
pub struct IconBadge {
    icon: dodai_icons::IconId,
    count: String,
    tone: Tone,
}

impl IconBadge {
    /// A new one. Content: icon, count.
    pub fn new(icon: dodai_icons::IconId, count: impl Into<String>) -> Self {
        Self {
            icon,
            count: count.into(),
            tone: Tone::Info,
        }
    }
    /// Colour by status tone.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::form::icon_badge(self.icon, self.count, self.tone)
    }
}

/// A button with only an icon.
pub struct IconButton {
    disabled: bool,
    glyph: dodai_icons::IconId,
    variant: ButtonVariant,
}

impl IconButton {
    /// A new one. Content: glyph.
    pub fn new(glyph: dodai_icons::IconId) -> Self {
        Self {
            disabled: false,
            glyph,
            variant: ButtonVariant::Primary,
        }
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
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::form::icon_button(self.glyph, self.variant),
            crate::disabled::UiDisabled(self.disabled),
        )
    }
}

/// A pulsing indicator.
pub struct LoadingIndicator {
    size: f32,
    contained: bool,
    cycle: Option<f32>,
}

impl LoadingIndicator {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            size: 32.0,
            contained: false,
            cycle: None,
        }
    }
    /// Draw inside a filled container.
    #[must_use]
    pub fn contained(mut self, on: bool) -> Self {
        self.contained = on;
        self
    }
    /// Override the cycle duration.
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.cycle = Some(m.duration.as_secs_f32());
        self
    }
    /// Side in px.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    /// Spawn it (a container disc with the spinner inside when `contained`).
    pub fn spawn<'a>(
        self,
        commands: &'a mut bevy::prelude::Commands,
    ) -> bevy::ecs::system::EntityCommands<'a> {
        use bevy::prelude::*;
        let pace = crate::pace::UiPace::new(dodai_core::motion::Playback::Loop, self.cycle);
        if !self.contained {
            let mut e = commands.spawn(crate::form::loading_indicator(self.size));
            e.insert(pace);
            return e;
        }
        let spinner = commands
            .spawn((crate::form::loading_indicator(self.size), pace))
            .id();
        let mut e = commands.spawn((
            crate::surface::Surface::default(),
            crate::kit::UiContainerFill,
            Node {
                width: Val::Px(self.size * 1.5),
                height: Val::Px(self.size * 1.5),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
        ));
        e.add_child(spinner);
        e
    }
}

/// A field with a prefix and suffix.
pub struct InputBox {
    placeholder: String,
    prefix: Option<String>,
    suffix: Option<String>,
}

impl InputBox {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            placeholder: String::new(),
            prefix: None,
            suffix: None,
        }
    }
    /// Dimmed hint shown while empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// Text before the input.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }
    /// Text after the input.
    #[must_use]
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::form::input_box(
            self.placeholder,
            self.prefix.as_deref(),
            self.suffix.as_deref(),
        )
    }
}

/// A keyboard key.
pub struct Kbd {
    key: String,
    corners: Option<dodai_core::Corners>,
}

impl Kbd {
    /// A new one. Content: key.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            corners: None,
        }
    }
    /// Cut (or round) only these corners instead of the design's.
    #[must_use]
    pub fn corners(mut self, c: dodai_core::Corners) -> Self {
        self.corners = Some(c);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let corners = self.corners;
        (
            crate::components::kbd(self.key),
            crate::deferred::Deferred::new(move |e| {
                if let Some(c) = corners {
                    e.insert(crate::surface::SurfaceShape {
                        corners: Some(c),
                        radii: None,
                    });
                }
            }),
        )
    }
}

/// A rotary control.
pub struct Knob {
    disabled: bool,
    value: f32,
    min: f32,
    max: f32,
    size: f32,
}

impl Knob {
    /// A new one. Content: value.
    pub fn new(value: f32) -> Self {
        Self {
            disabled: false,
            value,
            min: 0.0,
            max: 1.0,
            size: 64.0,
        }
    }
    /// Lowest value.
    #[must_use]
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }
    /// Highest value.
    #[must_use]
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }
    /// Side in px.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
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
            crate::knob::knob(self.value, self.min, self.max, self.size),
            crate::disabled::UiDisabled(self.disabled),
        )
    }
}

/// A number with plus and minus.
pub struct NumberStepper {
    value: f32,
    min: f32,
    max: f32,
    step: f32,
}

impl NumberStepper {
    /// A new one. Content: value.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            min: 0.0,
            max: 100.0,
            step: 1.0,
        }
    }
    /// Lowest value.
    #[must_use]
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }
    /// Highest value.
    #[must_use]
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }
    /// Amount per press.
    #[must_use]
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::form::number_stepper(self.value, self.min, self.max, self.step)
    }
}

/// One box per digit of a code.
pub struct OtpInput {
    len: usize,
}

impl OtpInput {
    /// A new one. Content: len.
    pub fn new(len: usize) -> Self {
        Self { len }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::form::otp_input(self.len)
    }
}

/// A field that turns entries into tags.
pub struct TagField {
    tags: Vec<String>,
}

impl TagField {
    /// A new one. Content: tags.
    pub fn new(tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            tags: tags.into_iter().map(Into::into).collect(),
        }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.tags.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::form::tag_field(&o)
        }
    }
}

/// Destinations along the bottom.
pub struct NavigationBar {
    items: Vec<String>,
    selected: usize,
}

impl NavigationBar {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            selected: 0,
        }
    }
    /// One destination.
    #[must_use]
    pub fn item(mut self, item: impl Into<String>) -> Self {
        self.items.push(item.into());
        self
    }
    /// Index of the active destination.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::nav::navigation_bar(&o, self.selected)
        }
    }
}

/// Destinations along the side.
pub struct NavigationRail {
    items: Vec<String>,
    selected: usize,
}

impl NavigationRail {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            selected: 0,
        }
    }
    /// One destination.
    #[must_use]
    pub fn item(mut self, item: impl Into<String>) -> Self {
        self.items.push(item.into());
        self
    }
    /// Index of the active destination.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::nav::navigation_rail(&o, self.selected)
        }
    }
}

/// A list of destinations with a title.
pub struct NavigationDrawer {
    headline: String,
    items: Vec<String>,
    selected: usize,
}

impl NavigationDrawer {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            headline: String::new(),
            items: Vec::new(),
            selected: 0,
        }
    }
    /// Title above the destinations.
    #[must_use]
    pub fn headline(mut self, headline: impl Into<String>) -> Self {
        self.headline = headline.into();
        self
    }
    /// One destination.
    #[must_use]
    pub fn item(mut self, item: impl Into<String>) -> Self {
        self.items.push(item.into());
        self
    }
    /// Index of the active destination.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::nav::navigation_drawer(&self.headline, &o, self.selected)
        }
    }
}

/// A navigation drawer over a scrim.
pub struct ModalDrawer {
    headline: String,
    items: Vec<String>,
    selected: usize,
}

impl ModalDrawer {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            headline: String::new(),
            items: Vec::new(),
            selected: 0,
        }
    }
    /// Title above the destinations.
    #[must_use]
    pub fn headline(mut self, headline: impl Into<String>) -> Self {
        self.headline = headline.into();
        self
    }
    /// One destination.
    #[must_use]
    pub fn item(mut self, item: impl Into<String>) -> Self {
        self.items.push(item.into());
        self
    }
    /// Index of the active destination.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            (
                crate::nav::modal_drawer(&self.headline, &o, self.selected),
                crate::disabled::UiDismiss,
            )
        }
    }
}

/// One destination.
pub struct NavigationItem {
    label: String,
    selected: bool,
}

impl NavigationItem {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            selected: false,
        }
    }
    /// The active destination.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::nav::navigation_item(self.label, self.selected)
    }
}

/// A title bar.
pub struct TopAppBar {
    title: String,
}

impl TopAppBar {
    /// A new one. Content: title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
        }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::nav::top_app_bar(self.title)
    }
}

/// A search field.
pub struct SearchBar {
    placeholder: String,
}

impl SearchBar {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            placeholder: String::new(),
        }
    }
    /// Dimmed hint shown while empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::nav::search_bar(self.placeholder)
    }
}

/// A search field with results.
pub struct SearchView {
    items: Vec<String>,
    placeholder: String,
}

impl SearchView {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            placeholder: String::new(),
        }
    }
    /// The results.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// Dimmed hint shown while empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::nav::search_view(self.placeholder, &o)
        }
    }
}

/// A layout that switches at a width.
pub struct ResponsiveShell {
    breakpoint: f32,
}

impl ResponsiveShell {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { breakpoint: 720.0 }
    }
    /// Width in px at which it switches.
    #[must_use]
    pub fn breakpoint(mut self, breakpoint: f32) -> Self {
        self.breakpoint = breakpoint;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::nav::responsive_shell(self.breakpoint)
    }
}

/// Nested rows that open and close.
pub struct TreeView {
    items: Vec<crate::nav::TreeItem>,
}

impl TreeView {
    /// A new one. Content: items.
    pub fn new(items: Vec<crate::nav::TreeItem>) -> Self {
        Self { items }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::nav::tree_view(self.items)
    }
}

/// A tree used as navigation.
pub struct TreeNavigation {
    items: Vec<crate::nav::TreeItem>,
}

impl TreeNavigation {
    /// A new one. Content: items.
    pub fn new(items: Vec<crate::nav::TreeItem>) -> Self {
        Self { items }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::nav::tree_navigation(self.items)
    }
}

/// A floating panel.
pub struct Popover {}

impl Popover {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {}
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::components::popover()
    }
}

/// A tooltip with a title and body.
pub struct RichTooltip {
    title: String,
    body: String,
}

impl RichTooltip {
    /// A new one. Content: title, body.
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
        }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::components::rich_tooltip(self.title, self.body)
    }
}

/// A tooltip in the design's own style.
pub struct DodaiTooltip {
    text: String,
}

impl DodaiTooltip {
    /// A new one. Content: text.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::overlay::dodai_tooltip(self.text)
    }
}

/// A row of actions.
pub struct Toolbar {
    floating: bool,
    vibrant: bool,
}

impl Toolbar {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            floating: false,
            vibrant: false,
        }
    }
    /// Float above the content.
    #[must_use]
    pub fn floating(mut self, floating: bool) -> Self {
        self.floating = floating;
        self
    }
    /// Use the vibrant colours.
    #[must_use]
    pub fn vibrant(mut self, vibrant: bool) -> Self {
        self.vibrant = vibrant;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::components::toolbar(self.floating, self.vibrant)
    }
}

/// A list that follows the scroll position.
pub struct ScrollSpy {
    sections: Vec<String>,
}

impl ScrollSpy {
    /// A new one. Content: sections.
    pub fn new(sections: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            sections: sections.into_iter().map(Into::into).collect(),
        }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self
                .sections
                .iter()
                .map(String::as_str)
                .collect::<Vec<&str>>();
            crate::data::scroll_spy(&o)
        }
    }
}

/// Items that snap into place.
pub struct SnapStack {
    items: Vec<String>,
    selected: usize,
    height: f32,
    dots: bool,
    arrows: bool,
    autoplay: Option<f32>,
    motion: Option<dodai_core::motion::Motion>,
}

impl SnapStack {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            selected: 0,
            height: 200.0,
            dots: true,
            arrows: false,
            autoplay: None,
            motion: None,
        }
    }
    /// Add a page.
    #[must_use]
    pub fn item(mut self, item: impl Into<String>) -> Self {
        self.items.push(item.into());
        self
    }
    /// Add pages.
    #[must_use]
    pub fn items<S: Into<String>>(mut self, items: impl IntoIterator<Item = S>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }
    /// The page shown first.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }
    /// Height of one page in px (default 200).
    #[must_use]
    pub fn height(mut self, px: f32) -> Self {
        self.height = px;
        self
    }
    /// Show the page dots (default on).
    #[must_use]
    pub fn dots(mut self, on: bool) -> Self {
        self.dots = on;
        self
    }
    /// Show chevron buttons that turn a page (default off).
    #[must_use]
    pub fn arrows(mut self, on: bool) -> Self {
        self.arrows = on;
        self
    }
    /// Turn a page by itself every `secs` seconds, back and forth, until the user turns one.
    #[must_use]
    pub fn autoplay(mut self, secs: f32) -> Self {
        self.autoplay = Some(secs);
        self
    }
    /// Pace and easing of the page change.
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.motion = Some(m);
        self
    }
    /// The bundle to spawn. Listen for `ControlKind::Select` when a page turns.
    pub fn bundle(self) -> impl Bundle {
        use crate::data::{SnapArrow, SnapChrome, SnapDot};
        use crate::kit::{kit, kit_pressable, Kit};
        use bevy::ecs::spawn::{SpawnRelated, SpawnWith};
        use bevy::prelude::{children, default, ChildOf, Children, JustifyContent, Node, Val};
        let len = self.items.len();
        let (items, dots, arrows, selected) = (self.items, self.dots, self.arrows, self.selected);
        let auto = self.autoplay;
        (
            crate::data::snap_stack(len),
            crate::data::UiSnapHeight(self.height),
            crate::pace::UiMotion(self.motion),
            crate::deferred::Deferred::new(move |e| {
                if let Some(mut s) = e.get_mut::<crate::data::UiSnapStack>() {
                    s.page = selected.min(len.saturating_sub(1));
                }
                if let Some(secs) = auto {
                    e.insert(crate::data::UiSnapAuto::every(secs));
                }
            }),
            Children::spawn(SpawnWith(
                move |c: &mut bevy::ecs::relationship::RelatedSpawner<ChildOf>| {
                    for label in items {
                        c.spawn((
                            kit(Kit::Card(dodai_core::CardVariant::Outlined)),
                            Node {
                                width: Val::Percent(100.0),
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            children![crate::widgets::text(
                                label,
                                crate::widgets::TextRole::Content
                            )],
                        ));
                    }
                    if arrows {
                        for d in [-1, 1] {
                            c.spawn((
                                SnapChrome,
                                SnapArrow(d),
                                kit_pressable(Kit::Chip { selected: false }),
                                children![crate::parts::glyph(
                                    if d < 0 {
                                        crate::parts::Glyph::ChevronUp
                                    } else {
                                        crate::parts::Glyph::ChevronDown
                                    },
                                    18
                                )],
                            ));
                        }
                    }
                    if dots {
                        for i in 0..len {
                            c.spawn((
                                SnapChrome,
                                SnapDot(i),
                                kit(Kit::Dot(None)),
                                Node {
                                    width: Val::Px(8.0),
                                    height: Val::Px(8.0),
                                    ..default()
                                },
                            ));
                        }
                    }
                },
            )),
        )
    }
}

/// Two panes with a draggable divider.
pub struct SplitPane {
    ratio: f32,
}

impl SplitPane {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { ratio: 0.5 }
    }
    /// Share of the first pane (0..1).
    #[must_use]
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.ratio = ratio;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::data::split_pane(self.ratio)
    }
}

/// A grid of pages.
pub struct PageGrid {}

impl PageGrid {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {}
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::data::page_grid()
    }
}

/// A table with sorting.
pub struct DataTable {
    columns: Vec<crate::data::Column>,
    rows: Vec<Vec<String>>,
    filter: String,
    height: Option<f32>,
    selectable: bool,
}

impl DataTable {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            rows: Vec::new(),
            filter: String::new(),
            height: None,
            selectable: false,
        }
    }
    /// The columns.
    #[must_use]
    pub fn columns(mut self, columns: Vec<crate::data::Column>) -> Self {
        self.columns = columns;
        self
    }
    /// The rows of cells.
    #[must_use]
    pub fn rows(mut self, rows: Vec<Vec<String>>) -> Self {
        self.rows = rows;
        self
    }
    /// Show only rows containing this text.
    #[must_use]
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = filter.into();
        self
    }
    /// Viewport height in px; the rows scroll inside it.
    #[must_use]
    pub fn height(mut self, px: f32) -> Self {
        self.height = Some(px);
        self
    }
    /// Add a checkbox column with select-all; the table sends `Change` and keeps the checked
    /// source rows in `UiDataTable::selected`.
    #[must_use]
    pub fn selectable(mut self, on: bool) -> Self {
        self.selectable = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::data::data_table_with(
            self.columns,
            self.rows,
            &self.filter,
            self.height,
            self.selectable,
        )
    }
}

/// A table.
pub struct Table {
    columns: Vec<crate::data::Column>,
    rows: Vec<Vec<String>>,
}

impl Table {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            rows: Vec::new(),
        }
    }
    /// The columns.
    #[must_use]
    pub fn columns(mut self, columns: Vec<crate::data::Column>) -> Self {
        self.columns = columns;
        self
    }
    /// The rows of cells.
    #[must_use]
    pub fn rows(mut self, rows: Vec<Vec<String>>) -> Self {
        self.rows = rows;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::data::table(self.columns, self.rows)
    }
}

/// Rows of content.
pub struct List {
    items: Vec<crate::data::ListRow>,
}

impl List {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }
    /// The rows.
    #[must_use]
    pub fn items(mut self, items: Vec<crate::data::ListRow>) -> Self {
        self.items = items;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::data::list(self.items)
    }
}

/// Pick a theme.
pub struct ThemeSelector {
    theme: crate::DodaiTheme,
}

impl ThemeSelector {
    /// A new one. Content: theme.
    pub fn new(theme: crate::DodaiTheme) -> Self {
        Self { theme }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::themes::theme_selector(&self.theme)
    }
}

/// Pick a design system.
pub struct DesignSystemSelector {
    theme: crate::DodaiTheme,
}

impl DesignSystemSelector {
    /// A new one. Content: theme.
    pub fn new(theme: crate::DodaiTheme) -> Self {
        Self { theme }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::themes::design_system_selector(&self.theme)
    }
}

/// One choice in a list.
pub struct SelectOption {
    label: String,
    selected: bool,
    index: usize,
}

impl SelectOption {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            selected: false,
            index: 0,
        }
    }
    /// The chosen option.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// Position in its list.
    #[must_use]
    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::overlay::select_option(self.label, self.selected, self.index)
    }
}

/// A picture.
pub struct Image {
    width: f32,
    height: f32,
    source: Option<Handle<bevy::prelude::Image>>,
}

impl Image {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            width: 100.0,
            height: 100.0,
            source: None,
        }
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    /// Height in px.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
    /// The image to draw.
    #[must_use]
    pub fn source(mut self, source: Handle<bevy::prelude::Image>) -> Self {
        self.source = Some(source);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::data::image(self.source, self.width, self.height)
    }
}

/// A dialog with a message and actions.
pub struct DialogCard {
    title: String,
    message: String,
    actions: Vec<String>,
}

impl DialogCard {
    /// A new one. Content: title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            message: String::new(),
            actions: Vec::new(),
        }
    }
    /// Body text.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }
    /// Button labels, the last is the primary.
    #[must_use]
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.actions = actions.into_iter().map(Into::into).collect();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self
                .actions
                .iter()
                .map(String::as_str)
                .collect::<Vec<&str>>();
            crate::overlay::dialog_card(self.title, self.message, &o)
        }
    }
}

/// A track with a marker over the chosen label.
pub struct SelectionTrack {
    labels: Vec<String>,
    selected: usize,
    marker: crate::effects::SelectionMarker,
}

impl SelectionTrack {
    /// A new one. Content: labels.
    pub fn new(labels: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            labels: labels.into_iter().map(Into::into).collect(),
            selected: 0,
            marker: crate::effects::SelectionMarker::Fill,
        }
    }
    /// Index of the chosen label.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// The marker drawn.
    #[must_use]
    pub fn marker(mut self, marker: crate::effects::SelectionMarker) -> Self {
        self.marker = marker;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self
                .labels
                .iter()
                .map(String::as_str)
                .collect::<Vec<&str>>();
            crate::effects::selection_track(&o, self.selected, self.marker)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builder_makes_a_bundle() {
        fn is_bundle(_: impl Bundle) {}
        is_bundle(AxisGizmo::new(1.0).bundle());
        is_bundle(BottomAppBar::new().bundle());
        is_bundle(BottomSheet::new().bundle());
        is_bundle(SideSheet::new("x").bundle());
        is_bundle(Carousel::new().bundle());
        is_bundle(Clock::new().bundle());
        is_bundle(CodeBlock::new("x").bundle());
        is_bundle(ColorPicker::new(vec![Color::WHITE]).bundle());
        is_bundle(Combobox::new(["a", "b"]).bundle());
        is_bundle(Command::new(["a", "b"]).bundle());
        is_bundle(CommandPalette::new(["a", "b"]).bundle());
        is_bundle(ContextMenu::new().bundle());
        is_bundle(Menu::new().bundle());
        is_bundle(DropdownMenu::new("x").bundle());
        is_bundle(SplitButton::new("x").bundle());
        is_bundle(FabMenu::new().bundle());
        is_bundle(Fab::new().bundle());
        is_bundle(CountUp::new(1.0).bundle());
        is_bundle(DateInput::new().bundle());
        is_bundle(TimeInput::new().bundle());
        is_bundle(DatePicker::new(2026, 1).bundle());
        is_bundle(DateTimeRangePicker::new(2026, 1).bundle());
        is_bundle(TimePicker::new(1, 1).bundle());
        is_bundle(DateTimePicker::new(2026, 1).bundle());
        is_bundle(Stopwatch::new().bundle());
        is_bundle(Timer::new().bundle());
        is_bundle(TapTempo::new().bundle());
        is_bundle(FileDropZone::new().bundle());
        is_bundle(FormField::new("x").bundle());
        is_bundle(FrostedScene::new(1.0, 1.0).bundle());
        is_bundle(FullScreenDialog::new("x").bundle());
        is_bundle(HoverCard::new().bundle());
        is_bundle(IconBadge::new(dodai_icons::IconId::Check, "x").bundle());
        is_bundle(IconButton::new(dodai_icons::IconId::Check).bundle());
        let _ = LoadingIndicator::new().contained(true);
        is_bundle(InputBox::new().bundle());
        is_bundle(Kbd::new("x").bundle());
        is_bundle(Knob::new(1.0).bundle());
        is_bundle(NumberStepper::new(1.0).bundle());
        is_bundle(OtpInput::new(3).bundle());
        is_bundle(TagField::new(["a", "b"]).bundle());
        is_bundle(NavigationBar::new().bundle());
        is_bundle(NavigationRail::new().bundle());
        is_bundle(NavigationDrawer::new().bundle());
        is_bundle(ModalDrawer::new().bundle());
        is_bundle(NavigationItem::new("x").bundle());
        is_bundle(TopAppBar::new("x").bundle());
        is_bundle(SearchBar::new().bundle());
        is_bundle(SearchView::new().bundle());
        is_bundle(ResponsiveShell::new().bundle());
        is_bundle(TreeView::new(vec![]).bundle());
        is_bundle(TreeNavigation::new(vec![]).bundle());
        is_bundle(Popover::new().bundle());
        is_bundle(RichTooltip::new("x", "x").bundle());
        is_bundle(DodaiTooltip::new("x").bundle());
        is_bundle(Toolbar::new().bundle());
        is_bundle(ScrollSpy::new(["a", "b"]).bundle());
        is_bundle(SnapStack::new().items(["a", "b"]).bundle());
        is_bundle(SplitPane::new().bundle());
        is_bundle(PageGrid::new().bundle());
        is_bundle(DataTable::new().bundle());
        is_bundle(Table::new().bundle());
        is_bundle(List::new().bundle());
        is_bundle(ThemeSelector::new(crate::DodaiTheme::default()).bundle());
        is_bundle(DesignSystemSelector::new(crate::DodaiTheme::default()).bundle());
        is_bundle(SelectOption::new("x").bundle());
        is_bundle(Image::new().bundle());
        is_bundle(DialogCard::new("x").bundle());
        is_bundle(SelectionTrack::new(["a", "b"]).bundle());
    }
}
