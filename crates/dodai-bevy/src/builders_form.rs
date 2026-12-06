//! Form builders with their spec properties: text fields, validation, one-time codes, pickers
//! (see `docs/NAMING.md`).

use bevy::ecs::relationship::RelatedSpawner;
use bevy::ecs::spawn::SpawnWith;
use bevy::prelude::*;
use dodai_core::calendar::Date;
use dodai_core::Tone;

use crate::deferred::Later;
use crate::kit::{kit, Kit};
use crate::systems::FocusedInput;
use crate::widgets::{self, text, UiFieldLook, UiTextInput};
use widgets::TextRole;

type Spawner<'a> = RelatedSpawner<'a, ChildOf>;
type ChildPart = Box<dyn FnOnce(&mut Spawner) + Send + Sync>;
type LaterPart = Box<dyn FnOnce(&mut Later) + Send + Sync>;

// ------------------------------------------------------------------ text input

/// A single-line field, or a textarea.
pub struct TextInput {
    placeholder: String,
    lines: u8,
    password: bool,
    value: String,
    label: Option<String>,
    look: UiFieldLook,
    corners: Option<dodai_core::Corners>,
    disabled: bool,
}

impl TextInput {
    /// The text the field starts with.
    pub fn text(&self) -> &str {
        &self.value
    }
    /// An empty single-line field.
    pub fn new() -> Self {
        Self {
            placeholder: String::new(),
            lines: 1,
            password: false,
            value: String::new(),
            label: None,
            look: UiFieldLook::default(),
            corners: None,
            disabled: false,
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
    /// Initial text.
    #[must_use]
    pub fn value(mut self, v: impl Into<String>) -> Self {
        self.value = v.into();
        self
    }
    /// A floating label: it sits in the empty, unfocused field and moves up onto the border.
    #[must_use]
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    /// The Material filled field (a tonal container, no outline) instead of the outlined one.
    #[must_use]
    pub fn filled(mut self, on: bool) -> Self {
        self.look.filled = on;
        self
    }
    /// No container (no fill, border, glow or height), for embedding in another surface.
    #[must_use]
    pub fn bare(mut self, on: bool) -> Self {
        self.look.bare = on;
        self
    }
    /// Cut (or round) only these corners instead of the design's.
    #[must_use]
    pub fn corners(mut self, c: dodai_core::Corners) -> Self {
        self.corners = Some(c);
        self
    }
    /// Ignore the pointer and keyboard.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// The bundle to spawn. Enter on a single-line field sends `ControlKind::Submit`.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        let (value, corners) = (self.value, self.corners);
        later.then(move |e| {
            if let Some(mut i) = e.get_mut::<UiTextInput>() {
                if i.value.is_empty() {
                    i.value = value;
                }
            }
            if let Some(c) = corners {
                e.insert(crate::surface::SurfaceShape {
                    corners: Some(c),
                    radii: None,
                });
            }
        });
        if let Some(l) = self.label {
            later.child((
                text(l, TextRole::Caption),
                FloatLabel,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(12.0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        }
        (
            widgets::text_field(self.placeholder, self.password, self.lines),
            self.look,
            crate::disabled::UiDisabled(self.disabled),
            later.into_deferred(),
        )
    }
}

impl Default for TextInput {
    fn default() -> Self {
        Self::new()
    }
}

/// The label of a field that floats between the field and its border.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct FloatLabel;

/// Keeps each floating label in the field while it is empty and unfocused, and on its border
/// otherwise.
pub(crate) fn float_labels(
    focus: Res<FocusedInput>,
    fields: Query<(Entity, &UiTextInput, &Children)>,
    mut labels: Query<&mut Node, With<FloatLabel>>,
) {
    for (e, i, kids) in &fields {
        let inside = i.value.is_empty() && focus.0 != Some(e);
        let top = Val::Px(if inside { 14.0 } else { -8.0 });
        for k in kids.iter() {
            if let Ok(mut n) = labels.get_mut(k) {
                if n.top != top {
                    n.top = top;
                }
            }
        }
    }
}

// ------------------------------------------------------------------ form field

/// A label, a control, and a help or validation line.
pub struct FormField {
    label: String,
    required: bool,
    help: Option<String>,
    state: crate::form::FieldState,
    child: Option<ChildPart>,
}

impl FormField {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            required: false,
            help: None,
            state: crate::form::FieldState::Default,
            child: None,
        }
    }
    /// The control the label is for.
    #[must_use]
    pub fn child(mut self, control: impl Bundle) -> Self {
        self.child = Some(Box::new(move |c: &mut Spawner| {
            c.spawn(control);
        }));
        self
    }
    /// Append a red `*` to the label.
    #[must_use]
    pub fn required(mut self, on: bool) -> Self {
        self.required = on;
        self
    }
    /// A muted hint under the control (hidden while a validation message shows).
    #[must_use]
    pub fn help(mut self, t: impl Into<String>) -> Self {
        self.help = Some(t.into());
        self
    }
    /// An error message and the error state.
    #[must_use]
    pub fn error(mut self, t: impl Into<String>) -> Self {
        self.state = crate::form::FieldState::Error(t.into());
        self
    }
    /// A warning message and the warning state.
    #[must_use]
    pub fn warning(mut self, t: impl Into<String>) -> Self {
        self.state = crate::form::FieldState::Warning(t.into());
        self
    }
    /// A success message and the success state.
    #[must_use]
    pub fn success(mut self, t: impl Into<String>) -> Self {
        self.state = crate::form::FieldState::Success(t.into());
        self
    }
    /// The validation state with its message.
    #[must_use]
    pub fn state(mut self, s: crate::form::FieldState) -> Self {
        self.state = s;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        use crate::form::FieldState as S;
        let (label, required, help, state, child) =
            (self.label, self.required, self.help, self.state, self.child);
        (
            Node {
                flex_direction: FlexDirection::Column,
                width: Val::Percent(100.0),
                row_gap: Val::Px(4.0),
                ..default()
            },
            Children::spawn(SpawnWith(move |c: &mut Spawner| {
                c.spawn((
                    Node {
                        column_gap: Val::Px(2.0),
                        ..default()
                    },
                    Children::spawn(SpawnWith(move |r: &mut Spawner| {
                        r.spawn(text(label, TextRole::Label));
                        if required {
                            r.spawn((
                                text("*", TextRole::Label),
                                crate::builders_menu::UiDanger(true),
                            ));
                        }
                    })),
                ));
                if let Some(child) = child {
                    child(c);
                }
                let (tone, msg) = match &state {
                    S::Error(m) => (Some(Tone::Danger), Some(m.clone())),
                    S::Warning(m) => (Some(Tone::Warning), Some(m.clone())),
                    S::Success(m) => (Some(Tone::Success), Some(m.clone())),
                    S::Hint(m) => (None, Some(m.clone())),
                    S::Default => (None, None),
                };
                match (tone, msg) {
                    (Some(t), Some(m)) => {
                        c.spawn((
                            Node {
                                column_gap: Val::Px(6.0),
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            Children::spawn(SpawnWith(move |r: &mut Spawner| {
                                r.spawn((
                                    kit(Kit::Dot(Some(t))),
                                    Node {
                                        width: Val::Px(8.0),
                                        height: Val::Px(8.0),
                                        ..default()
                                    },
                                ));
                                r.spawn(text(m, TextRole::Caption));
                            })),
                        ));
                    }
                    (None, Some(m)) => {
                        c.spawn(text(m, TextRole::Muted));
                    }
                    _ => {
                        if let Some(h) = help {
                            c.spawn(text(h, TextRole::Muted));
                        }
                    }
                }
            })),
        )
    }
}

// ------------------------------------------------------------------ one-time code

/// One box per character of a code.
pub struct OtpInput {
    len: usize,
    value: String,
    alphanumeric: bool,
    disabled: bool,
    masked: bool,
}

impl OtpInput {
    /// A new one. Content: len.
    pub fn new(len: usize) -> Self {
        Self {
            len,
            value: String::new(),
            alphanumeric: false,
            disabled: false,
            masked: false,
        }
    }
    /// Fill the cells (a demo, or restoring a draft); typing still edits them.
    #[must_use]
    pub fn value(mut self, v: impl Into<String>) -> Self {
        self.value = v.into();
        self
    }
    /// Accept letters as well as digits.
    #[must_use]
    pub fn alphanumeric(mut self, on: bool) -> Self {
        self.alphanumeric = on;
        self
    }
    /// Ignore the pointer and keyboard.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// Show a bullet instead of the character.
    #[must_use]
    pub fn masked(mut self, on: bool) -> Self {
        self.masked = on;
        self
    }
    /// The bundle to spawn. Filling every cell sends `ControlKind::Complete` once.
    pub fn bundle(self) -> impl Bundle {
        let (value, masked, len) = (self.value, self.masked, self.len);
        let mut later = Later::default();
        later.then(move |e| {
            let kids: Vec<Entity> = e
                .get::<Children>()
                .map(|c| c.iter().collect())
                .unwrap_or_default();
            let chars: Vec<char> = value.chars().collect();
            e.world_scope(|w| {
                for (i, k) in kids.into_iter().enumerate() {
                    if let Some(mut input) = w.get_mut::<UiTextInput>(k) {
                        input.masked = masked;
                        if let Some(c) = chars.get(i) {
                            input.value = c.to_string();
                        }
                    }
                }
            });
        });
        (
            crate::form::otp_input(len),
            UiOtp {
                alphanumeric: self.alphanumeric,
                done: false,
            },
            crate::disabled::UiDisabled(self.disabled),
            later.into_deferred(),
        )
    }
}

/// The options of an OTP input.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiOtp {
    /// Letters are accepted too.
    pub alphanumeric: bool,
    done: bool,
}

/// Filters what the cells accept, and tells when the code is complete.
pub(crate) fn otp_rules(
    mut roots: Query<(Entity, &mut UiOtp, &Children)>,
    mut boxes: Query<&mut UiTextInput, With<crate::form::OtpBox>>,
    mut out: MessageWriter<widgets::ControlEvent>,
) {
    for (e, mut otp, kids) in &mut roots {
        let mut filled = 0;
        let mut total = 0;
        for k in kids.iter() {
            let Ok(mut b) = boxes.get_mut(k) else {
                continue;
            };
            total += 1;
            if !otp.alphanumeric && b.value.chars().any(|c| !c.is_ascii_digit()) {
                b.value.retain(|c| c.is_ascii_digit());
            }
            if !b.value.is_empty() {
                filled += 1;
            }
        }
        let complete = total > 0 && filled == total;
        if complete && !otp.done {
            otp.done = true;
            out.write(widgets::ControlEvent {
                entity: e,
                kind: widgets::ControlKind::Complete,
            });
        } else if !complete && otp.done {
            otp.done = false;
        }
    }
}

// ------------------------------------------------------------------ dates and times

/// A text field for a date typed as `YYYY-MM-DD`.
pub struct DateInput {
    value: Option<Date>,
    disabled: bool,
}

impl DateInput {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            value: None,
            disabled: false,
        }
    }
    /// The date the field starts with.
    #[must_use]
    pub fn value(mut self, d: Date) -> Self {
        self.value = Some(d);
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
        let value = self.value;
        (
            crate::time::date_input(),
            crate::disabled::UiDisabled(self.disabled),
            crate::deferred::Deferred::new(move |e| {
                if let (Some(d), Some(mut i)) = (value, e.get_mut::<UiTextInput>()) {
                    i.value = crate::time::format_date(d);
                }
            }),
        )
    }
}

