//! Spec-named components that render to HTML: the same component, property and event names as
//! the other toolkits (`docs/NAMING.md`), over the functions of [`crate::html`].
//!
//! ```
//! use dodai_topcoat::components::{Render, Tag};
//! # use dodai_core::{themes, Surface, Tone};
//! # let t = themes::all().remove(0);
//! let cx = dodai_topcoat::html::Cx { theme: &t, surface: Surface::INHERIT };
//! assert!(Tag::new("Done").tone(Tone::Success).solid().html(&cx).contains("dodai-tag--success"));
//! ```
//!
//! A builder is made with `new(..)` (the spec's content), refined with property methods (flags
//! are adjectives) and drawn with [`Render::html`]. Events are the `on_*` methods: the page's
//! script decides what the raw attribute string they take means (see [`crate::html`]).

use crate::html::{self, Cx};
use dodai_core::{
    BubblePlacement, ButtonCrop, ButtonVariant, CardVariant, ControlSize, ImageFit, Kit,
    PopoverPlacement, SheetEdge, Surface, Tone,
};
use dodai_icons::IconId;
use std::rc::Rc;

/// Per-item attributes: the page's script decides what they mean.
type ItemAttrs = Rc<dyn Fn(usize) -> String>;

/// Axis of a slider.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    /// Left to right.
    #[default]
    Horizontal,
    /// Bottom to top.
    Vertical,
}

/// A component that draws itself as HTML.
pub trait Render {
    /// The markup, to put in a page that carries the stylesheet.
    fn html(&self, cx: &Cx) -> String;
}

/// A short label with a tone.
#[derive(Clone, Debug)]
pub struct Tag {
    text: String,
    tone: Tone,
    solid: bool,
}

impl Tag {
    /// A tag with this text.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tone: Tone::Info,
            solid: false,
        }
    }
    /// The tone.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Solid fill (default is outlined with a tinted background).
    #[must_use]
    pub fn solid(mut self) -> Self {
        self.solid = true;
        self
    }
}

impl Render for Tag {
    fn html(&self, _: &Cx) -> String {
        html::tag(self.tone, !self.solid, &self.text)
    }
}

/// A counter or label chip; with `dot` a label-less status dot.
#[derive(Clone, Debug)]
pub struct Badge {
    text: String,
    tone: Tone,
    dot: bool,
}

impl Badge {
    /// A badge with this text.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tone: Tone::Danger,
            dot: false,
        }
    }
    /// The tone.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Label-less status dot.
    #[must_use]
    pub fn dot(mut self) -> Self {
        self.dot = true;
        self
    }
}

impl Render for Badge {
    fn html(&self, _: &Cx) -> String {
        let (class, text) = if self.dot {
            ("dodai-badge dodai-badge--dot", String::new())
        } else {
            ("dodai-badge", html::esc(&self.text))
        };
        format!(
            "<span class=\"{class} {}\">{text}</span>",
            html::tag_class(self.tone)
        )
    }
}

/// A round or cut tile with initials.
#[derive(Clone, Debug)]
pub struct Avatar {
    initials: String,
    size: u32,
    tone: Option<Tone>,
    status: Option<Tone>,
    solid: bool,
}

impl Avatar {
    /// An avatar showing these initials.
    pub fn new(initials: impl Into<String>) -> Self {
        Self {
            initials: initials.into(),
            size: 40,
            tone: None,
            status: None,
            solid: false,
        }
    }
    /// Size in px.
    #[must_use]
    pub fn size(mut self, size: u32) -> Self {
        self.size = size;
        self
    }
    /// Tint the tile with a tone instead of the brand colour.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }
    /// Small presence dot at the bottom-right.
    #[must_use]
    pub fn status(mut self, tone: Tone) -> Self {
        self.status = Some(tone);
        self
    }
    /// Opaque tile, so overlapping avatars don't show through each other.
    #[must_use]
    pub fn solid(mut self) -> Self {
        self.solid = true;
        self
    }
}

impl Render for Avatar {
    fn html(&self, _: &Cx) -> String {
        let tile = html::avatar(&self.initials, self.size);
        let mut class = String::from("dodai-avatar-wrap");
        if let Some(t) = self.tone {
            class.push_str(&format!(" dodai-avatar-wrap--{}", tone_word(t)));
        }
        if self.solid {
            class.push_str(" dodai-avatar-wrap--solid");
        }
        let dot = self.status.map_or(String::new(), |t| {
            format!(
                "<i class=\"dodai-avatar__status dodai-avatar__status--{}\"></i>",
                tone_word(t)
            )
        });
        format!("<span class=\"{class}\">{tile}{dot}</span>")
    }
}

fn tone_word(t: Tone) -> &'static str {
    match t {
        Tone::Info => "info",
        Tone::Success => "success",
        Tone::Warning => "warning",
        Tone::Danger => "danger",
    }
}

/// A rule between groups.
#[derive(Clone, Debug, Default)]
pub struct Divider {
    vertical: bool,
}

impl Divider {
    /// A horizontal divider.
    pub fn new() -> Self {
        Self::default()
    }
    /// Vertical divider (needs a parent with a height).
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
}

impl Render for Divider {
    fn html(&self, _: &Cx) -> String {
        let v = if self.vertical {
            " dodai-divider--vertical"
        } else {
            ""
        };
        format!("<hr class=\"dodai-divider{v}\">")
    }
}

/// A heading of level 1 (largest) to 4 (smallest).
#[derive(Clone, Debug)]
pub struct Heading {
    text: String,
    level: u8,
}

impl Heading {
    /// A level 2 heading with this text.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            level: 2,
        }
    }
    /// Level 1 (largest) … 4 (smallest).
    #[must_use]
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 4);
        self
    }
}

impl Render for Heading {
    fn html(&self, _: &Cx) -> String {
        format!("<h{0}>{1}</h{0}>", self.level, html::esc(&self.text))
    }
}

macro_rules! choice {
    ($(#[$doc:meta])* $name:ident { $($extra:ident: $ety:ty),* }, |$s:ident| $draw:expr) => {
        $(#[$doc])*
        #[derive(Clone, Debug, Default)]
        pub struct $name {
            label: String,
            checked: bool,
            disabled: bool,
            change: String,
            $($extra: $ety,)*
        }
        impl $name {
            /// With this label, unchecked.
            pub fn new(label: impl Into<String>) -> Self {
                Self {
                    label: label.into(),
                    ..Self::default()
                }
            }
            /// The current value.
            #[must_use]
            pub fn checked(mut self, checked: bool) -> Self {
                self.checked = checked;
                self
            }
            /// Disable interaction.
            #[must_use]
            pub fn disabled(mut self) -> Self {
                self.disabled = true;
                self
            }
            /// Attributes of the input, for the page's script to handle a change.
            #[must_use]
            pub fn on_change(mut self, attrs: impl Into<String>) -> Self {
                self.change = attrs.into();
                self
            }
        }
        impl Render for $name {
            fn html(&self, _: &Cx) -> String {
                let $s = self;
                $draw
            }
        }
    };
}

choice!(
    /// An on/off switch.
    Toggle {},
    |s| html::switch(s.checked, s.disabled, &s.label, &s.change)
);
choice!(
    /// A check box.
    Checkbox { mixed: bool },
    |s| html::checkbox(s.checked, s.disabled, s.mixed, &s.label, &s.change)
);
choice!(
    /// One option of a group.
    Radio { group: String },
    |s| html::radio(&s.group, s.checked, s.disabled, &s.label, &s.change)
);

impl Checkbox {
    /// Half-checked ("some children selected"): drawn as a dash.
    #[must_use]
    pub fn indeterminate(mut self) -> Self {
        self.mixed = true;
        self
    }
}

impl Radio {
    /// The group this option belongs to (options with the same name exclude each other).
    #[must_use]
    pub fn group(mut self, name: impl Into<String>) -> Self {
        self.group = name.into();
        self
    }
}

/// A placeholder block while content loads.
#[derive(Clone, Debug, Default)]
pub struct Skeleton {
    width: u32,
    height: u32,
    circle: bool,
}

impl Skeleton {
    /// A block 16 px high that fills its parent.
    pub fn new() -> Self {
        Self {
            height: 16,
            ..Self::default()
        }
    }
    /// Fixed width in px (default: fill the parent).
    #[must_use]
    pub fn width(mut self, width: u32) -> Self {
        self.width = width;
        self
    }
    /// Height in px.
    #[must_use]
    pub fn height(mut self, height: u32) -> Self {
        self.height = height;
        self
    }
    /// Avatar-like block.
    #[must_use]
    pub fn circle(mut self) -> Self {
        self.circle = true;
        self
    }
}

impl Render for Skeleton {
    fn html(&self, _: &Cx) -> String {
        let block = html::skeleton(self.width, self.height);
        if self.circle {
            block.replacen(
                "class=\"dodai-skeleton\"",
                "class=\"dodai-skeleton dodai-skeleton--circle\"",
                1,
            )
        } else {
            block
        }
    }
}

/// The path to the current page.
#[derive(Clone, Debug)]
pub struct Breadcrumb {
    items: Vec<String>,
}

impl Breadcrumb {
    /// With these items, the last one being the current page.
    pub fn new<I: Into<String>>(items: impl IntoIterator<Item = I>) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
        }
    }
}

impl Render for Breadcrumb {
    fn html(&self, cx: &Cx) -> String {
        html::breadcrumb(cx, &self.items)
    }
}

/// A tiny inline line with a faint area; with `labels`, hovering a point shows its label, value
/// and the change from the point before it.
#[derive(Clone, Debug)]
pub struct Sparkline {
    values: Vec<f32>,
    labels: Vec<String>,
    width: f32,
    height: f32,
    needles: bool,
    color: Option<dodai_core::Color>,
    extra: html::SparkExtra,
    hover_id: Option<String>,
}

impl Sparkline {
    /// Drawing these values.
    pub fn new(values: impl IntoIterator<Item = f32>) -> Self {
        Self {
            values: values.into_iter().collect(),
            labels: Vec::new(),
            width: 96.0,
            height: 28.0,
            needles: false,
            color: None,
            extra: html::SparkExtra::default(),
            hover_id: None,
        }
    }
    /// One label per value (a date): enables the hover details.
    #[must_use]
    pub fn labels<I: Into<String>>(mut self, labels: impl IntoIterator<Item = I>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }
    /// The glow under the line: a radius in px (`0` = none).
    #[must_use]
    pub fn glow(mut self, radius: f32) -> Self {
        self.extra.glow = radius;
        self
    }
    /// Drawing style (default `SparkStyle::Line`).
    #[must_use]
    pub fn style(mut self, style: dodai_core::math::SparkStyle) -> Self {
        self.extra.style = style;
        self.needles = style == dodai_core::math::SparkStyle::Needles;
        self
    }
    /// A faint dashed reference line at the mean, the peak or a fixed value.
    #[must_use]
    pub fn guide(mut self, g: dodai_core::math::SparkGuide) -> Self {
        self.extra.guide = Some(g);
        self
    }
    /// Stretches to the available width instead of the fixed width.
    #[must_use]
    pub fn fluid(mut self, on: bool) -> Self {
        self.extra.fluid = on;
        self
    }
    /// Identity of the hover areas (put on the markup as `data-hover-id`).
    #[must_use]
    pub fn hover_id(mut self, id: impl Into<String>) -> Self {
        self.hover_id = Some(id.into());
        self
    }
    /// Shape at the line's tip (default `Dot`; `Marker::None` to hide).
    #[must_use]
    pub fn marker(mut self, m: dodai_core::math::Marker) -> Self {
        self.extra.marker = m;
        self
    }
    /// Draws the marker on every point instead of only the last.
    #[must_use]
    pub fn all_points(mut self, on: bool) -> Self {
        self.extra.all_points = on;
        self
    }
    /// Colour (default: the theme's primary).
    #[must_use]
    pub fn color(mut self, c: dodai_core::Color) -> Self {
        self.color = Some(c);
        self
    }
    /// Rounds the line with `n` interpolated points per segment (`0` = straight).
    #[must_use]
    pub fn smooth(mut self, n: usize) -> Self {
        self.extra.smooth = n;
        self
    }
    /// Fills (default) or leaves out the area under the line.
    #[must_use]
    pub fn area(mut self, on: bool) -> Self {
        self.extra.area = on;
        self
    }
    /// One thin vertical line per value instead of the line.
    #[must_use]
    pub fn needles(mut self) -> Self {
        self.needles = true;
        self
    }
    /// Width and height in px.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
}

impl Render for Sparkline {
    fn html(&self, _: &Cx) -> String {
        let color = self
            .color
            .map_or_else(|| "var(--dodai-primary)".to_string(), |c| c.to_css());
        let out = html::sparkline_with(
            &self.values,
            &self.labels,
            self.width,
            self.height,
            &color,
            self.needles,
            &self.extra,
        );
        match &self.hover_id {
            Some(id) => out.replacen(
                "<span class=\"dodai-spark\"",
                &format!(
                    "<span class=\"dodai-spark\" data-hover-id=\"{}\"",
                    html::esc(id)
                ),
                1,
            ),
            None => out,
        }
    }
}

/// A pie or donut with a legend, a popup per slice and an app-owned single selection.
#[derive(Clone, Debug)]
pub struct PieChart {
    slices: Vec<(String, f32)>,
    size: f32,
    hole: f32,
    legend: bool,
    popup: bool,
    selected: Option<usize>,
    on_select: Option<String>,
    extra: html::PieExtra,
}

impl PieChart {
    /// Slices as `(name, value)`.
    pub fn new<S: Into<String>>(slices: impl IntoIterator<Item = (S, f32)>) -> Self {
        Self {
            slices: slices.into_iter().map(|(n, v)| (n.into(), v)).collect(),
            size: 140.0,
            hole: 0.0,
            legend: false,
            popup: true,
            selected: None,
            on_select: None,
            extra: html::PieExtra::default(),
        }
    }
    /// Look of the slices (default `PieStyle::Solid`). `Segmented` and `Hud` are rings; `Rose`
    /// scales each radius by its value.
    #[must_use]
    pub fn style(mut self, style: dodai_core::math::PieStyle) -> Self {
        use dodai_core::math::PieStyle;
        match style {
            PieStyle::Segmented | PieStyle::Hud => {
                self.hole = self.hole.max(0.6);
                self.extra.gap = self.extra.gap.max(3.0);
            }
            PieStyle::Rose => self.extra.rose = true,
            PieStyle::Solid => {}
        }
        self
    }
    /// Straight gap between slices in px.
    #[must_use]
    pub fn gap(mut self, px: f32) -> Self {
        self.extra.gap = px;
        self
    }
    /// Pushes every slice outward by `px`, up to 10.
    #[must_use]
    pub fn explode(mut self, px: f32) -> Self {
        self.extra.explode = px;
        self
    }
    /// Slice colours, cycled, instead of the theme's series colours.
    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = dodai_core::Color>) -> Self {
        self.extra.colors = colors.into_iter().collect();
        self
    }
    /// Draws only `sweep` of a full turn (`0.5` = half), beginning at `start` turns clockwise from the top.
    #[must_use]
    pub fn arc(mut self, start: f32, sweep: f32) -> Self {
        self.extra.arc = (start, sweep.clamp(0.0, 1.0));
        self
    }
    /// Outline colour of the selected slice (default: the accent).
    #[must_use]
    pub fn selected_color(mut self, c: dodai_core::Color) -> Self {
        self.extra.selected_color = Some(c);
        self
    }
    /// Text in the centre: the first line is the headline, further lines are smaller.
    #[must_use]
    pub fn center(mut self, text: impl Into<String>) -> Self {
        self.extra.center = Some(text.into());
        self
    }
    /// A donut with a hole of this fraction (0 to 0.95) of the radius.
    #[must_use]
    pub fn donut(mut self, hole: f32) -> Self {
        self.hole = hole;
        self
    }
    /// Diameter in px.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    /// A key beside the disc.
    #[must_use]
    pub fn legend(mut self, on: bool) -> Self {
        self.legend = on;
        self
    }
    /// Shows (default) or hides the popup of the hovered or selected slice.
    #[must_use]
    pub fn popup(mut self, on: bool) -> Self {
        self.popup = on;
        self
    }
    /// The selected slice (`None` = nothing selected): outlined, the others dim, its popup stays open.
    #[must_use]
    pub fn selected(mut self, i: Option<usize>) -> Self {
        self.selected = i;
        self
    }
    /// An attribute template put on every slice, `{i}` being its index, e.g. `onclick="pick({i})"`.
    #[must_use]
    pub fn on_select(mut self, attr: impl Into<String>) -> Self {
        self.on_select = Some(attr.into());
        self
    }
}

impl Render for PieChart {
    fn html(&self, cx: &Cx) -> String {
        html::pie_with(
            cx,
            &self.slices,
            self.size,
            self.hole,
            self.legend,
            self.popup,
            self.selected,
            self.on_select.as_deref(),
            &self.extra,
        )
    }
}

/// One headline number, its change since last time and its recent trend.
#[derive(Clone)]
pub struct KpiTile {
    label: String,
    value: f32,
    previous: Option<f32>,
    trend: Vec<f32>,
    trend_labels: Vec<String>,
    lower_is_better: bool,
    format: Option<std::sync::Arc<dyn Fn(f32) -> String + Send + Sync>>,
}

impl std::fmt::Debug for KpiTile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KpiTile")
            .field("label", &self.label)
            .field("value", &self.value)
            .finish_non_exhaustive()
    }
}

impl KpiTile {
    /// Showing `value` under `label`.
    pub fn new(label: impl Into<String>, value: f32) -> Self {
        Self {
            label: label.into(),
            value,
            previous: None,
            trend: Vec::new(),
            trend_labels: Vec::new(),
            lower_is_better: false,
            format: None,
        }
    }
    /// Custom number formatter for the value.
    #[must_use]
    pub fn format(mut self, f: impl Fn(f32) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(std::sync::Arc::new(f));
        self
    }
    /// The value last period; the tile shows the change from it.
    #[must_use]
    pub fn previous(mut self, v: f32) -> Self {
        self.previous = v.is_finite().then_some(v);
        self
    }
    /// Recent values, drawn as a sparkline under the number.
    #[must_use]
    pub fn trend(mut self, values: impl IntoIterator<Item = f32>) -> Self {
        self.trend = values.into_iter().collect();
        self
    }
    /// One label per trend value: hovering the trend shows the point and its change.
    #[must_use]
    pub fn trend_labels<I: Into<String>>(mut self, l: impl IntoIterator<Item = I>) -> Self {
        self.trend_labels = l.into_iter().map(Into::into).collect();
        self
    }
    /// A fall is good news (costs, errors, latency).
    #[must_use]
    pub fn lower_is_better(mut self, l: bool) -> Self {
        self.lower_is_better = l;
        self
    }
}

impl Render for KpiTile {
    fn html(&self, _: &Cx) -> String {
        let change = dodai_core::math::kpi_change(self.value, self.previous, self.lower_is_better);
        let spark = html::sparkline(
            &self.trend,
            &self.trend_labels,
            160.0,
            32.0,
            "var(--dodai-primary)",
            false,
        );
        html::kpi_tile(
            &self.label,
            &self
                .format
                .as_ref()
                .map_or_else(|| dodai_core::math::fmt_num(self.value), |f| f(self.value)),
            change,
            &spark,
        )
    }
}

/// Stars showing a value.
#[derive(Clone, Debug)]
pub struct Rating {
    value: f32,
    max: u8,
}

impl Rating {
    /// Showing this many stars.
    pub fn new(value: f32) -> Self {
        Self { value, max: 5 }
    }
    /// Maximum value.
    #[must_use]
    pub fn max(mut self, max: u8) -> Self {
        self.max = max;
        self
    }
}

impl Render for Rating {
    fn html(&self, cx: &Cx) -> String {
        html::rating(cx, self.value, self.max)
    }
}

/// A pressable button.
#[derive(Clone)]
pub struct Button {
    label: String,
    look: html::Btn,
    click: String,
}

impl Button {
    /// A button with this label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            look: html::Btn::default(),
            click: String::new(),
        }
    }
    /// Fill and border.
    #[must_use]
    pub fn variant(mut self, v: ButtonVariant) -> Self {
        self.look.variant = Some(v);
        self
    }
    /// Height class.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.look.size = Some(size);
        self
    }
    /// Square corners.
    #[must_use]
    pub fn square(mut self) -> Self {
        self.look.square = true;
        self
    }
    /// Does not react.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.look.disabled = true;
        self
    }
    /// A sheen runs over it.
    #[must_use]
    pub fn shimmer(mut self) -> Self {
        self.look.shimmer = true;
        self
    }
    /// One end cut off, by the design's crop.
    #[must_use]
    pub fn crop(mut self, crop: ButtonCrop) -> Self {
        self.look.crop = Some(crop);
        self
    }
    /// Attributes for the page's script to handle a press.
    #[must_use]
    pub fn on_click(mut self, attrs: impl Into<String>) -> Self {
        self.click = attrs.into();
        self
    }
}

impl Render for Button {
    fn html(&self, cx: &Cx) -> String {
        html::button(
            cx,
            &self.look,
            &Surface::default(),
            &self.click,
            &html::esc(&self.label),
        )
    }
}

/// A row of tabs.
#[derive(Clone)]
pub struct Tabs {
    labels: Vec<String>,
    selected: usize,
    secondary: bool,
    disabled: Vec<usize>,
    icons: Vec<IconId>,
    select: ItemAttrs,
}

impl Tabs {
    /// Tabs with these labels, the first selected.
    pub fn new<I: Into<String>>(labels: impl IntoIterator<Item = I>) -> Self {
        Self {
            labels: labels.into_iter().map(Into::into).collect(),
            selected: 0,
            secondary: false,
            disabled: Vec::new(),
            icons: Vec::new(),
            select: Rc::new(|_| String::new()),
        }
    }
    /// The selected tab.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }
    /// The quieter style, a line under the selected tab.
    #[must_use]
    pub fn secondary(mut self) -> Self {
        self.secondary = true;
        self
    }
    /// Tabs (by index) that cannot be chosen.
    #[must_use]
    pub fn disabled(mut self, which: impl IntoIterator<Item = usize>) -> Self {
        self.disabled = which.into_iter().collect();
        self
    }
    /// One icon per tab.
    #[must_use]
    pub fn icons(mut self, icons: impl IntoIterator<Item = IconId>) -> Self {
        self.icons = icons.into_iter().collect();
        self
    }
    /// Attributes of tab `i`, for the page's script to handle a choice.
    #[must_use]
    pub fn on_select(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.select = Rc::new(attrs);
        self
    }
}

