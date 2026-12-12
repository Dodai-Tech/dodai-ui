//! Server-side HTML for the `.dodai-*` components: plain functions that return markup, for pages
//! built without a UI framework (see the `topcoat_showcase` example).
//!
//! Every function takes a [`Cx`] (the theme and the app-wide surface) where the look depends
//! on the design, and returns a `String` to put inside a page that carries the stylesheet of
//! [`multi_theme_stylesheet`](crate::multi_theme_stylesheet). Text is escaped by the functions
//! that take it; markup arguments (`inner`) are inserted as they are. A pressable element takes
//! `attrs`, a raw attribute string: the page's script decides what they mean (the example uses
//! `data-on` and `data-a`).

use dodai_core::{
    arc_points, busy, knob_angle,
    orientation::{place, AxisId, AxisTone, Basis, GizmoLayout},
    ButtonCrop, ButtonVariant, CardVariant, ControlSize, CropEdge, Kit, KnobGeometry, Palette,
    ResolvedSurface, SpinnerStyle, StepState, Surface, SurfaceClass, Theme, Tone,
};
use dodai_icons::IconId;

/// What the components read: the theme they draw in and the app-wide surface.
#[derive(Clone, Copy)]
pub struct Cx<'a> {
    /// The theme in use.
    pub theme: &'a Theme,
    /// The app-wide surface ([`Surface::INHERIT`]: the design's own glass; Dodai is
    /// frosted, the others not). A [`ResolvedSurface`] converts into a custom [`Surface`].
    pub surface: Surface,
}

impl Cx<'_> {
    /// The surface in use: the app's, or the design's own glass.
    pub fn resolved_surface(&self) -> ResolvedSurface {
        self.theme.resolve_surface(&self.surface)
    }
}

/// `s` as HTML text or attribute value.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            _ => o.push(c),
        }
    }
    o
}

/// The `dodai-glass` inline style of a `class` surface under the mix with the component's own
/// `over`; `None` when the fill stays as designed.
pub fn glass(cx: &Cx, class: Option<SurfaceClass>, over: &Surface) -> Option<String> {
    if !over.is_set() && class.is_none() {
        return None;
    }
    let s = crate::glass_style(
        cx.theme,
        class.unwrap_or(SurfaceClass::Button),
        over,
        if class.is_some() {
            cx.resolved_surface()
        } else {
            ResolvedSurface::NONE
        },
    );
    (!s.is_empty()).then_some(s)
}

/// An icon as inline SVG in the current colour.
pub fn icon(cx: &Cx, id: IconId, size: u32, filled: bool) -> String {
    match dodai_icons::glyph_for_theme(id, cx.theme, filled) {
        Some(g) => format!(
            "<span class=\"dodai-icon\" style=\"display:inline-flex;line-height:0\">{}</span>",
            g.svg(size, "currentColor")
        ),
        None => String::new(),
    }
}

/// The classes of a button.
pub fn button_classes(
    variant: ButtonVariant,
    size: Option<ControlSize>,
    square: bool,
    icon_only: bool,
) -> String {
    let mut c = String::from(match variant {
        ButtonVariant::Primary => "dodai-btn dodai-btn--primary",
        ButtonVariant::Secondary => "dodai-btn dodai-btn--secondary",
        ButtonVariant::Outline => "dodai-btn dodai-btn--outline",
        ButtonVariant::OutlineSecondary => "dodai-btn dodai-btn--outline-secondary",
        ButtonVariant::Danger => "dodai-btn dodai-btn--danger",
        ButtonVariant::Ghost => "dodai-btn dodai-btn--ghost",
        ButtonVariant::Scrim => "dodai-btn dodai-btn--scrim",
    });
    if let Some(z) = size {
        c.push_str(match z {
            ControlSize::XSmall => " dodai-btn--xs",
            ControlSize::Small => " dodai-btn--sm",
            ControlSize::Medium => " dodai-btn--md",
            ControlSize::Large => " dodai-btn--lg",
            ControlSize::XLarge => " dodai-btn--xl",
        });
    }
    if square {
        c.push_str(" dodai-btn--square");
    }
    if icon_only {
        c.push_str(" dodai-btn--icon");
    }
    c
}

/// How a button looks and behaves.
#[derive(Clone, Copy, Default)]
pub struct Btn {
    /// Fill and border.
    pub variant: Option<ButtonVariant>,
    /// Height class.
    pub size: Option<ControlSize>,
    /// Square corners.
    pub square: bool,
    /// Only an icon inside.
    pub icon_only: bool,
    /// Shows a spinner and does not react.
    pub loading: bool,
    /// Does not react.
    pub disabled: bool,
    /// A sheen runs over it.
    pub shimmer: bool,
    /// One end cut off, by the design's crop.
    pub crop: Option<ButtonCrop>,
    /// No border or hard shadow, whatever the variant gives.
    pub flat: bool,
}

/// A button (`inner` is its content markup).
pub fn button(cx: &Cx, b: &Btn, over: &Surface, attrs: &str, inner: &str) -> String {
    let mut class = button_classes(
        b.variant.unwrap_or(ButtonVariant::Primary),
        b.size,
        b.square,
        b.icon_only,
    );
    if b.shimmer {
        class.push_str(" dodai-btn--shimmer");
    }
    if b.flat {
        class.push_str(" dodai-btn--flat");
    }
    let mut style = String::new();
    let mut tick = None;
    if let Some(crop) = b.crop {
        style = crate::crop_style(cx.theme, crop);
        if let ButtonCrop::CutTicked { tick: edge, .. } = crop {
            let (side, cls) = match edge {
                CropEdge::Left => ("left", "dodai-tick dodai-tick--left"),
                _ => ("right", "dodai-tick dodai-tick--right"),
            };
            class.push_str(if side == "left" {
                " dodai-btn--notch-l"
            } else {
                " dodai-btn--notch-r"
            });
            if !b.icon_only {
                style.push_str(&format!(
                    "padding-{side}:calc(var(--dodai-space-lg) + var(--dodai-space-md));"
                ));
            }
            tick = Some(cls);
        }
    }
    if let Some(g) = glass(cx, Some(SurfaceClass::Button), over) {
        class.push_str(" dodai-glass");
        style.push_str(&g);
    }
    let off = if b.disabled || b.loading {
        " disabled"
    } else {
        ""
    };
    let spin = if b.loading {
        "<span class=\"dodai-spinner\" style=\"--s:14px\"></span>"
    } else {
        ""
    };
    let tick = tick.map_or(String::new(), |c| format!("<i class=\"{c}\"></i>"));
    format!("<button class=\"{class}\" style=\"{style}\"{off} {attrs}>{spin}{inner}{tick}</button>")
}

/// The classes a kit box carries.
pub fn kit_class(kit: Kit) -> String {
    let mut c = String::from("dodai-kit");
    match kit {
        Kit::Card(v) => {
            c.push_str(" dodai-kit--card");
            if v == CardVariant::Elevated {
                c.push_str(" dodai-kit--elevated");
            }
            if v == CardVariant::Outlined {
                c.push_str(" dodai-kit--outlined");
            }
        }
        Kit::Popup => c.push_str(" dodai-kit--popup"),
        Kit::Dot(_) => c.push_str(" dodai-kit--dot"),
        Kit::Chip { .. } | Kit::Row { .. } => c.push_str(" dodai-kit--chip"),
        _ => {}
    }
    c
}

/// A box that looks like `kit`; with `press` it is a button and hovers.
pub fn kit_box(
    cx: &Cx,
    kit: Kit,
    style: &str,
    over: &Surface,
    press: bool,
    attrs: &str,
    inner: &str,
) -> String {
    let mut style = format!("{}{style}", crate::kit_style(kit));
    let mut class = kit_class(kit);
    if let Some(g) = glass(cx, kit.surface_class(), over) {
        class.push_str(" dodai-glass");
        style.push_str(&g);
    }
    if press {
        format!(
            "<button class=\"{class} dodai-kit--press\" style=\"{style}\" {attrs}>{inner}</button>"
        )
    } else {
        format!("<div class=\"{class}\" style=\"{style}\" {attrs}>{inner}</div>")
    }
}

/// A panel with an optional title.
pub fn panel(
    cx: &Cx,
    title: Option<&str>,
    focus: bool,
    raised: bool,
    over: &Surface,
    style: &str,
    inner: &str,
) -> String {
    let mut class = String::from("dodai-panel");
    if focus {
        class.push_str(" dodai-panel--focus");
    }
    if raised {
        class.push_str(" dodai-panel--raised");
    }
    let mut style = style.to_string();
    if let Some(g) = glass(cx, Some(SurfaceClass::Panel), over) {
        class.push_str(" dodai-glass");
        style.push_str(&g);
    }
    let title = title.map_or(String::new(), |t| {
        format!("<div class=\"dodai-panel__title\">{}</div>", esc(t))
    });
    format!(
        "<div class=\"{class}\" style=\"{style}\"><span class=\"dodai-panel__shade\" aria-hidden=\"true\"></span>{title}{inner}</div>"
    )
}

/// The tag colour class of a status tone.
pub fn tag_class(tone: Tone) -> &'static str {
    match tone {
        Tone::Info => "",
        Tone::Success => "dodai-tag--success",
        Tone::Warning => "dodai-tag--warning",
        Tone::Danger => "dodai-tag--danger",
    }
}

/// A tag.
pub fn tag(tone: Tone, soft: bool, text: &str) -> String {
    let soft = if soft { "dodai-tag--soft" } else { "" };
    format!(
        "<span class=\"dodai-tag {} {soft}\">{}</span>",
        tag_class(tone),
        esc(text)
    )
}

