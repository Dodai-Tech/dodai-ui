//! Chart options as data, shared by every toolkit that draws a chart from its scene.
//!
//! A toolkit's chart builder (`LineChart::new().glow().height(220.0)`) records each setter here
//! under the spec's property name; [`draw`] turns the chart name plus these options into the
//! plot. Options that change the *shape* of the plot act here, in one place, for all toolkits:
//! `height`, `size`, `width` (the plot is resized), `glow` (a halo under every stroke), `color`
//! (one colour for every stroke), `area`, `stacked`, `horizontal`, `style` (a chart's variant).
//! `title` and `legend` are drawn by the toolkit around the plot. The remaining options are kept
//! (see [`Opts::get`]) for scenes that read them.

use std::collections::BTreeMap;

use dodai_core::{Color, Theme};

use super::{gallery::GALLERY, Line, Plot};

/// One option value.
#[derive(Debug, Clone, PartialEq)]
pub enum Opt {
    /// A flag with no value (`glow()`).
    Flag,
    /// A number.
    Num(f32),
    /// Text.
    Text(String),
    /// A colour.
    Color(Color),
    /// A list (values, labels, a pair).
    List(Vec<Opt>),
}

macro_rules! from_num {
    ($($t:ty),*) => {$(impl From<$t> for Opt { fn from(v: $t) -> Self { Opt::Num(v as f32) } })*};
}
from_num!(f32, f64, usize, u32, u64, i32, i64, u8);

impl From<bool> for Opt {
    fn from(v: bool) -> Self {
        if v {
            Opt::Flag
        } else {
            Opt::List(Vec::new())
        }
    }
}
impl From<&str> for Opt {
    fn from(v: &str) -> Self {
        Opt::Text(v.into())
    }
}
impl From<String> for Opt {
    fn from(v: String) -> Self {
        Opt::Text(v)
    }
}
impl From<Color> for Opt {
    fn from(v: Color) -> Self {
        Opt::Color(v)
    }
}
impl<T: Into<Opt>> From<Vec<T>> for Opt {
    fn from(v: Vec<T>) -> Self {
        Opt::List(v.into_iter().map(Into::into).collect())
    }
}
impl<T: Into<Opt>> From<Option<T>> for Opt {
    fn from(v: Option<T>) -> Self {
        v.map_or(Opt::List(Vec::new()), Into::into)
    }
}
impl<A: Into<Opt>, B: Into<Opt>> From<(A, B)> for Opt {
    fn from((a, b): (A, B)) -> Self {
        Opt::List(vec![a.into(), b.into()])
    }
}

/// The options set on a chart: property name → the arguments it was called with.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Opts(BTreeMap<&'static str, Vec<Opt>>);