impl Default for DateInput {
    fn default() -> Self {
        Self::new()
    }
}

/// A text field for a time typed as `HH:MM`.
pub struct TimeInput {
    value: Option<(u32, u32)>,
    disabled: bool,
}

impl TimeInput {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            value: None,
            disabled: false,
        }
    }
    /// The time the field starts with, as hour and minute.
    #[must_use]
    pub fn value(mut self, hour: u32, minute: u32) -> Self {
        self.value = Some((hour, minute));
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
        let value = self.value;
        (
            crate::time::time_input(),
            crate::disabled::UiDisabled(self.disabled),
            crate::deferred::Deferred::new(move |e| {
                if let (Some((h, m)), Some(mut i)) = (value, e.get_mut::<UiTextInput>()) {
                    i.value = format!("{h:02}:{m:02}");
                }
            }),
        )
    }
}

impl Default for TimeInput {
    fn default() -> Self {
        Self::new()
    }
}

// ------------------------------------------------------------------ pickers

use crate::time::{UiDatePicker, UiTimeOpts};
use dodai_core::calendar::DateRange;

/// A month calendar.
pub struct DatePicker {
    year: i32,
    month: u32,
    selected: Option<Date>,
    range: Option<DateRange>,
}

impl DatePicker {
    /// A new one. Content: year, month.
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month,
            selected: None,
            range: None,
        }
    }
    /// The picked day.
    #[must_use]
    pub fn selected(mut self, d: Date) -> Self {
        self.selected = Some(d);
        self
    }
    /// Highlight a span of days instead of one; two clicks pick a new span.
    #[must_use]
    pub fn range(mut self, r: DateRange) -> Self {
        self.range = Some(r);
        self
    }
    /// The bundle to spawn. Month arrows send `ControlKind::Month(year, month)`, a day sends
    /// `Select`.
    pub fn bundle(self) -> impl Bundle {
        let (selected, range) = (self.selected, self.range);
        let first = Date::new(self.year, self.month, 1);
        (
            crate::time::date_picker(first),
            crate::deferred::Deferred::new(move |e| apply_dates(e, selected, range)),
        )
    }
}