/// One tab: a label, an optional icon before it, and whether it can be picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabItem {
    label: String,
    icon: Option<IconId>,
    disabled: bool,
}

impl TabItem {
    /// A tab with this label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }
    /// An icon before the label.
    #[must_use]
    pub fn icon(mut self, icon: IconId) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Can't be picked: dimmed, skipped by the arrow keys.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
}

impl<S: Into<String>> From<S> for TabItem {
    fn from(label: S) -> Self {
        Self::new(label)
    }
}

/// Tabs; `attrs(i)` are the attributes of tab `i`.
pub fn tabs(
    cx: &Cx,
    items: &[TabItem],
    active: usize,
    secondary: bool,
    attrs: &dyn Fn(usize) -> String,
) -> String {
    tabs_editable(cx, items, active, secondary, attrs, None, None)
}

/// One row of a [`menu`].
#[derive(Clone, Copy, Default)]
pub struct MenuRow<'a> {
    /// The label; empty for a separator.
    pub label: &'a str,
    /// Right-aligned key hint, e.g. `⌘C`.
    pub shortcut: Option<&'a str>,
    /// Not pickable; the keyboard skips it.
    pub disabled: bool,
    /// Destructive action.
    pub danger: bool,
    /// Shows a check before the label.
    pub checked: bool,
    /// A horizontal rule between groups (the other fields are ignored).
    pub separator: bool,
    /// Choosing it leaves the popover around the menu open.
    pub keep_open: bool,
    /// The current row.
    pub active: bool,
    /// A leading icon (replaces the check column).
    pub icon: Option<IconId>,
    /// Markup of a sub-menu shown to the right while the row is hovered.
    pub submenu: Option<&'a str>,
}

/// Popup action list. `attrs(i)` is the attribute string of row `i` (an index into `rows`).
/// Load [`MENU_SCRIPT`](crate::MENU_SCRIPT) once for the arrow, Home, End and Enter keys.
pub fn menu(cx: &Cx, rows: &[MenuRow], attrs: &dyn Fn(usize) -> String) -> String {
    let mut o = String::from("<div class=\"dodai-menu\" role=\"menu\">");
    for (i, r) in rows.iter().enumerate() {
        if r.separator {
            o.push_str("<div class=\"dodai-menu__sep\" role=\"separator\"></div>");
            continue;
        }
        let mut class = String::from("dodai-menu__item");
        if r.disabled {
            class.push_str(" dodai-menu__item--disabled");
        }
        if r.danger {
            class.push_str(" dodai-menu__item--danger");
        }
        if r.active {
            class.push_str(" dodai-menu__item--active");
        }
        if r.submenu.is_some() {
            class.push_str(" dodai-menu__item--sub");
        }
        let check = match (r.icon, r.checked) {
            (Some(i), _) => icon(cx, i, 14, false),
            (None, true) => icon(cx, IconId::Check, 14, false),
            _ => String::new(),
        };
        let sub = r.submenu.map_or(String::new(), |m| {
            format!(
                "<span class=\"dodai-menu__chev\">{}</span><div class=\"dodai-menu__subpop\">{m}</div>",
                icon(cx, IconId::ChevronRight, 14, false)
            )
        });
        o.push_str(&format!(
            "<div class=\"{class}\" role=\"menuitem\" tabindex=\"{}\" aria-disabled=\"{}\"{} {}><span class=\"dodai-menu__check\">{check}</span><span class=\"dodai-menu__label\">{}</span>{}{sub}</div>",
            if i == 0 { 0 } else { -1 },
            r.disabled,
            if r.keep_open { " data-keep-open" } else { "" },
            attrs(i),
            esc(r.label),
            r.shortcut.map_or(String::new(), |s| format!("<span class=\"dodai-menu__key\">{}</span>", esc(s)))
        ));
    }
    o.push_str("</div>");
    o
}

/// [`tabs`] with editing: `close_attrs(i)` (when `Some`) gives every tab a close cross carrying
/// those attributes, and `add_attrs` (when `Some`) appends a "+" button. The page removes or
/// adds the tab itself.
pub fn tabs_editable(
    cx: &Cx,
    items: &[TabItem],
    active: usize,
    secondary: bool,
    attrs: &dyn Fn(usize) -> String,
    close_attrs: Option<&dyn Fn(usize) -> String>,
    add_attrs: Option<&str>,
) -> String {
    let mut o = format!(
        "<div class=\"{}\" role=\"tablist\">",
        if secondary {
            "dodai-tabs dodai-tabs--secondary"
        } else {
            "dodai-tabs"
        }
    );
    for (i, item) in items.iter().enumerate() {
        let mut class = String::from("dodai-tab");
        if i == active {
            class.push_str(" dodai-tab--active");
        }
        if item.disabled {
            class.push_str(" dodai-tab--disabled");
        }
        if item.icon.is_some() {
            class.push_str(" dodai-tab--icon");
        }
        let ic = item
            .icon
            .map_or(String::new(), |ic| icon(cx, ic, 18, false));
        o.push_str(&format!(
            "<a class=\"{class}\" role=\"tab\" aria-selected=\"{}\" aria-disabled=\"{}\" href=\"#\" {}>{ic}<span>{}</span>{}</a>",
            i == active,
            item.disabled,
            attrs(i),
            esc(&item.label),
            close_attrs.map_or(String::new(), |c| format!(
                "<span class=\"dodai-tab__close\" role=\"button\" tabindex=\"0\" aria-label=\"Close tab\" {}>{}</span>",
                c(i),
                icon(cx, IconId::Close, 14, false)
            ))
        ));
    }
    if let Some(a) = add_attrs {
        o.push_str(&format!(
            "<button type=\"button\" class=\"dodai-tab dodai-tab--add\" aria-label=\"Add tab\" {a}>{}</button>",
            icon(cx, IconId::Plus, 16, false)
        ));
    }
    o.push_str("</div>");
    o
}

/// A switch.
pub fn switch(checked: bool, disabled: bool, label: &str, attrs: &str) -> String {
    format!(
        "<label class=\"dodai-switch\"><input type=\"checkbox\" role=\"switch\"{}{} {attrs}><span class=\"dodai-switch__box\"></span>{}</label>",
        if checked { " checked" } else { "" },
        if disabled { " disabled" } else { "" },
        esc(label)
    )
}

/// A checkbox (`mixed`: the dash state).
pub fn checkbox(checked: bool, disabled: bool, mixed: bool, label: &str, attrs: &str) -> String {
    format!(
        "<label class=\"{}\"><input type=\"checkbox\"{}{} {attrs}><span class=\"dodai-check__box\"></span>{}</label>",
        if mixed {
            "dodai-check dodai-check--mixed"
        } else {
            "dodai-check"
        },
        if checked { " checked" } else { "" },
        if disabled { " disabled" } else { "" },
        esc(label)
    )
}

/// A radio button of the group `name`.
pub fn radio(name: &str, checked: bool, disabled: bool, label: &str, attrs: &str) -> String {
    format!(
        "<label class=\"dodai-radio\"><input type=\"radio\" name=\"{}\"{}{} {attrs}><span class=\"dodai-radio__box\"></span>{}</label>",
        esc(name),
        if checked { " checked" } else { "" },
        if disabled { " disabled" } else { "" },
        esc(label)
    )
}

/// A progress bar (`value` 0..=1).
pub fn progress(value: f32, tone: Option<Tone>) -> String {
    let pct = value.clamp(0.0, 1.0) * 100.0;
    let tone = match tone {
        Some(Tone::Success) => "dodai-progress--success",
        Some(Tone::Warning) => "dodai-progress--warning",
        Some(Tone::Danger) => "dodai-progress--danger",
        _ => "",
    };
    format!(
        "<div class=\"dodai-progress {tone}\" role=\"progressbar\" aria-valuenow=\"{pct:.0}\" style=\"--v:{pct}%\"><span style=\"--v:{pct}%\"></span></div>"
    )
}

/// What a slider shows.
#[derive(Clone, Default)]
pub struct SliderOpts {
    /// Lowest value.
    pub min: f32,
    /// Highest value.
    pub max: f32,
    /// Step of the input.
    pub step: f32,
    /// Does not react.
    pub disabled: bool,
    /// Stands up.
    pub vertical: bool,
    /// Height of a vertical slider, px.
    pub length: u32,
    /// Marks at every step.
    pub ticks: bool,
    /// Fills from the middle.
    pub centered: bool,
    /// A value bubble over (or under) the thumb.
    pub bubble: Option<String>,
    /// The bubble goes under the track.
    pub bubble_below: bool,
}

/// A slider at `value`.
pub fn slider(value: f32, o: &SliderOpts, attrs: &str) -> String {
    let span = (o.max - o.min).max(f32::EPSILON);
    let pct = ((value - o.min) / span).clamp(0.0, 1.0) * 100.0;
    let (a, v) = if o.centered {
        (pct.min(50.0), pct.max(50.0))
    } else {
        (0.0, pct)
    };
    let (class, style) = if o.vertical {
        (
            "dodai-slider dodai-slider--v",
            format!("--a:{a}%;--v:{v}%;height:{}px", o.length),
        )
    } else {
        ("dodai-slider", format!("--a:{a}%;--v:{v}%"))
    };
    let input = format!(
        "<input class=\"{class}\" type=\"range\" min=\"{}\" max=\"{}\" step=\"{}\" value=\"{value}\"{} style=\"{style}\" {attrs}>",
        o.min,
        o.max,
        o.step,
        if o.disabled { " disabled" } else { "" }
    );
    if o.vertical {
        return input;
    }
    let at = |f: f32| format!("left:calc(8px + {f} * (100% - 16px))");
    let mut marks = String::new();
    if o.ticks {
        for f in dodai_core::slider_math::tick_fractions(o.min, o.max, Some(o.step)) {
            marks.push_str(&format!(
                "<span class=\"dodai-slider__tick\" style=\"{}\"></span>",
                at(f)
            ));
        }
    }
    let room = match (&o.bubble, o.bubble_below) {
        (None, _) => "",
        (Some(_), false) => "padding-top:30px",
        (Some(_), true) => "padding-bottom:30px",
    };
    let bubble = o.bubble.as_ref().map_or(String::new(), |b| {
        format!(
            "<span class=\"dodai-slider__bubble\" style=\"{};{}\">{}</span>",
            at(pct / 100.0),
            if o.bubble_below { "top:26px" } else { "top:0" },
            esc(b)
        )
    });
    format!("<div class=\"dodai-slider-box\" style=\"{room}\">{input}{marks}{bubble}</div>")
}

