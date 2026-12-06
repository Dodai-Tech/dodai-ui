//! Components that mostly carry state and behaviour (a follow, a feed, a scroll spy, a shell).
//! Each renders its root element with its properties as `data-*` attributes, plus slots for
//! nested markup; the page's script and `components.css` act on them. The names are the spec's
//! (`docs/NAMING.md`).

use crate::components::Render;
use crate::html::Cx;
use crate::props::Extras;

fn list<T: ToString>(items: impl IntoIterator<Item = T>) -> String {
    items
        .into_iter()
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// An orientation gizmo: round, with axis handles and a home button.
#[derive(Clone, Debug, Default)]
pub struct AxisGizmo {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
    basis: String,
}

impl AxisGizmo {
    /// A new one.
    pub fn new(basis: impl Into<String>) -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
            basis: basis.into(),
        }
    }
    /// Sets `size`.
    #[must_use]
    pub fn size(mut self, v: f32) -> Self {
        self.ex.data("size", v.to_string());
        self
    }
    /// Sets `axes`.
    #[must_use]
    pub fn axes(mut self, v: impl IntoIterator<Item = impl std::fmt::Debug>) -> Self {
        self.ex.data(
            "axes",
            v.into_iter()
                .map(|i| format!("{i:?}"))
                .collect::<Vec<_>>()
                .join(","),
        );
        self
    }
    /// Sets `home`.
    #[must_use]
    pub fn on_home(mut self, template: impl Into<String>) -> Self {
        self.ex.on("home", template);
        self
    }
    /// Sets `select`.
    #[must_use]
    pub fn on_select(mut self, template: impl Into<String>) -> Self {
        self.ex.on("select", template);
        self
    }
    /// Sets `drag`.
    #[must_use]
    pub fn on_drag(mut self, template: impl Into<String>) -> Self {
        self.ex.on("drag", template);
        self
    }
}

impl Render for AxisGizmo {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        if !self.basis.is_empty() {
            s.push_str(&format!(
                "<span class=\"dodai-axis-gizmo__basis\">{}</span>",
                crate::html::esc(&self.basis)
            ));
        }
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-axis-gizmo\">{s}</div>"))
    }
}

/// One column of a data table.
#[derive(Clone, Debug, Default)]
pub struct Column {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
    title: String,
}

impl Column {
    /// A new one.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
            title: title.into(),
        }
    }
    /// Sets `width`.
    #[must_use]
    pub fn width(mut self, v: f32) -> Self {
        self.ex.data("width", v.to_string());
        self
    }
    /// Sets `sortable`.
    #[must_use]
    pub fn sortable(mut self, on: bool) -> Self {
        self.ex.flag("sortable", on);
        self
    }
    /// Sets `numeric`.
    #[must_use]
    pub fn numeric(mut self, on: bool) -> Self {
        self.ex.flag("numeric", on);
        self
    }
}

impl Render for Column {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        if !self.title.is_empty() {
            s.push_str(&format!(
                "<span class=\"dodai-column__title\">{}</span>",
                crate::html::esc(&self.title)
            ));
        }
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-column\">{s}</div>"))
    }
}

/// A date range with a start and an end time.
#[derive(Clone, Debug, Default)]
pub struct DateTimeRangePicker {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
    year: String,
}

impl DateTimeRangePicker {
    /// A new one.
    pub fn new(year: i32) -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
            year: year.to_string(),
        }
    }
    /// Sets `range`.
    #[must_use]
    pub fn range(mut self, v: impl std::fmt::Debug) -> Self {
        self.ex.data("range", format!("{v:?}"));
        self
    }
    /// Sets `start_time`.
    #[must_use]
    pub fn start_time(mut self, hour: u32, minute: u32) -> Self {
        self.ex.data("start-time", format!("{hour}:{minute:02}"));
        self
    }
    /// Sets `end_time`.
    #[must_use]
    pub fn end_time(mut self, hour: u32, minute: u32) -> Self {
        self.ex.data("end-time", format!("{hour}:{minute:02}"));
        self
    }
    /// Sets `twelve_hour`.
    #[must_use]
    pub fn twelve_hour(mut self, on: bool) -> Self {
        self.ex.flag("twelve-hour", on);
        self
    }
    /// Sets `minute_step`.
    #[must_use]
    pub fn minute_step(mut self, v: u32) -> Self {
        self.ex.data("minute-step", v.to_string());
        self
    }
    /// Sets `select`.
    #[must_use]
    pub fn on_select(mut self, template: impl Into<String>) -> Self {
        self.ex.on("select", template);
        self
    }
    /// Sets `month`.
    #[must_use]
    pub fn on_month(mut self, template: impl Into<String>) -> Self {
        self.ex.on("month", template);
        self
    }
    /// Sets `start_time`.
    #[must_use]
    pub fn on_start_time(mut self, template: impl Into<String>) -> Self {
        self.ex.on("start_time", template);
        self
    }
    /// Sets `end_time`.
    #[must_use]
    pub fn on_end_time(mut self, template: impl Into<String>) -> Self {
        self.ex.on("end_time", template);
        self
    }
}