/// Sets what a date picker has picked.
fn apply_dates(e: &mut EntityWorldMut, selected: Option<Date>, range: Option<DateRange>) {
    if let Some(mut p) = e.get_mut::<UiDatePicker>() {
        if let Some(r) = range {
            p.range = true;
            p.picked = r;
            p.selected = None;
        } else if selected.is_some() {
            p.selected = selected;
        }
    }
}

/// Pick a time of day.
pub struct TimePicker {
    hour: u32,
    minute: u32,
    twelve_hour: bool,
    minute_step: i32,
}

impl TimePicker {
    /// A new one. Content: hour, minute.
    pub fn new(hour: u32, minute: u32) -> Self {
        Self {
            hour,
            minute,
            twelve_hour: false,
            minute_step: 1,
        }
    }
    /// A 12-hour display with an AM/PM toggle.
    #[must_use]
    pub fn twelve_hour(mut self, on: bool) -> Self {
        self.twelve_hour = on;
        self
    }
    /// Minutes per step of the minute arrows.
    #[must_use]
    pub fn minute_step(mut self, step: u32) -> Self {
        self.minute_step = step.max(1) as i32;
        self
    }
    /// The bundle to spawn. Every change sends `ControlKind::Time(hour, minute)`.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::time::time_picker(self.hour, self.minute),
            UiTimeOpts {
                twelve_hour: self.twelve_hour,
                minute_step: self.minute_step,
            },
        )
    }
}