impl Render for Tabs {
    fn html(&self, cx: &Cx) -> String {
        html::tabs(
            cx,
            &self.labels,
            self.selected,
            self.secondary,
            &self.disabled,
            &self.icons,
            &*self.select,
        )
    }
}

/// Exclusive choices side by side.
#[derive(Clone)]
pub struct Segmented {
    labels: Vec<String>,
    selected: usize,
    select: ItemAttrs,
}

impl Segmented {
    /// Segments with these labels, the first selected.
    pub fn new<I: Into<String>>(labels: impl IntoIterator<Item = I>) -> Self {
        Self {
            labels: labels.into_iter().map(Into::into).collect(),
            selected: 0,
            select: Rc::new(|_| String::new()),
        }
    }
    /// The selected segment.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }
    /// Attributes of segment `i`, for the page's script to handle a choice.
    #[must_use]
    pub fn on_select(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.select = Rc::new(attrs);
        self
    }
}

impl Render for Segmented {
    fn html(&self, cx: &Cx) -> String {
        html::segmented(cx, &self.labels, self.selected, &*self.select)
    }
}

/// A dropdown of options.
#[derive(Clone)]
pub struct Select {
    options: Vec<String>,
    selected: Option<usize>,
    placeholder: String,
    disabled: bool,
    select: String,
}

impl Select {
    /// A dropdown with these options, none chosen.
    pub fn new<I: Into<String>>(options: impl IntoIterator<Item = I>) -> Self {
        Self {
            options: options.into_iter().map(Into::into).collect(),
            selected: None,
            placeholder: String::new(),
            disabled: false,
            select: String::new(),
        }
    }
    /// The chosen option.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = Some(i);
        self
    }
    /// Shown while nothing is chosen.
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }
    /// Disable interaction.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    /// Attributes of the `<select>`, for the page's script to handle a choice.
    #[must_use]
    pub fn on_select(mut self, attrs: impl Into<String>) -> Self {
        self.select = attrs.into();
        self
    }
}

impl Render for Select {
    fn html(&self, cx: &Cx) -> String {
        let attrs = if self.disabled {
            format!("disabled {}", self.select)
        } else {
            self.select.clone()
        };
        html::select(cx, &self.options, self.selected, &self.placeholder, &attrs)
    }
}

/// A text field.
#[derive(Clone, Default)]
pub struct TextInput {
    value: String,
    placeholder: String,
    password: bool,
    multiline: bool,
    disabled: bool,
    change: String,
}

impl TextInput {
    /// An empty field.
    pub fn new() -> Self {
        Self::default()
    }
    /// The text in it.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
    /// Shown while empty.
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }
    /// Hide what is typed.
    #[must_use]
    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }
    /// Several lines.
    #[must_use]
    pub fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }
    /// Disable interaction.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    /// Attributes of the field, for the page's script to handle an edit.
    #[must_use]
    pub fn on_change(mut self, attrs: impl Into<String>) -> Self {
        self.change = attrs.into();
        self
    }
}

impl Render for TextInput {
    fn html(&self, cx: &Cx) -> String {
        let attrs = if self.disabled {
            format!("disabled {}", self.change)
        } else {
            self.change.clone()
        };
        html::text_input(
            cx,
            &self.value,
            &self.placeholder,
            self.password,
            if self.multiline { 4 } else { 1 },
            &attrs,
        )
    }
}

/// A draggable value over a range.
#[derive(Clone)]
pub struct Slider {
    value: f32,
    opts: html::SliderOpts,
    change: String,
}

impl Slider {
    /// At this value, over `0..=1`.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            opts: html::SliderOpts {
                max: 1.0,
                step: 0.01,
                length: 160,
                ..html::SliderOpts::default()
            },
            change: String::new(),
        }
    }
    /// Value range.
    #[must_use]
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.opts.min = min;
        self.opts.max = max;
        self
    }
    /// Snap to multiples of `step` from the minimum.
    #[must_use]
    pub fn step(mut self, step: f32) -> Self {
        self.opts.step = step;
        self
    }
    /// A tick mark at every step.
    #[must_use]
    pub fn ticks(mut self) -> Self {
        self.opts.ticks = true;
        self
    }
    /// The active track grows from the middle.
    #[must_use]
    pub fn centered(mut self) -> Self {
        self.opts.centered = true;
        self
    }
    /// Disable the slider.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.opts.disabled = true;
        self
    }
    /// Horizontal (default) or vertical.
    #[must_use]
    pub fn orientation(mut self, o: Orientation) -> Self {
        self.opts.vertical = o == Orientation::Vertical;
        self
    }
    /// Height in px of a vertical slider.
    #[must_use]
    pub fn length(mut self, px: u32) -> Self {
        self.opts.length = px;
        self
    }
    /// A bubble with this text that follows the thumb, above or below it.
    #[must_use]
    pub fn bubble(mut self, text: impl Into<String>, at: BubblePlacement) -> Self {
        self.opts.bubble = Some(text.into());
        self.opts.bubble_below = at == BubblePlacement::Below;
        self
    }
    /// Attributes of the input, for the page's script to handle a change.
    #[must_use]
    pub fn on_change(mut self, attrs: impl Into<String>) -> Self {
        self.change = attrs.into();
        self
    }
}

impl Render for Slider {
    fn html(&self, _: &Cx) -> String {
        html::slider(self.value, &self.opts, &self.change)
    }
}

/// A progress bar over `0..=1`.
#[derive(Clone, Debug)]
pub struct ProgressBar {
    value: f32,
    tone: Option<Tone>,
}

impl ProgressBar {
    /// At this fraction.
    pub fn new(value: f32) -> Self {
        Self { value, tone: None }
    }
    /// The tone.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }
}

impl Render for ProgressBar {
    fn html(&self, _: &Cx) -> String {
        html::progress(self.value, self.tone)
    }
}

/// Pages to choose from.
#[derive(Clone)]
pub struct Pagination {
    pages: usize,
    page: usize,
    change: ItemAttrs,
}

impl Pagination {
    /// This many pages, the first shown.
    pub fn new(pages: usize) -> Self {
        Self {
            pages,
            page: 0,
            change: Rc::new(|_| String::new()),
        }
    }
    /// The current page, 0-based.
    #[must_use]
    pub fn page(mut self, page: usize) -> Self {
        self.page = page;
        self
    }
    /// Attributes of the control for page `i` (0-based), for the page's script.
    #[must_use]
    pub fn on_change(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.change = Rc::new(attrs);
        self
    }
}

impl Render for Pagination {
    fn html(&self, cx: &Cx) -> String {
        html::pagination(cx, self.pages, self.page, &*self.change)
    }
}

/// A round progress ring.
#[derive(Clone, Debug, Default)]
pub struct CircularProgress {
    value: Option<f32>,
    wavy: bool,
}

impl CircularProgress {
    /// Spinning, with no known value.
    pub fn new() -> Self {
        Self::default()
    }
    /// At this fraction.
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }
    /// A wavy ring.
    #[must_use]
    pub fn wavy(mut self) -> Self {
        self.wavy = true;
        self
    }
}

impl Render for CircularProgress {
    fn html(&self, _: &Cx) -> String {
        html::circular_progress(self.value, self.wavy)
    }
}

/// A rotary control over a range.
#[derive(Clone)]
pub struct Knob {
    value: f32,
    min: f32,
    max: f32,
    size: f32,
    disabled: bool,
    change: String,
}

impl Knob {
    /// At this value, over `0..=1`.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            min: 0.0,
            max: 1.0,
            size: 64.0,
            disabled: false,
            change: String::new(),
        }
    }
    /// Value range.
    #[must_use]
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }
    /// Side in px.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    /// Disable interaction.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    /// Attributes of the knob, for the page's script to handle a change.
    #[must_use]
    pub fn on_change(mut self, attrs: impl Into<String>) -> Self {
        self.change = attrs.into();
        self
    }
}

impl Render for Knob {
    fn html(&self, cx: &Cx) -> String {
        html::knob(
            cx.theme,
            self.value,
            self.min,
            self.max,
            self.size,
            self.disabled,
            &self.change,
        )
    }
}

/// A slider with two thumbs.
#[derive(Clone)]
pub struct RangeSlider {
    lo: f32,
    hi: f32,
    min: f32,
    max: f32,
    step: f32,
    vertical: Option<u32>,
    lo_attrs: String,
    hi_attrs: String,
}

impl RangeSlider {
    /// Selecting `lo..=hi` of `0..=1`.
    pub fn new(lo: f32, hi: f32) -> Self {
        Self {
            lo,
            hi,
            min: 0.0,
            max: 1.0,
            step: 0.01,
            vertical: None,
            lo_attrs: String::new(),
            hi_attrs: String::new(),
        }
    }
    /// Value range.
    #[must_use]
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }
    /// Snap to multiples of `step`.
    #[must_use]
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }
    /// Stand up, `length` px high.
    #[must_use]
    pub fn vertical(mut self, length: u32) -> Self {
        self.vertical = Some(length);
        self
    }
    /// Attributes of the low and high inputs.
    #[must_use]
    pub fn on_change(mut self, lo: impl Into<String>, hi: impl Into<String>) -> Self {
        self.lo_attrs = lo.into();
        self.hi_attrs = hi.into();
        self
    }
}

impl Render for RangeSlider {
    fn html(&self, _: &Cx) -> String {
        html::range_slider(
            [self.lo, self.hi, self.min, self.max, self.step],
            self.vertical,
            &self.lo_attrs,
            &self.hi_attrs,
        )
    }
}

/// One row of a [`Menu`].
#[derive(Clone, Debug, Default)]
pub struct MenuItem {
    label: String,
    shortcut: Option<String>,
    disabled: bool,
    danger: bool,
    checked: bool,
    separator: bool,
}

impl MenuItem {
    /// A row with this label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }
    /// A rule between groups.
    pub fn separator() -> Self {
        Self {
            separator: true,
            ..Self::default()
        }
    }
    /// Right-aligned key hint, e.g. `⌘C`.
    #[must_use]
    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }
    /// Not pickable.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    /// Destructive action.
    #[must_use]
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
    /// Shows a check before the label.
    #[must_use]
    pub fn checked(mut self) -> Self {
        self.checked = true;
        self
    }
}

impl From<&str> for MenuItem {
    fn from(label: &str) -> Self {
        Self::new(label)
    }
}

/// A popup list of actions.
#[derive(Clone)]
pub struct Menu {
    items: Vec<MenuItem>,
    select: ItemAttrs,
}

impl Menu {
    /// An empty menu.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            select: Rc::new(|_| String::new()),
        }
    }
    /// The rows.
    #[must_use]
    pub fn items<I: Into<MenuItem>>(mut self, items: impl IntoIterator<Item = I>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// Attributes of row `i`, for the page's script to handle a choice.
    #[must_use]
    pub fn on_select(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.select = Rc::new(attrs);
        self
    }
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for Menu {
    fn html(&self, cx: &Cx) -> String {
        let rows: Vec<html::MenuRow> = self
            .items
            .iter()
            .map(|r| html::MenuRow {
                label: &r.label,
                shortcut: r.shortcut.as_deref(),
                disabled: r.disabled,
                danger: r.danger,
                checked: r.checked,
                separator: r.separator,
            })
            .collect();
        html::menu(cx, &rows, &*self.select)
    }
}

/// A drawn symbol.
#[derive(Clone, Copy, Debug)]
pub struct Icon {
    id: IconId,
    size: u32,
    filled: bool,
}

impl Icon {
    /// This symbol, 24 px.
    pub fn new(id: IconId) -> Self {
        Self {
            id,
            size: 24,
            filled: false,
        }
    }
    /// Size in px.
    #[must_use]
    pub fn size(mut self, size: u32) -> Self {
        self.size = size;
        self
    }
    /// The filled form where the pack has one.
    #[must_use]
    pub fn filled(mut self) -> Self {
        self.filled = true;
        self
    }
}

impl Render for Icon {
    fn html(&self, cx: &Cx) -> String {
        html::icon(cx, self.id, self.size, self.filled)
    }
}

/// A surface that groups content. Children are markup from other builders.
#[derive(Clone, Default)]
pub struct Panel {
    title: Option<String>,
    focused: bool,
    children: Vec<String>,
}

impl Panel {
    /// An empty panel.
    pub fn new() -> Self {
        Self::default()
    }
    /// Title text.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
    /// Highlight border.
    #[must_use]
    pub fn focused(mut self) -> Self {
        self.focused = true;
        self
    }
    /// Add content, already rendered.
    #[must_use]
    pub fn child(mut self, markup: impl Into<String>) -> Self {
        self.children.push(markup.into());
        self
    }
}

impl Render for Panel {
    fn html(&self, cx: &Cx) -> String {
        html::panel(
            cx,
            self.title.as_deref(),
            self.focused,
            false,
            &Surface::default(),
            "",
            &self.children.concat(),
        )
    }
}

/// Progress through named steps.
#[derive(Clone)]
pub struct Stepper {
    steps: Vec<(String, Option<String>)>,
    current: usize,
}

impl Stepper {
    /// These step titles, the first current.
    pub fn new<I: Into<String>>(steps: impl IntoIterator<Item = I>) -> Self {
        Self {
            steps: steps.into_iter().map(|t| (t.into(), None)).collect(),
            current: 0,
        }
    }
    /// The step in progress; earlier ones are done.
    #[must_use]
    pub fn current(mut self, i: usize) -> Self {
        self.current = i;
        self
    }
}

impl Render for Stepper {
    fn html(&self, cx: &Cx) -> String {
        let items: Vec<html::StepItem> = self
            .steps
            .iter()
            .map(|(t, d)| html::StepItem {
                title: t,
                detail: d.as_deref(),
            })
            .collect();
        html::steps(cx, &items, self.current)
    }
}

/// A `-` value `+` control.
#[derive(Clone)]
pub struct NumberStepper {
    value: i32,
    min: i32,
    max: i32,
    minus: String,
    plus: String,
}

impl NumberStepper {
    /// At this value, over `0..=100`.
    pub fn new(value: i32) -> Self {
        Self {
            value,
            min: 0,
            max: 100,
            minus: String::new(),
            plus: String::new(),
        }
    }
    /// Value range.
    #[must_use]
    pub fn range(mut self, min: i32, max: i32) -> Self {
        self.min = min;
        self.max = max;
        self
    }
    /// Attributes of the minus and plus buttons.
    #[must_use]
    pub fn on_change(mut self, minus: impl Into<String>, plus: impl Into<String>) -> Self {
        self.minus = minus.into();
        self.plus = plus.into();
        self
    }
}

impl Render for NumberStepper {
    fn html(&self, _: &Cx) -> String {
        html::stepper(self.value, self.min, self.max, &self.minus, &self.plus)
    }
}

/// One entry of a [`Timeline`].
#[derive(Clone, Debug)]
pub struct TimelineEvent {
    title: String,
    time: String,
    detail: Option<String>,
    tone: Option<Tone>,
}

impl TimelineEvent {
    /// An event with this title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            time: String::new(),
            detail: None,
            tone: None,
        }
    }
    /// Time label.
    #[must_use]
    pub fn time(mut self, time: impl Into<String>) -> Self {
        self.time = time.into();
        self
    }
    /// Detail text.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
    /// Colour of its dot.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }
}

/// Events in order.
#[derive(Clone, Debug)]
pub struct Timeline {
    events: Vec<TimelineEvent>,
}

impl Timeline {
    /// With these events.
    pub fn new(events: impl IntoIterator<Item = TimelineEvent>) -> Self {
        Self {
            events: events.into_iter().collect(),
        }
    }
}

impl Render for Timeline {
    fn html(&self, cx: &Cx) -> String {
        let events: Vec<html::TimelineItem> = self
            .events
            .iter()
            .map(|e| html::TimelineItem {
                title: &e.title,
                time: &e.time,
                detail: e.detail.as_deref(),
                tone: e.tone,
            })
            .collect();
        html::timeline(cx, &events)
    }
}

/// A node of a [`TreeView`].
#[derive(Clone, Debug)]
pub struct TreeItem(html::TreeItem);

impl TreeItem {
    /// A leaf with this label.
    pub fn new(label: impl Into<String>) -> Self {
        Self(html::TreeItem {
            label: label.into(),
            icon: None,
            children: Vec::new(),
            open: false,
            selected: false,
        })
    }
    /// An icon before the label.
    #[must_use]
    pub fn icon(mut self, icon: IconId) -> Self {
        self.0.icon = Some(icon);
        self
    }
    /// Starts open.
    #[must_use]
    pub fn expanded(mut self) -> Self {
        self.0.open = true;
        self
    }
    /// Drawn as the picked row.
    #[must_use]
    pub fn selected(mut self) -> Self {
        self.0.selected = true;
        self
    }
    /// The nodes below this one.
    #[must_use]
    pub fn children(mut self, items: impl IntoIterator<Item = TreeItem>) -> Self {
        self.0.children = items.into_iter().map(|i| i.0).collect();
        self
    }
}

/// A tree of nodes.
#[derive(Clone, Debug)]
pub struct TreeView {
    items: Vec<html::TreeItem>,
}

impl TreeView {
    /// With these top-level nodes.
    pub fn new(items: impl IntoIterator<Item = TreeItem>) -> Self {
        Self {
            items: items.into_iter().map(|i| i.0).collect(),
        }
    }
}

impl Render for TreeView {
    fn html(&self, cx: &Cx) -> String {
        html::tree(cx, &self.items)
    }
}

fn message_bar(
    cx: &Cx,
    tone: Tone,
    banner: bool,
    title: &str,
    message: &str,
    action: Option<&str>,
    dismissible: bool,
) -> String {
    let mut inner = html::icon(cx, html::alert_icon(tone), 20, false);
    inner.push_str("<span class=\"dodai-col-text\">");
    if !title.is_empty() {
        inner.push_str(&format!("<strong>{}</strong>", html::esc(title)));
    }
    inner.push_str(&format!("<span>{}</span></span>", html::esc(message)));
    if let Some(a) = action {
        inner.push_str(&format!(
            "<button class=\"dodai-btn dodai-btn--ghost\">{}</button>",
            html::esc(a)
        ));
    }
    if dismissible {
        inner.push_str(&format!(
            "<button class=\"dodai-btn dodai-btn--ghost dodai-btn--icon\" aria-label=\"Dismiss\">{}</button>",
            html::icon(cx, IconId::Close, 18, false)
        ));
    }
    html::kit_box(
        cx,
        Kit::Alert { tone, banner },
        "width:100%;",
        &Surface::default(),
        false,
        "role=\"alert\"",
        &inner,
    )
}

/// A message bar with a status tone.
#[derive(Clone, Debug)]
pub struct Alert {
    tone: Tone,
    title: String,
    message: String,
    banner: bool,
}

impl Alert {
    /// An alert of this tone and title.
    pub fn new(tone: Tone, title: impl Into<String>) -> Self {
        Self {
            tone,
            title: title.into(),
            message: String::new(),
            banner: false,
        }
    }
    /// Message text.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }
    /// Solid, borderless banner style.
    #[must_use]
    pub fn banner(mut self) -> Self {
        self.banner = true;
        self
    }
}

impl Render for Alert {
    fn html(&self, cx: &Cx) -> String {
        message_bar(
            cx,
            self.tone,
            self.banner,
            &self.title,
            &self.message,
            None,
            false,
        )
    }
}

/// A full-width message with an optional action and dismiss button.
#[derive(Clone, Debug)]
pub struct Banner {
    tone: Tone,
    message: String,
    action: Option<String>,
    dismissible: bool,
}

impl Banner {
    /// A banner of this tone and message.
    pub fn new(tone: Tone, message: impl Into<String>) -> Self {
        Self {
            tone,
            message: message.into(),
            action: None,
            dismissible: false,
        }
    }
    /// Text button on the right, e.g. "Undo".
    #[must_use]
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.action = Some(label.into());
        self
    }
    /// Show a dismiss button.
    #[must_use]
    pub fn dismissible(mut self) -> Self {
        self.dismissible = true;
        self
    }
}

impl Render for Banner {
    fn html(&self, cx: &Cx) -> String {
        message_bar(
            cx,
            self.tone,
            true,
            "",
            &self.message,
            self.action.as_deref(),
            self.dismissible,
        )
    }
}

/// A short message at the bottom of the screen, with an optional action.
#[derive(Clone, Debug)]
pub struct Snackbar {
    message: String,
    action: Option<String>,
}

impl Snackbar {
    /// With this message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            action: None,
        }
    }
    /// Action label.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.action = Some(label.into());
        self
    }
}

impl Render for Snackbar {
    fn html(&self, cx: &Cx) -> String {
        let action = self.action.as_ref().map_or(String::new(), |a| {
            format!(
                "<button class=\"dodai-btn dodai-btn--ghost\">{}</button>",
                html::esc(a)
            )
        });
        html::kit_box(
            cx,
            Kit::Snackbar,
            "gap:var(--dodai-space-lg);width:fit-content;",
            &Surface::default(),
            false,
            "role=\"status\"",
            &format!("<span>{}</span>{action}", html::esc(&self.message)),
        )
    }
}

/// A grouped surface. Children are markup from other builders.
#[derive(Clone)]
pub struct Card {
    variant: CardVariant,
    headline: Option<String>,
    supporting: Option<String>,
    width: Option<u32>,
    children: Vec<String>,
}