impl Render for DateTimeRangePicker {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        if !self.year.is_empty() {
            s.push_str(&format!(
                "<span class=\"dodai-date-time-range-picker__year\">{}</span>",
                crate::html::esc(&self.year)
            ));
        }
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex.apply(
            cx,
            format!("<div class=\"dodai-date-time-range-picker\">{s}</div>"),
        )
    }
}

/// Chooses the design system.
#[derive(Clone, Debug, Default)]
pub struct DesignSystemSelector {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl DesignSystemSelector {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `popup_surface`.
    #[must_use]
    pub fn popup_surface(mut self, v: impl std::fmt::Debug) -> Self {
        self.ex.data("popup-surface", format!("{v:?}"));
        self
    }
}

impl Render for DesignSystemSelector {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex.apply(
            cx,
            format!("<div class=\"dodai-design-system-selector\">{s}</div>"),
        )
    }
}

/// The theme provider of a subtree.
#[derive(Clone, Debug, Default)]
pub struct DodaiTheme {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl DodaiTheme {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `theme`.
    #[must_use]
    pub fn theme(mut self, on: bool) -> Self {
        self.ex.flag("theme", on);
        self
    }
    /// Sets `switcher`.
    #[must_use]
    pub fn switcher(mut self, on: bool) -> Self {
        self.ex.flag("switcher", on);
        self
    }
    /// Sets `tone`.
    #[must_use]
    pub fn tone(mut self, v: impl std::fmt::Debug) -> Self {
        self.ex.data("tone", format!("{v:?}"));
        self
    }
}

impl Render for DodaiTheme {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-dodai-theme\">{s}</div>"))
    }
}

/// A tooltip in the design's own style.
#[derive(Clone, Debug, Default)]
pub struct DodaiTooltip {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl DodaiTooltip {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `text`.
    #[must_use]
    pub fn text(mut self, v: impl Into<String>) -> Self {
        self.ex.data("text", v);
        self
    }
}

impl Render for DodaiTooltip {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-dodai-tooltip\">{s}</div>"))
    }
}

/// Wraps a subtree so every component inside uses one entry animation.
#[derive(Clone, Debug, Default)]
pub struct EntryScope {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
    kind: String,
}

impl EntryScope {
    /// A new one.
    pub fn new(kind: impl Into<String>) -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
            kind: kind.into(),
        }
    }
    /// Sets `key`.
    #[must_use]
    pub fn key(mut self, v: impl Into<String>) -> Self {
        self.ex.data("key", v);
        self
    }
    /// Sets `delay`.
    #[must_use]
    pub fn delay(mut self, v: impl std::fmt::Debug) -> Self {
        self.ex.data("delay", format!("{v:?}"));
        self
    }
}

impl Render for EntryScope {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        if !self.kind.is_empty() {
            s.push_str(&format!(
                "<span class=\"dodai-entry-scope__kind\">{}</span>",
                crate::html::esc(&self.kind)
            ));
        }
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-entry-scope\">{s}</div>"))
    }
}

/// A source of samples fed from outside.
#[derive(Clone, Debug, Default)]
pub struct Feed {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl Feed {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `push`.
    #[must_use]
    pub fn push(mut self, v: f32) -> Self {
        self.ex.data("push", v.to_string());
        self
    }
    /// Sets `push_all`.
    #[must_use]
    pub fn push_all(mut self, v: impl IntoIterator<Item = impl ToString>) -> Self {
        self.ex.data("push-all", list(v));
        self
    }
}

impl Render for Feed {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-feed\">{s}</div>"))
    }
}

