//! Properties every component can take beyond its own markup: event attributes, motion,
//! playback, cut corners and a few presentation switches. A setter records its value in
//! [`Extras`]; [`Extras::apply`] puts it on the component's root element, where the stylesheet
//! (`components.css`) acts on it.

use dodai_core::motion::{Easing, Motion, Playback};
use dodai_core::Corners;

use crate::html::{esc, Cx};

/// What a component carries besides its own fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extras {
    attrs: Vec<(String, String)>,
    vars: Vec<(String, String)>,
    classes: Vec<String>,
    corners: Option<Corners>,
    tonal_classes: Vec<String>,
}

/// The CSS timing function of an easing.
fn easing_css(e: Easing) -> String {
    match e {
        Easing::Linear => "linear".into(),
        Easing::EaseIn => "ease-in".into(),
        Easing::EaseOut => "ease-out".into(),
        Easing::CubicBezier(a, b, c, d) => format!("cubic-bezier({a},{b},{c},{d})"),
        _ => "ease-in-out".into(),
    }
}

impl Extras {
    /// Sets the attribute `name` (a later call replaces an earlier one).
    pub fn attr(&mut self, name: &str, value: impl Into<String>) {
        self.attrs.retain(|(k, _)| k != name);
        self.attrs.push((name.to_owned(), value.into()));
    }
    /// Sets the custom property `name` on the root element.
    pub fn var(&mut self, name: &str, value: impl Into<String>) {
        self.vars.retain(|(k, _)| k != name);
        self.vars.push((name.to_owned(), value.into()));
    }
    /// Adds a class to the root element.
    pub fn class(&mut self, name: &str) {
        if !self.classes.iter().any(|c| c == name) {
            self.classes.push(name.to_owned());
        }
    }
    /// Adds a class on the root element, in tonal designs only (Material 3).
    pub fn class_if_tonal(&mut self, name: &str) {
        self.tonal_classes.push(name.to_owned());
    }
    /// An event: `template` is a set of attributes (`onclick="pick()"`) put on the root element
    /// for the page's script; recorded as `data-on-<name>` too so a script can find it.
    pub fn on(&mut self, name: &str, template: impl Into<String>) {
        self.attr(&format!("data-on-{name}"), template);
    }
    /// The flag `name` on (`data-<name>`).
    pub fn flag(&mut self, name: &str, on: bool) {
        self.attrs.retain(|(k, _)| k != &format!("data-{name}"));
        if on {
            self.attrs.push((format!("data-{name}"), String::new()));
        }
    }
    /// The value of `data-<name>`.
    pub fn data(&mut self, name: &str, value: impl Into<String>) {
        self.attr(&format!("data-{name}"), value);
    }
    /// Pace and easing of the component's transitions and animations.
    pub fn motion(&mut self, m: Motion) {
        self.var("--dur", format!("{}ms", m.duration.as_millis()));
        self.var("--ease", easing_css(m.easing));
        self.attr("data-motion", "");
    }
    /// Play once, loop or hold still.
    pub fn playback(&mut self, p: Playback) {
        let v = match p {
            Playback::Loop => "loop",
            Playback::Once => "once",
            Playback::Stopped => "stopped",
        };
        self.data("playback", v);
    }
    /// Cut these corners instead of the theme's.
    pub fn corners(&mut self, c: Corners) {
        self.corners = Some(c);
    }
    /// Whether the data attribute `name` is set.
    pub fn has(&self, name: &str) -> bool {
        self.attrs.iter().any(|(k, _)| k == &format!("data-{name}"))
    }