impl Card {
    /// A card of this variant.
    pub fn new(variant: CardVariant) -> Self {
        Self {
            variant,
            headline: None,
            supporting: None,
            width: None,
            children: Vec::new(),
        }
    }
    /// Headline text.
    #[must_use]
    pub fn headline(mut self, text: impl Into<String>) -> Self {
        self.headline = Some(text.into());
        self
    }
    /// Supporting text.
    #[must_use]
    pub fn supporting(mut self, text: impl Into<String>) -> Self {
        self.supporting = Some(text.into());
        self
    }
    /// Fixed width in px (default: fill the parent).
    #[must_use]
    pub fn width(mut self, px: u32) -> Self {
        self.width = Some(px);
        self
    }
    /// Add content, already rendered.
    #[must_use]
    pub fn child(mut self, markup: impl Into<String>) -> Self {
        self.children.push(markup.into());
        self
    }
}

impl Render for Card {
    fn html(&self, cx: &Cx) -> String {
        let mut inner = String::new();
        if let Some(h) = &self.headline {
            inner.push_str(&format!("<strong>{}</strong>", html::esc(h)));
        }
        if let Some(t) = &self.supporting {
            inner.push_str(&format!(
                "<span class=\"dodai-muted\">{}</span>",
                html::esc(t)
            ));
        }
        inner.push_str(&self.children.concat());
        let w = self
            .width
            .map_or("width:100%;".to_string(), |w| format!("width:{w}px;"));
        html::kit_box(
            cx,
            Kit::Card(self.variant),
            &format!("{w}flex-direction:column;align-items:flex-start;gap:var(--dodai-space-sm);"),
            &Surface::default(),
            false,
            "",
            &inner,
        )
    }
}

/// A key cap.
#[derive(Clone, Debug)]
pub struct Kbd {
    key: String,
}

impl Kbd {
    /// Showing this key.
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into() }
    }
}

impl Render for Kbd {
    fn html(&self, _: &Cx) -> String {
        format!("<kbd class=\"dodai-kbd\">{}</kbd>", html::esc(&self.key))
    }
}

/// A compact item: filter, assist or input.
#[derive(Clone)]
pub struct Chip {
    label: String,
    selected: bool,
    filter: bool,
    elevated: bool,
    disabled: bool,
    leading: Option<IconId>,
    removable: bool,
    click: String,
}

impl Chip {
    /// With this label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            selected: false,
            filter: false,
            elevated: false,
            disabled: false,
            leading: None,
            removable: false,
            click: String::new(),
        }
    }
    /// The selected item.
    #[must_use]
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    /// Filter chip: a check mark replaces the leading icon while selected.
    #[must_use]
    pub fn filter(mut self) -> Self {
        self.filter = true;
        self
    }
    /// A tonal container with a shadow instead of an outline.
    #[must_use]
    pub fn elevated(mut self) -> Self {
        self.elevated = true;
        self
    }
    /// Disable the control.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    /// Leading icon.
    #[must_use]
    pub fn leading(mut self, icon: IconId) -> Self {
        self.leading = Some(icon);
        self
    }
    /// Show a remove mark.
    #[must_use]
    pub fn remove(mut self) -> Self {
        self.removable = true;
        self
    }
    /// Attributes for the page's script to handle a press.
    #[must_use]
    pub fn on_click(mut self, attrs: impl Into<String>) -> Self {
        self.click = attrs.into();
        self
    }
}

impl Render for Chip {
    fn html(&self, cx: &Cx) -> String {
        let kit = if self.elevated {
            Kit::Elevated
        } else {
            Kit::Chip {
                selected: self.selected,
            }
        };
        let lead = if self.filter && self.selected {
            Some(IconId::Check)
        } else {
            self.leading
        };
        let mut inner = lead.map_or(String::new(), |i| html::icon(cx, i, 16, false));
        inner.push_str(&format!("<span>{}</span>", html::esc(&self.label)));
        if self.removable {
            inner.push_str(&html::icon(cx, IconId::Close, 14, false));
        }
        let attrs = if self.disabled {
            format!("disabled {}", self.click)
        } else {
            self.click.clone()
        };
        html::kit_box(
            cx,
            kit,
            "flex:none;gap:6px",
            &Surface::default(),
            true,
            &attrs,
            &inner,
        )
    }
}

/// A floating action button.
#[derive(Clone)]
pub struct Fab {
    icon: IconId,
    extended: Option<String>,
    click: String,
}

impl Fab {
    /// Showing this icon.
    pub fn new(icon: IconId) -> Self {
        Self {
            icon,
            extended: None,
            click: String::new(),
        }
    }
    /// Show a label next to the icon.
    #[must_use]
    pub fn extended(mut self, label: impl Into<String>) -> Self {
        self.extended = Some(label.into());
        self
    }
    /// Attributes for the page's script to handle a press.
    #[must_use]
    pub fn on_click(mut self, attrs: impl Into<String>) -> Self {
        self.click = attrs.into();
        self
    }
}

impl Render for Fab {
    fn html(&self, cx: &Cx) -> String {
        let label = self
            .extended
            .as_ref()
            .map_or(String::new(), |l| format!("<span>{}</span>", html::esc(l)));
        html::kit_box(
            cx,
            Kit::Fab {
                extended: self.extended.is_some(),
            },
            "flex:none;font-size:var(--dodai-size-md)",
            &Surface::default(),
            true,
            &self.click,
            &format!("{}{label}", html::icon(cx, self.icon, 24, false)),
        )
    }
}

/// A bar of icon actions.
#[derive(Clone, Debug, Default)]
pub struct Toolbar {
    floating: bool,
    vibrant: bool,
    icons: Vec<IconId>,
}

impl Toolbar {
    /// An empty toolbar.
    pub fn new() -> Self {
        Self::default()
    }
    /// A lifted pill that hugs its content.
    #[must_use]
    pub fn floating(mut self) -> Self {
        self.floating = true;
        self
    }
    /// Primary container colours.
    #[must_use]
    pub fn vibrant(mut self) -> Self {
        self.vibrant = true;
        self
    }
    /// Add an action.
    #[must_use]
    pub fn action(mut self, icon: IconId) -> Self {
        self.icons.push(icon);
        self
    }
}

impl Render for Toolbar {
    fn html(&self, cx: &Cx) -> String {
        let btn = html::Btn {
            variant: Some(ButtonVariant::Ghost),
            icon_only: true,
            ..html::Btn::default()
        };
        let inner: String = self
            .icons
            .iter()
            .map(|i| {
                html::button(
                    cx,
                    &btn,
                    &Surface::default(),
                    "",
                    &html::icon(cx, *i, 18, false),
                )
            })
            .collect();
        let width = if self.floating { "fit-content" } else { "100%" };
        html::kit_box(
            cx,
            Kit::Toolbar {
                floating: self.floating,
                vibrant: self.vibrant,
            },
            &format!("width:{width};gap:var(--dodai-space-xs);flex:none"),
            &Surface::default(),
            false,
            "role=\"toolbar\"",
            &inner,
        )
    }
}

/// One destination of a navigation bar, rail or drawer.
#[derive(Clone)]
pub struct NavigationItem {
    label: String,
    icon: Option<IconId>,
    badge: Option<String>,
    selected: bool,
    click: String,
}

impl NavigationItem {
    /// A destination with this label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            badge: None,
            selected: false,
            click: String::new(),
        }
    }
    /// Leading icon.
    #[must_use]
    pub fn icon(mut self, icon: IconId) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Count or short text.
    #[must_use]
    pub fn badge(mut self, text: impl Into<String>) -> Self {
        self.badge = Some(text.into());
        self
    }
    /// The selected destination.
    #[must_use]
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    /// Attributes for the page's script to handle a press.
    #[must_use]
    pub fn on_click(mut self, attrs: impl Into<String>) -> Self {
        self.click = attrs.into();
        self
    }

    fn html(&self, cx: &Cx, stacked: bool) -> String {
        let mut inner = self
            .icon
            .map_or(String::new(), |i| html::icon(cx, i, 22, self.selected));
        inner.push_str(&format!("<span>{}</span>", html::esc(&self.label)));
        if let Some(b) = &self.badge {
            inner.push_str(&format!(
                "<span class=\"dodai-caption\">{}</span>",
                html::esc(b)
            ));
        }
        let dir = if stacked {
            "flex-direction:column;gap:2px;"
        } else {
            "gap:var(--dodai-space-md);width:100%;"
        };
        let attrs = if self.selected {
            format!("aria-current=\"page\" {}", self.click)
        } else {
            self.click.clone()
        };
        html::kit_box(
            cx,
            Kit::Row {
                selected: self.selected,
            },
            dir,
            &Surface::default(),
            true,
            &attrs,
            &inner,
        )
    }
}

fn nav(cx: &Cx, items: &[NavigationItem], class: &str, stacked: bool, header: &str) -> String {
    let rows: String = items.iter().map(|i| i.html(cx, stacked)).collect();
    format!("<nav class=\"{class}\">{header}{rows}</nav>")
}

/// A row of destinations along the bottom.
#[derive(Clone, Default)]
pub struct NavigationBar {
    items: Vec<NavigationItem>,
}

impl NavigationBar {
    /// An empty bar.
    pub fn new() -> Self {
        Self::default()
    }
    /// Add a destination.
    #[must_use]
    pub fn item(mut self, item: NavigationItem) -> Self {
        self.items.push(item);
        self
    }
}

impl Render for NavigationBar {
    fn html(&self, cx: &Cx) -> String {
        nav(cx, &self.items, "dodai-navbar", true, "")
    }
}

/// A column of destinations along the side.
#[derive(Clone, Default)]
pub struct NavigationRail {
    items: Vec<NavigationItem>,
    header: String,
}

impl NavigationRail {
    /// An empty rail.
    pub fn new() -> Self {
        Self::default()
    }
    /// Add a destination.
    #[must_use]
    pub fn item(mut self, item: NavigationItem) -> Self {
        self.items.push(item);
        self
    }
    /// Markup above the destinations (menu button, Fab).
    #[must_use]
    pub fn header(mut self, markup: impl Into<String>) -> Self {
        self.header = markup.into();
        self
    }
}

impl Render for NavigationRail {
    fn html(&self, cx: &Cx) -> String {
        nav(cx, &self.items, "dodai-rail", true, &self.header)
    }
}

/// A bar across the top with a title.
#[derive(Clone)]
pub struct TopAppBar {
    title: String,
    leading: Option<IconId>,
    scrolled: bool,
}

impl TopAppBar {
    /// With this title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            leading: None,
            scrolled: false,
        }
    }
    /// Icon before the title.
    #[must_use]
    pub fn leading(mut self, icon: IconId) -> Self {
        self.leading = Some(icon);
        self
    }
    /// Content scrolls beneath the bar: raised look.
    #[must_use]
    pub fn scrolled(mut self) -> Self {
        self.scrolled = true;
        self
    }
}

impl Render for TopAppBar {
    fn html(&self, cx: &Cx) -> String {
        let lead = self
            .leading
            .map_or(String::new(), |i| html::icon(cx, i, 24, false));
        let class = if self.scrolled {
            "dodai-appbar dodai-appbar--scrolled"
        } else {
            "dodai-appbar"
        };
        format!(
            "<header class=\"{class}\">{lead}<span class=\"dodai-appbar__title\">{}</span></header>",
            html::esc(&self.title)
        )
    }
}

/// A search field.
#[derive(Clone, Debug, Default)]
pub struct SearchBar {
    placeholder: String,
    value: String,
}

impl SearchBar {
    /// An empty search field.
    pub fn new() -> Self {
        Self::default()
    }
    /// Placeholder text.
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }
    /// Current value.
    #[must_use]
    pub fn value(mut self, text: impl Into<String>) -> Self {
        self.value = text.into();
        self
    }
}

impl Render for SearchBar {
    fn html(&self, cx: &Cx) -> String {
        format!(
            "<label class=\"dodai-search\">{}<input type=\"search\" value=\"{}\" placeholder=\"{}\"></label>",
            html::icon(cx, IconId::Search, 20, false),
            html::esc(&self.value),
            html::esc(&self.placeholder)
        )
    }
}

/// Sections that open and close.
#[derive(Clone, Debug, Default)]
pub struct Accordion {
    items: Vec<(String, String)>,
    expanded: Vec<usize>,
}

impl Accordion {
    /// An empty accordion.
    pub fn new() -> Self {
        Self::default()
    }
    /// Add a section: title and body text.
    #[must_use]
    pub fn item(mut self, title: impl Into<String>, body: impl Into<String>) -> Self {
        self.items.push((title.into(), body.into()));
        self
    }
    /// Indices open initially.
    #[must_use]
    pub fn expanded(mut self, open: impl IntoIterator<Item = usize>) -> Self {
        self.expanded = open.into_iter().collect();
        self
    }
}

impl Render for Accordion {
    fn html(&self, cx: &Cx) -> String {
        let mut o = String::from("<div class=\"dodai-accordion\">");
        for (i, (t, b)) in self.items.iter().enumerate() {
            let open = if self.expanded.contains(&i) {
                " open"
            } else {
                ""
            };
            o.push_str(&format!(
                "<details{open}><summary>{}<span>{}</span></summary><div class=\"dodai-accordion__body\">{}</div></details>",
                html::icon(cx, IconId::ChevronRight, 18, false),
                html::esc(t),
                html::esc(b)
            ));
        }
        o.push_str("</div>");
        o
    }
}

/// A short, auto-dismissing message with a status tone.
#[derive(Clone, Debug)]
pub struct Toast {
    tone: Tone,
    message: String,
}

impl Toast {
    /// A toast of this tone and message.
    pub fn new(tone: Tone, message: impl Into<String>) -> Self {
        Self {
            tone,
            message: message.into(),
        }
    }
}

impl Render for Toast {
    fn html(&self, cx: &Cx) -> String {
        message_bar(cx, self.tone, false, "", &self.message, None, false)
            .replace("role=\"alert\"", "role=\"status\"")
    }
}

/// Body text.
#[derive(Clone, Debug)]
pub struct Text {
    text: String,
    muted: bool,
}

impl Text {
    /// With this text.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            muted: false,
        }
    }
    /// Use the secondary text colour.
    #[must_use]
    pub fn muted(mut self) -> Self {
        self.muted = true;
        self
    }
}

impl Render for Text {
    fn html(&self, _: &Cx) -> String {
        let class = if self.muted {
            "dodai-muted"
        } else {
            "dodai-text"
        };
        format!("<p class=\"{class}\">{}</p>", html::esc(&self.text))
    }
}

fn scrim(body: &str, dismiss: &str, modal: bool) -> String {
    let class = if modal {
        "dodai-scrim"
    } else {
        "dodai-scrim dodai-scrim--clear"
    };
    format!("<div class=\"{class}\" {dismiss}>{body}</div>")
}

/// A modal box over a scrim. Content is markup from other builders.
#[derive(Clone, Default)]
pub struct Dialog {
    surface: Surface,
    dismiss: String,
    children: Vec<String>,
}

impl Dialog {
    /// An empty dialog.
    pub fn new() -> Self {
        Self::default()
    }
    /// Texture and effects of the box.
    #[must_use]
    pub fn surface(mut self, surface: Surface) -> Self {
        self.surface = surface;
        self
    }
    /// Add content, already rendered.
    #[must_use]
    pub fn child(mut self, markup: impl Into<String>) -> Self {
        self.children.push(markup.into());
        self
    }
    /// Attributes of the scrim, for the page's script to close the dialog.
    #[must_use]
    pub fn on_dismiss(mut self, attrs: impl Into<String>) -> Self {
        self.dismiss = attrs.into();
        self
    }
}

impl Render for Dialog {
    fn html(&self, cx: &Cx) -> String {
        let card = html::kit_box(
            cx,
            Kit::Card(CardVariant::Elevated),
            "flex-direction:column;align-items:stretch;min-width:280px;max-width:90%;",
            &self.surface,
            false,
            "role=\"dialog\" aria-modal=\"true\" onclick=\"event.stopPropagation()\"",
            &self.children.concat(),
        );
        scrim(&card, &self.dismiss, true)
    }
}

/// A panel docked to the bottom edge.
#[derive(Clone, Default)]
pub struct BottomSheet {
    title: Option<String>,
    height: Option<u32>,
    dismiss: String,
    children: Vec<String>,
}

impl BottomSheet {
    /// An empty sheet.
    pub fn new() -> Self {
        Self::default()
    }
    /// Title text.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
    /// Height in px.
    #[must_use]
    pub fn height(mut self, px: u32) -> Self {
        self.height = Some(px);
        self
    }
    /// Add content, already rendered.
    #[must_use]
    pub fn child(mut self, markup: impl Into<String>) -> Self {
        self.children.push(markup.into());
        self
    }
    /// Attributes of the scrim, for the page's script to close the sheet.
    #[must_use]
    pub fn on_dismiss(mut self, attrs: impl Into<String>) -> Self {
        self.dismiss = attrs.into();
        self
    }
}

impl Render for BottomSheet {
    fn html(&self, cx: &Cx) -> String {
        let h = self
            .height
            .map_or(String::new(), |h| format!("height:{h}px;"));
        let title = self.title.as_ref().map_or(String::new(), |t| {
            format!("<strong>{}</strong>", html::esc(t))
        });
        let sheet = html::kit_box(
            cx,
            Kit::Popup,
            &format!("{h}position:absolute;left:0;right:0;bottom:0;flex-direction:column;align-items:stretch;"),
            &Surface::default(),
            false,
            "role=\"dialog\" onclick=\"event.stopPropagation()\"",
            &format!("{title}{}", self.children.concat()),
        );
        scrim(&sheet, &self.dismiss, true)
    }
}

/// A panel docked to a side edge.
#[derive(Clone)]
pub struct SideSheet {
    title: String,
    edge: SheetEdge,
    width: Option<u32>,
    modal: bool,
    dismiss: String,
    children: Vec<String>,
}

impl SideSheet {
    /// With this title, sliding from the right.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            edge: SheetEdge::Right,
            width: None,
            modal: true,
            dismiss: String::new(),
            children: Vec::new(),
        }
    }
    /// Screen edge it slides in from.
    #[must_use]
    pub fn edge(mut self, edge: SheetEdge) -> Self {
        self.edge = edge;
        self
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: u32) -> Self {
        self.width = Some(px);
        self
    }
    /// Draw no scrim.
    #[must_use]
    pub fn non_modal(mut self) -> Self {
        self.modal = false;
        self
    }
    /// Add content, already rendered.
    #[must_use]
    pub fn child(mut self, markup: impl Into<String>) -> Self {
        self.children.push(markup.into());
        self
    }
    /// Attributes of the scrim, for the page's script to close the sheet.
    #[must_use]
    pub fn on_dismiss(mut self, attrs: impl Into<String>) -> Self {
        self.dismiss = attrs.into();
        self
    }
}

impl Render for SideSheet {
    fn html(&self, cx: &Cx) -> String {
        let side = match self.edge {
            SheetEdge::Left => "left:0;",
            SheetEdge::Right => "right:0;",
        };
        let w = self.width.unwrap_or(320);
        let sheet = html::kit_box(
            cx,
            Kit::Popup,
            &format!("position:absolute;top:0;bottom:0;{side}width:{w}px;flex-direction:column;align-items:stretch;"),
            &Surface::default(),
            false,
            "role=\"dialog\" onclick=\"event.stopPropagation()\"",
            &format!("<strong>{}</strong>{}", html::esc(&self.title), self.children.concat()),
        );
        scrim(&sheet, &self.dismiss, self.modal)
    }
}

/// A popup next to a trigger, opened by clicking it.
#[derive(Clone)]
pub struct Popover {
    trigger: String,
    content: String,
    placement: PopoverPlacement,
    width: Option<u32>,
    bare: bool,
}

impl Popover {
    /// Toggled by this trigger markup, showing this content markup.
    pub fn new(trigger: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            trigger: trigger.into(),
            content: content.into(),
            placement: PopoverPlacement::Below,
            width: None,
            bare: false,
        }
    }
    /// Where the popup sits relative to its trigger.
    #[must_use]
    pub fn placement(mut self, placement: PopoverPlacement) -> Self {
        self.placement = placement;
        self
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: u32) -> Self {
        self.width = Some(px);
        self
    }
    /// No frame or padding: the content already is a popup.
    #[must_use]
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }
}

impl Render for Popover {
    fn html(&self, cx: &Cx) -> String {
        let at = match self.placement {
            PopoverPlacement::Below => "top:100%;left:0;",
            PopoverPlacement::Above => "bottom:100%;left:0;",
            PopoverPlacement::Right => "left:100%;top:0;",
            PopoverPlacement::Left => "right:100%;top:0;",
        };
        let w = self
            .width
            .map_or(String::new(), |w| format!("width:{w}px;"));
        let body = if self.bare {
            self.content.clone()
        } else {
            html::kit_box(
                cx,
                Kit::Popup,
                "flex-direction:column;align-items:stretch;",
                &Surface::default(),
                false,
                "",
                &self.content,
            )
        };
        format!(
            "<details class=\"dodai-popover\"><summary>{}</summary><div class=\"dodai-popover__pop\" style=\"{at}{w}\">{body}</div></details>",
            self.trigger
        )
    }
}

/// One row of a [`List`].
#[derive(Clone)]
pub struct ListItem {
    label: String,
    overline: Option<String>,
    supporting: Option<String>,
    trailing: Option<String>,
    icon: Option<IconId>,
    selected: bool,
    disabled: bool,
    click: String,
}