/// A two-thumb range slider over `[lo, hi, min, max, step]`; `lo_attrs` and `hi_attrs` are the
/// inputs' attributes.
pub fn range_slider(v: [f32; 5], vertical: Option<u32>, lo_attrs: &str, hi_attrs: &str) -> String {
    let [lo, hi, min, max, step] = v;
    let (lo, hi) = (lo.min(hi), hi.max(lo));
    let span = (max - min).max(f32::EPSILON);
    let pct = |v: f32| ((v - min) / span).clamp(0.0, 1.0) * 100.0;
    let (class, style, thumb) = match vertical {
        Some(len) => (
            "dodai-range dodai-range--v",
            format!("--a:{}%;--b:{}%;height:{len}px", pct(lo), pct(hi)),
            "dodai-slider dodai-slider--v",
        ),
        None => (
            "dodai-range",
            format!("--a:{}%;--b:{}%", pct(lo), pct(hi)),
            "dodai-slider",
        ),
    };
    format!(
        "<div class=\"{class}\" style=\"{style}\"><input class=\"{thumb}\" type=\"range\" min=\"{min}\" max=\"{max}\" step=\"{step}\" value=\"{lo}\" aria-label=\"From\" {lo_attrs}><input class=\"{thumb}\" type=\"range\" min=\"{min}\" max=\"{max}\" step=\"{step}\" value=\"{hi}\" aria-label=\"To\" {hi_attrs}></div>"
    )
}

/// The inline `class`/`style` pair that puts an input field on the glass the surface gives
/// input fields (both empty when the fill stays as designed).
fn field_glass(cx: &Cx) -> (&'static str, String) {
    match glass(cx, Some(SurfaceClass::Input), &Surface::INHERIT) {
        Some(g) => (" dodai-glass", g),
        None => ("", String::new()),
    }
}

/// `attrs` with the glass variables `g` in their `style` (added when they have none).
fn attrs_with_style(attrs: &str, g: &str) -> String {
    if g.is_empty() {
        return attrs.to_string();
    }
    match attrs.find("style=\"") {
        Some(i) => {
            let at = i + "style=\"".len();
            format!("{}{g}{}", &attrs[..at], &attrs[at..])
        }
        None => format!("style=\"{g}\" {attrs}"),
    }
}

/// A text input (several `lines` make a text area), on the glass the surface gives fields.
pub fn text_input(
    cx: &Cx,
    value: &str,
    placeholder: &str,
    password: bool,
    lines: u8,
    attrs: &str,
) -> String {
    let (glass_class, glass_style) = field_glass(cx);
    let attrs = attrs_with_style(attrs, &glass_style);
    if lines > 1 {
        return format!(
            "<textarea class=\"dodai-textarea{glass_class}\" rows=\"{lines}\" placeholder=\"{}\" {attrs}>{}</textarea>",
            esc(placeholder),
            esc(value)
        );
    }
    format!(
        "<input class=\"dodai-input{glass_class}\" type=\"{}\" value=\"{}\" placeholder=\"{}\" {attrs}>",
        if password { "password" } else { "text" },
        esc(value),
        esc(placeholder)
    )
}

/// A native dropdown on the glass the surface gives fields; `attrs` go on the `<select>`.
pub fn select(
    cx: &Cx,
    items: &[String],
    selected: Option<usize>,
    placeholder: &str,
    attrs: &str,
) -> String {
    let (glass_class, glass_style) = field_glass(cx);
    let attrs = attrs_with_style(attrs, &glass_style);
    let mut o = format!("<select class=\"dodai-select{glass_class}\" {attrs}>");
    if selected.is_none() {
        o.push_str(&format!(
            "<option value=\"\" selected disabled>{}</option>",
            esc(placeholder)
        ));
    }
    for (i, it) in items.iter().enumerate() {
        o.push_str(&format!(
            "<option value=\"{i}\"{}>{}</option>",
            if selected == Some(i) { " selected" } else { "" },
            esc(it)
        ));
    }
    o.push_str("</select>");
    o
}

/// A segmented control; `attrs(i)` are the attributes of segment `i`.
pub fn segmented(
    cx: &Cx,
    labels: &[String],
    selected: usize,
    attrs: &dyn Fn(usize) -> String,
) -> String {
    let theme = cx.theme;
    let tonal = theme.look().tonal;
    let h = if tonal {
        theme.sizes().segmented_height
    } else {
        theme.shape.control_height - 6.0
    };
    let gap = if tonal { 0.0 } else { theme.spacing.half() };
    let upper = if theme.typography.uppercase_labels {
        "text-transform:uppercase;"
    } else {
        ""
    };
    let size = theme.typography.size_md;
    let mut inner = String::new();
    for (i, l) in labels.iter().enumerate() {
        let tick = if i == selected && tonal {
            "\u{2713} "
        } else {
            ""
        };
        inner.push_str(&kit_box(
            cx,
            Kit::Segment {
                selected: i == selected,
            },
            &format!("height:{h}px;display:flex;align-items:center;white-space:nowrap;{upper}font-size:{size}px"),
            &Surface::default(),
            true,
            &attrs(i),
            &format!("{tick}{}", esc(l)),
        ));
    }
    kit_box(
        cx,
        Kit::Segmented,
        &format!("display:inline-flex;align-self:flex-start;flex:none;gap:{gap}px"),
        &Surface::default(),
        false,
        "",
        &inner,
    )
}

/// An avatar with initials.
pub fn avatar(initials: &str, size: u32) -> String {
    format!(
        "<div class=\"dodai-kit dodai-avatar\" style=\"{}width:{size}px;height:{size}px;\">{}</div>",
        crate::kit_style(Kit::Avatar),
        esc(initials)
    )
}

/// The icon an alert of `tone` shows.
pub fn alert_icon(tone: Tone) -> IconId {
    match tone {
        Tone::Danger | Tone::Warning => IconId::Warning,
        Tone::Success => IconId::CheckCircle,
        Tone::Info => IconId::Info,
    }
}

/// A step of [`steps`].
pub struct StepItem<'a> {
    /// Its title.
    pub title: &'a str,
    /// A line under it.
    pub detail: Option<&'a str>,
}

/// A stepper track with `current` the active step.
pub fn steps(cx: &Cx, items: &[StepItem], current: usize) -> String {
    let n = items.len();
    let mut o = String::from("<div class=\"dodai-steps\">");
    for (i, s) in items.iter().enumerate() {
        let state = StepState::of(i, current);
        let inner = if state == StepState::Done {
            icon(cx, IconId::Check, 16, false)
        } else {
            format!("<span class=\"dodai-sm\">{}</span>", i + 1)
        };
        o.push_str(&kit_box(
            cx,
            Kit::StepDot(state),
            "width:28px;height:28px;padding:0;justify-content:center;",
            &Surface::default(),
            false,
            "",
            &inner,
        ));
        o.push_str(&format!(
            "<div class=\"dodai-col-text\"><span class=\"dodai-label\">{}</span>{}</div>",
            esc(s.title),
            s.detail.map_or(String::new(), |d| format!(
                "<span class=\"dodai-caption\">{}</span>",
                esc(d)
            ))
        ));
        if i + 1 < n {
            o.push_str("<span class=\"dodai-steps__line\"></span>");
        }
    }
    o.push_str("</div>");
    o
}

/// Breadcrumbs.
pub fn breadcrumb(cx: &Cx, items: &[String]) -> String {
    let n = items.len();
    let mut o = String::from("<nav class=\"dodai-crumbs\" aria-label=\"Breadcrumb\">");
    for (i, it) in items.iter().enumerate() {
        o.push_str(&format!(
            "<span aria-current=\"{}\">{}</span>",
            if i + 1 == n { "page" } else { "false" },
            esc(it)
        ));
        if i + 1 < n {
            o.push_str(&icon(cx, IconId::ChevronRight, 14, false));
        }
    }
    o.push_str("</nav>");
    o
}

/// The page numbers shown (`None` is a gap), 0-based.
pub fn page_slots(page: usize, pages: usize) -> Vec<Option<usize>> {
    dodai_core::paging::page_window(page + 1, pages, 7)
        .into_iter()
        .map(|it| match it {
            dodai_core::paging::PageItem::Page(p) => Some(p - 1),
            dodai_core::paging::PageItem::Ellipsis => None,
        })
        .collect()
}