impl Opts {
    /// Records `name` with its `args`; a later call replaces an earlier one.
    pub fn set(&mut self, name: &'static str, args: Vec<Opt>) {
        self.0.insert(name, args);
    }
    /// The arguments `name` was set with.
    pub fn get(&self, name: &str) -> Option<&[Opt]> {
        self.0.get(name).map(Vec::as_slice)
    }
    /// Whether `name` is on (a flag, or a `true`).
    pub fn has(&self, name: &str) -> bool {
        self.get(name).is_some_and(|a| a != [Opt::List(Vec::new())])
    }
    /// `name` as a number.
    pub fn num(&self, name: &str) -> Option<f32> {
        match self.get(name)?.first()? {
            Opt::Num(v) => Some(*v),
            _ => None,
        }
    }
    /// `name` as text.
    pub fn text(&self, name: &str) -> Option<&str> {
        match self.get(name)?.first()? {
            Opt::Text(v) => Some(v),
            _ => None,
        }
    }
    /// `name` as a colour.
    pub fn color(&self, name: &str) -> Option<Color> {
        match self.get(name)?.first()? {
            Opt::Color(v) => Some(*v),
            _ => None,
        }
    }
    /// `name` as a list of texts (non-text items are skipped).
    pub fn texts(&self, name: &str) -> Vec<String> {
        match self.get(name).and_then(<[Opt]>::first) {
            Some(Opt::List(l)) => l
                .iter()
                .filter_map(|o| match o {
                    Opt::Text(t) => Some(t.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// The plot of the chart `chart` (a spec name such as `"LineChart"`) in `theme` at animation time
/// `now`, shaped by `opts`. `None` when the library has no scene of that name.
pub fn draw(chart: &str, t: &Theme, now: f32, opts: &Opts) -> Option<Plot> {
    let by_name = |n: &str| {
        GALLERY
            .iter()
            .find(|e| e.name == n && (e.chart == chart || e.chart.is_empty()))
    };
    let variant =
        |plain: &'static str, alt: &'static str, on: bool| by_name(if on { alt } else { plain });
    let style = opts.text("style").unwrap_or("").to_lowercase();
    let entry = match chart {
        "LineChart" => variant("Line", "Area", opts.has("area")),
        "BarChart" if opts.has("horizontal") => {
            GALLERY.iter().find(|e| e.name == "Horizontal, grouped")
        }
        "BarChart" => variant("Bar", "Stacked bar", opts.has("stacked")),
        "Lollipop" => variant("Lollipop", "Dumbbell", opts.has("dumbbell")),
        "Sparkline" => {
            let n = match style.as_str() {
                "bars" => "Bars",
                "step" => "Step",
                "dots" => "Dots",
                "winloss" | "win_loss" => "Win / loss",
                _ => "Line",
            };
            GALLERY
                .iter()
                .find(|e| e.family == "Sparkline" && e.name == n)
        }
        "PieChart" => GALLERY.iter().find(|e| {
            (e.chart == chart || e.chart.is_empty())
                && e.name
                    == match style.as_str() {
                        "donut" => "Donut",
                        "half" => "Half donut",
                        "exploded" => "Exploded",
                        _ => "Pie",
                    }
        }),
        _ => GALLERY.iter().find(|e| e.chart == chart),
    }
    .or_else(|| GALLERY.iter().find(|e| e.chart == chart))?;
    Some(shape((entry.build)(t, now), opts))
}

/// Applies the options that change a plot's shape.
pub fn shape(mut p: Plot, opts: &Opts) -> Plot {
    let (w, h) = (
        opts.num("width").or(opts.num("size")).unwrap_or(p.w),
        opts.num("height").or(opts.num("size")).unwrap_or(p.h),
    );
    if (w - p.w).abs() > f32::EPSILON || (h - p.h).abs() > f32::EPSILON {
        p = p.scaled(w, h);
    }
    if let Some(c) = opts.color("color") {
        p.lines.iter_mut().for_each(|l| l.color = c);
    }
    if opts.has("glow") {
        let halos: Vec<Line> = p
            .lines
            .iter()
            .map(|l| Line {
                color: l.color.with_alpha(f32::from(l.color.a) / 255.0 * 0.22),
                width: l.width * 3.0,
                points: l.points.clone(),
                dash: 0.0,
            })
            .collect();
        let at = 0;
        p.lines.splice(at..at, halos);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme() -> Theme {
        Theme::default()
    }

    #[test]
    fn height_resizes_and_glow_adds_halos() {
        let t = theme();
        let plain = draw("LineChart", &t, 0.0, &Opts::default()).unwrap();
        let mut o = Opts::default();
        o.set("height", vec![Opt::Num(60.0)]);
        o.set("glow", vec![]);
        let tall = draw("LineChart", &t, 0.0, &o).unwrap();
        assert_eq!(tall.h, 60.0);
        assert_eq!(tall.w, plain.w);
        assert_eq!(tall.lines.len(), plain.lines.len() * 2);
        assert!(tall.lines[0].width > plain.lines[0].width);
    }

    #[test]
    fn variants_pick_their_scene() {
        let t = theme();
        let mut o = Opts::default();
        o.set("stacked", vec![]);
        let a = draw("BarChart", &t, 0.0, &o).unwrap();
        let b = draw("BarChart", &t, 0.0, &Opts::default()).unwrap();
        assert_ne!(a, b);
        let mut c = Opts::default();
        c.set("color", vec![Opt::Color(Color::hex(0xff0000))]);
        assert!(draw("RadarChart", &t, 0.0, &c)
            .unwrap()
            .lines
            .iter()
            .all(|l| l.color == Color::hex(0xff0000)));
        assert!(draw("NoSuchChart", &t, 0.0, &Opts::default()).is_none());
    }

    #[test]
    fn a_false_flag_is_off() {
        let mut o = Opts::default();
        o.set("glow", vec![false.into()]);
        assert!(!o.has("glow"));
        o.set("glow", vec![true.into()]);
        assert!(o.has("glow"));
    }
}