impl ListItem {
    /// A row with this headline.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            overline: None,
            supporting: None,
            trailing: None,
            icon: None,
            selected: false,
            disabled: false,
            click: String::new(),
        }
    }
    /// Small text above the headline.
    #[must_use]
    pub fn overline(mut self, text: impl Into<String>) -> Self {
        self.overline = Some(text.into());
        self
    }
    /// Text below the headline.
    #[must_use]
    pub fn supporting(mut self, text: impl Into<String>) -> Self {
        self.supporting = Some(text.into());
        self
    }
    /// Text at the row end.
    #[must_use]
    pub fn trailing(mut self, text: impl Into<String>) -> Self {
        self.trailing = Some(text.into());
        self
    }
    /// Icon at the row start.
    #[must_use]
    pub fn icon(mut self, icon: IconId) -> Self {
        self.icon = Some(icon);
        self
    }
    /// The selected row.
    #[must_use]
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    /// Dimmed and not clickable.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    /// Attributes for the page's script to handle a press.
    #[must_use]
    pub fn on_click(mut self, attrs: impl Into<String>) -> Self {
        self.click = attrs.into();
        self
    }

    fn html(&self, cx: &Cx) -> String {
        let lead = self
            .icon
            .map_or(String::new(), |i| html::icon(cx, i, 20, false));
        let mut text = String::new();
        if let Some(o) = &self.overline {
            text.push_str(&format!(
                "<span class=\"dodai-caption\">{}</span>",
                html::esc(o)
            ));
        }
        text.push_str(&format!("<span>{}</span>", html::esc(&self.label)));
        if let Some(d) = &self.supporting {
            text.push_str(&format!(
                "<span class=\"dodai-muted dodai-sm\">{}</span>",
                html::esc(d)
            ));
        }
        let trail = self.trailing.as_ref().map_or(String::new(), |t| {
            format!("<span class=\"dodai-caption\">{}</span>", html::esc(t))
        });
        let attrs = if self.disabled {
            format!("disabled {}", self.click)
        } else {
            self.click.clone()
        };
        html::kit_box(
            cx,
            Kit::Row {
                selected: self.selected,
            },
            "gap:var(--dodai-space-md)",
            &Surface::default(),
            true,
            &attrs,
            &format!("{lead}<div class=\"dodai-grow dodai-col-text\">{text}</div>{trail}"),
        )
    }
}

/// Rows in a column.
#[derive(Clone, Default)]
pub struct List {
    items: Vec<ListItem>,
}

impl List {
    /// With these rows.
    pub fn new(items: impl IntoIterator<Item = ListItem>) -> Self {
        Self {
            items: items.into_iter().collect(),
        }
    }
}

impl Render for List {
    fn html(&self, cx: &Cx) -> String {
        let mut o = String::from("<div class=\"dodai-list dodai-list--plain\">");
        for (n, row) in self.items.iter().enumerate() {
            if n > 0 {
                o.push_str("<hr class=\"dodai-divider\" style=\"margin:0\">");
            }
            o.push_str(&row.html(cx));
        }
        o.push_str("</div>");
        o
    }
}

/// A grid of text cells under column headers.
#[derive(Clone)]
pub struct Table {
    columns: Vec<String>,
    weights: Vec<f32>,
    rows: Vec<Vec<String>>,
    selected: Option<usize>,
    sorted: Option<(usize, bool)>,
    select: ItemAttrs,
    sort: ItemAttrs,
}

impl Table {
    /// With these column headers.
    pub fn new<I: Into<String>>(columns: impl IntoIterator<Item = I>) -> Self {
        Self {
            columns: columns.into_iter().map(Into::into).collect(),
            weights: Vec::new(),
            rows: Vec::new(),
            selected: None,
            sorted: None,
            select: Rc::new(|_| String::new()),
            sort: Rc::new(|_| String::new()),
        }
    }
    /// Relative column widths.
    #[must_use]
    pub fn weights(mut self, weights: impl IntoIterator<Item = f32>) -> Self {
        self.weights = weights.into_iter().collect();
        self
    }
    /// Add a row of cells.
    #[must_use]
    pub fn rows<I: Into<String>>(mut self, rows: impl IntoIterator<Item = Vec<I>>) -> Self {
        self.rows = rows
            .into_iter()
            .map(|r| r.into_iter().map(Into::into).collect())
            .collect();
        self
    }
    /// The selected row.
    #[must_use]
    pub fn selected(mut self, row: usize) -> Self {
        self.selected = Some(row);
        self
    }
    /// Show a sort arrow on `column`.
    #[must_use]
    pub fn sorted(mut self, column: usize, ascending: bool) -> Self {
        self.sorted = Some((column, ascending));
        self
    }
    /// Attributes of row `i`, for the page's script to handle a choice.
    #[must_use]
    pub fn on_select(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.select = Rc::new(attrs);
        self
    }
    /// Make headers clickable; attributes of column `i`.
    #[must_use]
    pub fn on_sort(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.sort = Rc::new(attrs);
        self
    }
}

impl Render for Table {
    fn html(&self, cx: &Cx) -> String {
        let total: f32 = self.weights.iter().sum();
        let mut o = String::from("<table class=\"dodai-table\">");
        if total > 0.0 {
            o.push_str("<colgroup>");
            for w in &self.weights {
                o.push_str(&format!("<col style=\"width:{:.1}%\">", w / total * 100.0));
            }
            o.push_str("</colgroup>");
        }
        o.push_str("<thead><tr>");
        for (i, c) in self.columns.iter().enumerate() {
            let arrow = match self.sorted {
                Some((col, up)) if col == i => html::icon(
                    cx,
                    if up {
                        IconId::ArrowUp
                    } else {
                        IconId::ArrowDown
                    },
                    14,
                    false,
                ),
                _ => String::new(),
            };
            o.push_str(&format!(
                "<th {}>{}{arrow}</th>",
                (self.sort)(i),
                html::esc(c)
            ));
        }
        o.push_str("</tr></thead><tbody>");
        for (r, row) in self.rows.iter().enumerate() {
            let cur = if self.selected == Some(r) {
                " aria-selected=\"true\""
            } else {
                ""
            };
            o.push_str(&format!("<tr{cur} {}>", (self.select)(r)));
            for c in row {
                o.push_str(&format!("<td>{}</td>", html::esc(c)));
            }
            o.push_str("</tr>");
        }
        o.push_str("</tbody></table>");
        o
    }
}

/// A block of code.
#[derive(Clone, Debug)]
pub struct CodeBlock {
    code: String,
    language: String,
    line_numbers: bool,
    max_height: Option<u32>,
}

impl CodeBlock {
    /// Showing this code.
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            language: String::new(),
            line_numbers: false,
            max_height: None,
        }
    }
    /// Language, as a caption.
    #[must_use]
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = language.into();
        self
    }
    /// Show line numbers.
    #[must_use]
    pub fn line_numbers(mut self) -> Self {
        self.line_numbers = true;
        self
    }
    /// Scroll vertically past this height in px.
    #[must_use]
    pub fn max_height(mut self, px: u32) -> Self {
        self.max_height = Some(px);
        self
    }
}

impl Render for CodeBlock {
    fn html(&self, cx: &Cx) -> String {
        use dodai_core::syntax::{highlight_lines, CodeToken as K};
        let p = &cx.theme.palette;
        let colour = |k: K| match k {
            K::Keyword => p.primary,
            K::Str => p.success,
            K::Comment => p.text_muted,
            K::Number => p.warning,
            K::Type => p.info,
        };
        let spans = highlight_lines(&self.code, &self.language);
        let lines: String = self
            .code
            .split('\n')
            .enumerate()
            .map(|(i, l)| {
                let n = if self.line_numbers {
                    format!("<span class=\"dodai-muted\" style=\"display:inline-block;width:2.5em\">{}</span>", i + 1)
                } else {
                    String::new()
                };
                let mut out = String::new();
                let mut at = 0;
                for (rg, k) in spans.get(i).into_iter().flatten() {
                    if rg.start > at {
                        out.push_str(&html::esc(&l[at..rg.start]));
                    }
                    out.push_str(&format!("<span style=\"color:{}\">{}</span>", colour(*k).to_css(), html::esc(&l[rg.clone()])));
                    at = rg.end;
                }
                out.push_str(&html::esc(&l[at..]));
                format!("<div style=\"min-height:1.3em\">{n}{out}</div>")
            })
            .collect();
        let h = self.max_height.map_or(String::new(), |h| {
            format!("max-height:{h}px;overflow-y:auto;")
        });
        let lang = if self.language.is_empty() {
            String::new()
        } else {
            format!(" data-lang=\"{}\"", html::esc(&self.language))
        };
        format!("<pre class=\"dodai-code\" style=\"{h}\"{lang}><code>{lines}</code></pre>")
    }
}

/// A small caption text.
#[derive(Clone, Debug)]
pub struct Label {
    text: String,
}

impl Label {
    /// With this text.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

impl Render for Label {
    fn html(&self, _: &Cx) -> String {
        format!(
            "<span class=\"dodai-label\">{}</span>",
            html::esc(&self.text)
        )
    }
}

/// A picture from a URL.
#[derive(Clone, Debug)]
pub struct Image {
    url: String,
    size: Option<(u32, u32)>,
    fit: ImageFit,
    caption: Option<String>,
}

impl Image {
    /// Loading this URL.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            size: None,
            fit: ImageFit::Cover,
            caption: None,
        }
    }
    /// Width and height in px.
    #[must_use]
    pub fn size(mut self, w: u32, h: u32) -> Self {
        self.size = Some((w, h));
        self
    }
    /// How the picture fills its box.
    #[must_use]
    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }
    /// Caption text below.
    #[must_use]
    pub fn caption(mut self, text: impl Into<String>) -> Self {
        self.caption = Some(text.into());
        self
    }
}

impl Render for Image {
    fn html(&self, _: &Cx) -> String {
        let fit = match self.fit {
            ImageFit::Cover => "cover",
            ImageFit::Contain => "contain",
            ImageFit::Fill => "fill",
        };
        let (w, h) = self.size.map_or((String::new(), String::new()), |(w, h)| {
            (format!("width:{w}px;"), format!("height:{h}px;"))
        });
        let cap = self.caption.as_ref().map_or(String::new(), |c| {
            format!(
                "<figcaption class=\"dodai-muted\">{}</figcaption>",
                html::esc(c)
            )
        });
        format!(
            "<figure style=\"margin:0\"><img src=\"{}\" alt=\"{}\" style=\"{w}{h}object-fit:{fit}\">{cap}</figure>",
            html::esc(&self.url),
            html::esc(self.caption.as_deref().unwrap_or(""))
        )
    }
}

/// A row of single-character cells for a one-time code.
#[derive(Clone, Debug)]
pub struct OtpInput {
    len: usize,
    value: String,
    masked: bool,
    disabled: bool,
    alphanumeric: bool,
}

impl OtpInput {
    /// With `len` cells.
    pub fn new(len: usize) -> Self {
        Self {
            len,
            value: String::new(),
            masked: false,
            disabled: false,
            alphanumeric: false,
        }
    }
    /// Fill the cells from outside.
    #[must_use]
    pub fn value(mut self, text: impl Into<String>) -> Self {
        self.value = text.into();
        self
    }
    /// Show `•` instead of the character.
    #[must_use]
    pub fn masked(mut self) -> Self {
        self.masked = true;
        self
    }
    /// Disable interaction.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    /// Accept letters as well as digits.
    #[must_use]
    pub fn alphanumeric(mut self) -> Self {
        self.alphanumeric = true;
        self
    }
}

impl Render for OtpInput {
    fn html(&self, _: &Cx) -> String {
        let chars: Vec<char> = self.value.chars().collect();
        let kind = if self.masked { "password" } else { "text" };
        let mode = if self.alphanumeric { "text" } else { "numeric" };
        let dis = if self.disabled { " disabled" } else { "" };
        let cells: String = (0..self.len)
            .map(|i| {
                let v = chars.get(i).map_or(String::new(), |c| html::esc(&c.to_string()));
                format!("<input class=\"dodai-otp__cell\" type=\"{kind}\" inputmode=\"{mode}\" maxlength=\"1\" value=\"{v}\"{dis}>")
            })
            .collect();
        format!("<div class=\"dodai-otp\" role=\"group\">{cells}</div>")
    }
}

/// Days in `month` (1-12) of `year`.
fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Weekday of the first of the month, Monday = 0.
fn first_weekday(year: i32, month: u32) -> u32 {
    let (y, m) = if month < 3 {
        (year - 1, month + 12)
    } else {
        (year, month)
    };
    let k = y.rem_euclid(100);
    let j = y.div_euclid(100);
    // Zeller: 0 = Saturday.
    let h = (1 + (13 * (m as i32 + 1)) / 5 + k + k / 4 + j / 4 + 5 * j).rem_euclid(7);
    ((h + 5) % 7) as u32
}

/// A month grid for picking a day.
#[derive(Clone)]
pub struct DatePicker {
    year: i32,
    month: u32,
    selected: Option<u32>,
    day: ItemAttrs,
}

impl DatePicker {
    /// Showing this month (1-12).
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            selected: None,
            day: Rc::new(|_| String::new()),
        }
    }
    /// The selected day of the month.
    #[must_use]
    pub fn selected(mut self, day: u32) -> Self {
        self.selected = Some(day);
        self
    }
    /// Attributes of day `d` (1-based), for the page's script to handle a choice.
    #[must_use]
    pub fn on_select(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.day = Rc::new(attrs);
        self
    }
}

impl Render for DatePicker {
    fn html(&self, _: &Cx) -> String {
        const NAMES: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        let mut o = format!(
            "<div class=\"dodai-cal\"><strong>{} {}</strong><div class=\"dodai-cal__grid\">",
            NAMES[self.month as usize - 1],
            self.year
        );
        for d in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
            o.push_str(&format!("<span class=\"dodai-caption\">{d}</span>"));
        }
        for _ in 0..first_weekday(self.year, self.month) {
            o.push_str("<span></span>");
        }
        for d in 1..=days_in_month(self.year, self.month) {
            let cur = if self.selected == Some(d) {
                " aria-current=\"date\""
            } else {
                ""
            };
            o.push_str(&format!(
                "<button{cur} {}>{d}</button>",
                (self.day)(d as usize)
            ));
        }
        o.push_str("</div></div>");
        o
    }
}

/// Hour and minute fields.
#[derive(Clone, Debug)]
pub struct TimePicker {
    hour: u32,
    minute: u32,
    twelve_hour: bool,
    minute_step: u32,
}

impl TimePicker {
    /// At this time (24-hour clock).
    pub fn new(hour: u32, minute: u32) -> Self {
        Self {
            hour: hour.min(23),
            minute: minute.min(59),
            twelve_hour: false,
            minute_step: 1,
        }
    }
    /// 12-hour display with AM/PM.
    #[must_use]
    pub fn twelve_hour(mut self) -> Self {
        self.twelve_hour = true;
        self
    }
    /// Minute step of the picker.
    #[must_use]
    pub fn minute_step(mut self, step: u32) -> Self {
        self.minute_step = step.max(1);
        self
    }
}

impl Render for TimePicker {
    fn html(&self, _: &Cx) -> String {
        let (max, min, hour, suffix) = if self.twelve_hour {
            let h = if self.hour % 12 == 0 {
                12
            } else {
                self.hour % 12
            };
            (12, 1, h, if self.hour < 12 { "AM" } else { "PM" })
        } else {
            (23, 0, self.hour, "")
        };
        let ampm = if suffix.is_empty() {
            String::new()
        } else {
            format!("<span>{suffix}</span>")
        };
        format!(
            "<div class=\"dodai-time\"><input type=\"number\" min=\"{min}\" max=\"{max}\" value=\"{hour:02}\"><span>:</span><input type=\"number\" min=\"0\" max=\"59\" step=\"{}\" value=\"{:02}\">{ampm}</div>",
            self.minute_step, self.minute
        )
    }
}

/// A text field that suggests options as you type.
#[derive(Clone)]
pub struct Combobox {
    input: String,
    options: Vec<String>,
    open: bool,
    select: ItemAttrs,
}

impl Combobox {
    /// With this text in the input.
    pub fn new(input: impl Into<String>) -> Self {
        Self {
            input: input.into(),
            options: Vec::new(),
            open: false,
            select: Rc::new(|_| String::new()),
        }
    }
    /// The options to offer.
    #[must_use]
    pub fn options<I: Into<String>>(mut self, options: impl IntoIterator<Item = I>) -> Self {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }
    /// Show the popup.
    #[must_use]
    pub fn open(mut self) -> Self {
        self.open = true;
        self
    }
    /// Attributes of option `i`, for the page's script to handle a choice.
    #[must_use]
    pub fn on_select(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.select = Rc::new(attrs);
        self
    }
}

impl Render for Combobox {
    fn html(&self, cx: &Cx) -> String {
        let needle = self.input.to_lowercase();
        let rows: String = self
            .options
            .iter()
            .enumerate()
            .filter(|(_, o)| o.to_lowercase().contains(&needle))
            .map(|(i, o)| {
                html::kit_box(
                    cx,
                    Kit::Row { selected: false },
                    "",
                    &Surface::default(),
                    true,
                    &(self.select)(i),
                    &format!("<span>{}</span>", html::esc(o)),
                )
            })
            .collect();
        let pop = if self.open {
            html::kit_box(cx, Kit::Popup, "flex-direction:column;align-items:stretch;position:absolute;top:100%;left:0;right:0;z-index:40;", &Surface::default(), false, "role=\"listbox\"", &rows)
        } else {
            String::new()
        };
        format!(
            "<div style=\"position:relative\"><input class=\"dodai-input\" role=\"combobox\" aria-expanded=\"{}\" value=\"{}\">{pop}</div>",
            self.open,
            html::esc(&self.input)
        )
    }
}

/// A figure with a caption line.
#[derive(Clone, Debug)]
pub struct Stat {
    value: String,
    label: String,
}

impl Stat {
    /// A value under a label.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

impl Render for Stat {
    fn html(&self, _: &Cx) -> String {
        format!(
            "<div class=\"dodai-stat\"><strong>{}</strong><span class=\"dodai-muted\">{}</span></div>",
            html::esc(&self.value),
            html::esc(&self.label)
        )
    }
}

/// A hyperlink.
#[derive(Clone, Debug)]
pub struct Link {
    text: String,
    href: String,
}

impl Link {
    /// Showing `text`, pointing at `href`.
    pub fn new(text: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            href: href.into(),
        }
    }
}

impl Render for Link {
    fn html(&self, _: &Cx) -> String {
        format!(
            "<a class=\"dodai-link\" href=\"{}\">{}</a>",
            html::esc(&self.href),
            html::esc(&self.text)
        )
    }
}

/// A button showing only an icon.
#[derive(Clone)]
pub struct IconButton {
    icon: IconId,
    look: html::Btn,
    selected: bool,
    label: String,
    click: String,
}

impl IconButton {
    /// Showing this icon; `label` is its accessible name.
    pub fn new(icon: IconId, label: impl Into<String>) -> Self {
        Self {
            icon,
            look: html::Btn {
                variant: Some(ButtonVariant::Ghost),
                icon_only: true,
                ..html::Btn::default()
            },
            selected: false,
            label: label.into(),
            click: String::new(),
        }
    }
    /// Visual variant.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.look.variant = Some(variant);
        self
    }
    /// One of the five sizes.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.look.size = Some(size);
        self
    }
    /// Square shape instead of the circle.
    #[must_use]
    pub fn square(mut self) -> Self {
        self.look.square = true;
        self
    }
    /// Make it a toggle button and show it pressed.
    #[must_use]
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    /// Disable the control.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.look.disabled = true;
        self
    }
    /// Attributes for the page's script to handle a press.
    #[must_use]
    pub fn on_click(mut self, attrs: impl Into<String>) -> Self {
        self.click = attrs.into();
        self
    }
}

impl Render for IconButton {
    fn html(&self, cx: &Cx) -> String {
        let attrs = format!(
            "aria-label=\"{}\" aria-pressed=\"{}\" {}",
            html::esc(&self.label),
            self.selected,
            self.click
        );
        html::button(
            cx,
            &self.look,
            &Surface::default(),
            &attrs,
            &html::icon(cx, self.icon, 20, self.selected),
        )
    }
}

/// An icon with a count or dot on its corner.
#[derive(Clone, Copy, Debug)]
pub struct IconBadge {
    icon: IconId,
    count: Option<(u32, Tone)>,
    dot: Option<Tone>,
}

impl IconBadge {
    /// Wrapping this icon.
    pub fn new(icon: IconId) -> Self {
        Self {
            icon,
            count: None,
            dot: None,
        }
    }
    /// Counter badge.
    #[must_use]
    pub fn count(mut self, n: u32, tone: Tone) -> Self {
        self.count = Some((n, tone));
        self
    }
    /// Status dot.
    #[must_use]
    pub fn dot(mut self, tone: Tone) -> Self {
        self.dot = Some(tone);
        self
    }
}

impl Render for IconBadge {
    fn html(&self, cx: &Cx) -> String {
        html::badged(cx, self.icon, self.count, self.dot)
    }
}

/// A button with a second, arrow part that opens a menu.
#[derive(Clone)]
pub struct SplitButton {
    label: String,
    look: html::Btn,
    open: bool,
    click: String,
    toggle: String,
}

impl SplitButton {
    /// With this label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            look: html::Btn::default(),
            open: false,
            click: String::new(),
            toggle: String::new(),
        }
    }
    /// Visual variant.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.look.variant = Some(variant);
        self
    }
    /// Disable interaction.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.look.disabled = true;
        self
    }
    /// Draw the toggle as open (chevron up).
    #[must_use]
    pub fn open(mut self) -> Self {
        self.open = true;
        self
    }
    /// Attributes of the main part.
    #[must_use]
    pub fn on_click(mut self, attrs: impl Into<String>) -> Self {
        self.click = attrs.into();
        self
    }
    /// Attributes of the arrow part.
    #[must_use]
    pub fn on_toggle(mut self, attrs: impl Into<String>) -> Self {
        self.toggle = attrs.into();
        self
    }
}

impl Render for SplitButton {
    fn html(&self, cx: &Cx) -> String {
        let main = html::button(
            cx,
            &self.look,
            &Surface::default(),
            &self.click,
            &html::esc(&self.label),
        );
        let arrow_look = html::Btn {
            icon_only: true,
            ..self.look
        };
        let chev = if self.open {
            IconId::ChevronUp
        } else {
            IconId::ChevronDown
        };
        let arrow = html::button(
            cx,
            &arrow_look,
            &Surface::default(),
            &self.toggle,
            &html::icon(cx, chev, 18, false),
        );
        format!("<div class=\"dodai-split\">{main}{arrow}</div>")
    }
}

/// A control with a label, hint and validation message.
#[derive(Clone)]
pub struct FormField {
    label: String,
    required: bool,
    help: Option<String>,
    message: Option<(Tone, String)>,
    control: String,
}