/// Pick a date and a time.
pub struct DateTimePicker {
    year: i32,
    month: u32,
    selected: Option<Date>,
    time: (u32, u32),
    opts: UiTimeOpts,
}

impl DateTimePicker {
    /// A new one. Content: year, month.
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month,
            selected: None,
            time: (0, 0),
            opts: UiTimeOpts::default(),
        }
    }
    /// The picked day.
    #[must_use]
    pub fn selected(mut self, d: Date) -> Self {
        self.selected = Some(d);
        self
    }
    /// The time of day, as hour and minute.
    #[must_use]
    pub fn time(mut self, hour: u32, minute: u32) -> Self {
        self.time = (hour, minute);
        self
    }
    /// A 12-hour display with an AM/PM toggle.
    #[must_use]
    pub fn twelve_hour(mut self, on: bool) -> Self {
        self.opts.twelve_hour = on;
        self
    }
    /// Minutes per step of the minute arrows.
    #[must_use]
    pub fn minute_step(mut self, step: u32) -> Self {
        self.opts.minute_step = step.max(1) as i32;
        self
    }
    /// The bundle to spawn. A day sends `Select`; the month arrows `Month`; the time `Time`.
    pub fn bundle(self) -> impl Bundle {
        let (selected, opts) = (self.selected, self.opts);
        (
            crate::time::date_time_picker(
                Date::new(self.year, self.month, 1),
                self.time.0,
                self.time.1,
            ),
            crate::deferred::Deferred::new(move |e| {
                let kids: Vec<Entity> = e
                    .get::<Children>()
                    .map(|c| c.iter().collect())
                    .unwrap_or_default();
                e.world_scope(|w| {
                    for k in kids {
                        if w.get::<UiDatePicker>(k).is_some() {
                            if let (Some(d), Some(mut p)) = (selected, w.get_mut::<UiDatePicker>(k))
                            {
                                p.selected = Some(d);
                            }
                        }
                        if let Some(mut o) = w.get_mut::<UiTimeOpts>(k) {
                            *o = opts;
                        }
                    }
                });
            }),
        )
    }
}