/// How one component follows its data and its pointer.
#[derive(Clone, Debug, Default)]
pub struct Follow {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl Follow {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `animate`.
    #[must_use]
    pub fn animate(mut self, on: bool) -> Self {
        self.ex.flag("animate", on);
        self
    }
    /// Sets `interactive`.
    #[must_use]
    pub fn interactive(mut self, on: bool) -> Self {
        self.ex.flag("interactive", on);
        self
    }
    /// Sets `self_moving`.
    #[must_use]
    pub fn self_moving(mut self, on: bool) -> Self {
        self.ex.flag("self-moving", on);
        self
    }
    /// Sets `focus`.
    #[must_use]
    pub fn on_focus(mut self, template: impl Into<String>) -> Self {
        self.ex.on("focus", template);
        self
    }
    /// Sets `select`.
    #[must_use]
    pub fn on_select(mut self, template: impl Into<String>) -> Self {
        self.ex.on("select", template);
        self
    }
    /// Sets `select_fn`.
    #[must_use]
    pub fn select_fn(mut self, on: bool) -> Self {
        self.ex.flag("select-fn", on);
        self
    }
    /// Sets `popup_parts`.
    #[must_use]
    pub fn popup_parts(mut self, on: bool) -> Self {
        self.ex.flag("popup-parts", on);
        self
    }
    /// Sets `popup_on`.
    #[must_use]
    pub fn popup_on(mut self, on: bool) -> Self {
        self.ex.flag("popup-on", on);
        self
    }
    /// Sets `selected_value`.
    #[must_use]
    pub fn selected_value(mut self, on: bool) -> Self {
        self.ex.flag("selected-value", on);
        self
    }
    /// Sets `response`.
    #[must_use]
    pub fn response(mut self, v: impl std::fmt::Debug) -> Self {
        self.ex.data("response", format!("{v:?}"));
        self
    }
}

impl Render for Follow {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-follow\">{s}</div>"))
    }
}

/// A picture with glass panels over it.
#[derive(Clone, Debug, Default)]
pub struct FrostedScene {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl FrostedScene {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `mesh`.
    #[must_use]
    pub fn mesh(mut self, id: impl Into<String>, width: f32, height: f32) -> Self {
        self.ex
            .data("mesh", format!("{} {width} {height}", id.into()));
        self
    }
    /// Sets `pixels`.
    #[must_use]
    pub fn pixels(mut self, id: impl Into<String>, width: u32, height: u32) -> Self {
        self.ex
            .data("pixels", format!("{} {width} {height}", id.into()));
        self
    }
    /// Sets `radius`.
    #[must_use]
    pub fn radius(mut self, v: f32) -> Self {
        self.ex.data("radius", v.to_string());
        self
    }
    /// Sets `panel`.
    #[must_use]
    pub fn panel(mut self, html: impl Into<String>) -> Self {
        self.slots.push(("panel", html.into()));
        self
    }
}

impl Render for FrostedScene {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-frosted-scene\">{s}</div>"))
    }
}

/// The box of an input field.
#[derive(Clone, Debug, Default)]
pub struct InputBox {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl InputBox {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `focused`.
    #[must_use]
    pub fn focused(mut self, on: bool) -> Self {
        self.ex.flag("focused", on);
        self
    }
    /// Sets `placeholder`.
    #[must_use]
    pub fn placeholder(mut self, v: impl Into<String>) -> Self {
        self.ex.data("placeholder", v);
        self
    }
}

impl Render for InputBox {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-input-box\">{s}</div>"))
    }
}

/// The pointer behaviour of a component.
#[derive(Clone, Debug, Default)]
pub struct Interact {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl Interact {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
}

impl Render for Interact {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-interact\">{s}</div>"))
    }
}

/// Builds its content when it nears the viewport.
#[derive(Clone, Debug, Default)]
pub struct Lazy {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl Lazy {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `margin`.
    #[must_use]
    pub fn margin(mut self, v: f32) -> Self {
        self.ex.data("margin", v.to_string());
        self
    }
}

impl Render for Lazy {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-lazy\">{s}</div>"))
    }
}

/// A sliding window over a feed of samples.
#[derive(Clone, Debug, Default)]
pub struct Live {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
    capacity: String,
}

impl Live {
    /// A new one.
    pub fn new(capacity: u32) -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
            capacity: capacity.to_string(),
        }
    }
    /// Sets `prefilled`.
    #[must_use]
    pub fn prefilled(mut self, v: u32) -> Self {
        self.ex.data("prefilled", v.to_string());
        self
    }
    /// Sets `attach`.
    #[must_use]
    pub fn attach(mut self, v: impl std::fmt::Debug) -> Self {
        self.ex.data("attach", format!("{v:?}"));
        self
    }
    /// Sets `push`.
    #[must_use]
    pub fn push(mut self, v: f32) -> Self {
        self.ex.data("push", v.to_string());
        self
    }
    /// Sets `advance`.
    #[must_use]
    pub fn advance(mut self, v: f32) -> Self {
        self.ex.data("advance", v.to_string());
        self
    }
    /// Sets `values`.
    #[must_use]
    pub fn values(mut self, on: bool) -> Self {
        self.ex.flag("values", on);
        self
    }
    /// Sets `scroll`.
    #[must_use]
    pub fn scroll(mut self, on: bool) -> Self {
        self.ex.flag("scroll", on);
        self
    }
}

