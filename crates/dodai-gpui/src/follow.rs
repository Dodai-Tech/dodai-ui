//! How instruments follow a changing value. Each animated instrument owns a [`Follow`]: a stable
//! id for its spring state and an optional [`NeedleResponse`] override. Without an override the
//! design's own feel (`ChartStyle::response`) applies, so a Cyberpunk needle snaps and a
//! Neo-Brutalism one overshoots.

use crate::motion::now;
use crate::theme_of;
use dodai_core::motion::{Spring, SpringState};
use dodai_core::NeedleResponse;
use gpui::{App, ElementId, SharedString, Window, WindowId};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    /// Per window: how many components claimed each call-site id during the current frame.
    static CLAIMS: RefCell<HashMap<WindowId, HashMap<ElementId, u32>>> = RefCell::default();
    /// Needle response for every instrument that has no `.response(..)` of its own.
    static DEFAULT_RESPONSE: Cell<Option<NeedleResponse>> = const { Cell::new(None) };
}

/// Sets the needle response used by every instrument that has no `.response(..)` of its own
/// (`None`: the design's own again). For a page that offers one switch for a whole set of
/// instruments; set it each frame from the page's state.
pub fn set_default_response(r: Option<NeedleResponse>) {
    DEFAULT_RESPONSE.with(|c| c.set(r));
}

/// The next free instance number for `id` in this draw. The tally is cleared as soon as the draw
/// that started it ends, so the same component keeps the same number while the layout is stable.
/// (Clearing "before the next frame" is not enough: input events can draw several times between
/// two frames, and every extra draw would hand out new numbers, restarting every instrument.)
fn claim(w: &mut Window, cx: &mut App, id: &ElementId) -> u32 {
    let win = w.window_handle().window_id();
    let fresh = CLAIMS.with(|c| !c.borrow().contains_key(&win));
    if fresh {
        w.defer(cx, move |_, _| {
            CLAIMS.with(|c| {
                c.borrow_mut().remove(&win);
            });
        });
    }
    CLAIMS.with(|c| {
        let mut c = c.borrow_mut();
        let n = c.entry(win).or_default().entry(id.clone()).or_insert(0);
        let k = *n;
        *n += 1;
        k
    })
}

/// Seconds of animation time (follows the app's Motion speed): what scrolling and sweeping
/// instruments are driven with.
pub fn clock() -> f32 {
    crate::motion::time()
}

/// Asks for another frame, unless instruments are not animated.
pub fn next_frame(w: &Window) {
    if crate::motion::enabled() {
        crate::motion::next_frame(w);
    }
}

/// Whether a follow eases: ambient ones need Animate on; ones answering input (or running just
/// after the user's own input, see [`crate::motion::input_recent`]) also run with it off, and
/// only "reduce motion" stops them.
/// Whether a change counts as the answer to input: the follow says so, or the user just acted
/// and the data is not moving on its own.
fn answers(answering: bool, self_moving: bool, recent_input: bool) -> bool {
    answering || (recent_input && !self_moving)
}

fn eases(animated: bool, enabled: bool, answers_input: bool, reduced: bool) -> bool {
    animated && if answers_input { !reduced } else { enabled }
}

#[cfg(test)]
mod ease_tests {
    use super::eases;

    #[test]
    fn self_moving_data_ignores_recent_input() {
        assert!(
            super::answers(false, false, true),
            "user-driven data eases after a click"
        );
        assert!(!super::answers(false, true, true), "a feed does not");
        assert!(
            super::answers(true, true, false),
            "a hover easing always does"
        );
        assert!(!super::answers(false, false, false));
    }

    #[test]
    fn a_change_just_after_user_input_counts_as_an_answer() {
        assert!(!crate::motion::input_recent(), "no input yet");
        crate::motion::note_input();
        assert!(crate::motion::input_recent());
    }