/// Pick a span of days with a time on the first and the last.
pub struct DateTimeRangePicker {
    year: i32,
    month: u32,
    range: Option<DateRange>,
    start: (u32, u32),
    end: (u32, u32),
    opts: UiTimeOpts,
}

impl DateTimeRangePicker {
    /// A new one. Content: year, month.
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month,
            range: None,
            start: (0, 0),
            end: (23, 59),
            opts: UiTimeOpts::default(),
        }
    }
    /// The picked span of days.
    #[must_use]
    pub fn range(mut self, r: DateRange) -> Self {
        self.range = Some(r);
        self
    }
    /// The time on the first day.
    #[must_use]
    pub fn start_time(mut self, hour: u32, minute: u32) -> Self {
        self.start = (hour, minute);
        self
    }
    /// The time on the last day.
    #[must_use]
    pub fn end_time(mut self, hour: u32, minute: u32) -> Self {
        self.end = (hour, minute);
        self
    }
    /// A 12-hour display with an AM/PM toggle on both times.
    #[must_use]
    pub fn twelve_hour(mut self, on: bool) -> Self {
        self.opts.twelve_hour = on;
        self
    }
    /// Minutes per step of both minute arrows.
    #[must_use]
    pub fn minute_step(mut self, step: u32) -> Self {
        self.opts.minute_step = step.max(1) as i32;
        self
    }
    /// The bundle to spawn. Days send `Select`, the month arrows `Month`, either time `Time`.
    pub fn bundle(self) -> impl Bundle {
        let (range, opts, start, end) = (self.range, self.opts, self.start, self.end);
        let first = Date::new(self.year, self.month, 1);
        (
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                align_self: AlignSelf::FlexStart,
                ..default()
            },
            Children::spawn(SpawnWith(move |c: &mut Spawner| {
                c.spawn(crate::time::date_time_range_picker(first));
                c.spawn((
                    Node {
                        column_gap: Val::Px(8.0),
                        ..default()
                    },
                    Children::spawn(SpawnWith(move |r: &mut Spawner| {
                        r.spawn((crate::time::time_picker(start.0, start.1), opts));
                        r.spawn((crate::time::time_picker(end.0, end.1), opts));
                    })),
                ));
            })),
            crate::deferred::Deferred::new(move |e| {
                let first_kid = e.get::<Children>().and_then(|c| c.first().copied());
                if let Some(k) = first_kid {
                    e.world_scope(|w| {
                        if let (Some(r), Some(mut p)) = (range, w.get_mut::<UiDatePicker>(k)) {
                            p.picked = r;
                        }
                    });
                }
            }),
        )
    }
}

// ------------------------------------------------------------------ small fields

/// A search field with its magnifier.
pub struct SearchBar {
    placeholder: String,
    value: String,
}

impl SearchBar {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            placeholder: String::new(),
            value: String::new(),
        }
    }
    /// Dimmed hint shown while empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// The text the field starts with.
    #[must_use]
    pub fn value(mut self, v: impl Into<String>) -> Self {
        self.value = v.into();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let value = self.value;
        (
            crate::nav::search_bar(self.placeholder),
            crate::deferred::Deferred::new(move |e| {
                let kids: Vec<Entity> = e
                    .get::<Children>()
                    .map(|c| c.iter().collect())
                    .unwrap_or_default();
                e.world_scope(|w| {
                    for k in kids {
                        if let Some(mut i) = w.get_mut::<UiTextInput>(k) {
                            i.value = value.clone();
                        }
                    }
                });
            }),
        )
    }
}

impl Default for SearchBar {
    fn default() -> Self {
        Self::new()
    }
}

/// A field that turns entries into tags.
pub struct TagField {
    tags: Vec<String>,
    trailing: Option<LaterPart>,
}

impl TagField {
    /// A new one. Content: tags.
    pub fn new(tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            tags: tags.into_iter().map(Into::into).collect(),
            trailing: None,
        }
    }
    /// An element after the chips (typically a text input).
    #[must_use]
    pub fn trailing(mut self, element: impl Bundle) -> Self {
        self.trailing = Some(Box::new(move |l: &mut Later| l.child(element)));
        self
    }
    /// The bundle to spawn. Enter adds the typed text; pressing a tag sends `Remove`.
    pub fn bundle(self) -> impl Bundle {
        let o: Vec<&str> = self.tags.iter().map(String::as_str).collect();
        let mut later = Later::default();
        if let Some(t) = self.trailing {
            t(&mut later);
        }
        (crate::form::tag_field(&o), later.into_deferred())
    }
}