/// Pagination; `attrs(i)` are the attributes of the button that goes to page `i`.
pub fn pagination(cx: &Cx, pages: usize, page: usize, attrs: &dyn Fn(usize) -> String) -> String {
    let nav = |label: IconId, to: usize, off: bool| {
        format!(
            "<button class=\"dodai-btn dodai-btn--outline dodai-btn--sm dodai-btn--icon\"{} {}>{}</button>",
            if off { " disabled" } else { "" },
            attrs(to),
            icon(cx, label, 16, false)
        )
    };
    let mut o = String::from("<nav class=\"dodai-pager\" aria-label=\"Pagination\">");
    o.push_str(&nav(IconId::ChevronLeft, page.saturating_sub(1), page == 0));
    for slot in page_slots(page, pages) {
        match slot {
            Some(i) => o.push_str(&kit_box(
                cx,
                Kit::Page {
                    selected: i == page,
                },
                "",
                &Surface::default(),
                true,
                &attrs(i),
                &(i + 1).to_string(),
            )),
            None => o.push_str("<span class=\"dodai-muted\">…</span>"),
        }
    }
    o.push_str(&nav(
        IconId::ChevronRight,
        (page + 1).min(pages.saturating_sub(1)),
        page + 1 >= pages,
    ));
    o.push_str("</nav>");
    o
}

/// A node of [`tree`].
#[derive(Clone, Debug)]
pub struct TreeItem {
    /// Its label.
    pub label: String,
    /// An icon before it.
    pub icon: Option<IconId>,
    /// Its children.
    pub children: Vec<TreeItem>,
    /// Starts open.
    pub open: bool,
    /// Drawn as the picked row.
    pub selected: bool,
    /// Cannot be chosen.
    pub disabled: bool,
}

fn tree_branch(cx: &Cx, it: &TreeItem, depth: usize) -> String {
    let lead = if it.children.is_empty() {
        "<span style=\"width:14px\"></span>".to_string()
    } else {
        format!(
            "<span class=\"dodai-tree__chev\">{}</span>",
            icon(cx, IconId::ChevronRight, 14, false)
        )
    };
    let ic = it.icon.map_or(String::new(), |i| icon(cx, i, 16, false));
    let row = kit_box(
        cx,
        Kit::Row {
            selected: it.selected,
        },
        &format!("padding-left:calc(var(--kx) + {}px);", depth * 18),
        &Surface::default(),
        false,
        if it.disabled {
            "aria-disabled=\"true\""
        } else if it.children.is_empty() {
            "tabindex=\"0\""
        } else {
            ""
        },
        &format!("{lead}{ic}<span>{}</span>", esc(&it.label)),
    );
    if it.children.is_empty() {
        return row;
    }
    let kids: String = it
        .children
        .iter()
        .map(|c| tree_branch(cx, c, depth + 1))
        .collect();
    format!(
        "<details{}><summary>{row}</summary><div class=\"dodai-tree__children\">{kids}</div></details>",
        if it.open { " open" } else { "" }
    )
}

/// A tree view.
pub fn tree(cx: &Cx, items: &[TreeItem]) -> String {
    let inner: String = items.iter().map(|i| tree_branch(cx, i, 0)).collect();
    format!("<div class=\"dodai-tree\">{inner}</div>")
}

/// An event of [`timeline`].
pub struct TimelineItem<'a> {
    /// What happened.
    pub title: &'a str,
    /// When.
    pub time: &'a str,
    /// More about it.
    pub detail: Option<&'a str>,
    /// Colour of its dot.
    pub tone: Option<Tone>,
}

/// A timeline.
pub fn timeline(cx: &Cx, events: &[TimelineItem]) -> String {
    let mut o = String::from("<div class=\"dodai-timeline\">");
    for e in events {
        let dot = kit_box(
            cx,
            Kit::Dot(e.tone),
            "",
            &Surface::default(),
            false,
            "",
            "<div></div>",
        );
        o.push_str(&format!(
            "<div class=\"dodai-timeline__item\">{dot}<div class=\"dodai-col-text\"><span>{}</span><span class=\"dodai-caption\">{}</span>{}</div></div>",
            esc(e.title),
            esc(e.time),
            e.detail.map_or(String::new(), |d| format!(
                "<span class=\"dodai-muted\">{}</span>",
                esc(d)
            ))
        ));
    }
    o.push_str("</div>");
    o
}

/// Which of `max` stars are filled for `value`.
pub fn star_fills(value: f32, max: u8) -> Vec<bool> {
    let full = value.round().max(0.0) as u8;
    (0..max).map(|i| i < full).collect()
}

/// A star rating that shows half stars: the value rounds to the nearest half.
pub fn rating_half(cx: &Cx, value: f32, max: u8) -> String {
    let v = (value * 2.0).round() / 2.0;
    let stars: String = (0..max)
        .map(|i| {
            let at = f32::from(i);
            if v >= at + 1.0 {
                icon(cx, IconId::Star, 20, true)
            } else if v >= at + 0.5 {
                format!(
                    "<span class=\"dodai-star-half\">{}<span>{}</span></span>",
                    icon(cx, IconId::Star, 20, false),
                    icon(cx, IconId::Star, 20, true)
                )
            } else {
                icon(cx, IconId::Star, 20, false)
            }
        })
        .collect();
    format!("<span class=\"dodai-rating\" role=\"img\" aria-label=\"{v} of {max}\">{stars}</span>")
}

/// A star rating. Keyboard and click change it with `RATING_SCRIPT`; each star holds an outline
/// and a filled glyph and `dodai-rating__star--on` shows the filled one.
pub fn rating(cx: &Cx, value: f32, max: u8) -> String {
    let stars: String = star_fills(value, max)
        .into_iter()
        .map(|on| {
            format!(
                "<span class=\"dodai-rating__star{}\" data-star><span class=\"dodai-rating__off\">{}</span><span class=\"dodai-rating__on\">{}</span></span>",
                if on { " dodai-rating__star--on" } else { "" },
                icon(cx, IconId::Star, 20, false),
                icon(cx, IconId::Star, 20, true)
            )
        })
        .collect();
    let now = star_fills(value, max).into_iter().filter(|x| *x).count();
    format!(
        "<span class=\"dodai-rating\" data-rate role=\"slider\" tabindex=\"0\" aria-label=\"Rating\" aria-valuemin=\"0\" aria-valuemax=\"{max}\" aria-valuenow=\"{now}\" aria-valuetext=\"{now} of {max}\">{stars}</span>"
    )
}

/// A number stepper; `minus` and `plus` are the buttons' attributes.
pub fn stepper(value: i32, min: i32, max: i32, minus: &str, plus: &str) -> String {
    format!(
        "<span class=\"dodai-stepper\"><button class=\"dodai-btn dodai-btn--outline dodai-btn--sm dodai-btn--icon\" aria-label=\"Decrease\"{} {minus}>−</button><span>{value}</span><button class=\"dodai-btn dodai-btn--outline dodai-btn--sm dodai-btn--icon\" aria-label=\"Increase\"{} {plus}>+</button></span>",
        if value <= min { " disabled" } else { "" },
        if value >= max { " disabled" } else { "" },
    )
}

/// The class suffix of a spinner style and the style of each of its cells.
pub fn spinner_cells(style: SpinnerStyle, size: f32) -> (&'static str, Vec<String>) {
    // The web draws the Material 3 arc with a real border arc.
    if matches!(
        style,
        SpinnerStyle::Arc | SpinnerStyle::Classic | SpinnerStyle::Sweep
    ) {
        return ("ring", vec![]);
    }
    let kind = match style {
        SpinnerStyle::Ring => "ring",
        SpinnerStyle::Bars => "bars",
        SpinnerStyle::Orbit => "orbit",
        SpinnerStyle::Steps => "steps",
        SpinnerStyle::Grid => "grid",
        SpinnerStyle::Scanner => "scanner",
        SpinnerStyle::Hop => "hop",
        SpinnerStyle::Petals => "petals",
        SpinnerStyle::Quad => "quad",
        SpinnerStyle::Glitch => "glitch",
        SpinnerStyle::Shuffle => "shuffle",
        SpinnerStyle::Data => "data",
        SpinnerStyle::Reticle => "reticle",
        SpinnerStyle::Arc | SpinnerStyle::Classic | SpinnerStyle::Sweep => "ring",
        SpinnerStyle::Pillars => "pillars",
        SpinnerStyle::Courses => "courses",
        SpinnerStyle::Bounce => "bounce",
    };
    let cells = busy::cells(style, size)
        .iter()
        .map(|c| {
            // A negative delay starts the cell part-way through its cycle, as the head left it.
            // (A shuffle piece's `lag` is its number: the pieces run on their own tracks.)
            let delay = if style == SpinnerStyle::Shuffle {
                0.0
            } else {
                -(-c.lag).rem_euclid(1.0) / busy::SPIN_RATE
            };
            // Quad and shuffle cells slide between the corners of the square: how far.
            let far = size - c.w;
            let fary = size - c.h;
            let fade = 1.0 - c.lag * 0.55;
            let extra = if style == SpinnerStyle::Quad {
                format!(";opacity:{fade:.2}")
            } else {
                String::new()
            };
            format!(
                "left:{:.2}px;top:{:.2}px;width:{:.2}px;height:{:.2}px;border-radius:{:.2}px;--far:{far:.2}px;--fary:{fary:.2}px;animation-delay:{:.3}s{extra}",
                c.x, c.y, c.w, c.h, c.radius, delay
            )
        })
        .collect();
    (kind, cells)
}

/// The design's busy spinner.
pub fn spinner(cx: &Cx, size: u32) -> String {
    spinner_of(cx.theme.look().spinner, size)
}