impl FormField {
    /// Labelled `label`, around this control markup.
    pub fn new(label: impl Into<String>, control: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            required: false,
            help: None,
            message: None,
            control: control.into(),
        }
    }
    /// Append `*` to the label.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }
    /// Muted hint under the control (hidden while a message shows).
    #[must_use]
    pub fn help(mut self, text: impl Into<String>) -> Self {
        self.help = Some(text.into());
        self
    }
    /// Show an error message.
    #[must_use]
    pub fn error(mut self, text: impl Into<String>) -> Self {
        self.message = Some((Tone::Danger, text.into()));
        self
    }
    /// Show a warning message.
    #[must_use]
    pub fn warning(mut self, text: impl Into<String>) -> Self {
        self.message = Some((Tone::Warning, text.into()));
        self
    }
    /// Show a success message.
    #[must_use]
    pub fn success(mut self, text: impl Into<String>) -> Self {
        self.message = Some((Tone::Success, text.into()));
        self
    }
}

impl Render for FormField {
    fn html(&self, _: &Cx) -> String {
        let star = if self.required {
            " <span class=\"dodai-required\">*</span>"
        } else {
            ""
        };
        let note = match (&self.message, &self.help) {
            (Some((tone, m)), _) => format!(
                "<span class=\"dodai-field__msg dodai-field__msg--{}\">{}</span>",
                html::tag_class(*tone),
                html::esc(m)
            ),
            (None, Some(h)) => format!(
                "<span class=\"dodai-muted dodai-sm\">{}</span>",
                html::esc(h)
            ),
            _ => String::new(),
        };
        format!(
            "<div class=\"dodai-field\"><label class=\"dodai-label\">{}{star}</label>{}{note}</div>",
            html::esc(&self.label),
            self.control
        )
    }
}

/// A menu that opens from a labelled button.
#[derive(Clone)]
pub struct DropdownMenu {
    label: String,
    menu: Menu,
    width: Option<u32>,
}

impl DropdownMenu {
    /// A button labelled `label` opening `menu`.
    pub fn new(label: impl Into<String>, menu: Menu) -> Self {
        Self {
            label: label.into(),
            menu,
            width: None,
        }
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: u32) -> Self {
        self.width = Some(px);
        self
    }
}

impl Render for DropdownMenu {
    fn html(&self, cx: &Cx) -> String {
        let trigger = html::button(
            cx,
            &html::Btn::default(),
            &Surface::default(),
            "",
            &html::esc(&self.label),
        );
        let mut p = Popover::new(trigger, self.menu.html(cx)).bare();
        if let Some(w) = self.width {
            p = p.width(w);
        }
        p.html(cx)
    }
}

/// A menu shown at a point, for a right-click.
#[derive(Clone)]
pub struct ContextMenu {
    menu: Menu,
    width: Option<u32>,
}

impl ContextMenu {
    /// Showing `menu`.
    pub fn new(menu: Menu) -> Self {
        Self { menu, width: None }
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: u32) -> Self {
        self.width = Some(px);
        self
    }
}

impl Render for ContextMenu {
    fn html(&self, cx: &Cx) -> String {
        let w = self
            .width
            .map_or(String::new(), |w| format!("width:{w}px;"));
        format!(
            "<div class=\"dodai-contextmenu\" style=\"{w}\">{}</div>",
            self.menu.html(cx)
        )
    }
}

/// A popup that opens while the pointer is over its trigger.
#[derive(Clone)]
pub struct HoverCard {
    trigger: String,
    content: String,
    placement: PopoverPlacement,
    width: Option<u32>,
}

impl HoverCard {
    /// Opened by this trigger markup, showing this content markup.
    pub fn new(trigger: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            trigger: trigger.into(),
            content: content.into(),
            placement: PopoverPlacement::Below,
            width: None,
        }
    }
    /// Where the popup sits relative to its trigger.
    #[must_use]
    pub fn placement(mut self, placement: PopoverPlacement) -> Self {
        self.placement = placement;
        self
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: u32) -> Self {
        self.width = Some(px);
        self
    }
}

impl Render for HoverCard {
    fn html(&self, cx: &Cx) -> String {
        let mut p = Popover::new(&self.trigger, &self.content).placement(self.placement);
        if let Some(w) = self.width {
            p = p.width(w);
        }
        p.html(cx)
            .replacen("dodai-popover", "dodai-popover dodai-popover--hover", 1)
    }
}

/// A bar along the bottom with actions and an optional trailing element.
#[derive(Clone, Default)]
pub struct BottomAppBar {
    actions: Vec<IconId>,
    trailing: String,
}

impl BottomAppBar {
    /// An empty bar.
    pub fn new() -> Self {
        Self::default()
    }
    /// Add an action icon.
    #[must_use]
    pub fn action(mut self, icon: IconId) -> Self {
        self.actions.push(icon);
        self
    }
    /// Markup pinned to the end (a Fab).
    #[must_use]
    pub fn trailing(mut self, markup: impl Into<String>) -> Self {
        self.trailing = markup.into();
        self
    }
}

impl Render for BottomAppBar {
    fn html(&self, cx: &Cx) -> String {
        let acts: String = self
            .actions
            .iter()
            .map(|i| IconButton::new(*i, "action").html(cx))
            .collect();
        format!(
            "<div class=\"dodai-bottombar\">{acts}<span class=\"dodai-grow\"></span>{}</div>",
            self.trailing
        )
    }
}

/// A bar that runs while the length of the wait is unknown.
#[derive(Clone, Copy, Debug, Default)]
pub struct IndeterminateBar;

impl Render for IndeterminateBar {
    fn html(&self, _: &Cx) -> String {
        html::indeterminate()
    }
}

/// A spinner for loading.
#[derive(Clone, Copy, Debug)]
pub struct LoadingIndicator {
    size: u32,
}

impl LoadingIndicator {
    /// 40 px.
    pub fn new() -> Self {
        Self { size: 40 }
    }
    /// Size in px.
    #[must_use]
    pub fn size(mut self, px: u32) -> Self {
        self.size = px;
        self
    }
}

impl Default for LoadingIndicator {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for LoadingIndicator {
    fn html(&self, cx: &Cx) -> String {
        html::spinner(cx, self.size)
    }
}

/// A scrolling viewport.
#[derive(Clone, Default)]
pub struct ScrollArea {
    height: Option<u32>,
    max_height: Option<u32>,
    horizontal: bool,
    children: Vec<String>,
}

impl ScrollArea {
    /// An empty viewport.
    pub fn new() -> Self {
        Self::default()
    }
    /// Viewport height in px.
    #[must_use]
    pub fn height(mut self, px: u32) -> Self {
        self.height = Some(px);
        self
    }
    /// Grow with the content up to this height in px.
    #[must_use]
    pub fn max_height(mut self, px: u32) -> Self {
        self.max_height = Some(px);
        self
    }
    /// Also scroll sideways.
    #[must_use]
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }
    /// Add content, already rendered.
    #[must_use]
    pub fn child(mut self, markup: impl Into<String>) -> Self {
        self.children.push(markup.into());
        self
    }
}

impl Render for ScrollArea {
    fn html(&self, _: &Cx) -> String {
        let h = self
            .height
            .map_or(String::new(), |h| format!("height:{h}px;"));
        let m = self
            .max_height
            .map_or(String::new(), |h| format!("max-height:{h}px;"));
        let x = if self.horizontal {
            "overflow-x:auto;"
        } else {
            "overflow-x:hidden;"
        };
        format!(
            "<div class=\"dodai-scroll\" style=\"{h}{m}overflow-y:auto;{x}\">{}</div>",
            self.children.concat()
        )
    }
}

/// A column of destinations and section headings.
#[derive(Clone, Default)]
pub struct NavigationDrawer {
    parts: Vec<String>,
    items: Vec<NavigationItem>,
    width: Option<u32>,
    dismiss: Option<String>,
}

impl NavigationDrawer {
    /// An empty drawer.
    pub fn new() -> Self {
        Self::default()
    }
    /// Add a destination.
    #[must_use]
    pub fn item(mut self, item: NavigationItem) -> Self {
        self.parts.push(format!("\u{1}{}", self.items.len()));
        self.items.push(item);
        self
    }
    /// Section headline above the following items.
    #[must_use]
    pub fn headline(mut self, text: impl Into<String>) -> Self {
        self.parts.push(format!(
            "<span class=\"dodai-caption dodai-drawer__head\">{}</span>",
            html::esc(&text.into())
        ));
        self
    }
    /// Add a divider.
    #[must_use]
    pub fn divider(mut self) -> Self {
        self.parts.push("<hr class=\"dodai-divider\">".into());
        self
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: u32) -> Self {
        self.width = Some(px);
        self
    }
    /// Show as a modal over a scrim; attributes of the scrim close it.
    #[must_use]
    pub fn modal(mut self, dismiss_attrs: impl Into<String>) -> Self {
        self.dismiss = Some(dismiss_attrs.into());
        self
    }
}

impl Render for NavigationDrawer {
    fn html(&self, cx: &Cx) -> String {
        let body: String = self
            .parts
            .iter()
            .map(|p| match p.strip_prefix('\u{1}') {
                Some(i) => self.items[i.parse::<usize>().unwrap_or(0)].html(cx, false),
                None => p.clone(),
            })
            .collect();
        let w = self.width.unwrap_or(300);
        let drawer = format!("<nav class=\"dodai-drawer\" style=\"width:{w}px\" onclick=\"event.stopPropagation()\">{body}</nav>");
        match &self.dismiss {
            Some(d) => format!("<div class=\"dodai-scrim dodai-scrim--start\" {d}>{drawer}</div>"),
            None => drawer,
        }
    }
}

/// Two panes with a draggable divider.
#[derive(Clone)]
pub struct SplitPane {
    ratio: f32,
    height: Option<u32>,
    first: String,
    second: String,
}

impl SplitPane {
    /// Split at `ratio` (0-1) of the width.
    pub fn new(ratio: f32) -> Self {
        Self {
            ratio: ratio.clamp(0.05, 0.95),
            height: None,
            first: String::new(),
            second: String::new(),
        }
    }
    /// Height in px.
    #[must_use]
    pub fn height(mut self, px: u32) -> Self {
        self.height = Some(px);
        self
    }
    /// The first pane.
    #[must_use]
    pub fn first(mut self, markup: impl Into<String>) -> Self {
        self.first = markup.into();
        self
    }
    /// The second pane.
    #[must_use]
    pub fn second(mut self, markup: impl Into<String>) -> Self {
        self.second = markup.into();
        self
    }
}

impl Render for SplitPane {
    fn html(&self, _: &Cx) -> String {
        let h = self
            .height
            .map_or(String::new(), |h| format!("height:{h}px;"));
        format!(
            "<div class=\"dodai-split-pane\" style=\"{h}\"><div style=\"flex:{:.4}\">{}</div><div class=\"dodai-split-pane__bar\" role=\"separator\"></div><div style=\"flex:{:.4}\">{}</div></div>",
            self.ratio,
            self.first,
            1.0 - self.ratio,
            self.second
        )
    }
}

/// A search field with a list of matches under it.
#[derive(Clone)]
pub struct SearchView {
    input: String,
    items: Vec<String>,
    open: bool,
    recent: usize,
    max_rows: Option<u32>,
    select: ItemAttrs,
}

impl SearchView {
    /// With this text in the input.
    pub fn new(input: impl Into<String>) -> Self {
        Self {
            input: input.into(),
            items: Vec::new(),
            open: false,
            recent: 0,
            max_rows: None,
            select: Rc::new(|_| String::new()),
        }
    }
    /// The items to search.
    #[must_use]
    pub fn items<I: Into<String>>(mut self, items: impl IntoIterator<Item = I>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// Show the results.
    #[must_use]
    pub fn open(mut self) -> Self {
        self.open = true;
        self
    }
    /// The first `n` items are recent searches (drawn with a history icon).
    #[must_use]
    pub fn recent(mut self, n: usize) -> Self {
        self.recent = n;
        self
    }
    /// Most rows shown before scrolling.
    #[must_use]
    pub fn max_rows(mut self, n: u32) -> Self {
        self.max_rows = Some(n);
        self
    }
    /// Attributes of item `i`, for the page's script to handle a choice.
    #[must_use]
    pub fn on_select(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.select = Rc::new(attrs);
        self
    }
}

impl Render for SearchView {
    fn html(&self, cx: &Cx) -> String {
        let bar = SearchBar::new().value(&self.input).html(cx);
        if !self.open {
            return bar;
        }
        let needle = self.input.to_lowercase();
        let rows: String = self
            .items
            .iter()
            .enumerate()
            .filter(|(i, o)| *i < self.recent || o.to_lowercase().contains(&needle))
            .map(|(i, o)| {
                let lead = if i < self.recent {
                    html::icon(cx, IconId::Clock, 18, false)
                } else {
                    String::new()
                };
                html::kit_box(
                    cx,
                    Kit::Row { selected: false },
                    "gap:var(--dodai-space-md)",
                    &Surface::default(),
                    true,
                    &(self.select)(i),
                    &format!("{lead}<span>{}</span>", html::esc(o)),
                )
            })
            .collect();
        let cap = self.max_rows.map_or(String::new(), |n| {
            format!("max-height:{}em;overflow-y:auto;", n * 3)
        });
        format!("<div class=\"dodai-searchview\">{bar}<div style=\"{cap}\">{rows}</div></div>")
    }
}

/// A horizontal strip of items with arrows.
#[derive(Clone, Default)]
pub struct Carousel {
    items: Vec<String>,
    selected: usize,
    item_width: Option<u32>,
    disabled: bool,
}

impl Carousel {
    /// An empty carousel.
    pub fn new() -> Self {
        Self::default()
    }
    /// Add an item, already rendered.
    #[must_use]
    pub fn item(mut self, markup: impl Into<String>) -> Self {
        self.items.push(markup.into());
        self
    }
    /// The selected item.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }
    /// Width of each item in px.
    #[must_use]
    pub fn item_width(mut self, px: u32) -> Self {
        self.item_width = Some(px);
        self
    }
    /// Disable paging.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

impl Render for Carousel {
    fn html(&self, _: &Cx) -> String {
        let w = self
            .item_width
            .map_or(String::new(), |w| format!("width:{w}px;"));
        let cells: String = self
            .items
            .iter()
            .enumerate()
            .map(|(i, it)| {
                let cur = if i == self.selected {
                    " aria-current=\"true\""
                } else {
                    ""
                };
                format!("<div class=\"dodai-carousel__item\" style=\"{w}\"{cur}>{it}</div>")
            })
            .collect();
        let dis = if self.disabled {
            " aria-disabled=\"true\""
        } else {
            ""
        };
        format!("<div class=\"dodai-carousel\"{dis}>{cells}</div>")
    }
}

/// A number shown with a prefix, suffix and fixed decimals.
#[derive(Clone, Debug)]
pub struct CountUp {
    value: f64,
    prefix: String,
    suffix: String,
    decimals: usize,
}

impl CountUp {
    /// Showing this value.
    pub fn new(value: f64) -> Self {
        Self {
            value,
            prefix: String::new(),
            suffix: String::new(),
            decimals: 0,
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
    pub fn decimals(mut self, n: usize) -> Self {
        self.decimals = n;
        self
    }
}

impl Render for CountUp {
    fn html(&self, _: &Cx) -> String {
        format!(
            "<span class=\"dodai-countup\">{}{:.*}{}</span>",
            html::esc(&self.prefix),
            self.decimals,
            self.value,
            html::esc(&self.suffix)
        )
    }
}

/// Horizontal CRT lines laid over its parent.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scanlines;

impl Render for Scanlines {
    fn html(&self, _: &Cx) -> String {
        "<div class=\"dodai-scanlines\" aria-hidden=\"true\"></div>".into()
    }
}

/// A soft glow in the design's accent colour behind its parent's content.
#[derive(Clone, Copy, Debug, Default)]
pub struct GlowLayer;

impl Render for GlowLayer {
    fn html(&self, _: &Cx) -> String {
        "<div class=\"dodai-glowlayer\" aria-hidden=\"true\"></div>".into()
    }
}

/// A blurred, tinted pane over what is behind it.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrostLayer;

impl Render for FrostLayer {
    fn html(&self, _: &Cx) -> String {
        "<div class=\"dodai-frostlayer\" aria-hidden=\"true\"></div>".into()
    }
}

/// A document written in Markdown.
#[derive(Clone, Debug)]
pub struct Markdown {
    src: String,
}

impl Markdown {
    /// Showing this source.
    pub fn new(src: impl Into<String>) -> Self {
        Self { src: src.into() }
    }
}

/// Inline Markdown to escaped HTML.
fn md_inline(src: &str) -> String {
    use dodai_core::markdown::{parse_inline, MdInline};
    let (text, spans) = parse_inline(src);
    let slice = |a: usize, b: usize| html::esc(text.get(a..b).unwrap_or_default());
    let mut out = String::new();
    let mut at = 0;
    for (r, kind) in spans {
        if r.start > at {
            out.push_str(&slice(at, r.start));
        }
        let t = slice(r.start, r.end);
        out.push_str(&match kind {
            MdInline::Bold => format!("<strong>{t}</strong>"),
            MdInline::Italic => format!("<em>{t}</em>"),
            MdInline::Code => format!("<code class=\"dodai-kbd\">{t}</code>"),
            MdInline::Link => format!("<a class=\"dodai-link\">{t}</a>"),
        });
        at = r.end;
    }
    out.push_str(&slice(at, text.len()));
    out
}

impl Render for Markdown {
    fn html(&self, cx: &Cx) -> String {
        use dodai_core::markdown::{list_markers, parse_blocks, Align, MdBlock};
        let mut o = String::from("<div class=\"dodai-markdown\">");
        for b in parse_blocks(&self.src) {
            match b {
                MdBlock::Heading(l, t) => {
                    let l = l.clamp(1, 6);
                    o.push_str(&format!("<h{l}>{}</h{l}>", md_inline(&t)));
                }
                MdBlock::Paragraph(t) => o.push_str(&format!("<p>{}</p>", md_inline(&t))),
                MdBlock::Quote(t) => {
                    o.push_str(&format!("<blockquote>{}</blockquote>", md_inline(&t)))
                }
                MdBlock::Code { lang, text } => {
                    o.push_str(&CodeBlock::new(text).language(lang).html(cx))
                }
                MdBlock::Rule => o.push_str("<hr class=\"dodai-divider\">"),
                MdBlock::List(items) => {
                    let marks = list_markers(&items);
                    o.push_str("<div class=\"dodai-md-list\">");
                    for (n, it) in items.iter().enumerate() {
                        o.push_str(&format!(
                            "<div style=\"padding-left:{}em\"><span class=\"dodai-muted\">{}</span> <span>{}</span></div>",
                            u32::from(it.depth) * 2,
                            html::esc(&marks[n]),
                            md_inline(&it.text)
                        ));
                    }
                    o.push_str("</div>");
                }
                MdBlock::Table { head, aligns, rows } => {
                    let al = |c: usize| match aligns.get(c).copied().unwrap_or_default() {
                        Align::Left => "left",
                        Align::Center => "center",
                        Align::Right => "right",
                    };
                    o.push_str("<table class=\"dodai-table\"><thead><tr>");
                    for (c, h) in head.iter().enumerate() {
                        o.push_str(&format!(
                            "<th style=\"text-align:{}\">{}</th>",
                            al(c),
                            md_inline(h)
                        ));
                    }
                    o.push_str("</tr></thead><tbody>");
                    for row in &rows {
                        o.push_str("<tr>");
                        for (c, cell) in row.iter().enumerate() {
                            o.push_str(&format!(
                                "<td style=\"text-align:{}\">{}</td>",
                                al(c),
                                md_inline(cell)
                            ));
                        }
                        o.push_str("</tr>");
                    }
                    o.push_str("</tbody></table>");
                }
            }
        }
        o.push_str("</div>");
        o
    }
}

/// A clock showing the time as of rendering.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    size: u32,
    face: dodai_core::clock_math::ClockFace,
    seconds: bool,
    digital: bool,
    utc_offset_minutes: i32,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            size: 160,
            face: dodai_core::clock_math::ClockFace::Auto,
            seconds: true,
            digital: true,
            utc_offset_minutes: 0,
        }
    }
}

impl Clock {
    /// A 160 px clock at UTC.
    pub fn new() -> Self {
        Self::default()
    }
    /// Size in px.
    #[must_use]
    pub fn size(mut self, px: u32) -> Self {
        self.size = px;
        self
    }
    /// Pick the face.
    #[must_use]
    pub fn face(mut self, face: dodai_core::clock_math::ClockFace) -> Self {
        self.face = face;
        self
    }
    /// Show the second hand.
    #[must_use]
    pub fn seconds(mut self, on: bool) -> Self {
        self.seconds = on;
        self
    }
    /// Show `HH:MM:SS` under the face.
    #[must_use]
    pub fn digital(mut self, on: bool) -> Self {
        self.digital = on;
        self
    }
    /// Offset from UTC in minutes.
    #[must_use]
    pub fn utc_offset_minutes(mut self, minutes: i32) -> Self {
        self.utc_offset_minutes = minutes;
        self
    }

