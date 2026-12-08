//! [`ProgressBar`] and the bar painters the slider shares.

use super::*;
use crate::paint::{shaped, ShapeStyle};
use crate::{hsla, theme_of};
use dodai_core::{Theme, Tone};
use gpui::{canvas, div, px, relative, App, IntoElement, ParentElement, Styled, Window};

pub(super) fn bar(t: &Theme, frac: f32, tone: Option<Tone>, height: f32) -> gpui::Div {
    let k = t.progress(tone);
    let track_style = ShapeStyle::from_tokens(t, Some(k.track), Some(k.border), false, false);
    let shape = crate::paint::round_shape(&t.shape, height);
    let mut d = shaped(&shape, track_style).w_full().h(px(height));
    let f = clamp01(frac);
    let n = k.segments;
    if f > 0.0 {
        let fill = ShapeStyle::from_tokens(t, Some(k.fill), None, true, false);
        d = d.child(
            shaped(&shape, fill)
                .absolute()
                .top_0()
                .left_0()
                .h_full()
                .w(relative(f)),
        );
    }
    // HUD gauge: thin gaps in the track colour cut the bar into segments.
    for i in 1..n {
        d = d.child(
            div()
                .absolute()
                .top_0()
                .h_full()
                .left(relative(i as f32 / n as f32))
                .w(px(3.0))
                .bg(hsla(k.track)),
        );
    }
    d
}

/// Track whose fill spans from the middle to `frac`.
pub(super) fn centered_bar(t: &Theme, frac: f32, height: f32) -> gpui::Div {
    let k = t.progress(None);
    let track_style = ShapeStyle::from_tokens(t, Some(k.track), Some(k.border), false, false);
    let shape = crate::paint::round_shape(&t.shape, height);
    let f = clamp01(frac);
    let (a, b) = (f.min(0.5), f.max(0.5));
    let mut d = shaped(&shape, track_style).w_full().h(px(height));
    if b > a {
        let fill = ShapeStyle::from_tokens(t, Some(k.fill), None, true, false);
        d = d.child(
            shaped(&shape, fill)
                .absolute()
                .top_0()
                .h_full()
                .left(relative(a))
                .w(relative(b - a)),
        );
    }
    d
}

pub(super) fn vbar(t: &Theme, frac: f32, width: f32) -> gpui::Div {
    let k = t.progress(None);
    let track_style = ShapeStyle::from_tokens(t, Some(k.track), Some(k.border), false, false);
    let shape = crate::paint::round_shape(&t.shape, width);
    let mut d = shaped(&shape, track_style).h_full().w(px(width));
    let f = clamp01(frac);
    if f > 0.0 {
        let fill = ShapeStyle::from_tokens(t, Some(k.fill), None, true, false);
        d = d.child(
            shaped(&shape, fill)
                .absolute()
                .bottom_0()
                .left_0()
                .w_full()
                .h(relative(f)),
        );
    }
    d
}

/// Horizontal progress bar (`0.0..=1.0`).
#[derive(IntoElement)]
pub struct ProgressBar {
    follow: crate::follow::Follow,
    value: f32,
    tone: Option<Tone>,
    wavy: bool,
    weight: dodai_core::busy::m3::Weight,
    style: Option<dodai_core::ProgressStyle>,
}

impl ProgressBar {
    /// Create a new [`ProgressBar`]; a changed value glides.
    #[track_caller]
    pub fn new(value: f32) -> Self {
        Self {
            follow: crate::follow::Follow::here(),
            value,
            tone: None,
            wavy: false,
            weight: Default::default(),
            style: None,
        }
    }
    crate::follow_api!();
    /// Colour by status tone (default: brand colour).
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }
    /// Draw the bar the way a design does (see [`dodai_core::ProgressStyle`]).
    pub fn style(mut self, s: dodai_core::ProgressStyle) -> Self {
        self.style = Some(s);
        self
    }
    /// Thickness of the Material 3 indicator: default (4 dp) or thick (8 dp).
    pub fn weight(mut self, w: dodai_core::busy::m3::Weight) -> Self {
        self.weight = w;
        self
    }
    /// Material 3 Expressive wavy indicator: the active part is a travelling sine wave.
    /// Other design systems draw their usual bar.
    pub fn wavy(mut self, on: bool) -> Self {
        self.wavy = on;
        self
    }
}