/// A grid of colour swatches.
pub struct ColorPicker {
    colors: Vec<Color>,
    selected: usize,
    columns: Option<usize>,
}

impl ColorPicker {
    /// A new one. Content: colors.
    pub fn new(colors: Vec<Color>) -> Self {
        Self {
            colors,
            selected: 0,
            columns: None,
        }
    }
    /// Index of the chosen swatch.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// Number of columns.
    #[must_use]
    pub fn columns(mut self, n: usize) -> Self {
        self.columns = Some(n);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let cols = self.columns;
        (
            crate::form::color_picker(&self.colors, self.selected),
            crate::deferred::Deferred::new(move |e| {
                if let (Some(n), Some(mut node)) = (cols, e.get_mut::<Node>()) {
                    // 28 px swatches and 8 px gaps.
                    node.width = Val::Px(28.0 * n as f32 + 8.0 * n.saturating_sub(1) as f32);
                }
            }),
        )
    }
}

/// A drop target for files dragged from the desktop.
pub struct FileDropZone {
    title: String,
    hint: Option<String>,
}

impl FileDropZone {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            title: String::new(),
            hint: None,
        }
    }
    /// Text of the zone.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }
    /// Secondary hint text.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        if let Some(h) = self.hint {
            later.child(text(h, TextRole::Muted));
        }
        (
            crate::form::file_drop_zone(self.title),
            later.into_deferred(),
        )
    }
}

impl Default for FileDropZone {
    fn default() -> Self {
        Self::new()
    }
}

/// A text field with a prefix and a suffix.
pub struct InputBox {
    placeholder: String,
    prefix: Option<String>,
    suffix: Option<String>,
    focused: bool,
}

impl InputBox {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            placeholder: String::new(),
            prefix: None,
            suffix: None,
            focused: false,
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
    /// Draw the focus ring: the border colour changes and glows.
    #[must_use]
    pub fn focused(mut self, on: bool) -> Self {
        self.focused = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let focused = self.focused;
        (
            crate::form::input_box(
                self.placeholder,
                self.prefix.as_deref(),
                self.suffix.as_deref(),
            ),
            crate::deferred::Deferred::new(move |e| {
                if focused {
                    e.insert(UiFieldLook {
                        focused: true,
                        ..default()
                    });
                }
            }),
        )
    }
}

impl Default for InputBox {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use widgets::{ControlEvent, ControlKind};

    #[test]
    fn a_filled_code_completes_once_and_digits_only_filters_letters() {
        let mut app = crate::testing::component_app();
        app.add_systems(Update, (crate::deferred::run_deferred, otp_rules).chain());
        let otp = app
            .world_mut()
            .spawn(OtpInput::new(2).value("1a").bundle())
            .id();
        app.update();
        app.update();
        let kids: Vec<Entity> = app.world().get::<Children>(otp).unwrap().iter().collect();
        let values: Vec<String> = kids
            .iter()
            .map(|k| app.world().get::<UiTextInput>(*k).unwrap().value.clone())
            .collect();
        // The letter is dropped, so the code is not complete yet.
        assert_eq!(values, ["1", ""]);
        app.world_mut()
            .get_mut::<UiTextInput>(kids[1])
            .unwrap()
            .value = "2".into();
        app.update();
        app.update();
        let done: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<ControlEvent>>()
            .drain()
            .filter(|e| e.kind == ControlKind::Complete)
            .collect();
        assert_eq!(done.len(), 1);
    }

    #[test]
    fn a_form_field_shows_the_error_instead_of_the_help() {
        let mut app = crate::testing::component_app();
        let f = app
            .world_mut()
            .spawn(
                FormField::new("Name")
                    .required(true)
                    .help("h")
                    .error("bad")
                    .bundle(),
            )
            .id();
        app.update();
        let texts: Vec<String> = app
            .world()
            .iter_entities()
            .filter_map(|e| e.get::<widgets::UiText>().map(|t| t.raw.clone()))
            .collect();
        assert!(texts.contains(&"bad".to_string()));
        assert!(!texts.contains(&"h".to_string()));
        assert!(texts.contains(&"*".to_string()));
        let _ = f;
    }
}