    /// Markup for a given time of day in seconds.
    fn at(&self, cx: &Cx, day_secs: f64) -> String {
        use dodai_core::clock_math::{hand_angles, hms};
        let text = if self.digital {
            format!(
                "<span class=\"dodai-clock__text\">{}</span>",
                hms(day_secs as u64)
            )
        } else {
            String::new()
        };
        if self.face.is_digital(cx.theme.shape.kind()) {
            return format!(
                "<div class=\"dodai-clock dodai-clock--digital\" style=\"font-size:{}px\">{}</div>",
                self.size / 4,
                hms(day_secs as u64)
            );
        }
        let (h, m, sec) = hand_angles(day_secs);
        let hand = |a: f32, len: u32, cls: &str| {
            format!("<span class=\"dodai-clock__hand {cls}\" style=\"height:{len}%;transform:translateX(-50%) rotate({:.1}deg)\"></span>", a.to_degrees())
        };
        let sh = if self.seconds {
            hand(sec, 45, "dodai-clock__hand--sec")
        } else {
            String::new()
        };
        format!(
            "<div class=\"dodai-clock\"><div class=\"dodai-clock__dial\" style=\"width:{0}px;height:{0}px\" role=\"img\">{1}{2}{sh}</div>{text}</div>",
            self.size,
            hand(h, 25, ""),
            hand(m, 38, "")
        )
    }
}

impl Render for Clock {
    fn html(&self, cx: &Cx) -> String {
        let now = dodai_core::clock_math::day_secs(
            dodai_core::clock_math::unix_now(),
            self.utc_offset_minutes,
        );
        self.at(cx, now)
    }
}

/// A countdown showing its remaining time.
#[derive(Clone, Copy, Debug)]
pub struct Timer {
    total_ms: u64,
    remaining_ms: u64,
}

impl Timer {
    /// Counting down from `minutes`.
    pub fn minutes(minutes: u64) -> Self {
        Self::seconds(minutes * 60)
    }
    /// Counting down from `seconds`.
    pub fn seconds(seconds: u64) -> Self {
        Self {
            total_ms: seconds * 1000,
            remaining_ms: seconds * 1000,
        }
    }
    /// Show this many milliseconds as left.
    #[must_use]
    pub fn remaining_ms(mut self, ms: u64) -> Self {
        self.remaining_ms = ms.min(self.total_ms);
        self
    }
}

impl Render for Timer {
    fn html(&self, _: &Cx) -> String {
        let pct = if self.total_ms == 0 {
            100.0
        } else {
            100.0 * (1.0 - self.remaining_ms as f64 / self.total_ms as f64)
        };
        format!(
            "<div class=\"dodai-timer\"><span class=\"dodai-clock__text\">{}</span><progress max=\"100\" value=\"{pct:.1}\"></progress></div>",
            dodai_core::clock_math::countdown_text(self.remaining_ms)
        )
    }
}

/// A chronometer showing elapsed time and the newest laps.
#[derive(Clone, Debug)]
pub struct Stopwatch {
    elapsed_ms: u64,
    laps: Vec<u64>,
    max_laps: usize,
}

impl Default for Stopwatch {
    fn default() -> Self {
        Self {
            elapsed_ms: 0,
            laps: Vec::new(),
            max_laps: 5,
        }
    }
}

impl Stopwatch {
    /// At zero, listing up to 5 laps.
    pub fn new() -> Self {
        Self::default()
    }
    /// Show this much time as elapsed.
    #[must_use]
    pub fn elapsed_ms(mut self, ms: u64) -> Self {
        self.elapsed_ms = ms;
        self
    }
    /// Lap totals in ms, oldest first.
    #[must_use]
    pub fn laps(mut self, totals: impl IntoIterator<Item = u64>) -> Self {
        self.laps = totals.into_iter().collect();
        self
    }
    /// How many of the newest laps to list.
    #[must_use]
    pub fn max_laps(mut self, n: usize) -> Self {
        self.max_laps = n;
        self
    }
}

impl Render for Stopwatch {
    fn html(&self, _: &Cx) -> String {
        use dodai_core::clock_math::{lap_splits, stopwatch_text};
        let splits = lap_splits(&self.laps);
        let first = splits.len().saturating_sub(self.max_laps);
        let rows: String = splits
            .iter()
            .enumerate()
            .skip(first)
            .rev()
            .map(|(i, d)| {
                format!(
                    "<li><span class=\"dodai-muted\">Lap {}</span> {}</li>",
                    i + 1,
                    stopwatch_text(*d)
                )
            })
            .collect();
        format!(
            "<div class=\"dodai-stopwatch\"><span class=\"dodai-clock__text\">{}</span><ol reversed>{rows}</ol></div>",
            stopwatch_text(self.elapsed_ms)
        )
    }
}

/// A BPM readout with metronome lights.
#[derive(Clone, Copy, Debug)]
pub struct TapTempo {
    bpm: f32,
    beats: usize,
}

impl TapTempo {
    /// Showing this tempo, 4 beats to the bar.
    pub fn new(bpm: f32) -> Self {
        Self { bpm, beats: 4 }
    }
    /// Beats per bar in the metronome lights.
    #[must_use]
    pub fn beats(mut self, n: usize) -> Self {
        self.beats = n.max(1);
        self
    }
}

impl Render for TapTempo {
    fn html(&self, _: &Cx) -> String {
        let lights: String = (0..self.beats)
            .map(|_| "<span class=\"dodai-tempo__light\"></span>")
            .collect();
        format!(
            "<div class=\"dodai-tempo\"><strong>{:.0}</strong> <span class=\"dodai-muted\">BPM · {}</span><div>{lights}</div></div>",
            self.bpm,
            dodai_core::clock_math::tempo_name(self.bpm)
        )
    }
}

/// A field for one calendar date.
#[derive(Clone, Debug)]
pub struct DateInput {
    value: Option<(i32, u32, u32)>,
    disabled: bool,
    change: String,
}

impl DateInput {
    /// An empty field.
    pub fn new() -> Self {
        Self {
            value: None,
            disabled: false,
            change: String::new(),
        }
    }
    /// The date as `(year, month, day)`.
    #[must_use]
    pub fn value(mut self, year: i32, month: u32, day: u32) -> Self {
        self.value = Some((year, month, day));
        self
    }
    /// Disable the field.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    /// Attributes for the page's script to handle a change.
    #[must_use]
    pub fn on_change(mut self, attrs: impl Into<String>) -> Self {
        self.change = attrs.into();
        self
    }
}

impl Default for DateInput {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for DateInput {
    fn html(&self, _: &Cx) -> String {
        let v = self.value.map_or(String::new(), |(y, m, d)| {
            format!(" value=\"{y:04}-{m:02}-{d:02}\"")
        });
        let dis = if self.disabled { " disabled" } else { "" };
        format!(
            "<input class=\"dodai-input\" type=\"date\"{v}{dis} {}>",
            self.change
        )
    }
}

/// A field for a time of day.
#[derive(Clone, Debug)]
pub struct TimeInput {
    value: Option<(u32, u32)>,
    disabled: bool,
    change: String,
}

impl TimeInput {
    /// An empty field.
    pub fn new() -> Self {
        Self {
            value: None,
            disabled: false,
            change: String::new(),
        }
    }
    /// The time as `(hour, minute)`.
    #[must_use]
    pub fn value(mut self, hour: u32, minute: u32) -> Self {
        self.value = Some((hour.min(23), minute.min(59)));
        self
    }
    /// Disable the field.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    /// Attributes for the page's script to handle a change.
    #[must_use]
    pub fn on_change(mut self, attrs: impl Into<String>) -> Self {
        self.change = attrs.into();
        self
    }
}

impl Default for TimeInput {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for TimeInput {
    fn html(&self, _: &Cx) -> String {
        let v = self
            .value
            .map_or(String::new(), |(h, m)| format!(" value=\"{h:02}:{m:02}\""));
        let dis = if self.disabled { " disabled" } else { "" };
        format!(
            "<input class=\"dodai-input\" type=\"time\"{v}{dis} {}>",
            self.change
        )
    }
}

/// Removable chips in a field, with an optional input after them.
#[derive(Clone)]
pub struct TagField {
    tags: Vec<String>,
    trailing: String,
    remove: ItemAttrs,
}

impl TagField {
    /// Showing these tags.
    pub fn new<I: Into<String>>(tags: impl IntoIterator<Item = I>) -> Self {
        Self {
            tags: tags.into_iter().map(Into::into).collect(),
            trailing: String::new(),
            remove: Rc::new(|_| String::new()),
        }
    }
    /// Markup after the chips (typically a text input).
    #[must_use]
    pub fn trailing(mut self, markup: impl Into<String>) -> Self {
        self.trailing = markup.into();
        self
    }
    /// Attributes of tag `i`'s remove button.
    #[must_use]
    pub fn on_remove(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.remove = Rc::new(attrs);
        self
    }
}

impl Render for TagField {
    fn html(&self, cx: &Cx) -> String {
        let chips: String = self
            .tags
            .iter()
            .enumerate()
            .map(|(i, t)| {
                format!(
                    "{}<button class=\"dodai-tag__x\" aria-label=\"Remove {}\" {}>{}</button>",
                    html::kit_box(
                        cx,
                        Kit::Chip { selected: false },
                        "",
                        &Surface::default(),
                        false,
                        "",
                        &html::esc(t)
                    ),
                    html::esc(t),
                    (self.remove)(i),
                    html::icon(cx, IconId::Close, 12, false)
                )
            })
            .collect();
        format!(
            "<div class=\"dodai-tagfield\">{chips}{}</div>",
            self.trailing
        )
    }
}

/// A dashed area that invites a file.
#[derive(Clone, Debug)]
pub struct FileDropZone {
    title: String,
    hint: String,
    click: String,
}

impl FileDropZone {
    /// With a default title.
    pub fn new() -> Self {
        Self {
            title: "Drop files here".into(),
            hint: String::new(),
            click: String::new(),
        }
    }
    /// Title text.
    #[must_use]
    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.title = text.into();
        self
    }
    /// Secondary hint text.
    #[must_use]
    pub fn hint(mut self, text: impl Into<String>) -> Self {
        self.hint = text.into();
        self
    }
    /// Attributes for the page's script to handle a click.
    #[must_use]
    pub fn on_click(mut self, attrs: impl Into<String>) -> Self {
        self.click = attrs.into();
        self
    }
}

impl Default for FileDropZone {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for FileDropZone {
    fn html(&self, cx: &Cx) -> String {
        let hint = if self.hint.is_empty() {
            String::new()
        } else {
            format!(
                "<span class=\"dodai-muted dodai-sm\">{}</span>",
                html::esc(&self.hint)
            )
        };
        format!(
            "<div class=\"dodai-dropzone\" role=\"button\" tabindex=\"0\" {}>{}<strong>{}</strong>{hint}</div>",
            self.click,
            html::icon(cx, IconId::Upload, 28, false),
            html::esc(&self.title)
        )
    }
}

/// A table with a filter, selectable rows and a scrolling body.
#[derive(Clone)]
pub struct DataTable {
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    filter: String,
    selectable: bool,
    selected: Vec<usize>,
    height: Option<u32>,
    change: ItemAttrs,
}

impl DataTable {
    /// With these column headers.
    pub fn new<I: Into<String>>(columns: impl IntoIterator<Item = I>) -> Self {
        Self {
            columns: columns.into_iter().map(Into::into).collect(),
            rows: Vec::new(),
            filter: String::new(),
            selectable: true,
            selected: Vec::new(),
            height: None,
            change: Rc::new(|_| String::new()),
        }
    }
    /// The rows.
    #[must_use]
    pub fn rows<I: Into<String>>(mut self, rows: impl IntoIterator<Item = Vec<I>>) -> Self {
        self.rows = rows
            .into_iter()
            .map(|r| r.into_iter().map(Into::into).collect())
            .collect();
        self
    }
    /// Show only rows containing this text.
    #[must_use]
    pub fn filter(mut self, text: impl Into<String>) -> Self {
        self.filter = text.into();
        self
    }
    /// Checkbox column (default on).
    #[must_use]
    pub fn selectable(mut self, on: bool) -> Self {
        self.selectable = on;
        self
    }
    /// Indices of the checked rows in the original order.
    #[must_use]
    pub fn selected(mut self, rows: impl IntoIterator<Item = usize>) -> Self {
        self.selected = rows.into_iter().collect();
        self
    }
    /// Body viewport height in px.
    #[must_use]
    pub fn height(mut self, px: u32) -> Self {
        self.height = Some(px);
        self
    }
    /// Attributes of the checkbox of row `i` (original index).
    #[must_use]
    pub fn on_change(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.change = Rc::new(attrs);
        self
    }
}

impl Render for DataTable {
    fn html(&self, _: &Cx) -> String {
        let needle = self.filter.to_lowercase();
        let shown: Vec<(usize, &Vec<String>)> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                needle.is_empty() || r.iter().any(|c| c.to_lowercase().contains(&needle))
            })
            .collect();
        let all = !shown.is_empty() && shown.iter().all(|(i, _)| self.selected.contains(i));
        let mut o = String::from("<table class=\"dodai-table\"><thead><tr>");
        if self.selectable {
            o.push_str(&format!(
                "<th><input type=\"checkbox\" aria-label=\"Select all\"{}></th>",
                if all { " checked" } else { "" }
            ));
        }
        for c in &self.columns {
            o.push_str(&format!("<th>{}</th>", html::esc(c)));
        }
        o.push_str("</tr></thead><tbody>");
        for (i, r) in shown {
            let on = self.selected.contains(&i);
            o.push_str(&format!(
                "<tr{}>",
                if on { " aria-selected=\"true\"" } else { "" }
            ));
            if self.selectable {
                o.push_str(&format!(
                    "<td><input type=\"checkbox\"{} {}></td>",
                    if on { " checked" } else { "" },
                    (self.change)(i)
                ));
            }
            for c in r {
                o.push_str(&format!("<td>{}</td>", html::esc(c)));
            }
            o.push_str("</tr>");
        }
        o.push_str("</tbody></table>");
        match self.height {
            Some(h) => format!("<div style=\"max-height:{h}px;overflow:auto\">{o}</div>"),
            None => o,
        }
    }
}

/// A grid of colour swatches.
#[derive(Clone)]
pub struct ColorPicker {
    colors: Vec<dodai_core::Color>,
    selected: Option<usize>,
    columns: usize,
    select: ItemAttrs,
}

impl ColorPicker {
    /// Offering these colours.
    pub fn new(colors: impl IntoIterator<Item = dodai_core::Color>) -> Self {
        Self {
            colors: colors.into_iter().collect(),
            selected: None,
            columns: 6,
            select: Rc::new(|_| String::new()),
        }
    }
    /// The selected swatch.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = Some(i);
        self
    }
    /// Number of columns.
    #[must_use]
    pub fn columns(mut self, n: usize) -> Self {
        self.columns = n.max(1);
        self
    }
    /// Attributes of swatch `i`.
    #[must_use]
    pub fn on_select(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.select = Rc::new(attrs);
        self
    }
}

impl Render for ColorPicker {
    fn html(&self, _: &Cx) -> String {
        let cells: String = self
            .colors
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let cur = if self.selected == Some(i) { " aria-pressed=\"true\"" } else { " aria-pressed=\"false\"" };
                format!(
                    "<button class=\"dodai-swatch\" style=\"background:{}\" aria-label=\"{}\"{cur} {}></button>",
                    c.to_css(),
                    c.to_hex(),
                    (self.select)(i)
                )
            })
            .collect();
        format!("<div class=\"dodai-colorpicker\" style=\"grid-template-columns:repeat({},1fr)\">{cells}</div>", self.columns)
    }
}

/// One entry of a [`CommandPalette`].
#[derive(Clone, Debug)]
pub struct Command {
    label: String,
    hint: Option<String>,
}

impl Command {
    /// With this label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            hint: None,
        }
    }
    /// Secondary hint text (a shortcut).
    #[must_use]
    pub fn hint(mut self, text: impl Into<String>) -> Self {
        self.hint = Some(text.into());
        self
    }
}

/// A searchable list of commands in a dialog.
#[derive(Clone)]
pub struct CommandPalette {
    input: String,
    commands: Vec<Command>,
    max_rows: Option<u32>,
    run: ItemAttrs,
    dismiss: String,
}

impl CommandPalette {
    /// With this text in the input.
    pub fn new(input: impl Into<String>) -> Self {
        Self {
            input: input.into(),
            commands: Vec::new(),
            max_rows: None,
            run: Rc::new(|_| String::new()),
            dismiss: String::new(),
        }
    }
    /// The commands to offer.
    #[must_use]
    pub fn commands(mut self, commands: impl IntoIterator<Item = Command>) -> Self {
        self.commands = commands.into_iter().collect();
        self
    }
    /// Most rows shown before scrolling.
    #[must_use]
    pub fn max_rows(mut self, n: u32) -> Self {
        self.max_rows = Some(n);
        self
    }
    /// Attributes of command `i` (original index).
    #[must_use]
    pub fn on_run(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.run = Rc::new(attrs);
        self
    }
    /// Attributes of the scrim that dismisses it.
    #[must_use]
    pub fn on_dismiss(mut self, attrs: impl Into<String>) -> Self {
        self.dismiss = attrs.into();
        self
    }
}

impl Render for CommandPalette {
    fn html(&self, cx: &Cx) -> String {
        let needle = self.input.to_lowercase();
        let rows: String = self
            .commands
            .iter()
            .enumerate()
            .filter(|(_, c)| c.label.to_lowercase().contains(&needle))
            .map(|(i, c)| {
                let hint = c.hint.as_ref().map_or(String::new(), |h| {
                    format!(
                        "<span class=\"dodai-muted dodai-sm\">{}</span>",
                        html::esc(h)
                    )
                });
                html::kit_box(
                    cx,
                    Kit::Row { selected: false },
                    "justify-content:space-between",
                    &Surface::default(),
                    true,
                    &(self.run)(i),
                    &format!("<span>{}</span>{hint}", html::esc(&c.label)),
                )
            })
            .collect();
        let cap = self.max_rows.map_or(String::new(), |n| {
            format!("max-height:{}em;overflow-y:auto;", n * 3)
        });
        format!(
            "<div class=\"dodai-scrim\" {}><div class=\"dodai-palette\" role=\"dialog\" onclick=\"event.stopPropagation()\"><input class=\"dodai-input\" value=\"{}\" autofocus><div style=\"{cap}\">{rows}</div></div></div>",
            self.dismiss,
            html::esc(&self.input)
        )
    }
}

/// A dialog that fills the screen, with a close button, title and action.
#[derive(Clone)]
pub struct FullScreenDialog {
    title: String,
    action: Option<String>,
    action_attrs: String,
    dismiss: String,
    children: Vec<String>,
}

impl FullScreenDialog {
    /// With this title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            action: None,
            action_attrs: String::new(),
            dismiss: String::new(),
            children: Vec::new(),
        }
    }
    /// Label of the header action button (e.g. "Save").
    #[must_use]
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.action = Some(label.into());
        self
    }
    /// Attributes of the header action button.
    #[must_use]
    pub fn on_action(mut self, attrs: impl Into<String>) -> Self {
        self.action_attrs = attrs.into();
        self
    }
    /// Attributes of the close button.
    #[must_use]
    pub fn on_dismiss(mut self, attrs: impl Into<String>) -> Self {
        self.dismiss = attrs.into();
        self
    }
    /// Add content, already rendered.
    #[must_use]
    pub fn child(mut self, markup: impl Into<String>) -> Self {
        self.children.push(markup.into());
        self
    }
}

impl Render for FullScreenDialog {
    fn html(&self, cx: &Cx) -> String {
        let close = IconButton::new(IconId::Close, "Close")
            .on_click(&self.dismiss)
            .html(cx);
        let act = self.action.as_ref().map_or(String::new(), |a| {
            Button::new(a).on_click(&self.action_attrs).html(cx)
        });
        format!(
            "<div class=\"dodai-fullscreen\" role=\"dialog\" aria-modal=\"true\"><header class=\"dodai-fullscreen__bar\">{close}<strong class=\"dodai-grow\">{}</strong>{act}</header><div class=\"dodai-fullscreen__body\">{}</div></div>",
            html::esc(&self.title),
            self.children.concat()
        )
    }
}

/// A centred dialog with an optional icon, a title and a footer of actions.
#[derive(Clone)]
pub struct DialogCard {
    title: String,
    icon: Option<IconId>,
    width: u32,
    actions: Vec<String>,
    dismiss: String,
    children: Vec<String>,
}

impl DialogCard {
    /// With this title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            width: 360,
            actions: Vec::new(),
            dismiss: String::new(),
            children: Vec::new(),
        }
    }
    /// An icon above a centred title.
    #[must_use]
    pub fn icon(mut self, icon: IconId) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Footer action markup (usually a `Button`); order is left to right.
    #[must_use]
    pub fn action(mut self, markup: impl Into<String>) -> Self {
        self.actions.push(markup.into());
        self
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, px: u32) -> Self {
        self.width = px;
        self
    }
    /// Attributes of the scrim that dismisses it.
    #[must_use]
    pub fn on_dismiss(mut self, attrs: impl Into<String>) -> Self {
        self.dismiss = attrs.into();
        self
    }
    /// Add content, already rendered.
    #[must_use]
    pub fn child(mut self, markup: impl Into<String>) -> Self {
        self.children.push(markup.into());
        self
    }
}

impl Render for DialogCard {
    fn html(&self, cx: &Cx) -> String {
        let (head, align) = match self.icon {
            Some(i) => (
                format!(
                    "<div class=\"dodai-dialogcard__icon\">{}</div>",
                    html::icon(cx, i, 24, false)
                ),
                "center",
            ),
            None => (String::new(), "left"),
        };
        let foot = if self.actions.is_empty() {
            String::new()
        } else {
            format!(
                "<footer class=\"dodai-dialogcard__foot\">{}</footer>",
                self.actions.concat()
            )
        };
        let card = format!(
            "<div class=\"dodai-dialogcard\" role=\"dialog\" aria-modal=\"true\" style=\"width:{}px\" onclick=\"event.stopPropagation()\">{head}<strong style=\"text-align:{align}\">{}</strong><div>{}</div>{foot}</div>",
            self.width,
            html::esc(&self.title),
            self.children.concat()
        );
        scrim(&card, &self.dismiss, true)
    }
}

/// A navigation drawer over a scrim.
#[derive(Clone, Default)]
pub struct ModalDrawer {
    items: Vec<NavigationItem>,
    dismiss: String,
}

impl ModalDrawer {
    /// An empty drawer.
    pub fn new() -> Self {
        Self::default()
    }
    /// The items.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = NavigationItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }
    /// Attributes of the scrim that dismisses it.
    #[must_use]
    pub fn on_dismiss(mut self, attrs: impl Into<String>) -> Self {
        self.dismiss = attrs.into();
        self
    }
}