/// Wavy linear indicator: straight track from `frac` on, a travelling sine wave before it.
pub(super) fn wavy_bar(
    t: &Theme,
    frac: f32,
    tone: Option<Tone>,
    weight: dodai_core::busy::m3::Weight,
) -> gpui::Div {
    use gpui::{point, PathBuilder};
    let k = t.progress(tone);
    let (track, fill) = (hsla(k.track), hsla(k.fill));
    let clear = hsla(k.track.with_alpha(0.0));
    let frac = clamp01(frac);
    div().w_full().h(px(t.sizes().chart_cell)).relative().child(
        canvas(
            |_, _, _| (),
            move |b, _, window, _| {
                let w: f32 = b.size.width.into();
                let (ox, cy) = (b.origin.x, b.origin.y + b.size.height / 2.0);
                let stroke = weight.px();
                let active = (w * frac).max(0.0);
                // Straight remainder of the track, after a small gap.
                let from = (active + dodai_core::busy::m3::GAP + stroke).min(w);
                if from < w {
                    let mut pb = PathBuilder::stroke(px(stroke));
                    pb.move_to(point(ox + px(from), cy));
                    pb.line_to(point(ox + px(w), cy));
                    if let Ok(p) = pb.build() {
                        window.paint_path(p, track);
                    }
                }
                let d = dodai_core::busy::m3::STOP;
                if w - from > d * 3.0 {
                    window.paint_quad(gpui::quad(
                        gpui::Bounds::new(
                            point(ox + px(w - d - (stroke - d) / 2.0), cy - px(d / 2.0)),
                            gpui::size(px(d), px(d)),
                        ),
                        px(d / 2.0),
                        fill,
                        0.0,
                        clear,
                        gpui::BorderStyle::default(),
                    ));
                }
                if active > 0.5 {
                    let (amp, len) = (
                        dodai_core::busy::m3::WAVE_AMPLITUDE,
                        dodai_core::busy::m3::WAVELENGTH,
                    );
                    let phase = crate::display::elapsed_secs() * 4.0;
                    let mut pb = PathBuilder::stroke(px(stroke));
                    let steps = (active / 2.0).ceil().max(2.0) as usize;
                    for i in 0..=steps {
                        let x = active * i as f32 / steps as f32;
                        let y = amp * (x / len * std::f32::consts::TAU - phase).sin();
                        let p = point(ox + px(x), cy + px(y));
                        if i == 0 {
                            pb.move_to(p);
                        } else {
                            pb.line_to(p);
                        }
                    }
                    if let Ok(p) = pb.build() {
                        window.paint_path(p, fill);
                    }
                    crate::motion::next_frame(window);
                }
            },
        )
        .absolute()
        .size_full(),
    )
}

/// Material 3 flat linear indicator: active bar, a gap, the track and a stop dot at its end.
fn m3_bar(
    t: &Theme,
    frac: f32,
    tone: Option<Tone>,
    weight: dodai_core::busy::m3::Weight,
) -> gpui::Div {
    use dodai_core::busy::m3;
    let k = t.progress(tone);
    let (track, fill) = (hsla(k.track), hsla(k.fill));
    let clear = hsla(k.track.with_alpha(0.0));
    let f = clamp01(frac);
    div()
        .w_full()
        .h(px(weight.px()))
        .child(
            canvas(
                |_, _, _| (),
                move |b, _, window, _| {
                    use gpui::{point, size, Bounds};
                    let w: f32 = b.size.width.into();
                    let h = weight.px();
                    let mut pill = |x0: f32, x1: f32, c| {
                        if x1 - x0 > 0.5 {
                            let r = Bounds::new(
                                point(b.origin.x + px(x0), b.origin.y),
                                size(px(x1 - x0), px(h)),
                            );
                            window.paint_quad(gpui::quad(
                                r,
                                px(h / 2.0),
                                c,
                                0.0,
                                clear,
                                gpui::BorderStyle::default(),
                            ));
                        }
                    };
                    let active = w * f;
                    let from = if f > 0.0 { active + m3::GAP } else { 0.0 };
                    pill(0.0, active, fill);
                    pill(from, w, track);
                    let d = m3::STOP.min(h);
                    if w - from > d * 3.0 {
                        let r = Bounds::new(
                            point(
                                b.origin.x + px(w - d - (h - d) / 2.0),
                                b.origin.y + px((h - d) / 2.0),
                            ),
                            size(px(d), px(d)),
                        );
                        window.paint_quad(gpui::quad(
                            r,
                            px(d / 2.0),
                            fill,
                            0.0,
                            clear,
                            gpui::BorderStyle::default(),
                        ));
                    }
                },
            )
            .absolute()
            .size_full(),
        )
        .relative()
}

impl ProgressBar {
    fn build(self, window: &mut Window, cx: &mut App) -> gpui::AnyElement {
        let t = theme_of(cx);
        let g = crate::motion::grow(window, cx, "ProgressBar");
        let value = crate::follow::follow(window, cx, &self.follow, 0, self.value);
        if let Some(st) = self.style {
            return styled_bar(&t, st, Some(value * g), self.tone).into_any_element();
        }
        if self.wavy && t.look().tonal {
            return wavy_bar(&t, value * g, self.tone, self.weight).into_any_element();
        }
        if t.look().tonal {
            return m3_bar(&t, value * g, self.tone, self.weight).into_any_element();
        }
        bar(&t, value * g, self.tone, t.sizes().bar_thickness).into_any_element()
    }
}

crate::entry_render!(ProgressBar);
