//! Hover and select focus shared by the item-based charts: the hovered or selected item pops
//! forward while, once one is selected, the others dim. Both ease with the component's
//! response, like the pie's slices.

use gpui::{App, Bounds, Entity, Pixels, Window};
use std::cell::Cell;
use std::rc::Rc;

use dodai_gpui::follow::{follow_all, FocusFn, Follow};

/// Opacity of the other items while one is selected.
const DIM: f32 = 0.35;

/// Opacity of the other items while the pointer rests on one.
const HOVER_DIM: f32 = 0.6;

#[derive(Default, Clone, Copy)]
pub(crate) struct FocusState {
    pub hover: Option<usize>,
    pub sel: Option<usize>,
}

/// One item's eased focus: `alpha` to paint with, `lift` in 0..=1 for its pop.
#[derive(Clone, Copy)]
pub(crate) struct ItemFocus {
    pub alpha: f32,
    pub lift: f32,
}

/// The handlers' side of a chart's focus: changes the shared state and tells the chart's
/// `on_focus` callback when the focused item (hovered, else selected) changes.
#[derive(Clone)]
pub(crate) struct Gate {
    state: Entity<FocusState>,
    on_focus: Option<FocusFn>,
    on_select: Option<FocusFn>,
    /// The app owns the selection: a click only reports it.
    controlled: bool,
}

/// The selection after a click on `hit`: clicking the selected item clears it.
pub(crate) fn next_selection(cur: Option<usize>, hit: Option<usize>) -> Option<usize> {
    hit.filter(|i| cur != Some(*i))
}

impl Gate {
    fn change(&self, w: &mut Window, cx: &mut App, f: impl FnOnce(&mut FocusState)) {
        let (before, after) = self.state.update(cx, |s, cx| {
            let before = s.hover.or(s.sel);
            let old = *s;
            f(s);
            if s.hover != old.hover || s.sel != old.sel {
                cx.notify();
            }
            (before, s.hover.or(s.sel))
        });
        w.refresh();
        if before != after {
            if let Some(cb) = &self.on_focus {
                cb(after, w, cx);
            }
        }
    }

    /// Sets the hovered item.
    pub fn hover(&self, i: Option<usize>, w: &mut Window, cx: &mut App) {
        self.change(w, cx, |s| s.hover = i);
    }

    /// Selects item `i`, or clears the selection when it already is.
    pub fn toggle(&self, i: Option<usize>, w: &mut Window, cx: &mut App) {
        let next = next_selection(self.state.read(cx).sel, i);
        if !self.controlled {
            self.change(w, cx, |s| s.sel = next);
        }
        if let Some(f) = &self.on_select {
            f(next, w, cx);
        }
    }

    /// The pointer left item `i`: clears the hover only if it is still on `i`.
    fn leave(&self, i: usize, w: &mut Window, cx: &mut App) {
        self.change(w, cx, |s| {
            if s.hover == Some(i) {
                s.hover = None;
            }
        });
    }
}

/// The state shared by the items of one chart.
pub(crate) struct Focus {
    state: Entity<FocusState>,
    items: Vec<ItemFocus>,
    /// `None` when the chart is not interactive: nothing is hit-tested or selected.
    gate: Option<Gate>,
    /// Whether the details popup is shown (the `popup` property).
    popup: bool,
    title: Option<dodai_gpui::follow::ItemTextFn>,
    body: Option<dodai_gpui::follow::ItemTextFn>,
    placement: dodai_gpui::follow::PopupPlacement,
    pinned: bool,
}

/// The popup text from the chart's `default` (heading line, then body lines), the app's own
/// heading and body, and `picked` (`Some(selected?)` when a click hint applies). Pure.
pub(crate) fn popup_compose(
    default: &str,
    title: Option<String>,
    body: Option<String>,
    picked: Option<bool>,
) -> String {
    let (head, rest) = default.split_once('\n').unwrap_or((default, ""));
    let mut out = title.unwrap_or_else(|| head.to_string());
    let body = body.unwrap_or_else(|| rest.to_string());
    if !body.is_empty() {
        out.push('\n');
        out.push_str(&body);
    }
    if let Some(sel) = picked {
        out.push_str(if sel {
            "\nclick to deselect"
        } else {
            "\nclick to select"
        });
    }
    out
}