/// The Material 3 loading indicator: one filled shape that morphs and turns, animated by SMIL
/// over frames of `dodai_core::busy::loading_outline`. Ink comes from the CSS (`currentColor`).
pub fn morph(_cx: &Cx, size: u32) -> String {
    const FRAMES: usize = 84;
    let frames: Vec<String> = (0..FRAMES)
        .map(|f| {
            let pts = dodai_core::busy::loading_outline(f as f32 / FRAMES as f32, 36);
            let mut d = String::new();
            for (i, (x, y)) in pts.iter().enumerate() {
                let c = if i == 0 { 'M' } else { 'L' };
                d.push_str(&format!("{c}{:.1} {:.1}", 50.0 + x * 38.0, 50.0 + y * 38.0));
            }
            d.push('Z');
            d
        })
        .collect();
    let first = frames[0].clone();
    let values = frames.join(";");
    format!(
        "<svg class=\"dodai-morph\" role=\"progressbar\" width=\"{size}\" height=\"{size}\" viewBox=\"0 0 100 100\"><path d=\"{first}\" fill=\"currentColor\"><animate attributeName=\"d\" dur=\"4.2s\" repeatCount=\"indefinite\" calcMode=\"linear\" values=\"{values};{first}\"/></path></svg>"
    )
}

/// A spinner in `style`.
pub fn spinner_of(style: SpinnerStyle, size: u32) -> String {
    if style == SpinnerStyle::Sweep {
        // A thin rounded-square ring with a bright arc running round it.
        return format!(
            "<svg class=\"dodai-sweep\" role=\"progressbar\" width=\"{size}\" height=\"{size}\" viewBox=\"0 0 100 100\"><rect class=\"dodai-sweep-track\" x=\"3\" y=\"3\" width=\"94\" height=\"94\" rx=\"28\" pathLength=\"100\"/><rect class=\"dodai-sweep-arc\" x=\"3\" y=\"3\" width=\"94\" height=\"94\" rx=\"28\" pathLength=\"100\"/></svg>"
        );
    }
    let (kind, cells) = spinner_cells(style, size as f32);
    let cells: String = cells
        .iter()
        .map(|c| format!("<i style=\"{c}\"></i>"))
        .collect();
    format!(
        "<span class=\"dodai-spinner dodai-spinner--{kind}\" role=\"progressbar\" style=\"--s:{size}px\">{cells}</span>"
    )
}

/// A progress bar in a design's own style: determinate at `value`, or running when `None`.
pub fn styled_progress(style: dodai_core::ProgressStyle, value: Option<f32>) -> String {
    use dodai_core::ProgressStyle::*;
    let run = if value.is_none() {
        " dodai-pb--run"
    } else {
        ""
    };
    let (kind, n) = match style {
        Hud => ("hud", 26usize),
        Stripes => ("stripes", 0),
        Stones => ("stones", 12),
    };
    if n == 0 {
        let v = value.map_or("100%".to_string(), |v| {
            format!("{:.0}%", v.clamp(0.0, 1.0) * 100.0)
        });
        return format!(
            "<div class=\"dodai-pb dodai-pb--stripes\" role=\"progressbar\"><span style=\"--v:{v}\"></span></div>"
        );
    }
    let cells: String = (0..n)
        .map(|i| {
            let on = value.map_or(0.0, |v| {
                (v.clamp(0.0, 1.0) * n as f32 - i as f32).clamp(0.0, 1.0)
            });
            format!("<i style=\"--i:{i};--on:{on:.2}\"></i>")
        })
        .collect();
    format!("<div class=\"dodai-pb dodai-pb--{kind}{run}\" role=\"progressbar\">{cells}</div>")
}

/// An indeterminate progress bar.
fn svg_path(pts: &[(f32, f32)], dx: f32, dy: f32) -> String {
    let mut d = String::new();
    for (i, (x, y)) in pts.iter().enumerate() {
        d.push_str(&format!(
            "{}{:.2} {:.2} ",
            if i == 0 { 'M' } else { 'L' },
            x + dx,
            y + dy
        ));
    }
    d
}

/// A wavy linear progress bar (Material 3): determinate at `value`, running when `None`.
pub fn wavy_progress(value: Option<f32>) -> String {
    let (w, h) = (420.0, 14.0);
    let d = svg_path(
        &dodai_core::busy::wave_line(
            w - 8.0,
            dodai_core::busy::m3::WAVE_AMPLITUDE,
            dodai_core::busy::m3::WAVELENGTH,
            2.0,
        ),
        4.0,
        h / 2.0,
    );
    let (arc_style, arc_class) = match value {
        Some(v) => (
            format!("stroke-dasharray:{:.2} 100", v.clamp(0.0, 1.0) * 100.0),
            "dodai-wp-arc",
        ),
        None => (String::new(), "dodai-wp-arc dodai-wp-run"),
    };
    format!(
        "<svg class=\"dodai-wp\" role=\"progressbar\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\"><path class=\"dodai-wp-track\" d=\"{d}\" pathLength=\"100\"/><path class=\"{arc_class}\" d=\"{d}\" pathLength=\"100\" style=\"{arc_style}\"/><circle class=\"dodai-wp-stop\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\"/></svg>",
        w - 4.0,
        h / 2.0,
        dodai_core::busy::m3::STOP / 2.0
    )
}

/// A circular progress indicator (Material 3), optionally wavy.
pub fn circular_progress(value: Option<f32>, wavy: bool) -> String {
    let size = 48.0f32;
    let pts: Vec<(f32, f32)> = if wavy {
        dodai_core::busy::wave_ring(
            size,
            dodai_core::busy::m3::RING_AMPLITUDE,
            dodai_core::busy::m3::RING_LOBES,
            160,
        )
    } else {
        dodai_core::busy::wave_ring(size, 0.0, 1, 96)
    };
    let d = svg_path(&pts, 0.0, 0.0);
    let (style, class) = match value {
        Some(v) => (
            format!("stroke-dasharray:{:.2} 100", v.clamp(0.0, 1.0) * 100.0),
            "dodai-cp-arc",
        ),
        None => (String::new(), "dodai-cp-arc dodai-cp-run"),
    };
    let spin = if value.is_none() {
        " dodai-cp-spin"
    } else {
        ""
    };
    format!(
        "<svg class=\"dodai-cp{spin}\" role=\"progressbar\" width=\"{size}\" height=\"{size}\" viewBox=\"0 0 {size} {size}\"><path class=\"dodai-cp-track\" d=\"{d}\" pathLength=\"100\"/><path class=\"{class}\" d=\"{d}\" pathLength=\"100\" style=\"{style}\"/></svg>"
    )
}

pub fn indeterminate() -> String {
    "<div class=\"dodai-indeterminate\" role=\"progressbar\"><span></span></div>".to_string()
}

/// A skeleton placeholder (`width` 0 = full).
pub fn skeleton(width: u32, height: u32) -> String {
    let w = if width == 0 {
        "100%".to_string()
    } else {
        format!("{width}px")
    };
    format!(
        "<span class=\"dodai-skeleton\" style=\"width:{w};height:{height}px;{}background:var(--dodai-kit-skeleton-bg)\"></span>",
        crate::kit_style(Kit::Skeleton)
    )
}

/// An icon button with a count or dot badge.
pub fn badged(cx: &Cx, id: IconId, count: Option<(u32, Tone)>, dot: Option<Tone>) -> String {
    let badge = if let Some((n, tone)) = count {
        kit_box(
            cx,
            Kit::Count(tone),
            "",
            &Surface::default(),
            false,
            "",
            &if n > 99 {
                "99+".to_string()
            } else {
                n.to_string()
            },
        )
    } else if let Some(tone) = dot {
        kit_box(
            cx,
            Kit::Dot(Some(tone)),
            "",
            &Surface::default(),
            false,
            "",
            "<span></span>",
        )
    } else {
        String::new()
    };
    format!(
        "<span class=\"dodai-badged\"><button class=\"dodai-btn dodai-btn--ghost dodai-btn--md dodai-btn--icon\">{}</button>{badge}</span>",
        icon(cx, id, 18, false)
    )
}

fn knob_path(pts: &[(f32, f32)]) -> String {
    let mut d = String::new();
    for (i, (x, y)) in pts.iter().enumerate() {
        d.push_str(if i == 0 { "M" } else { "L" });
        d.push_str(&format!("{x:.2} {y:.2} "));
    }
    d
}

/// The inside of a rotary knob's SVG at `frac` (0..=1).
pub fn knob_svg(theme: &Theme, size: f32, frac: f32, disabled: bool) -> String {
    let st = theme.knob(disabled);
    let g = KnobGeometry::new(size);
    let c = size / 2.0;
    let frac = frac.clamp(0.0, 1.0);
    let track = knob_path(&arc_points(c, c, g.r_ring, 0.0, 1.0));
    let mut s = format!(
        "<path d=\"{track}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/>",
        st.track.to_css(),
        g.ring
    );
    if frac > 0.0 {
        let arc = knob_path(&arc_points(c, c, g.r_ring, 0.0, frac));
        if let Some((col, r)) = st.glow {
            s.push_str(&format!(
                "<path d=\"{arc}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" opacity=\"0.5\" style=\"filter:blur({}px)\"/>",
                col.to_css(),
                g.ring + r * 0.5,
                (r * 0.5).max(1.0)
            ));
        }
        s.push_str(&format!(
            "<path d=\"{arc}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/>",
            st.fill.to_css(),
            g.ring
        ));
    }
    s.push_str(&format!(
        "<circle cx=\"{c}\" cy=\"{c}\" r=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\"/>",
        g.r_body,
        st.body.to_css(),
        st.body_edge.to_css(),
        st.border_width
    ));
    let th = knob_angle(frac);
    let (co, si) = (th.cos(), th.sin());
    s.push_str(&format!(
        "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"{}\" stroke-width=\"{}\"/>",
        c + co * g.r_body * 0.35,
        c + si * g.r_body * 0.35,
        c + co * g.r_body * 0.9,
        c + si * g.r_body * 0.9,
        st.tick.to_css(),
        g.tick
    ));
    s
}