impl Render for Live {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        if !self.capacity.is_empty() {
            s.push_str(&format!(
                "<span class=\"dodai-live__capacity\">{}</span>",
                crate::html::esc(&self.capacity)
            ));
        }
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-live\">{s}</div>"))
    }
}

/// A sidebar and content that collapse to a rail below a width.
#[derive(Clone, Debug, Default)]
pub struct ResponsiveShell {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl ResponsiveShell {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `sidebar`.
    #[must_use]
    pub fn sidebar(mut self, html: impl Into<String>) -> Self {
        self.slots.push(("sidebar", html.into()));
        self
    }
    /// Sets `content`.
    #[must_use]
    pub fn content(mut self, html: impl Into<String>) -> Self {
        self.slots.push(("content", html.into()));
        self
    }
    /// Sets `breakpoint`.
    #[must_use]
    pub fn breakpoint(mut self, v: f32) -> Self {
        self.ex.data("breakpoint", v.to_string());
        self
    }
    /// Sets `sidebar_width`.
    #[must_use]
    pub fn sidebar_width(mut self, v: f32) -> Self {
        self.ex.data("sidebar-width", v.to_string());
        self
    }
    /// Sets `rail`.
    #[must_use]
    pub fn rail(mut self, html: impl Into<String>) -> Self {
        self.slots.push(("rail", html.into()));
        self
    }
    /// Sets `rail_width`.
    #[must_use]
    pub fn rail_width(mut self, v: f32) -> Self {
        self.ex.data("rail-width", v.to_string());
        self
    }
    /// Sets `collapsed`.
    #[must_use]
    pub fn collapsed(mut self, on: bool) -> Self {
        self.ex.flag("collapsed", on);
        self
    }
    /// Sets `menu_label`.
    #[must_use]
    pub fn menu_label(mut self, v: impl Into<String>) -> Self {
        self.ex.data("menu-label", v);
        self
    }
    /// Sets `collapse`.
    #[must_use]
    pub fn collapse(mut self, on: bool) -> Self {
        self.ex.flag("collapse", on);
        self
    }
    /// Sets `collapse`.
    #[must_use]
    pub fn on_collapse(mut self, template: impl Into<String>) -> Self {
        self.ex.on("collapse", template);
        self
    }
}

impl Render for ResponsiveShell {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex.apply(
            cx,
            format!("<div class=\"dodai-responsive-shell\">{s}</div>"),
        )
    }
}

/// A tooltip with a heading, a body and a footer.
#[derive(Clone, Debug, Default)]
pub struct RichTooltip {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl RichTooltip {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
}

impl Render for RichTooltip {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-rich-tooltip\">{s}</div>"))
    }
}

/// Tracks which section of a scrolled page is current.
#[derive(Clone, Debug, Default)]
pub struct ScrollSpy {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl ScrollSpy {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `pin`.
    #[must_use]
    pub fn pin(mut self, v: impl Into<String>) -> Self {
        self.ex.data("pin", v);
        self
    }
    /// Sets `release`.
    #[must_use]
    pub fn release(mut self, on: bool) -> Self {
        self.ex.flag("release", on);
        self
    }
    /// Sets `current`.
    #[must_use]
    pub fn current(mut self, on: bool) -> Self {
        self.ex.flag("current", on);
        self
    }
}

impl Render for ScrollSpy {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-scroll-spy\">{s}</div>"))
    }
}

/// One option of a select.
#[derive(Clone, Debug, Default)]
pub struct SelectOption {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
    label: String,
}

impl SelectOption {
    /// A new one.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
            label: label.into(),
        }
    }
    /// Sets `swatches`.
    #[must_use]
    pub fn swatches(mut self, v: impl IntoIterator<Item = impl ToString>) -> Self {
        self.ex.data("swatches", list(v));
        self
    }
}

impl Render for SelectOption {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        if !self.label.is_empty() {
            s.push_str(&format!(
                "<span class=\"dodai-select-option__label\">{}</span>",
                crate::html::esc(&self.label)
            ));
        }
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-select-option\">{s}</div>"))
    }
}