impl Focus {
    /// The eased focus of `n` items. `id` must be unique to the chart.
    pub fn new(w: &mut Window, cx: &mut App, follow: &Follow, n: usize) -> Self {
        // Hover and selection answer the pointer: they ease even while Animate is off.
        let follow = &follow.sub("focus").answering_input();
        let key = follow.element_id(w, cx);
        let state = w.with_id(key, |w| {
            w.use_keyed_state("focus", cx, |_, _| FocusState::default())
        });
        if let Some(sel) = follow.selected_value() {
            if state.read(cx).sel != sel {
                state.update(cx, |s, _| s.sel = sel);
            }
        }
        let s = *state.read(cx);
        let mut target = Vec::with_capacity(n * 2);
        for i in 0..n {
            let picked = s.sel == Some(i);
            let dim = s.sel.is_some() && !picked;
            target.push(if dim { DIM } else { 1.0 });
            target.push(if picked {
                1.0
            } else if s.hover == Some(i) {
                0.65
            } else {
                0.0
            });
        }
        let shown = follow_all(w, cx, follow, &target);
        let items = (0..n)
            .map(|i| ItemFocus {
                alpha: shown.get(2 * i).copied().unwrap_or(1.0).clamp(0.0, 1.0),
                lift: shown.get(2 * i + 1).copied().unwrap_or(0.0).max(0.0),
            })
            .collect();
        let gate = follow.is_interactive().then(|| Gate {
            state: state.clone(),
            on_focus: follow.focus_fn(),
            on_select: follow.select_fn(),
            controlled: follow.selected_value().is_some(),
        });
        Self {
            state,
            items,
            gate,
            popup: follow.popup_on(),
            title: follow.popup_parts().0,
            body: follow.popup_parts().1,
            placement: follow.popup_parts().2,
            pinned: follow.popup_parts().3,
        }
    }

    pub fn item(&self, i: usize) -> ItemFocus {
        self.items.get(i).copied().unwrap_or(ItemFocus {
            alpha: 1.0,
            lift: 0.0,
        })
    }

    /// Opacity for item `i` of a chart made of elements: its eased dimming, and fainter still
    /// while the pointer rests on another item.
    pub fn opacity(&self, i: usize, cx: &App) -> f32 {
        let other = self.shown(cx).is_some_and(|k| k != i);
        self.item(i).alpha * if other { HOVER_DIM } else { 1.0 }
    }

    /// The handlers' side of the focus, or `None` when the chart is not interactive.
    pub fn gate(&self) -> Option<Gate> {
        self.gate.clone()
    }

    /// The shared state, for handlers that outlive the build.
    pub fn state(&self) -> Entity<FocusState> {
        self.state.clone()
    }

    /// The selected item.
    pub fn selected(&self, cx: &App) -> Option<usize> {
        self.state.read(cx).sel
    }

    /// The bubble of item `i` when it is the selected one: it stays open, placed by
    /// `popup_placement`, until the selection is cleared. `None` for every other item (those
    /// show theirs on hover), and when the popup is off or not pinned.
    pub fn pinned(&self, i: usize, text: &str, cx: &mut App) -> Option<gpui::AnyElement> {
        use dodai_gpui::follow::PopupPlacement::{Above, Beside, Over};
        use gpui::{div, IntoElement as _, ParentElement as _, Styled as _};
        if !(self.popup && self.pinned && self.selected(cx) == Some(i)) {
            return None;
        }
        // A zero-size spot on the item; `anchored` keeps the bubble inside the window by
        // switching to the other side (right of the item, else its left).
        let (spot, corner) = match self.placement {
            Over => (div().left_1_2(), gpui::Corner::TopLeft),
            Above => (div().left_1_2(), gpui::Corner::BottomLeft),
            Beside => (div().left_full(), gpui::Corner::TopLeft),
        };
        let tip = dodai_gpui::panel::DodaiTooltip::view(text.to_string(), cx);
        let pop = gpui::anchored()
            .anchor(corner)
            .offset(gpui::point(gpui::px(6.0), gpui::px(0.0)))
            .child(tip);
        Some(gpui::deferred(spot.absolute().top_0().size_0().child(pop)).into_any_element())
    }

    /// The popup text of item `i`: the heading (`popup_title`, else the first line of `default`),
    /// the body (`popup_with`, else the rest of `default`) and the click hint when interactive.
    pub fn popup_text(&self, i: usize, default: String, cx: &App) -> String {
        popup_compose(
            &default,
            self.title.as_ref().map(|f| f(i)),
            self.body.as_ref().map(|f| f(i)),
            self.is_interactive().then(|| self.selected(cx) == Some(i)),
        )
    }

    /// Whether an item shows its popup on hover (a selected one only when it is not pinned).
    pub fn hover_popup(&self, picked: bool) -> bool {
        self.popup && (!picked || !self.pinned)
    }

    /// Whether the chart reacts to the pointer.
    pub fn is_interactive(&self) -> bool {
        self.gate.is_some()
    }