/// A rotary knob; `attrs` go on the `<svg>`.
pub fn knob(
    theme: &Theme,
    value: f32,
    min: f32,
    max: f32,
    size: f32,
    disabled: bool,
    attrs: &str,
) -> String {
    let span = (max - min).max(f32::EPSILON);
    let svg = knob_svg(theme, size, (value - min) / span, disabled);
    let dim = if disabled {
        "opacity:.45;"
    } else {
        "cursor:ns-resize;"
    };
    format!(
        "<svg class=\"dodai-knob\" width=\"{size}\" height=\"{size}\" viewBox=\"0 0 {size} {size}\" style=\"{dim}touch-action:none;user-select:none\" role=\"slider\" aria-valuemin=\"{min}\" aria-valuemax=\"{max}\" aria-valuenow=\"{value}\" aria-disabled=\"{disabled}\" {attrs}>{svg}</svg>"
    )
}

fn gizmo_tone(p: &Palette, t: AxisTone) -> dodai_core::Color {
    match t {
        AxisTone::X => p.danger,
        AxisTone::Y => p.success,
        AxisTone::Z => p.primary,
    }
}

/// The inside of the orientation gizmo's SVG for an orbit camera at `yaw` and `pitch`.
pub fn gizmo_svg(theme: &Theme, size: f32, yaw: f32, pitch: f32) -> String {
    let p = &theme.palette;
    let layout = GizmoLayout::new(size);
    let placed = place(&Basis::from_orbit(yaw, pitch), &layout, &AxisId::DEFAULT);
    let [cx, cy] = layout.centre();
    let bw = theme.shape.border_width.max(1.0);
    let mut s = format!(
        "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" fill=\"{}\" fill-opacity=\"0.72\" stroke=\"{}\" stroke-width=\"{bw}\"/>",
        size / 2.0 - bw / 2.0,
        p.surface.to_css(),
        p.border_strong.to_css(),
    );
    for a in &placed {
        let op = if a.axis.positive() { 1.0 } else { 0.55 };
        s.push_str(&format!(
            "<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"{}\" stroke-opacity=\"{op}\" stroke-width=\"{}\" stroke-linecap=\"round\"/>",
            a.centre[0],
            a.centre[1],
            gizmo_tone(p, a.axis.tone()).to_css(),
            layout.stem
        ));
    }
    for a in &placed {
        let c = gizmo_tone(p, a.axis.tone());
        let (x, y) = (a.centre[0], a.centre[1]);
        if a.axis.positive() {
            s.push_str(&format!(
                "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{:.2}\" fill=\"{}\"/><text x=\"{x:.2}\" y=\"{y:.2}\" fill=\"{}\" font-size=\"{:.1}\" font-weight=\"700\" text-anchor=\"middle\" dominant-baseline=\"central\">{}</text>",
                a.radius,
                c.to_css(),
                theme.on(c).to_css(),
                a.radius * 2.0 * 0.55,
                a.axis.letter()
            ));
        } else {
            let w = (a.radius * 2.0 * 0.17).max(2.0);
            s.push_str(&format!(
                "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{:.2}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{w:.2}\"/>",
                a.radius - w / 2.0,
                c.to_css()
            ));
        }
    }
    let [hx, hy] = layout.home_centre();
    let hr = layout.home / 2.0;
    let k = hr * 0.55;
    s.push_str(&format!(
        "<circle cx=\"{hx:.2}\" cy=\"{hy:.2}\" r=\"{hr:.2}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{bw}\"/><path d=\"M{:.2} {hy:.2} L{hx:.2} {:.2} L{:.2} {hy:.2} M{:.2} {:.2} V{:.2} H{:.2} V{:.2}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.5\"/>",
        p.surface_raised.to_css(),
        p.border.to_css(),
        hx - k,
        hy - k,
        hx + k,
        hx - k * 0.7,
        hy - k * 0.2,
        hy + k * 0.8,
        hx + k * 0.7,
        hy - k * 0.2,
        p.text.to_css(),
    ));
    s
}

/// The orientation gizmo; `attrs` go on the `<svg>`.
pub fn gizmo(theme: &Theme, size: f32, yaw: f32, pitch: f32, attrs: &str) -> String {
    let svg = gizmo_svg(theme, size, yaw, pitch);
    format!(
        "<svg class=\"dodai-gizmo\" width=\"{size}\" height=\"{size}\" viewBox=\"0 0 {size} {size}\" style=\"cursor:pointer;touch-action:none;user-select:none\" {attrs}>{svg}</svg>"
    )
}

/// Options of a [`sparkline`] beyond its values.
#[derive(Clone, Debug, PartialEq)]
pub struct SparkExtra {
    /// Fills the area under the line.
    pub area: bool,
    /// Glow radius px under the line (`0` = none).
    pub glow: f32,
    /// A dashed reference line (mean, peak or a fixed value).
    pub guide: Option<dodai_core::math::SparkGuide>,
    /// How the values are drawn.
    pub style: dodai_core::math::SparkStyle,
    /// Stretches to the available width.
    pub fluid: bool,
    /// The shape at the line's tip (`Marker::None` hides it).
    pub marker: dodai_core::math::Marker,
    /// Draws the marker on every point.
    pub all_points: bool,
    /// Interpolated points per segment (`0` = straight).
    pub smooth: usize,
}

impl Default for SparkExtra {
    fn default() -> Self {
        Self {
            area: true,
            glow: 0.0,
            guide: None,
            style: dodai_core::math::SparkStyle::Line,
            fluid: false,
            marker: dodai_core::math::Marker::Dot,
            all_points: false,
            smooth: 0,
        }
    }
}