/// The mark that shows a selection.
#[derive(Clone, Debug, Default)]
pub struct SelectionMarker {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl SelectionMarker {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `fill`.
    #[must_use]
    pub fn fill(mut self, v: impl std::fmt::Debug) -> Self {
        self.ex.data("fill", format!("{v:?}"));
        self
    }
    /// Sets `underline`.
    #[must_use]
    pub fn underline(mut self, v: impl std::fmt::Debug) -> Self {
        self.ex.data("underline", format!("{v:?}"));
        self
    }
}

impl Render for SelectionMarker {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex.apply(
            cx,
            format!("<div class=\"dodai-selection-marker\">{s}</div>"),
        )
    }
}

/// The row that holds selectable items and their marker.
#[derive(Clone, Debug, Default)]
pub struct SelectionTrack {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl SelectionTrack {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `container`.
    #[must_use]
    pub fn container(mut self, on: bool) -> Self {
        self.ex.flag("container", on);
        self
    }
    /// Sets `item`.
    #[must_use]
    pub fn item(mut self, v: u32) -> Self {
        self.ex.data("item", v.to_string());
        self
    }
}

impl Render for SelectionTrack {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex.apply(
            cx,
            format!("<div class=\"dodai-selection-track\">{s}</div>"),
        )
    }
}

/// Chooses the theme.
#[derive(Clone, Debug, Default)]
pub struct ThemeSelector {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl ThemeSelector {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
    /// Sets `popup_surface`.
    #[must_use]
    pub fn popup_surface(mut self, v: impl std::fmt::Debug) -> Self {
        self.ex.data("popup-surface", format!("{v:?}"));
        self
    }
    /// Sets `system`.
    #[must_use]
    pub fn system(mut self, on: bool) -> Self {
        self.ex.flag("system", on);
        self
    }
}

impl Render for ThemeSelector {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-theme-selector\">{s}</div>"))
    }
}

/// A bar of theme choices.
#[derive(Clone, Debug, Default)]
pub struct ThemeSwitcherBar {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl ThemeSwitcherBar {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
}

impl Render for ThemeSwitcherBar {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex.apply(
            cx,
            format!("<div class=\"dodai-theme-switcher-bar\">{s}</div>"),
        )
    }
}

/// One row of a tree.
#[derive(Clone, Debug, Default)]
pub struct TreeRow {
    ex: Extras,
    slots: Vec<(&'static str, String)>,
}

impl TreeRow {
    /// A new one.
    pub fn new() -> Self {
        Self {
            ex: Extras::default(),
            slots: Vec::new(),
        }
    }
}

impl Render for TreeRow {
    fn html(&self, cx: &Cx) -> String {
        let mut s = String::new();
        for (slot, html) in &self.slots {
            s.push_str(&format!("<div data-slot=\"{slot}\">{html}</div>"));
        }
        self.ex
            .apply(cx, format!("<div class=\"dodai-tree-row\">{s}</div>"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `html` in the first theme.
    trait HtmlIn {
        fn html_in(&self) -> String;
    }
    impl<T: Render> HtmlIn for T {
        fn html_in(&self) -> String {
            with_cx(|cx| self.html(cx))
        }
    }

    fn with_cx<T>(f: impl FnOnce(&Cx) -> T) -> T {
        let theme = dodai_core::themes::all().remove(0);
        f(&Cx {
            theme: &theme,
            surface: dodai_core::Surface::INHERIT,
        })
    }

    #[test]
    fn properties_land_on_the_root_and_slots_nest_markup() {
        let h = ResponsiveShell::new()
            .breakpoint(720.0)
            .collapsed(true)
            .menu_label("Menu")
            .sidebar("<nav>a</nav>")
            .on_collapse("fold()")
            .html_in();
        assert!(
            h.starts_with("<div class=\"dodai-responsive-shell\""),
            "{h}"
        );
        assert!(
            h.contains("data-breakpoint=\"720\"") && h.contains("data-collapsed"),
            "{h}"
        );
        assert!(
            h.contains("data-menu-label=\"Menu\"") && h.contains("data-on-collapse"),
            "{h}"
        );
        assert!(
            h.contains("<div data-slot=\"sidebar\"><nav>a</nav></div>"),
            "{h}"
        );
    }

    #[test]
    fn content_items_render_escaped_and_lists_join() {
        let h = Column::new("a<b").sortable(true).width(120.0).html_in();
        assert!(
            h.contains("a&lt;b") && h.contains("data-sortable") && h.contains("data-width=\"120\""),
            "{h}"
        );
        let s = SelectOption::new("x").swatches(["#fff", "#000"]).html_in();
        assert!(s.contains("data-swatches=\"#fff,#000\""), "{s}");
        let r = DateTimeRangePicker::new(2026).start_time(9, 5).html_in();
        assert!(r.contains("data-start-time=\"9:05\""), "{r}");
    }
}