impl Render for ModalDrawer {
    fn html(&self, cx: &Cx) -> String {
        let mut d = NavigationDrawer::new().modal(&self.dismiss);
        for it in &self.items {
            d = d.item(it.clone());
        }
        d.html(cx)
    }
}

/// A button that unfolds a stack of actions.
#[derive(Clone)]
pub struct FabMenu {
    icon: IconId,
    items: Vec<(IconId, String)>,
    open: bool,
    select: ItemAttrs,
    toggle: String,
}

impl FabMenu {
    /// Showing this icon on the main button.
    pub fn new(icon: IconId) -> Self {
        Self {
            icon,
            items: Vec::new(),
            open: false,
            select: Rc::new(|_| String::new()),
            toggle: String::new(),
        }
    }
    /// The actions, nearest to the button last.
    #[must_use]
    pub fn items<L: Into<String>>(mut self, items: impl IntoIterator<Item = (IconId, L)>) -> Self {
        self.items = items.into_iter().map(|(i, l)| (i, l.into())).collect();
        self
    }
    /// Show the stack.
    #[must_use]
    pub fn open(mut self) -> Self {
        self.open = true;
        self
    }
    /// Attributes of action `i`.
    #[must_use]
    pub fn on_select(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.select = Rc::new(attrs);
        self
    }
    /// Attributes of the main button.
    #[must_use]
    pub fn on_toggle(mut self, attrs: impl Into<String>) -> Self {
        self.toggle = attrs.into();
        self
    }
}

impl Render for FabMenu {
    fn html(&self, cx: &Cx) -> String {
        let stack: String = if self.open {
            self.items
                .iter()
                .enumerate()
                .map(|(i, (ic, l))| {
                    Fab::new(*ic)
                        .extended(l)
                        .on_click((self.select)(i))
                        .html(cx)
                })
                .collect()
        } else {
            String::new()
        };
        let main = Fab::new(if self.open { IconId::Close } else { self.icon })
            .on_click(format!("aria-expanded=\"{}\" {}", self.open, self.toggle))
            .html(cx);
        format!("<div class=\"dodai-fabmenu\">{stack}{main}</div>")
    }
}

/// A responsive grid of cells that span columns.
#[derive(Clone, Debug)]
pub struct PageGrid {
    columns: usize,
    width: Option<u32>,
    cells: Vec<(usize, String)>,
}

impl PageGrid {
    /// A grid of this many columns.
    pub fn new(columns: usize) -> Self {
        Self {
            columns: columns.max(1),
            width: None,
            cells: Vec::new(),
        }
    }
    /// The width the grid lays out in, instead of the container's.
    #[must_use]
    pub fn width(mut self, px: u32) -> Self {
        self.width = Some(px);
        self
    }
    /// A cell spanning `span` columns (clamped to the column count).
    #[must_use]
    pub fn cell(mut self, span: usize, markup: impl Into<String>) -> Self {
        self.cells
            .push((span.clamp(1, self.columns), markup.into()));
        self
    }
}

impl Render for PageGrid {
    fn html(&self, _: &Cx) -> String {
        let w = self
            .width
            .map_or(String::new(), |w| format!("width:{w}px;"));
        let cells: String = self
            .cells
            .iter()
            .map(|(n, m)| format!("<div style=\"grid-column:span {n}\">{m}</div>"))
            .collect();
        format!(
            "<div class=\"dodai-pagegrid\" style=\"{w}grid-template-columns:repeat({},minmax(0,1fr))\">{cells}</div>",
            self.columns
        )
    }
}

/// Full-height pages that snap into place as you scroll.
#[derive(Clone, Debug)]
pub struct SnapStack {
    pages: Vec<String>,
    selected: usize,
    height: u32,
    dots: bool,
}

impl SnapStack {
    /// An empty stack.
    pub fn new() -> Self {
        Self {
            pages: Vec::new(),
            selected: 0,
            height: 200,
            dots: true,
        }
    }
    /// Add an item.
    #[must_use]
    pub fn item(mut self, markup: impl Into<String>) -> Self {
        self.pages.push(markup.into());
        self
    }
    /// Add items.
    #[must_use]
    pub fn items<I: Into<String>>(mut self, markup: impl IntoIterator<Item = I>) -> Self {
        self.pages.extend(markup.into_iter().map(Into::into));
        self
    }
    /// The page marked as current.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }
    /// The height of one page, in px (default 200).
    #[must_use]
    pub fn height(mut self, px: u32) -> Self {
        self.height = px;
        self
    }
    /// Show the page dots (default on).
    #[must_use]
    pub fn dots(mut self, on: bool) -> Self {
        self.dots = on;
        self
    }
}

impl Default for SnapStack {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for SnapStack {
    fn html(&self, _: &Cx) -> String {
        let pages: String = self
            .pages
            .iter()
            .map(|p| format!("<div class=\"dodai-snap__page\">{p}</div>"))
            .collect();
        let dots = if self.dots {
            let d: String = (0..self.pages.len())
                .map(|i| {
                    format!(
                        "<i{}></i>",
                        if i == self.selected {
                            " aria-current=\"true\""
                        } else {
                            ""
                        }
                    )
                })
                .collect();
            format!("<div class=\"dodai-snap__dots\">{d}</div>")
        } else {
            String::new()
        };
        format!("<div class=\"dodai-snap\"><div class=\"dodai-snap__pages\" style=\"height:{}px\">{pages}</div>{dots}</div>", self.height)
    }
}

/// A tree whose leaf at a path is selected.
#[derive(Clone, Debug)]
pub struct TreeNavigation {
    items: Vec<html::TreeItem>,
}

impl TreeNavigation {
    /// With these top-level nodes.
    pub fn new(items: impl IntoIterator<Item = TreeItem>) -> Self {
        Self {
            items: items.into_iter().map(|i| i.0).collect(),
        }
    }
    /// The leaf selected, as indices from the top; its parents open.
    #[must_use]
    pub fn selected(mut self, path: &[usize]) -> Self {
        fn mark(items: &mut [html::TreeItem], path: &[usize]) {
            let Some((&i, rest)) = path.split_first() else {
                return;
            };
            if let Some(n) = items.get_mut(i) {
                if rest.is_empty() {
                    n.selected = true;
                } else {
                    n.open = true;
                    mark(&mut n.children, rest);
                }
            }
        }
        mark(&mut self.items, path);
        self
    }
}

impl Render for TreeNavigation {
    fn html(&self, cx: &Cx) -> String {
        html::tree(cx, &self.items)
    }
}

/// A month calendar over a time-of-day picker.
#[derive(Clone)]
pub struct DateTimePicker {
    year: i32,
    month: u32,
    selected: Option<u32>,
    time: (u32, u32),
    twelve_hour: bool,
    minute_step: u32,
    day: ItemAttrs,
}

impl DateTimePicker {
    /// Showing this month (1-12), at midnight.
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month,
            selected: None,
            time: (0, 0),
            twelve_hour: false,
            minute_step: 1,
            day: Rc::new(|_| String::new()),
        }
    }
    /// The selected day of the month.
    #[must_use]
    pub fn selected(mut self, day: u32) -> Self {
        self.selected = Some(day);
        self
    }
    /// The time of day.
    #[must_use]
    pub fn time(mut self, hour: u32, minute: u32) -> Self {
        self.time = (hour, minute);
        self
    }
    /// 12-hour display with AM/PM.
    #[must_use]
    pub fn twelve_hour(mut self) -> Self {
        self.twelve_hour = true;
        self
    }
    /// Minute step of the time stepper.
    #[must_use]
    pub fn minute_step(mut self, step: u32) -> Self {
        self.minute_step = step;
        self
    }
    /// Attributes of day `d` (1-based).
    #[must_use]
    pub fn on_date(mut self, attrs: impl Fn(usize) -> String + 'static) -> Self {
        self.day = Rc::new(attrs);
        self
    }
}

impl Render for DateTimePicker {
    fn html(&self, cx: &Cx) -> String {
        let mut d = DatePicker::new(self.year, self.month);
        if let Some(s) = self.selected {
            d = d.selected(s);
        }
        let day = self.day.clone();
        d = d.on_select(move |i| day(i));
        let mut t = TimePicker::new(self.time.0, self.time.1).minute_step(self.minute_step);
        if self.twelve_hour {
            t = t.twelve_hour();
        }
        format!(
            "<div class=\"dodai-datetime\">{}{}</div>",
            d.html(cx),
            t.html(cx)
        )
    }
}

/// One chart of the library's gallery (`dodai_charts::scene::GALLERY`), drawn as inline SVG in the
/// active design.
#[derive(Clone, Debug)]
pub struct Chart {
    name: String,
    family: Option<String>,
    time: f32,
}

impl Chart {
    /// The chart called `name` (for example `"Radar"`, `"Sankey"`).
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            family: None,
            time: 0.0,
        }
    }
    /// The gallery family, when the name is not unique (`"Line"` is also a sparkline).
    #[must_use]
    pub fn family(mut self, family: impl Into<String>) -> Self {
        self.family = Some(family.into());
        self
    }
    /// The animation time in seconds the chart is drawn at.
    #[must_use]
    pub fn time(mut self, seconds: f32) -> Self {
        self.time = seconds;
        self
    }
    /// The gallery entry, when there is one of this name.
    fn entry(&self) -> Option<&'static dodai_charts::scene::gallery::Entry> {
        dodai_charts::scene::gallery::GALLERY
            .iter()
            .find(|e| e.name == self.name && self.family.as_deref().is_none_or(|f| f == e.family))
    }
}