    #[test]
    fn answers_to_input_ease_while_animate_is_off() {
        assert!(
            !eases(true, false, false, false),
            "ambient stops with Animate"
        );
        assert!(eases(true, false, true, false), "input answers keep easing");
        assert!(!eases(true, true, true, true), "reduce motion stops them");
        assert!(
            !eases(false, true, true, false),
            "animate(false) stops them"
        );
        assert!(eases(true, true, false, false));
    }
}

/// Called when the item under the pointer (else the selected one) changes: `Some(index)`, or
/// `None` when nothing has the focus any more.
pub type FocusFn = Rc<dyn Fn(Option<usize>, &mut Window, &mut App)>;

/// Text for item `i` of a chart (a popup's heading or body).
pub type ItemTextFn = Rc<dyn Fn(usize) -> String>;

/// Where an item's popup sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopupPlacement {
    /// On the item itself, at its top centre.
    Over,
    /// Above the item.
    Above,
    /// To the right of the item; flips to its left when the window has no room (default).
    #[default]
    Beside,
}

/// Animation identity and feel of one instrument.
#[derive(Clone)]
pub struct Follow {
    id: ElementId,
    /// Set for call-site ids: the instance number claimed this frame, so components built at
    /// the same spot (in a loop) get separate state.
    slot: Option<Rc<Cell<Option<u32>>>>,
    response: Option<NeedleResponse>,
    animated: bool,
    interactive: bool,
    on_focus: Option<FocusFn>,
    on_select: Option<FocusFn>,
    /// `false` hides the popup that shows the hovered or selected item's details.
    popup: bool,
    popup_title: Option<ItemTextFn>,
    popup_body: Option<ItemTextFn>,
    popup_placement: PopupPlacement,
    /// `false`: the selected item's popup closes with the pointer like any other.
    popup_pinned: bool,
    /// The app's own selection (`Some(None)` = nothing selected); `None` = the chart keeps it.
    selected: Option<Option<usize>>,
    answers_input: bool,
    self_moving: bool,
}