/// `pts` with `n` eased points between each pair (a smooth curve through the points). Pure.
pub fn smooth_points(pts: &[(f32, f32)], n: usize) -> Vec<(f32, f32)> {
    if n == 0 || pts.len() < 2 {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(pts.len() * (n + 1));
    for pair in pts.windows(2) {
        for k in 0..=n {
            let t = k as f32 / (n + 1) as f32;
            let e = (1.0 - (t * std::f32::consts::PI).cos()) / 2.0;
            out.push((
                pair[0].0 + (pair[1].0 - pair[0].0) * t,
                pair[0].1 + (pair[1].1 - pair[0].1) * e,
            ));
        }
    }
    out.push(pts[pts.len() - 1]);
    out
}

/// A sparkline: the values as a line over a faint area, in `w`×`h` px. With one label per value
/// each point gets a hover area showing its label, its value and the change from the point
/// before it (see [`spark_tip`](dodai_core::math::spark_tip)).
pub fn sparkline(
    vals: &[f32],
    labels: &[String],
    w: f32,
    h: f32,
    color: &str,
    needles: bool,
) -> String {
    sparkline_with(vals, labels, w, h, color, needles, &SparkExtra::default())
}

/// [`sparkline`] with the options of [`SparkExtra`].
pub fn sparkline_with(
    vals: &[f32],
    labels: &[String],
    w: f32,
    h: f32,
    color: &str,
    needles: bool,
    x: &SparkExtra,
) -> String {
    if vals.len() < 2 {
        return String::new();
    }
    let pad = 2.0;
    let (lo, hi) = dodai_core::math::extent(vals.iter().copied()).unwrap_or((0.0, 0.0));
    let m = vals.len();
    let at = |v: f32| pad + (1.0 - dodai_core::math::norm(v, lo, hi)) * (h - 2.0 * pad);
    let pts: Vec<(f32, f32)> = vals
        .iter()
        .enumerate()
        .map(|(i, v)| (i as f32 / (m - 1) as f32 * w, at(*v)))
        .collect();
    let curve = smooth_points(&pts, x.smooth);
    let (lx, ly) = pts[m - 1];
    // Needles: one 1px vertical line per value, centred in its column, as tall as a bar.
    use dodai_core::math::{Marker, SparkStyle};
    let style = if needles {
        SparkStyle::Needles
    } else {
        x.style
    };
    let body = match style {
        SparkStyle::Needles => {
            // One 1px vertical line per value, centred in its column, as tall as a bar.
            let col = w / m as f32;
            pts.iter()
                .enumerate()
                .map(|(i, (_, y))| {
                    let x = (i as f32 + 0.5) * col;
                    format!("<line class=\"dodai-spark-needle\" x1=\"{x:.2}\" y1=\"{y:.2}\" x2=\"{x:.2}\" y2=\"{h:.2}\"/>")
                })
                .collect::<String>()
        }
        SparkStyle::Bars | SparkStyle::WinLoss => {
            dodai_core::math::spark_columns(vals, w, h, style == SparkStyle::WinLoss)
                .iter()
                .map(|(x0, y0, x1, y1)| {
                    format!("<rect class=\"dodai-spark-bar\" x=\"{x0:.2}\" y=\"{y0:.2}\" width=\"{:.2}\" height=\"{:.2}\"/>", x1 - x0, y1 - y0)
                })
                .collect::<String>()
        }
        _ => {
            let guide = x
                .guide
                .and_then(|g| g.level(vals))
                .map(|v| {
                    let y = at(v.clamp(lo, hi));
                    format!("<line class=\"dodai-spark-guide\" x1=\"0\" y1=\"{y:.2}\" x2=\"{w:.2}\" y2=\"{y:.2}\"/>")
                })
                .unwrap_or_default();
            let stepped = if style == SparkStyle::Step {
                dodai_core::math::step_points(&curve)
            } else {
                curve.clone()
            };
            let line = svg_path(&stepped, 0.0, 0.0);
            let fill = if x.area && style != SparkStyle::Dots {
                format!(
                    "<path class=\"dodai-spark-area\" d=\"{line}L{w:.2} {h:.2} L0 {h:.2} Z\"/>"
                )
            } else {
                String::new()
            };
            let stroke = if style == SparkStyle::Dots {
                String::new()
            } else {
                format!("<path class=\"dodai-spark-line\" d=\"{line}\"/>")
            };
            let marks: Vec<(f32, f32)> = if x.marker == Marker::None && style != SparkStyle::Dots {
                Vec::new()
            } else if x.all_points || style == SparkStyle::Dots {
                pts.clone()
            } else {
                vec![(lx, ly)]
            };
            let dots: String = marks
                .iter()
                .map(|(px, py)| {
                    let shape = if x.marker == Marker::Dot || x.marker == Marker::None {
                        format!("<circle class=\"dodai-spark-tip\" cx=\"{px:.2}\" cy=\"{py:.2}\" r=\"2.6\"/>")
                    } else {
                        format!(
                            "<polygon class=\"dodai-spark-tip\" points=\"{}\"/>",
                            dodai_core::math::marker_points(x.marker, *px, *py, 3.0)
                                .iter()
                                .map(|(a, b)| format!("{a:.2},{b:.2}"))
                                .collect::<Vec<_>>()
                                .join(" ")
                        )
                    };
                    shape
                })
                .collect();
            format!("{guide}{fill}{stroke}{dots}")
        }
    };
    let width = if x.fluid {
        "100%".to_string()
    } else {
        format!("{w}px")
    };
    let glow = if x.glow > 0.0 {
        format!(";filter:drop-shadow(0 0 {}px {color})", x.glow)
    } else {
        String::new()
    };
    let svg_w = if x.fluid {
        "100%".to_string()
    } else {
        w.to_string()
    };
    let aspect = if x.fluid {
        " preserveAspectRatio=\"none\""
    } else {
        ""
    };
    let mut out = format!(
        "<span class=\"dodai-spark\" style=\"width:{width};height:{h}px;--spark:{color}{glow}\"><svg width=\"{svg_w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\"{aspect} aria-hidden=\"true\">{body}</svg>"
    );
    if labels.len() == m {
        out.push_str("<span class=\"dodai-spark-hits\">");
        for i in 0..m {
            let tip = esc(&dodai_core::math::spark_tip(vals, labels, i));
            out.push_str(&format!(
                "<span class=\"dodai-tip dodai-spark-hit\" data-tip=\"{tip}\"></span>"
            ));
        }
        out.push_str("</span>");
    }
    out.push_str("</span>");
    out
}

/// The SVG path of a ring slice from turn `a0` to `a1` (0 = top, clockwise; a full turn is
/// drawn as two halves), between radii `r_in` and `r_out` around `(c, c)`. Pure.
fn slice_path(c: f32, r_out: f32, r_in: f32, a0: f32, a1: f32) -> String {
    let pt = |r: f32, t: f32| {
        let a = t * std::f32::consts::TAU;
        (c + r * a.sin(), c - r * a.cos())
    };
    let a1 = if a1 - a0 >= 0.9999 { a0 + 0.9999 } else { a1 };
    let large = i32::from(a1 - a0 > 0.5);
    let (ox0, oy0) = pt(r_out, a0);
    let (ox1, oy1) = pt(r_out, a1);
    if r_in <= 0.0 {
        return format!(
            "M{c:.2} {c:.2} L{ox0:.2} {oy0:.2} A{r_out:.2} {r_out:.2} 0 {large} 1 {ox1:.2} {oy1:.2} Z"
        );
    }
    let (ix0, iy0) = pt(r_in, a0);
    let (ix1, iy1) = pt(r_in, a1);
    format!(
        "M{ox0:.2} {oy0:.2} A{r_out:.2} {r_out:.2} 0 {large} 1 {ox1:.2} {oy1:.2} L{ix1:.2} {iy1:.2} A{r_in:.2} {r_in:.2} 0 {large} 0 {ix0:.2} {iy0:.2} Z"
    )
}

/// A pie, or with `hole` > 0 a donut, of `slices` in `size` px. Each slice shows a popup on
/// hover (`popup`); the `selected` one is outlined, the others dim, and its popup stays open.
/// `on_select` is an attribute template (`{i}` = the slice index) put on every slice, e.g.
/// `onclick="pick({i})"`; the app owns the selection. `legend` adds a key beside the disc.
#[allow(clippy::too_many_arguments)] // one markup function; the builder is the friendly entry
pub fn pie(
    cx: &Cx,
    slices: &[(String, f32)],
    size: f32,
    hole: f32,
    legend: bool,
    popup: bool,
    selected: Option<usize>,
    on_select: Option<&str>,
) -> String {
    pie_with(
        cx,
        slices,
        size,
        hole,
        legend,
        popup,
        selected,
        on_select,
        &PieExtra::default(),
    )
}

/// Options of a [`pie`] beyond its slices.
#[derive(Clone, Debug, PartialEq)]
pub struct PieExtra {
    /// Slice colours, cycled (empty: the theme's series colours).
    pub colors: Vec<dodai_core::Color>,
    /// Straight gap between slices px.
    pub gap: f32,
    /// Pushes every slice outward by this many px.
    pub explode: f32,
    /// Text in the centre (the first line is the headline).
    pub center: Option<String>,
    /// Outline of the selected slice (default: the accent).
    pub selected_color: Option<dodai_core::Color>,
    /// Radius follows the value (a rose / polar-area chart).
    pub rose: bool,
    /// `(start, sweep)` in turns: draws only `sweep` of a full turn, from `start`.
    pub arc: (f32, f32),
}

impl Default for PieExtra {
    fn default() -> Self {
        Self {
            colors: Vec::new(),
            gap: 0.0,
            explode: 0.0,
            center: None,
            selected_color: None,
            rose: false,
            arc: (0.0, 1.0),
        }
    }
}

/// [`pie`] with the options of [`PieExtra`].
#[allow(clippy::too_many_arguments)] // one markup function; the builder is the friendly entry
pub fn pie_with(
    cx: &Cx,
    slices: &[(String, f32)],
    size: f32,
    hole: f32,
    legend: bool,
    popup: bool,
    selected: Option<usize>,
    on_select: Option<&str>,
    x: &PieExtra,
) -> String {
    let total: f32 = slices.iter().map(|(_, v)| v.max(0.0)).sum();
    let r = size / 2.0 - 2.0;
    let mut acc = 0.0;
    let mut out = format!(
        "<span class=\"dodai-pie\"><span class=\"dodai-pie-disc\" style=\"width:{size}px;height:{size}px\">"
    );
    for (i, (name, v)) in slices.iter().enumerate() {
        let v = v.max(0.0);
        let (a0, a1) = if total > 0.0 {
            (
                x.arc.0 + acc / total * x.arc.1,
                x.arc.0 + (acc + v) / total * x.arc.1,
            )
        } else {
            (0.0, 0.0)
        };
        acc += v;
        if a1 <= a0 {
            continue;
        }
        let ink = if x.colors.is_empty() {
            cx.theme.palette.series_at(i)
        } else {
            x.colors[i % x.colors.len()]
        };
        let col = ink.to_css();
        let tip = if popup {
            format!(
                " data-tip=\"{}\"",
                esc(&dodai_core::math::pie_tip(
                    name,
                    v,
                    total,
                    on_select.map(|_| selected == Some(i))
                ))
            )
        } else {
            String::new()
        };
        let state = match selected {
            Some(s) if s == i => " is-open dodai-pie-picked",
            Some(_) => " dodai-pie-dim",
            None => "",
        };
        let attrs = on_select.map_or_else(String::new, |t| t.replace("{i}", &i.to_string()));
        let ro = if x.rose {
            r * (v / slices
                .iter()
                .map(|s| s.1)
                .fold(f32::MIN, f32::max)
                .max(f32::EPSILON))
            .sqrt()
        } else {
            r
        };
        let d = slice_path(size / 2.0, ro, ro * hole.clamp(0.0, 0.95), a0, a1);
        let mid = (a0 + a1) / 2.0 * std::f32::consts::TAU;
        let shift = format!(
            "transform:translate({:.2}px,{:.2}px)",
            x.explode.clamp(0.0, 10.0) * mid.sin(),
            -x.explode.clamp(0.0, 10.0) * mid.cos()
        );
        let edge = if x.gap > 0.0 {
            format!(
                " stroke=\"var(--dodai-surface,#000)\" stroke-width=\"{}\"",
                x.gap
            )
        } else if let (Some(c), true) = (x.selected_color, selected == Some(i)) {
            format!(" stroke=\"{}\" stroke-width=\"2\"", c.to_css())
        } else {
            String::new()
        };
        out.push_str(&format!(
            "<span class=\"dodai-tip dodai-pie-slice{state}\"{tip}><svg width=\"{size}\" height=\"{size}\" viewBox=\"0 0 {size} {size}\" style=\"{shift}\"><path d=\"{d}\" fill=\"{col}\"{edge} {attrs}/></svg></span>"
        ));
    }
    if let Some(text) = &x.center {
        let mut lines = text.lines();
        let head = esc(lines.next().unwrap_or_default());
        let rest: String = lines
            .map(|l| format!("<small>{}</small>", esc(l)))
            .collect();
        out.push_str(&format!(
            "<span class=\"dodai-pie-center\"><b>{head}</b>{rest}</span>"
        ));
    }
    out.push_str("</span>");
    if legend {
        out.push_str("<span class=\"dodai-pie-legend\">");
        for (i, (name, v)) in slices.iter().enumerate() {
            let pct = if total > 0.0 {
                v.max(0.0) / total * 100.0
            } else {
                0.0
            };
            out.push_str(&format!(
                "<span><i style=\"background:{}\"></i>{} · {}%</span>",
                cx.theme.palette.series_at(i).to_css(),
                esc(name),
                dodai_core::math::fmt_num(pct)
            ));
        }
        out.push_str("</span>");
    }
    out.push_str("</span>");
    out
}

/// A key figure: `label`, the `value` text, the change from the previous value as a percentage
/// (`good` colours it as good news) and the trend `spark` markup under the number.
pub fn kpi_tile(label: &str, value: &str, change: Option<(f32, bool)>, spark: &str) -> String {
    let chip = change.map_or_else(String::new, |(d, good)| {
        let class = if d.abs() < 0.05 {
            "dodai-kpi-flat"
        } else if good {
            "dodai-kpi-good"
        } else {
            "dodai-kpi-bad"
        };
        format!(
            "<span class=\"dodai-kpi-chip {class}\">{}</span>",
            dodai_core::math::kpi_chip(d)
        )
    });
    format!(
        "<div class=\"dodai-kpi\"><div class=\"dodai-kpi-label\">{}</div><div class=\"dodai-kpi-row\"><span class=\"dodai-kpi-value\">{}</span>{chip}</div>{spark}</div>",
        esc(label),
        esc(value)
    )
}

/// A chart scene (filled polygons, then strokes, in a `w`×`h` px box) as an inline SVG.
pub fn plot(p: &dodai_charts::scene::Plot) -> String {
    let pts = |v: &[(f32, f32)]| {
        v.iter()
            .map(|(x, y)| format!("{x:.1},{y:.1}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let fills: String = p
        .fills
        .iter()
        .map(|f| {
            format!(
                "<polygon fill=\"{}\" points=\"{}\"/>",
                f.color.to_css(),
                pts(&f.points)
            )
        })
        .collect();
    let lines: String = p
        .lines
        .iter()
        .map(|l| {
            format!(
                "<polyline fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\" stroke-linecap=\"round\" points=\"{}\"/>",
                l.color.to_css(),
                l.width,
                pts(&l.points)
            )
        })
        .collect();
    format!(
        "<svg class=\"dodai-chart\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" style=\"flex:none\" role=\"img\">{fills}{lines}</svg>",
        w = p.w,
        h = p.h
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use dodai_core::themes;

    fn cx(t: &Theme) -> Cx<'_> {
        Cx {
            theme: t,
            surface: Surface::NONE,
        }
    }

    #[test]
    fn a_menu_marks_rows_and_escapes_labels() {
        let t = themes::cyberpunk::yellow();
        let rows = [
            MenuRow {
                label: "<Cut>",
                shortcut: Some("⌘X"),
                ..Default::default()
            },
            MenuRow {
                separator: true,
                ..Default::default()
            },
            MenuRow {
                label: "Delete",
                danger: true,
                disabled: true,
                checked: true,
                ..Default::default()
            },
        ];
        let h = menu(&cx(&t), &rows, &|i| format!("data-i=\"{i}\""));
        assert!(h.contains("&lt;Cut&gt;") && h.contains("dodai-menu__key"));
        assert_eq!(h.matches("role=\"separator\"").count(), 1);
        assert!(
            h.contains("dodai-menu__item--danger dodai-menu__item--disabled")
                || h.contains("dodai-menu__item--disabled dodai-menu__item--danger")
        );
        assert!(h.contains("data-i=\"2\"") && h.contains("tabindex=\"0\""));
    }

    #[test]
    fn text_is_escaped() {
        assert_eq!(
            esc("<a href=\"x\">&</a>"),
            "&lt;a href=&quot;x&quot;&gt;&amp;&lt;/a&gt;"
        );
        assert!(tag(Tone::Info, false, "<b>").contains("&lt;b&gt;"));
    }

    #[test]
    fn buttons_carry_variant_size_and_state() {
        let t = themes::all().remove(0);
        let c = cx(&t);
        let b = Btn {
            variant: Some(ButtonVariant::Danger),
            size: Some(ControlSize::Large),
            disabled: true,
            ..Btn::default()
        };
        let h = button(&c, &b, &Surface::default(), "data-a=\"x\"", "Go");
        assert!(h.contains("dodai-btn--danger") && h.contains("dodai-btn--lg"));
        assert!(h.contains(" disabled") && h.contains("data-a=\"x\"") && h.contains(">Go<"));
    }

    #[test]
    fn slider_and_progress_fill() {
        let o = SliderOpts {
            min: 0.0,
            max: 1.0,
            step: 0.01,
            ..SliderOpts::default()
        };
        assert!(slider(0.25, &o, "").contains("--v:25%"));
        assert!(progress(2.0, None).contains("--v:100%"));
    }

    #[test]
    fn rating_fills_whole_stars_and_rounds_halves_up() {
        assert_eq!(star_fills(3.5, 5), vec![true, true, true, true, false]);
        assert_eq!(star_fills(-2.0, 2), vec![false; 2]);
    }

    #[test]
    fn pagination_shows_a_window_with_gaps() {
        assert!(page_slots(0, 0).is_empty());
        let s = page_slots(4, 20);
        assert_eq!((s[0], s[s.len() - 1]), (Some(0), Some(19)));
        assert!(s.contains(&None) && s.contains(&Some(4)));
    }

    #[test]
    fn each_spinner_style_has_a_class_and_styled_cells() {
        assert_eq!(spinner_cells(SpinnerStyle::Ring, 24.0), ("ring", vec![]));
        assert_eq!(spinner_cells(SpinnerStyle::Grid, 24.0).1.len(), 9);
        let (_, cells) = spinner_cells(SpinnerStyle::Steps, 24.0);
        assert!(cells[0].ends_with("animation-delay:0.000s"));
    }

    #[test]
    fn components_render_their_markup() {
        let t = themes::all().remove(0);
        let c = cx(&t);
        let h = [
            kit_box(
                &c,
                Kit::Card(CardVariant::Elevated),
                "",
                &Surface::default(),
                false,
                "",
                "x",
            ),
            pagination(&c, 3, 1, &|i| format!("data-a=\"{i}\"")),
            steps(
                &c,
                &[
                    StepItem {
                        title: "One",
                        detail: None,
                    },
                    StepItem {
                        title: "Two",
                        detail: Some("d"),
                    },
                ],
                1,
            ),
            skeleton(0, 16),
            stepper(0, 0, 20, "", ""),
        ]
        .concat();
        for want in [
            "dodai-kit--card",
            "dodai-kit--elevated",
            "dodai-pager",
            "dodai-steps__line",
            "dodai-skeleton",
            "disabled",
        ] {
            assert!(h.contains(want), "missing {want}");
        }
    }

    #[test]
    fn the_gizmo_svg_has_the_disc_stems_balls_and_home() {
        let t = themes::all().remove(0);
        let s = gizmo_svg(&t, 130.0, 0.6, 0.45);
        assert_eq!(s.matches("<line").count(), AxisId::DEFAULT.len());
        assert!(s.contains(">X<") && s.contains("<path"));
    }

    #[test]
    fn sparkline_hover_has_one_area_per_labelled_point() {
        let l: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
        let h = sparkline(&[1.0, 3.0, 2.0], &l, 96.0, 28.0, "red", false);
        assert_eq!(h.matches("dodai-spark-hit\"").count(), 3);
        assert!(h.contains("before  1  a"));
        // no labels, no hover areas; fewer than two values, nothing
        assert!(!sparkline(&[1.0, 3.0], &[], 96.0, 28.0, "red", false).contains("data-tip"));
        assert_eq!(sparkline(&[1.0], &[], 96.0, 28.0, "red", false), "");
        let n = sparkline(&[1.0, 3.0, 2.0], &[], 96.0, 28.0, "red", true);
        assert_eq!(n.matches("dodai-spark-needle").count(), 3);
    }

    #[test]
    fn pie_slices_carry_popups_selection_and_events() {
        let t = themes::cyberpunk::yellow();
        let sl = vec![("A".to_string(), 3.0), ("B".to_string(), 1.0)];
        let h = pie(
            &cx(&t),
            &sl,
            100.0,
            0.6,
            true,
            true,
            Some(1),
            Some("onclick=\"p({i})\""),
        );
        assert_eq!(
            h.matches("<span class=\"dodai-tip dodai-pie-slice").count(),
            2
        );
        assert!(h.contains("A&#10;3  75%") || h.contains("A\n3  75%"));
        assert!(h.contains("onclick=\"p(0)\"") && h.contains("onclick=\"p(1)\""));
        assert!(h.contains("is-open dodai-pie-picked") && h.contains("dodai-pie-dim"));
        assert!(h.contains("click to deselect") && h.contains("click to select"));
        assert!(h.contains("dodai-pie-legend"));
        let off = pie(&cx(&t), &sl, 100.0, 0.0, false, false, None, None);
        assert!(!off.contains("data-tip") && !off.contains("dodai-pie-legend"));
    }

    #[test]
    fn slice_paths_close_and_full_turns_do_not_collapse() {
        assert!(slice_path(50.0, 40.0, 0.0, 0.0, 0.25).starts_with("M50.00 50.00 L50.00 10.00"));
        assert!(slice_path(50.0, 40.0, 20.0, 0.0, 1.0).contains("A40.00 40.00 0 1 1"));
    }

    #[test]
    fn kpi_tile_colours_the_change_by_whether_it_is_good() {
        assert!(kpi_tile("q", "5", Some((25.0, true)), "").contains("dodai-kpi-good"));
        assert!(kpi_tile("q", "5", Some((25.0, false)), "").contains("dodai-kpi-bad"));
        assert!(kpi_tile("q", "5", Some((0.0, true)), "").contains("dodai-kpi-flat"));
    }
}