impl Render for Chart {
    fn html(&self, cx: &Cx) -> String {
        self.entry()
            .map(|e| html::plot(&(e.build)(cx.theme, self.time)))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dodai_core::{themes, Surface};

    fn page(f: impl Fn(&Cx) -> String) -> String {
        let t = themes::all().remove(0);
        f(&Cx {
            theme: &t,
            surface: Surface::INHERIT,
        })
    }

    #[test]
    fn a_tag_is_soft_until_solid() {
        assert!(page(|c| Tag::new("a").html(c)).contains("dodai-tag--soft"));
        assert!(!page(|c| Tag::new("a").solid().html(c)).contains("dodai-tag--soft"));
    }

    #[test]
    fn a_dot_badge_has_no_text_and_text_is_escaped() {
        let dot = page(|c| Badge::new("<3").dot().html(c));
        assert!(dot.contains("dodai-badge--dot") && !dot.contains("3"));
        assert!(page(|c| Badge::new("<3").html(c)).contains("&lt;3"));
    }

    #[test]
    fn an_avatar_carries_size_tone_status_and_solid() {
        let h = page(|c| {
            Avatar::new("AB")
                .size(56)
                .tone(Tone::Success)
                .status(Tone::Warning)
                .solid()
                .html(c)
        });
        assert!(h.contains("width:56px"));
        assert!(h.contains("dodai-avatar-wrap--success"));
        assert!(h.contains("dodai-avatar-wrap--solid"));
        assert!(h.contains("dodai-avatar__status--warning"));
    }

    #[test]
    fn divider_heading_and_skeleton_options_show_in_the_markup() {
        assert!(page(|c| Divider::new().vertical().html(c)).contains("dodai-divider--vertical"));
        assert!(page(|c| Heading::new("x").level(9).html(c)).starts_with("<h4>"));
        let s = page(|c| Skeleton::new().width(80).height(20).circle().html(c));
        assert!(s.contains("width:80px") && s.contains("height:20px") && s.contains("--circle"));
    }

    #[test]
    fn choices_carry_state_group_and_events() {
        let t = page(|c| {
            Toggle::new("On")
                .checked(true)
                .disabled()
                .on_change("data-a=x")
                .html(c)
        });
        assert!(t.contains(" checked") && t.contains(" disabled") && t.contains("data-a=x"));
        assert!(page(|c| Checkbox::new("c").indeterminate().html(c)).contains("--mixed"));
        assert!(page(|c| Radio::new("r").group("g").html(c)).contains("name=\"g\""));
    }

    #[test]
    fn breadcrumb_and_rating_render() {
        assert_eq!(
            page(|c| Breadcrumb::new(["a", "b"]).html(c))
                .matches("aria-current")
                .count(),
            2
        );
        assert_eq!(
            page(|c| Rating::new(3.0).max(4).html(c))
                .matches("<svg")
                .count(),
            4
        );
    }

    #[test]
    fn button_options_and_events_show_in_the_markup() {
        let b = page(|c| {
            Button::new("<Go>")
                .variant(ButtonVariant::Danger)
                .size(ControlSize::Small)
                .shimmer()
                .disabled()
                .on_click("data-a=go")
                .html(c)
        });
        assert!(b.contains("dodai-btn--danger") && b.contains("dodai-btn--sm"));
        assert!(b.contains("shimmer") && b.contains("disabled") && b.contains("data-a=go"));
        assert!(b.contains("&lt;Go&gt;"));
    }

    #[test]
    fn tabs_and_segmented_mark_the_selection_and_ask_for_attrs_per_item() {
        let t = page(|c| {
            Tabs::new(["a", "b", "c"])
                .selected(1)
                .disabled([2])
                .on_select(|i| format!("data-i={i}"))
                .html(c)
        });
        assert!(t.contains("data-i=0") && t.contains("data-i=2"));
        let seg = page(|c| {
            Segmented::new(["x", "y"])
                .selected(1)
                .on_select(|i| format!("data-s={i}"))
                .html(c)
        });
        assert!(seg.contains("data-s=1"));
    }

    #[test]
    fn fields_carry_value_placeholder_kind_and_disabled() {
        let i = page(|c| {
            TextInput::new()
                .value("v")
                .placeholder("p")
                .password()
                .disabled()
                .html(c)
        });
        assert!(
            i.contains("type=\"password\"") && i.contains("value=\"v\"") && i.contains("disabled")
        );
        assert!(page(|c| TextInput::new().multiline().html(c)).contains("<textarea"));
        let s = page(|c| Select::new(["a", "b"]).selected(1).disabled().html(c));
        assert!(
            s.contains("<select") && s.contains("disabled") && s.contains("value=\"1\" selected")
        );
        assert!(page(|c| Select::new(["a"]).placeholder("Pick").html(c)).contains("Pick"));
    }

    #[test]
    fn slider_progress_pagination_and_ring_render_their_options() {
        let s = page(|c| {
            Slider::new(0.5)
                .range(0.0, 10.0)
                .step(2.0)
                .ticks()
                .orientation(Orientation::Vertical)
                .length(120)
                .on_change("data-a=v")
                .html(c)
        });
        assert!(s.contains("max=\"10\"") && s.contains("step=\"2\"") && s.contains("data-a=v"));
        assert!(page(|c| ProgressBar::new(0.4).tone(Tone::Success).html(c)).contains("--success"));
        let p = page(|c| {
            Pagination::new(5)
                .page(2)
                .on_change(|i| format!("data-p={i}"))
                .html(c)
        });
        assert!(p.contains("data-p=0") && p.contains("data-p=4"));
        assert!(page(|c| CircularProgress::new().value(0.5).html(c)).contains("<svg"));
    }

    #[test]
    fn knob_range_slider_and_menu_render_their_options() {
        assert!(page(|c| Knob::new(5.0)
            .range(0.0, 10.0)
            .size(40.0)
            .disabled()
            .on_change("data-k=1")
            .html(c))
        .contains("data-k=1"));
        let r = page(|c| {
            RangeSlider::new(0.2, 0.8)
                .step(0.1)
                .on_change("data-lo=1", "data-hi=1")
                .html(c)
        });
        assert!(r.contains("data-lo=1") && r.contains("data-hi=1"));
        let m = page(|c| {
            Menu::new()
                .items([
                    MenuItem::new("Copy").shortcut("C"),
                    MenuItem::separator(),
                    MenuItem::new("Del").danger().disabled(),
                ])
                .on_select(|i| format!("data-m={i}"))
                .html(c)
        });
        assert!(m.contains("data-m=0") && m.contains("dodai-menu__sep") && m.contains("Del"));
    }

    #[test]
    fn icon_panel_and_stepper_render_their_options() {
        assert!(
            page(|c| Icon::new(IconId::Check).size(32).filled().html(c)).contains("width=\"32\"")
        );
        let p = page(|c| Panel::new().title("T").focused().child("<i>x</i>").html(c));
        assert!(
            p.contains("dodai-panel--focus")
                && p.contains("dodai-panel__title")
                && p.contains("<i>x</i>")
        );
        let st = page(|c| Stepper::new(["a", "b", "c"]).current(1).html(c));
        assert!(st.contains("dodai-steps"));
        let n = page(|c| {
            NumberStepper::new(0)
                .range(0, 5)
                .on_change("data-m=1", "data-p=1")
                .html(c)
        });
        assert!(n.contains("data-m=1") && n.contains("disabled"));
    }

    #[test]
    fn timeline_and_tree_render_nested_content() {
        let t = page(|c| {
            Timeline::new([TimelineEvent::new("Built")
                .time("now")
                .detail("ok")
                .tone(Tone::Success)])
            .html(c)
        });
        assert!(t.contains("Built") && t.contains("now") && t.contains("ok"));
        let tr = page(|c| {
            TreeView::new([TreeItem::new("src")
                .expanded()
                .children([TreeItem::new("main.rs").selected()])])
            .html(c)
        });
        assert!(tr.contains("src") && tr.contains("main.rs"));
    }

    #[test]
    fn message_components_render_their_text_and_options() {
        let a = page(|c| {
            Alert::new(Tone::Warning, "Heads up")
                .message("<b>")
                .banner()
                .html(c)
        });
        assert!(a.contains("Heads up") && a.contains("&lt;b&gt;") && a.contains("role=\"alert\""));
        let b = page(|c| {
            Banner::new(Tone::Info, "Hi")
                .action("Undo")
                .dismissible()
                .html(c)
        });
        assert!(b.contains("Undo") && b.contains("Dismiss"));
        assert!(!page(|c| Banner::new(Tone::Info, "Hi").html(c)).contains("Dismiss"));
        let s = page(|c| Snackbar::new("Saved").action("Undo").html(c));
        assert!(s.contains("Saved") && s.contains("Undo"));
    }

    #[test]
    fn card_kbd_chip_and_fab_render_their_options() {
        let c = page(|c| {
            Card::new(CardVariant::Outlined)
                .headline("H")
                .supporting("S")
                .width(240)
                .child("<p>x</p>")
                .html(c)
        });
        assert!(
            c.contains("width:240px") && c.contains("<strong>H</strong>") && c.contains("<p>x</p>")
        );
        assert!(page(|c| Kbd::new("<").html(c)).contains("&lt;"));
        let ch = page(|c| {
            Chip::new("Tag")
                .filter()
                .selected(true)
                .remove()
                .disabled()
                .on_click("data-c=1")
                .html(c)
        });
        assert!(
            ch.contains("Tag")
                && ch.contains("disabled")
                && ch.contains("data-c=1")
                && ch.matches("<svg").count() == 2
        );
        let f = page(|c| {
            Fab::new(IconId::Plus)
                .extended("New")
                .on_click("data-f=1")
                .html(c)
        });
        assert!(f.contains("New") && f.contains("data-f=1"));
    }

    #[test]
    fn navigation_components_render_items_and_selection() {
        let t = page(|c| {
            Toolbar::new()
                .floating()
                .vibrant()
                .action(IconId::Plus)
                .action(IconId::Close)
                .html(c)
        });
        assert!(t.contains("fit-content") && t.matches("<button").count() == 2);
        let items = || {
            NavigationItem::new("Home")
                .icon(IconId::Home)
                .badge("3")
                .selected(true)
                .on_click("data-n=1")
        };
        let b = page(|c| {
            NavigationBar::new()
                .item(items())
                .item(NavigationItem::new("Out"))
                .html(c)
        });
        assert!(
            b.contains("dodai-navbar")
                && b.contains("aria-current")
                && b.contains("data-n=1")
                && b.contains(">3<")
        );
        let r = page(|c| {
            NavigationRail::new()
                .header("<i>H</i>")
                .item(items())
                .html(c)
        });
        assert!(r.contains("dodai-rail") && r.contains("<i>H</i>"));
    }

    #[test]
    fn app_bar_search_and_accordion_render_their_options() {
        let a = page(|c| {
            TopAppBar::new("Inbox")
                .leading(IconId::Menu)
                .scrolled()
                .html(c)
        });
        assert!(a.contains("Inbox") && a.contains("--scrolled") && a.contains("<svg"));
        let s = page(|c| SearchBar::new().placeholder("Find").value("a\"b").html(c));
        assert!(s.contains("placeholder=\"Find\"") && s.contains("a&quot;b"));
        let acc = page(|c| {
            Accordion::new()
                .item("One", "1")
                .item("Two", "<2>")
                .expanded([1])
                .html(c)
        });
        assert!(
            acc.matches("<details").count() == 2
                && acc.matches("<details open").count() == 1
                && acc.contains("&lt;2&gt;")
        );
    }

    #[test]
    fn overlays_render_scrim_placement_and_content() {
        let d = page(|c| {
            Dialog::new()
                .child("<p>hi</p>")
                .on_dismiss("data-d=1")
                .html(c)
        });
        assert!(
            d.contains("dodai-scrim")
                && d.contains("data-d=1")
                && d.contains("<p>hi</p>")
                && d.contains("aria-modal")
        );
        let b = page(|c| BottomSheet::new().title("T").height(200).child("x").html(c));
        assert!(
            b.contains("height:200px")
                && b.contains("bottom:0")
                && b.contains("<strong>T</strong>")
        );
        let l = page(|c| SideSheet::new("S").edge(SheetEdge::Left).width(240).html(c));
        assert!(l.contains("left:0;width:240px") && l.contains("dodai-scrim"));
        assert!(page(|c| SideSheet::new("S").non_modal().html(c)).contains("dodai-scrim--clear"));
        let p = page(|c| {
            Popover::new("<b>go</b>", "body")
                .placement(PopoverPlacement::Above)
                .width(120)
                .html(c)
        });
        assert!(
            p.contains("bottom:100%")
                && p.contains("width:120px")
                && p.contains("<b>go</b>")
                && p.contains("dodai-kit--popup")
        );
        assert!(!page(|c| Popover::new("t", "body").bare().html(c)).contains("dodai-kit--popup"));
    }

    #[test]
    fn toast_and_text_render() {
        let t = page(|c| Toast::new(Tone::Success, "Done").html(c));
        assert!(t.contains("Done") && t.contains("role=\"status\""));
        assert!(page(|c| Text::new("a<b").muted().html(c)).contains("dodai-muted\">a&lt;b"));
    }

    #[test]
    fn list_table_and_code_render_their_options() {
        let l = page(|c| {
            List::new([
                ListItem::new("A")
                    .overline("o")
                    .supporting("s")
                    .trailing("t")
                    .icon(IconId::Home)
                    .selected(true),
                ListItem::new("B").disabled().on_click("data-b=1"),
            ])
            .html(c)
        });
        assert!(
            l.contains(">o<")
                && l.contains(">s<")
                && l.contains(">t<")
                && l.matches("<hr").count() == 1
                && l.contains("disabled data-b=1")
        );
        let t = page(|c| {
            Table::new(["N", "V"])
                .weights([1.0, 3.0])
                .rows([vec!["a<", "1"], vec!["b", "2"]])
                .selected(1)
                .sorted(0, true)
                .on_select(|i| format!("data-r={i}"))
                .on_sort(|i| format!("data-c={i}"))
                .html(c)
        });
        assert!(
            t.contains("width:25.0%")
                && t.contains("a&lt;")
                && t.contains("aria-selected")
                && t.contains("data-r=1")
                && t.contains("data-c=1")
                && t.contains("<svg")
        );
        let code = page(|c| {
            CodeBlock::new("a\n<b>")
                .language("rs")
                .line_numbers()
                .max_height(80)
                .html(c)
        });
        assert!(
            code.contains("max-height:80px")
                && code.contains("&lt;b&gt;")
                && code.contains(">2<")
                && code.contains("data-lang=\"rs\"")
        );
    }

    #[test]
    fn label_image_and_otp_render() {
        assert!(page(|c| Label::new("L&").html(c)).contains("L&amp;"));
        let i = page(|c| {
            Image::new("a.png?x=\"1")
                .size(10, 20)
                .fit(ImageFit::Contain)
                .caption("cap")
                .html(c)
        });
        assert!(
            i.contains("width:10px;height:20px")
                && i.contains("contain")
                && i.contains("cap")
                && i.contains("&quot;")
        );
        let o = page(|c| {
            OtpInput::new(4)
                .value("12")
                .masked()
                .alphanumeric()
                .disabled()
                .html(c)
        });
        assert!(
            o.matches("<input").count() == 4
                && o.contains("value=\"2\"")
                && o.contains("password")
                && o.contains("disabled")
        );
    }

    #[test]
    fn calendar_math_is_right() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(2025, 4), 30);
        // 1 Jan 2025 was a Wednesday, 1 Feb 2025 a Saturday, 1 Mar 2024 a Friday.
        assert_eq!(first_weekday(2025, 1), 2);
        assert_eq!(first_weekday(2025, 2), 5);
        assert_eq!(first_weekday(2024, 3), 4);
    }

    #[test]
    fn pickers_combobox_stat_and_link_render() {
        let d = page(|c| {
            DatePicker::new(2025, 2)
                .selected(14)
                .on_select(|d| format!("data-d={d}"))
                .html(c)
        });
        assert!(
            d.contains("February 2025")
                && d.matches("<button").count() == 28
                && d.contains("aria-current=\"date\"")
                && d.contains("data-d=28")
        );
        let t = page(|c| TimePicker::new(15, 5).twelve_hour().minute_step(5).html(c));
        assert!(
            t.contains("value=\"03\"")
                && t.contains("value=\"05\"")
                && t.contains("PM")
                && t.contains("step=\"5\"")
        );
        let cb = page(|c| {
            Combobox::new("ap")
                .options(["Apple", "Pear", "Grape"])
                .open()
                .on_select(|i| format!("data-o={i}"))
                .html(c)
        });
        assert!(
            cb.contains("Apple")
                && cb.contains("Grape")
                && !cb.contains("Pear")
                && cb.contains("data-o=2")
        );
        assert!(!page(|c| Combobox::new("").options(["x"]).html(c)).contains("listbox"));
        assert!(page(|c| Stat::new("9", "L").html(c)).contains("<strong>9</strong>"));
        assert!(page(|c| Link::new("a", "/b?x=\"").html(c)).contains("&quot;"));
    }

    #[test]
    fn buttons_badge_and_field_render_their_options() {
        let b = page(|c| {
            IconButton::new(IconId::Plus, "Add")
                .square()
                .selected(true)
                .disabled()
                .on_click("data-i=1")
                .html(c)
        });
        assert!(
            b.contains("aria-label=\"Add\"")
                && b.contains("aria-pressed=\"true\"")
                && b.contains("data-i=1")
                && b.contains("disabled")
        );
        assert!(page(|c| IconBadge::new(IconId::Bell)
            .count(120, Tone::Danger)
            .html(c))
        .contains("99+"));
        let sp = page(|c| {
            SplitButton::new("Save")
                .open()
                .on_click("data-a=1")
                .on_toggle("data-t=1")
                .html(c)
        });
        assert!(
            sp.contains("dodai-split")
                && sp.contains("data-a=1")
                && sp.contains("data-t=1")
                && sp.matches("<button").count() == 2
        );
        let f = page(|c| {
            FormField::new("Name", "<input>")
                .required()
                .help("hint")
                .error("bad<")
                .html(c)
        });
        assert!(
            f.contains("dodai-required")
                && f.contains("bad&lt;")
                && !f.contains("hint")
                && f.contains("<input>")
        );
        assert!(page(|c| FormField::new("N", "").help("hint").html(c)).contains("hint"));
    }

    #[test]
    fn menus_cards_and_bars_render() {
        let menu = || {
            Menu::new()
                .items(["A", "B"])
                .on_select(|i| format!("data-m={i}"))
        };
        let d = page(|c| DropdownMenu::new("Open", menu()).width(160).html(c));
        assert!(
            d.contains("Open")
                && d.contains("data-m=1")
                && d.contains("width:160px")
                && d.contains("<details")
        );
        let cm = page(|c| ContextMenu::new(menu()).width(100).html(c));
        assert!(cm.contains("dodai-contextmenu") && cm.contains("width:100px"));
        let h = page(|c| {
            HoverCard::new("t", "c")
                .placement(PopoverPlacement::Right)
                .html(c)
        });
        assert!(h.contains("dodai-popover--hover") && h.contains("left:100%"));
        let bb = page(|c| {
            BottomAppBar::new()
                .action(IconId::Home)
                .trailing("<i>F</i>")
                .html(c)
        });
        assert!(bb.contains("dodai-bottombar") && bb.contains("<i>F</i>"));
        assert!(page(|c| IndeterminateBar.html(c)).contains("dodai-indeterminate"));
        assert!(page(|c| LoadingIndicator::new().size(24).html(c)).contains("24"));
        let sa = page(|c| {
            ScrollArea::new()
                .height(50)
                .max_height(80)
                .horizontal()
                .child("x")
                .html(c)
        });
        assert!(
            sa.contains("height:50px")
                && sa.contains("max-height:80px")
                && sa.contains("overflow-x:auto")
        );
    }

    #[test]
    fn drawer_split_search_carousel_and_countup_render() {
        let d = page(|c| {
            NavigationDrawer::new()
                .headline("Mail")
                .item(NavigationItem::new("Inbox").selected(true))
                .divider()
                .item(NavigationItem::new("Sent"))
                .width(280)
                .modal("data-x=1")
                .html(c)
        });
        assert!(
            d.contains("dodai-scrim--start")
                && d.contains("data-x=1")
                && d.contains("width:280px")
                && d.contains("Mail")
                && d.contains("<hr")
        );
        assert!(d.find("Inbox") < d.find("<hr") && d.find("<hr") < d.find("Sent"));
        assert!(!page(|c| NavigationDrawer::new().html(c)).contains("scrim"));
        let sp = page(|c| {
            SplitPane::new(0.3)
                .height(100)
                .first("A")
                .second("B")
                .html(c)
        });
        assert!(
            sp.contains("flex:0.3000") && sp.contains("flex:0.7000") && sp.contains("height:100px")
        );
        assert!(page(|c| SplitPane::new(5.0).html(c)).contains("flex:0.9500"));
        let sv = page(|c| {
            SearchView::new("ap")
                .items(["old", "Apple", "Pear"])
                .recent(1)
                .open()
                .max_rows(2)
                .on_select(|i| format!("data-s={i}"))
                .html(c)
        });
        assert!(
            sv.contains("old")
                && sv.contains("Apple")
                && !sv.contains("Pear")
                && sv.contains("data-s=1")
                && sv.contains("max-height:6em")
        );
        assert!(!page(|c| SearchView::new("").items(["x"]).html(c)).contains("dodai-searchview"));
        let ca = page(|c| {
            Carousel::new()
                .item("a")
                .item("b")
                .selected(1)
                .item_width(90)
                .disabled()
                .html(c)
        });
        assert!(
            ca.matches("dodai-carousel__item").count() == 2
                && ca.contains("aria-disabled")
                && ca.contains("width:90px")
        );
        assert!(page(|c| CountUp::new(3.14001)
            .prefix("$")
            .suffix("k")
            .decimals(2)
            .html(c))
        .contains("$3.14k"));
    }

    #[test]
    fn effect_layers_are_decorative() {
        for h in [
            page(|c| Scanlines.html(c)),
            page(|c| GlowLayer.html(c)),
            page(|c| FrostLayer.html(c)),
        ] {
            assert!(h.contains("aria-hidden=\"true\"") && h.contains("dodai-"));
        }
    }

    #[test]
    fn markdown_renders_every_block() {
        let src = "# T\n\nHi **b** & `c`\n\n- a\n  - b\n\n> q\n\n| H | I |\n|:-:|--:|\n| 1 | 2 |\n\n---\n\n```rs\nlet x = 1 < 2;\n```\n";
        let h = page(|c| Markdown::new(src).html(c));
        for want in [
            "<h1>T</h1>",
            "<strong>b</strong>",
            "&amp;",
            "dodai-kbd",
            "dodai-md-list",
            "padding-left:2em",
            "<blockquote>q",
            "text-align:center",
            "text-align:right",
            "<hr",
            "&lt; <span",
        ] {
            assert!(h.contains(want), "missing {want} in {h}");
        }
    }

    #[test]
    fn clock_timer_stopwatch_and_tempo_render() {
        use dodai_core::clock_math::ClockFace;
        let a = page(|c| {
            Clock::new()
                .face(ClockFace::Analog)
                .size(100)
                .at(c, 3.0 * 3600.0)
        });
        assert!(
            a.contains("width:100px")
                && a.contains("rotate(90.0deg)")
                && a.contains("03:00:00")
                && a.contains("dodai-clock__hand--sec")
        );
        let a = page(|c| {
            Clock::new()
                .face(ClockFace::Analog)
                .seconds(false)
                .digital(false)
                .at(c, 0.0)
        });
        assert!(!a.contains("--sec") && !a.contains("dodai-clock__text"));
        assert!(page(|c| Clock::new().face(ClockFace::Digital).at(c, 61.0)).contains("00:01:01"));
        assert!(page(|c| Clock::new().html(c)).contains("dodai-clock"));
        let t = page(|c| Timer::minutes(2).remaining_ms(30_000).html(c));
        assert!(t.contains("00:30") && t.contains("value=\"75.0\""));
        let s = page(|c| {
            Stopwatch::new()
                .elapsed_ms(61_230)
                .laps([1000, 3000, 6000])
                .max_laps(2)
                .html(c)
        });
        assert!(
            s.contains("01:01.23")
                && s.contains("Lap 3")
                && s.contains("Lap 2")
                && !s.contains("Lap 1")
        );
        let tt = page(|c| TapTempo::new(120.0).beats(3).html(c));
        assert!(tt.contains("120") && tt.matches("dodai-tempo__light").count() == 3);
    }

    #[test]
    fn form_fields_render() {
        let d = page(|c| {
            DateInput::new()
                .value(2025, 3, 9)
                .disabled()
                .on_change("data-c=1")
                .html(c)
        });
        assert!(
            d.contains("type=\"date\"")
                && d.contains("2025-03-09")
                && d.contains("disabled")
                && d.contains("data-c=1")
        );
        assert!(!page(|c| DateInput::new().html(c)).contains("value="));
        let t = page(|c| TimeInput::new().value(7, 5).html(c));
        assert!(t.contains("type=\"time\"") && t.contains("07:05"));
        let tf = page(|c| {
            TagField::new(["a<", "b"])
                .trailing("<input>")
                .on_remove(|i| format!("data-r={i}"))
                .html(c)
        });
        assert!(
            tf.contains("a&lt;")
                && tf.contains("data-r=1")
                && tf.contains("<input>")
                && tf.contains("Remove b")
        );
        let z = page(|c| {
            FileDropZone::new()
                .title("Up")
                .hint("png")
                .on_click("data-z=1")
                .html(c)
        });
        assert!(z.contains("Up") && z.contains("png") && z.contains("data-z=1"));
    }

    #[test]
    fn data_table_filters_selects_and_scrolls() {
        let rows = || vec![vec!["Ann", "x"], vec!["Bob", "y"], vec!["Cy", "z"]];
        let h = page(|c| {
            DataTable::new(["N", "V"])
                .rows(rows())
                .filter("b")
                .selected([1])
                .height(90)
                .on_change(|i| format!("data-i={i}"))
                .html(c)
        });
        assert!(
            h.contains("Bob")
                && !h.contains("Ann")
                && h.contains("data-i=1")
                && h.contains("max-height:90px")
                && h.contains("aria-selected")
        );
        assert!(h.contains("Select all\" checked"));
        let n = page(|c| {
            DataTable::new(["N"])
                .rows([vec!["a"]])
                .selectable(false)
                .html(c)
        });
        assert!(!n.contains("checkbox"));
    }

    #[test]
    fn color_picker_and_palette_render() {
        use dodai_core::Color;
        let cp = page(|c| {
            ColorPicker::new([Color::hex(0xff0000), Color::hex(0x0000ff)])
                .selected(1)
                .columns(2)
                .on_select(|i| format!("data-c={i}"))
                .html(c)
        });
        assert!(
            cp.contains("#ff0000")
                && cp.contains("repeat(2,1fr)")
                && cp.contains("data-c=1")
                && cp.matches("aria-pressed=\"true\"").count() == 1
        );
        let pal = page(|c| {
            CommandPalette::new("sa")
                .commands([Command::new("Open"), Command::new("Save").hint("Ctrl+S")])
                .max_rows(4)
                .on_run(|i| format!("data-run={i}"))
                .on_dismiss("data-x=1")
                .html(c)
        });
        assert!(
            pal.contains("Save")
                && pal.contains("Ctrl+S")
                && !pal.contains(">Open<")
                && pal.contains("data-run=1")
                && pal.contains("data-x=1")
                && pal.contains("max-height:12em")
        );
    }

    #[test]
    fn overlays_render() {
        let f = page(|c| {
            FullScreenDialog::new("T<")
                .action("Save")
                .on_action("data-a=1")
                .on_dismiss("data-d=1")
                .child("body")
                .html(c)
        });
        assert!(
            f.contains("T&lt;")
                && f.contains("Save")
                && f.contains("data-a=1")
                && f.contains("data-d=1")
                && f.contains("body")
                && f.contains("aria-modal")
        );
        assert!(!page(|c| FullScreenDialog::new("x").html(c)).contains("dodai-btn--primary"));
        let d = page(|c| {
            DialogCard::new("Sure?")
                .icon(IconId::Info)
                .width(300)
                .action("<b>OK</b>")
                .child("txt")
                .on_dismiss("data-x=1")
                .html(c)
        });
        assert!(
            d.contains("width:300px")
                && d.contains("<b>OK</b>")
                && d.contains("center")
                && d.contains("data-x=1")
                && d.contains("dodai-scrim")
        );
        assert!(!page(|c| DialogCard::new("x").html(c)).contains("<footer"));
        let m = page(|c| {
            ModalDrawer::new()
                .items([NavigationItem::new("A"), NavigationItem::new("B")])
                .on_dismiss("data-m=1")
                .html(c)
        });
        assert!(
            m.contains("data-m=1")
                && m.contains(">A<")
                && m.contains(">B<")
                && m.contains("dodai-scrim--start")
        );
        let fm = || {
            FabMenu::new(IconId::Plus)
                .items([(IconId::Home, "Home"), (IconId::Search, "Find")])
                .on_select(|i| format!("data-f={i}"))
                .on_toggle("data-t=1")
        };
        let shut = page(|c| fm().html(c));
        assert!(
            !shut.contains("Home")
                && shut.contains("data-t=1")
                && shut.contains("aria-expanded=\"false\"")
        );
        let open = page(|c| fm().open().html(c));
        assert!(
            open.contains("Home")
                && open.contains("data-f=1")
                && open.contains("aria-expanded=\"true\"")
        );
    }

    #[test]
    fn layout_helpers_render() {
        let g = page(|c| {
            PageGrid::new(3)
                .width(600)
                .cell(9, "a")
                .cell(1, "b")
                .html(c)
        });
        assert!(
            g.contains("repeat(3,")
                && g.contains("width:600px")
                && g.contains("span 3")
                && g.contains("span 1")
        );
        let s = page(|c| {
            SnapStack::new()
                .items(["a", "b", "c"])
                .selected(1)
                .height(80)
                .html(c)
        });
        assert!(
            s.contains("height:80px")
                && s.matches("class=\"dodai-snap__page\"").count() == 3
                && s.matches("aria-current").count() == 1
        );
        assert!(
            !page(|c| SnapStack::new().item("a").dots(false).html(c)).contains("dodai-snap__dots")
        );
        let plain = page(|c| {
            TreeNavigation::new([
                TreeItem::new("A").children([TreeItem::new("x"), TreeItem::new("y")])
            ])
            .html(c)
        });
        let picked = page(|c| {
            TreeNavigation::new([
                TreeItem::new("A").children([TreeItem::new("x"), TreeItem::new("y")])
            ])
            .selected(&[0, 1])
            .html(c)
        });
        assert_ne!(plain, picked);
        assert!(picked.contains(">y<"));
    }

    #[test]
    fn date_time_picker_joins_both() {
        let h = page(|c| {
            DateTimePicker::new(2024, 2)
                .selected(29)
                .time(15, 30)
                .twelve_hour()
                .on_date(|d| format!("data-d={d}"))
                .html(c)
        });
        assert!(h.contains("data-d=29") && h.contains("PM") && h.contains("dodai-datetime"));
    }

    #[test]
    fn code_block_colours_tokens() {
        let h = page(|c| {
            CodeBlock::new("let x = \"a<\"; // hi")
                .language("rust")
                .html(c)
        });
        assert!(h.matches("<span style=\"color:").count() >= 3 && h.contains("a&lt;"));
        let plain = page(|c| CodeBlock::new("let x").html(c));
        assert!(!plain.contains("<span style=\"color:"));
    }

    #[test]
    fn chart_draws_a_gallery_entry_as_svg() {
        let t = dodai_core::themes::all().remove(0);
        let cx = Cx {
            theme: &t,
            surface: Surface::INHERIT,
        };
        let svg = Chart::new("Radar").html(&cx);
        assert!(svg.starts_with("<svg") && svg.contains("<polygon"));
        assert!(Chart::new("Line")
            .family("Sparkline")
            .time(2.0)
            .html(&cx)
            .contains("<polyline"));
        assert_eq!(Chart::new("No such chart").html(&cx), "");
    }

    #[test]
    fn sparkline_options_change_the_markup() {
        let t = dodai_core::themes::all().remove(0);
        let cx = Cx {
            theme: &t,
            surface: Surface::INHERIT,
        };
        let base = Sparkline::new([1.0, 3.0, 2.0, 5.0]).html(&cx);
        assert!(base.contains("dodai-spark-area") && !base.contains("dodai-spark-guide"));
        let s = Sparkline::new([1.0, 3.0, 2.0, 5.0])
            .area(false)
            .guide(dodai_core::math::SparkGuide::Mean)
            .fluid(true)
            .glow(4.0)
            .smooth(3)
            .color(dodai_core::Color::hex(0xff0000))
            .hover_id("a")
            .html(&cx);
        assert!(!s.contains("dodai-spark-area") && s.contains("dodai-spark-guide"));
        assert!(
            s.contains("width:100%") && s.contains("drop-shadow") && s.contains("rgb(255")
                || s.contains("#ff0000")
        );
        assert!(s.contains("data-hover-id=\"a\""));
        assert!(s.len() > base.len());
        assert_eq!(
            Sparkline::new([1.0, 3.0, 2.0])
                .all_points(true)
                .html(&cx)
                .matches("dodai-spark-tip")
                .count(),
            3
        );
    }

    #[test]
    fn pie_options_change_the_markup() {
        let t = dodai_core::themes::all().remove(0);
        let cx = Cx {
            theme: &t,
            surface: Surface::INHERIT,
        };
        let p = || PieChart::new([("a", 1.0), ("b", 2.0)]);
        let plain = p().html(&cx);
        assert!(!plain.contains("dodai-pie-center") && !plain.contains("stroke-width"));
        let s = p()
            .gap(3.0)
            .explode(5.0)
            .center("42\nsales")
            .colors([dodai_core::Color::hex(0x00ff00)])
            .html(&cx);
        assert!(
            s.contains("stroke-width=\"3\"")
                && s.contains("translate(")
                && s.contains("<small>sales</small>")
        );
        assert!(s.contains("<b>42</b>"));
        let half = p().style(dodai_core::math::PieStyle::Rose).html(&cx);
        assert_ne!(half, plain);
    }

    #[test]
    fn kpi_tile_uses_its_formatter() {
        let t = dodai_core::themes::all().remove(0);
        let cx = Cx {
            theme: &t,
            surface: Surface::INHERIT,
        };
        assert!(KpiTile::new("Rev", 4.0)
            .format(|v| format!("${v}k"))
            .html(&cx)
            .contains("$4k"));
    }
}