impl Follow {
    /// An id derived from the call site of the instrument's constructor. Instruments built on
    /// the same source line (in a loop) are told apart by their order within the frame; give
    /// them an explicit `.id(..)` if that order can change between frames.
    #[track_caller]
    pub fn here() -> Self {
        let l = std::panic::Location::caller();
        Self {
            id: ElementId::from(SharedString::from(format!(
                "needle-{}:{}:{}",
                l.file(),
                l.line(),
                l.column()
            ))),
            slot: Some(Rc::default()),
            response: None,
            animated: true,
            interactive: true,
            on_focus: None,
            on_select: None,
            popup: true,
            popup_title: None,
            popup_body: None,
            popup_placement: PopupPlacement::Beside,
            popup_pinned: true,
            selected: None,
            answers_input: false,
            self_moving: false,
        }
    }
    /// An id from a name, for components that already have one.
    pub fn named(id: &str) -> Self {
        Self {
            id: ElementId::from(SharedString::from(format!("follow-{id}"))),
            slot: None,
            response: None,
            animated: true,
            interactive: true,
            on_focus: None,
            on_select: None,
            popup: true,
            popup_title: None,
            popup_body: None,
            popup_placement: PopupPlacement::Beside,
            popup_pinned: true,
            selected: None,
            answers_input: false,
            self_moving: false,
        }
    }
    /// Turns following on or off for this component; off, it shows its value at once.
    pub fn animate(mut self, on: bool) -> Self {
        self.animated = on;
        self
    }
    /// Whether the component reacts to the pointer (hover readouts, click selection,
    /// tooltips). Off, it is a plain picture.
    pub fn interactive(mut self, on: bool) -> Self {
        self.interactive = on;
        self
    }
    /// Marks this follow as the answer to input (a hover or selection easing) rather than
    /// ambient motion: it keeps easing while the global Animate switch is off, and only
    /// "reduce motion" makes it land at once.
    pub fn answering_input(mut self) -> Self {
        self.answers_input = true;
        self
    }
    /// Marks the data as moving on its own (a feed, a simulation) rather than because of the
    /// user: it then eases only while the Animate switch is on, even right after a click.
    pub fn self_moving(mut self, on: bool) -> Self {
        self.self_moving = on;
        self
    }
    fn running(&self) -> bool {
        eases(
            self.animated,
            crate::motion::enabled(),
            answers(
                self.answers_input,
                self.self_moving,
                crate::motion::input_recent(),
            ),
            crate::motion::reduce_motion(),
        )
    }
    /// Whether the component reacts to the pointer.
    pub fn is_interactive(&self) -> bool {
        self.interactive
    }
    /// Sets the callback told which item has the focus.
    pub fn focus(mut self, f: FocusFn) -> Self {
        self.on_focus = Some(f);
        self
    }
    /// Sets the callback told the new selection (`None` = cleared) on each click.
    pub fn select(mut self, f: FocusFn) -> Self {
        self.on_select = Some(f);
        self
    }
    /// The callback told the new selection, if one is set.
    pub fn select_fn(&self) -> Option<FocusFn> {
        self.on_select.clone()
    }
    /// Shows (default) or hides the popup of the hovered or selected item.
    pub fn with_popup(mut self, on: bool) -> Self {
        self.popup = on;
        self
    }
    /// Sets the popup's heading per item.
    pub fn with_popup_title(mut self, f: ItemTextFn) -> Self {
        self.popup_title = Some(f);
        self
    }
    /// Sets the popup's body per item, replacing the chart's own text.
    pub fn with_popup_body(mut self, f: ItemTextFn) -> Self {
        self.popup_body = Some(f);
        self
    }
    /// Sets where the popup sits.
    pub fn with_popup_placement(mut self, p: PopupPlacement) -> Self {
        self.popup_placement = p;
        self
    }
    /// Sets whether the selected item's popup stays open.
    pub fn with_popup_pinned(mut self, on: bool) -> Self {
        self.popup_pinned = on;
        self
    }
    /// The popup heading, body override, placement and pinning.
    pub fn popup_parts(&self) -> (Option<ItemTextFn>, Option<ItemTextFn>, PopupPlacement, bool) {
        (
            self.popup_title.clone(),
            self.popup_body.clone(),
            self.popup_placement,
            self.popup_pinned,
        )
    }
    /// Whether the popup is shown.
    pub fn popup_on(&self) -> bool {
        self.popup
    }
    /// Takes the selection from the app (`None` = nothing selected).
    pub fn with_selected(mut self, i: Option<usize>) -> Self {
        self.selected = Some(i);
        self
    }
    /// The app's selection, if it owns it.
    pub fn selected_value(&self) -> Option<Option<usize>> {
        self.selected
    }
    /// The callback told which item has the focus, if one is set.
    pub fn focus_fn(&self) -> Option<FocusFn> {
        self.on_focus.clone()
    }
    /// A sibling identity for a second piece of state of the same component.
    pub fn sub(&self, name: &str) -> Self {
        Self {
            id: ElementId::from((self.id.clone(), SharedString::from(name.to_string()))),
            slot: self.slot.clone(),
            response: self.response,
            animated: self.animated,
            interactive: self.interactive,
            on_focus: self.on_focus.clone(),
            on_select: self.on_select.clone(),
            popup: self.popup,
            popup_title: self.popup_title.clone(),
            popup_body: self.popup_body.clone(),
            popup_placement: self.popup_placement,
            popup_pinned: self.popup_pinned,
            selected: self.selected,
            answers_input: self.answers_input,
            self_moving: self.self_moving,
        }
    }
    /// The state key of this component in the current frame: its id, plus the instance number
    /// for call-site ids.
    pub fn element_id(&self, w: &mut Window, cx: &mut App) -> ElementId {
        match &self.slot {
            Some(slot) => {
                let n = match slot.get() {
                    Some(n) => n,
                    None => {
                        let n = claim(w, cx, &self.id);
                        slot.set(Some(n));
                        n
                    }
                };
                ElementId::from((self.id.clone(), SharedString::from(format!("#{n}"))))
            }
            None => self.id.clone(),
        }
    }
    /// Replaces the id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self.slot = None;
        self
    }
    /// Overrides the design's response.
    pub fn response(mut self, r: NeedleResponse) -> Self {
        self.response = Some(r);
        self
    }
}