    /// The item under the pointer, else the selected one.
    pub fn shown(&self, cx: &App) -> Option<usize> {
        let s = self.state.read(cx);
        s.hover.or(s.sel)
    }

    /// Makes `el` (which holds the chart's canvas) hit-test the pointer: `hit(x, y, w, h)`
    /// gets the pointer in the canvas's own pixels and names the item there. Hover follows the
    /// pointer, a click selects (again to clear), leaving clears the hover. The canvas must
    /// store its bounds in `bounds` while painting.
    pub fn pointer(
        &self,
        el: gpui::Stateful<gpui::Div>,
        bounds: &Rc<Cell<Bounds<Pixels>>>,
        hit: impl Fn(f32, f32, f32, f32) -> Option<usize> + 'static,
    ) -> gpui::Stateful<gpui::Div> {
        use gpui::{InteractiveElement as _, StatefulInteractiveElement as _};
        let Some(gate) = self.gate() else {
            return el;
        };
        let hit = Rc::new(hit);
        let at = {
            let b = bounds.clone();
            move |p: gpui::Point<Pixels>| {
                let b = b.get();
                hit(
                    (p.x - b.origin.x).into(),
                    (p.y - b.origin.y).into(),
                    b.size.width.into(),
                    b.size.height.into(),
                )
            }
        };
        let (at_move, at_click) = (at.clone(), at);
        let (g_move, g_click, g_leave) = (gate.clone(), gate.clone(), gate);
        el.on_mouse_move(move |e, w, cx| g_move.hover(at_move(e.position), w, cx))
            .on_hover(move |over, w, cx| {
                if !*over {
                    g_leave.hover(None, w, cx);
                }
            })
            .on_click(move |e, w, cx| g_click.toggle(at_click(e.position()), w, cx))
    }

    /// Hover and click handlers for item `i`'s element.
    pub fn bind<E: gpui::InteractiveElement + gpui::StatefulInteractiveElement>(
        &self,
        el: E,
        i: usize,
    ) -> E {
        let Some(gate) = self.gate() else {
            return el;
        };
        let (a, b) = (gate.clone(), gate);
        el.on_hover(move |on, w, cx| {
            if *on {
                a.hover(Some(i), w, cx);
            } else {
                a.leave(i, w, cx);
            }
        })
        .on_click(move |_, w, cx| b.toggle(Some(i), w, cx))
    }
}

/// Hit test for `n` equal columns across a canvas: the column under the pointer.
pub(crate) fn columns(n: usize) -> impl Fn(f32, f32, f32, f32) -> Option<usize> + 'static {
    move |x, _, w, _| slot(x, w, n)
}

/// Which of `n` equal slots along `0..len` holds `at`.
fn slot(at: f32, len: f32, n: usize) -> Option<usize> {
    (n > 0 && len > 0.0 && (0.0..len).contains(&at))
        .then(|| ((at / len * n as f32) as usize).min(n - 1))
}

/// A one-line readout under a chart: the focused item's text, else `hint`. Always one line
/// tall, so hovering never moves the layout.
pub(crate) fn readout(t: &dodai_core::Theme, text: Option<String>, hint: &str) -> gpui::Div {
    use gpui::{div, px, ParentElement as _, Styled as _};
    let line = (t.typography.size_xs * 1.5).ceil();
    let (text, col) = match text {
        Some(s) => (s, t.palette.text),
        None => (hint.to_string(), t.palette.text_muted),
    };
    crate::gpui::common::label_style(t, div())
        .h(px(line))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_color(dodai_gpui::hsla(col))
        .child(text)
}

#[cfg(test)]
mod tests {
    use super::{next_selection, popup_compose};

    #[test]
    fn popup_text_takes_the_apps_heading_and_body() {
        let d = "Apr\nRevenue  3";
        assert_eq!(popup_compose(d, None, None, None), d);
        assert_eq!(
            popup_compose(d, Some("April".into()), None, None),
            "April\nRevenue  3"
        );
        assert_eq!(
            popup_compose(d, None, Some("mine".into()), Some(false)),
            "Apr\nmine\nclick to select"
        );
        assert_eq!(
            popup_compose("x", None, None, Some(true)),
            "x\nclick to deselect"
        );
    }

    #[test]
    fn a_click_selects_and_a_second_click_clears() {
        assert_eq!(next_selection(None, Some(2)), Some(2));
        assert_eq!(next_selection(Some(2), Some(2)), None);
        assert_eq!(next_selection(Some(1), Some(2)), Some(2));
        assert_eq!(next_selection(Some(1), None), None);
    }
}