    /// `html` with the recorded attributes, variables, classes and corners on its first element.
    pub fn apply(&self, cx: &Cx, html: String) -> String {
        let mut vars = self.vars.clone();
        let mut classes = self.classes.clone();
        if cx.theme.look().tonal {
            classes.extend(self.tonal_classes.iter().cloned());
        }
        if let Some(c) = self.corners {
            let cut = cx.theme.shape.chamfer.max(cx.theme.shape.radius.min(16.0));
            vars.push(("clip-path".into(), corners_clip(c, cut)));
        }
        if self.attrs.is_empty() && vars.is_empty() && classes.is_empty() {
            return html;
        }
        let Some(end) = html.find('>') else {
            return html;
        };
        let (head, tail) = html.split_at(end);
        let self_closing = head.ends_with('/');
        let head = head.trim_end_matches('/');
        let mut head = head.to_owned();
        let style: String = vars.iter().map(|(k, v)| format!("{k}:{v};")).collect();
        if !style.is_empty() {
            head = merge(&head, "style", &style, false);
        }
        if !classes.is_empty() {
            head = merge(&head, "class", &classes.join(" "), true);
        }
        for (k, v) in &self.attrs {
            if v.is_empty() {
                head.push_str(&format!(" {k}"));
            } else if k.starts_with("data-on-") {
                // A template of attributes, put on as is (and named for scripts).
                head.push_str(&format!(" {k}=\"{}\" {v}", esc(v)));
            } else {
                head.push_str(&format!(" {k}=\"{}\"", esc(v)));
            }
        }
        format!("{head}{}{tail}", if self_closing { "/" } else { "" })
    }
}

/// `head` with `value` added to its `attr` attribute (created when missing).
fn merge(head: &str, attr: &str, value: &str, space: bool) -> String {
    let key = format!(" {attr}=\"");
    match head.find(&key) {
        Some(at) => {
            let at = at + key.len();
            let sep = if space { " " } else { "" };
            format!("{}{value}{sep}{}", &head[..at], &head[at..])
        }
        None => format!("{head}{key}{value}\""),
    }
}

/// A `clip-path` polygon cutting the chosen corners of a box by `cut` px.
pub fn corners_clip(c: Corners, cut: f32) -> String {
    let k = format!("{cut}px");
    let mut p: Vec<String> = Vec::new();
    if c.top_left {
        p.push(format!("0 {k}"));
        p.push(format!("{k} 0"));
    } else {
        p.push("0 0".into());
    }
    if c.top_right {
        p.push(format!("calc(100% - {k}) 0"));
        p.push(format!("100% {k}"));
    } else {
        p.push("100% 0".into());
    }
    if c.bottom_right {
        p.push(format!("100% calc(100% - {k})"));
        p.push(format!("calc(100% - {k}) 100%"));
    } else {
        p.push("100% 100%".into());
    }
    if c.bottom_left {
        p.push(format!("{k} 100%"));
        p.push(format!("0 calc(100% - {k})"));
    } else {
        p.push("0 100%".into());
    }
    format!("polygon({})", p.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extras_land_on_the_root_element() {
        let mut x = Extras::default();
        x.on("select", "onclick=\"go()\"");
        x.flag("closable", true);
        x.class("is-wide");
        x.var("--w", "3px");
        let out = merge("<div class=\"a\" style=\"b:c;\"", "class", "is-wide", true);
        assert!(out.contains("class=\"is-wide a\""));
        assert_eq!(merge("<p", "style", "x:y;", false), "<p style=\"x:y;\"");
        assert!(corners_clip(Corners::TOP_LEFT, 8.0).starts_with("polygon(0 8px,8px 0,100% 0"));
    }

    #[test]
    fn a_motion_sets_duration_and_easing_variables() {
        let t = dodai_core::themes::all().remove(0);
        let cx = Cx {
            theme: &t,
            surface: dodai_core::Surface::INHERIT,
        };
        let mut x = Extras::default();
        x.motion(Motion::new(
            std::time::Duration::from_millis(250),
            Easing::Linear,
        ));
        x.playback(Playback::Once);
        let out = x.apply(&cx, "<span class=\"s\"></span>".into());
        assert!(out.contains("--dur:250ms;") && out.contains("data-playback=\"once\""));
        assert!(out.contains("data-motion"));
        assert_eq!(Extras::default().apply(&cx, "<i></i>".into()), "<i></i>");
    }
}