/// Adds `.id(..)` and `.response(..)` to an instrument with a `follow: Follow` field.
#[macro_export]
macro_rules! follow_api {
    () => {
        /// Stable id of this instrument's animation state. Needed only when several
        /// instruments are built from one source line and their order can change.
        pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
            self.follow = self.follow.id(id);
            self
        }
        /// How the needle follows a changing value; by default the design's own.
        pub fn response(mut self, r: dodai_core::NeedleResponse) -> Self {
            self.follow = self.follow.response(r);
            self
        }
        /// Animates towards new values (the default) or shows them at once. The global
        /// Animate switch still turns every component off.
        pub fn animate(mut self, on: bool) -> Self {
            self.follow = self.follow.animate(on);
            self
        }
        /// Whether the component reacts to the pointer: hover readouts, click selection and
        /// tooltips. Off, it is a plain picture. On by default.
        pub fn interactive(mut self, on: bool) -> Self {
            self.follow = self.follow.interactive(on);
            self
        }
        /// Marks the data as moving on its own (a feed, a simulation), not because of the user:
        /// it then eases only while the Animate switch is on, even just after a click.
        pub fn self_moving(mut self, on: bool) -> Self {
            self.follow = self.follow.self_moving(on);
            self
        }
        /// Called with the item that has the focus (hovered, else selected) each time it
        /// changes; `None` when it is lost.
        pub fn on_focus(
            mut self,
            f: impl Fn(Option<usize>, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.follow = self.follow.focus(std::rc::Rc::new(f));
            self
        }
        /// Called with the new selection (`None` when cleared) on each click of an item.
        pub fn on_select(
            mut self,
            f: impl Fn(Option<usize>, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.follow = self.follow.select(std::rc::Rc::new(f));
            self
        }
        /// Shows (default) or hides the popup with the details of the hovered or selected item.
        pub fn popup(mut self, on: bool) -> Self {
            self.follow = self.follow.with_popup(on);
            self
        }
        /// The popup's heading for item `i` (default: the first line of the chart's text).
        pub fn popup_title(mut self, f: impl Fn(usize) -> String + 'static) -> Self {
            self.follow = self.follow.with_popup_title(std::rc::Rc::new(f));
            self
        }
        /// The popup's body for item `i`, replacing the chart's own lines.
        pub fn popup_with(mut self, f: impl Fn(usize) -> String + 'static) -> Self {
            self.follow = self.follow.with_popup_body(std::rc::Rc::new(f));
            self
        }
        /// Where the popup sits: over the item (default), above it or beside it.
        pub fn popup_placement(mut self, p: $crate::follow::PopupPlacement) -> Self {
            self.follow = self.follow.with_popup_placement(p);
            self
        }
        /// Keeps (default) or releases the selected item's popup: `false` shows it on hover only.
        pub fn popup_pinned(mut self, on: bool) -> Self {
            self.follow = self.follow.with_popup_pinned(on);
            self
        }
        /// The selected item, owned by the app (`None` = nothing selected). Without this the
        /// chart keeps its own selection, toggled by clicking an item.
        pub fn selected(mut self, i: Option<usize>) -> Self {
            self.follow = self.follow.with_selected(i);
            self
        }
        /// Like `response` for an optional override (`None` keeps the design's own).
        pub fn response_opt(self, r: Option<dodai_core::NeedleResponse>) -> Self {
            match r {
                Some(r) => self.response(r),
                None => self,
            }
        }
    };
}

struct Needle {
    response: NeedleResponse,
    spring: SpringState,
    last: f32,
}

fn state(
    w: &mut Window,
    cx: &mut App,
    f: &Follow,
    part: u8,
    target: f32,
    angle: bool,
) -> Option<f32> {
    let response = f
        .response
        .or_else(|| DEFAULT_RESPONSE.with(Cell::get))
        .unwrap_or_else(|| theme_of(cx).chart_style().response);
    if !f.running() {
        return None;
    }
    let (secs, bounce) = response.spring()?;
    let spring = Spring::from_response(secs / crate::motion::speed(), bounce);
    // A value starts at zero and sweeps up to its reading, like an instrument's self-test.
    let start = if angle { target } else { 0.0 };
    let key = f.element_id(w, cx);
    let st = w.with_id(key, |w| {
        w.use_keyed_state(("needle", u32::from(part)), cx, move |_, _| Needle {
            response,
            spring: SpringState::new(spring, start),
            last: f32::NAN,
        })
    });
    let t = now();
    let (v, settled) = st.update(cx, |n, _| {
        if n.response != response {
            n.spring = SpringState::new(spring, n.spring.value(t));
            n.response = response;
        }
        if n.last.is_nan() || n.last != target {
            n.last = target;
            let aim = if angle {
                let cur = n.spring.value(t);
                cur + (target - cur + 180.0).rem_euclid(360.0) - 180.0
            } else {
                target
            };
            n.spring.retarget(aim, t);
        }
        (n.spring.value(t), n.spring.settled(t, 0.01))
    });
    if !settled {
        next_frame(w);
    }
    Some(v)
}

/// `target` smoothed per the instrument's response. `part` tells several values of one
/// instrument apart.
pub fn follow(w: &mut Window, cx: &mut App, f: &Follow, part: u8, target: f32) -> f32 {
    state(w, cx, f, part, target, false).unwrap_or(target)
}

/// Like [`follow`] for a heading in degrees: turns the short way round and returns the angle
/// wrapped to `0..360`.
pub fn follow_angle(w: &mut Window, cx: &mut App, f: &Follow, part: u8, target: f32) -> f32 {
    let target = target.rem_euclid(360.0);
    state(w, cx, f, part, target, true)
        .unwrap_or(target)
        .rem_euclid(360.0)
}

struct Many {
    sig: (u32, u32),
    springs: Vec<SpringState>,
    last: Vec<f32>,
}

/// Every value of `target` followed at once, for a chart's data. Values that appear start at
/// their target; the rest ease with the component's response. Requests frames until settled.
pub fn follow_all(w: &mut Window, cx: &mut App, f: &Follow, target: &[f32]) -> Vec<f32> {
    if !f.running() {
        return target.to_vec();
    }
    // Data follows the app's motion set (duration and personality), so the Motion controls
    // steer charts too; a component's own `.response()` overrides it.
    let (_, secs, bounce) = match f.response {
        Some(r) => match r.spring() {
            Some((s, b)) => (r, s, b),
            None => return target.to_vec(),
        },
        None => {
            let m = crate::motion::current(cx);
            if m.duration.is_zero() {
                return target.to_vec();
            }
            let bounce = match m.personality {
                dodai_core::motion::Personality::Snappy => 0.0,
                dodai_core::motion::Personality::Smooth => 0.05,
                dodai_core::motion::Personality::Playful => 0.15,
            };
            (
                theme_of(cx).chart_style().response,
                m.duration.as_secs_f32() * 0.6,
                bounce,
            )
        }
    };
    // Data does not overshoot: bars and areas keep a gentle settle at most.
    let spring = Spring::from_response(secs / crate::motion::speed(), bounce.min(0.15));
    let sig = (
        (secs * 1000.0 / crate::motion::speed()) as u32,
        (bounce.min(0.15) * 1000.0) as u32,
    );
    let key = f.element_id(w, cx);
    let st = w.with_id(key, |w| {
        w.use_keyed_state(("many", 0u32), cx, |_, _| Many {
            sig,
            springs: Vec::new(),
            last: Vec::new(),
        })
    });
    let t = now();
    let eps = (target.iter().fold(0.0_f32, |m, v| m.max(v.abs())) * 0.002).max(1e-4);
    let (out, settled) = st.update(cx, |m, _| {
        if m.sig != sig {
            m.sig = sig;
            for (sp, v) in m.springs.iter_mut().zip(&m.last) {
                *sp = SpringState::new(spring, *v);
            }
        }
        m.springs.truncate(target.len());
        m.last.truncate(target.len());
        for (i, v) in target.iter().enumerate() {
            if i >= m.springs.len() {
                m.springs.push(SpringState::new(spring, *v));
                m.last.push(*v);
            } else if m.last[i] != *v {
                m.last[i] = *v;
                m.springs[i].retarget(*v, t);
            }
        }
        (
            m.springs.iter().map(|s| s.value(t)).collect::<Vec<_>>(),
            m.springs.iter().all(|s| s.settled(t, eps)),
        )
    });
    if !settled {
        next_frame(w);
    }
    out
}

/// An axis range followed. A chart's nice-rounded range changes in steps as its data moves; easing
/// it keeps the whole plot from jumping when the data crosses a step.
pub fn follow_range(
    w: &mut Window,
    cx: &mut App,
    f: &Follow,
    name: &str,
    (lo, hi): (f32, f32),
) -> (f32, f32) {
    let v = follow_all(w, cx, &f.sub(name), &[lo, hi]);
    match v.as_slice() {
        [a, b] if (b - a).abs() > 1e-9 => (*a, *b),
        _ => (lo, hi),
    }
}

/// The `f32` of each `(label, value)` pair followed, in place.
pub fn follow_pairs<T>(w: &mut Window, cx: &mut App, f: &Follow, items: &mut [(T, f32)]) {
    let flat: Vec<f32> = items.iter().map(|p| p.1).collect();
    for (p, v) in items.iter_mut().zip(follow_all(w, cx, f, &flat)) {
        p.1 = v;
    }
}

/// The two numbers of each `(label, a, b)` row followed, in place.
pub fn follow_triples<T>(w: &mut Window, cx: &mut App, f: &Follow, items: &mut [(T, f32, f32)]) {
    let flat: Vec<f32> = items.iter().flat_map(|p| [p.1, p.2]).collect();
    let mut shown = follow_all(w, cx, f, &flat).into_iter();
    for p in items.iter_mut() {
        p.1 = shown.next().unwrap_or(p.1);
        p.2 = shown.next().unwrap_or(p.2);
    }
}

/// A grid of values followed, in place.
pub fn follow_rows(w: &mut Window, cx: &mut App, f: &Follow, rows: &mut [Vec<f32>]) {
    let flat: Vec<f32> = rows.iter().flatten().copied().collect();
    let mut shown = follow_all(w, cx, f, &flat).into_iter();
    for v in rows.iter_mut().flatten() {
        *v = shown.next().unwrap_or(*v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{div, prelude::*, px, size, Context, Render, TestAppContext};

    thread_local! {
        static KEYS: RefCell<Vec<Vec<String>>> = const { RefCell::new(Vec::new()) };
    }

    /// Builds three instruments from one source line each draw, like a loop in a showcase.
    struct Host;

    impl Render for Host {
        fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let keys = (0..3)
                .map(|_| Follow::here().element_id(w, cx).to_string())
                .collect();
            KEYS.with(|k| k.borrow_mut().push(keys));
            div()
        }
    }

    /// Input events can draw several times between two frames. Every draw must hand the same
    /// instance numbers to the same instruments, or each one restarts from zero.
    #[gpui::test]
    fn instance_numbers_survive_extra_draws(cx: &mut TestAppContext) {
        KEYS.with(|k| k.borrow_mut().clear());
        let (_, vcx) = cx.add_window_view(|_, _| Host);
        vcx.simulate_resize(size(px(100.0), px(100.0)));
        vcx.run_until_parked();
        for _ in 0..3 {
            vcx.update(|w, cx| w.draw(cx).clear());
            vcx.run_until_parked();
        }
        let all = KEYS.with(|k| k.borrow().clone());
        assert!(all.len() >= 4, "drew {} times", all.len());
        for k in &all {
            assert_eq!(k, &all[0], "instance numbers changed between draws");
        }
    }
}
