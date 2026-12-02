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
use dodai_core::Tone;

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
}
