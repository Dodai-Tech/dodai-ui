//! [`Tabs`]: a row of selectable tabs driven by `theme.tab` tokens.

use crate::interact::{track, use_interact};
use crate::motion::{Motion, MotionExt, SelectionMotion};
use crate::paint::{edge_band_canvas, shaped_id, ShapeStyle};
use crate::selection::{SelectionMarker, SelectionTrack};
use crate::text::{first_family, format_label};
use crate::{hsla, theme_of};
use dodai_core::Theme;
use gpui::{
    div, prelude::FluentBuilder, px, App, ElementId, Hsla, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window,
};
use std::cell::Cell;
use std::rc::Rc;

/// Resolved tab paint: shape style, text colour, optional indicator colour.
pub fn tab_style(theme: &Theme, active: bool, hovered: bool) -> (ShapeStyle, Hsla, Option<Hsla>) {
    let k = theme.tab(dodai_core::ItemState::of(active, hovered));
    (
        ShapeStyle::from_tokens(
            theme,
            k.background,
            k.outline.then_some(theme.palette.border_strong),
            active,
            k.outline,
        ),
        hsla(k.foreground),
        k.indicator.map(hsla),
    )
}

/// One tab: an optional label, an optional icon (stacked above the label, or alone) and whether
/// it can be picked.
#[derive(Clone, Debug, PartialEq)]
pub struct TabItem {
    label: Option<SharedString>,
    icon: Option<crate::icons::IconName>,
    disabled: bool,
}

impl TabItem {
    /// A tab with this label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: Some(label.into()),
            icon: None,
            disabled: false,
        }
    }
    /// A tab with only an icon.
    pub fn icon_only(icon: crate::icons::IconName) -> Self {
        Self {
            label: None,
            icon: Some(icon),
            disabled: false,
        }
    }
    /// An icon, placed by [`Tabs::icon_placement`] (above the label unless set).
    #[must_use]
    pub fn icon(mut self, icon: crate::icons::IconName) -> Self {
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

impl<S: Into<SharedString>> From<S> for TabItem {
    fn from(label: S) -> Self {
        Self::new(label)
    }
}

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Tab strip. Controlled: pass `selected` and update it in `on_select`.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    items: Vec<TabItem>,
    active: usize,
    on_select: Option<SelectHandler>,
    corners: Option<dodai_core::Corners>,
    secondary: bool,
    position: Option<dodai_core::TabPosition>,
    icon_placement: Option<dodai_core::IconPlacement>,
    scrollable: bool,
    animation: Option<SelectionMotion>,
    motion: Option<Motion>,
    closable: bool,
    on_close: Option<SelectHandler>,
    on_add: Option<AddHandler>,
}

type AddHandler = Rc<dyn Fn(&mut Window, &mut App)>;

crate::corners_setter!(Tabs);

impl Tabs {
    /// Create a new [`Tabs`]. The active indicator slides from tab to tab.
    #[track_caller]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            corners: None,
            id: id.into(),
            items: Vec::new(),
            active: 0,
            on_select: None,
            secondary: false,
            position: None,
            icon_placement: None,
            scrollable: false,
            animation: None,
            motion: None,
            closable: false,
            on_close: None,
            on_add: None,
        }
    }
    /// Give every tab a close button (a cross after the label). Controlled: the app drops the
    /// label in [`Tabs::on_close`]; the tab is not removed here.
    pub fn closable(mut self, on: bool) -> Self {
        self.closable = on;
        self
    }
    /// Show a "+" button after the last tab; the app adds the tab in the handler.
    pub fn on_add(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_add = Some(Rc::new(f));
        self
    }
    /// How the selection moves between tabs. `None` (the default) is the design's own
    /// ([`Look::selection`](dodai_core::Look::selection)).
    pub fn animation(mut self, a: impl Into<Option<SelectionMotion>>) -> Self {
        self.animation = a.into();
        self
    }
    /// Pace, easing and travel of the tab animations. Defaults to the design's motion.
    pub fn motion(mut self, m: Motion) -> Self {
        self.motion = Some(m);
        self
    }
    /// Scrollable tabs: keep every tab at its natural width and scroll the strip sideways when
    /// it overflows (instead of squeezing the labels).
    pub fn scrollable(mut self, on: bool) -> Self {
        self.scrollable = on;
        self
    }
    /// Secondary tabs: an on-surface label and a full-width underline, for sub-navigation.
    pub fn secondary(mut self, on: bool) -> Self {
        self.secondary = on;
        self
    }
    /// Which side of its content the strip sits on: `Top`, `Bottom`, or `Start` / `End` for a
    /// vertical rail. The active indicator is the edge facing the content; the arrow keys follow
    /// the strip's direction. `None` (the default) is the design's own
    /// ([`Look::tab_position`](dodai_core::Look::tab_position)). Vertical strips do not scroll.
    pub fn position(mut self, p: impl Into<Option<dodai_core::TabPosition>>) -> Self {
        self.position = p.into();
        self
    }
    /// Where each tab's icon sits relative to its label: `Top` (stacked above), `Bottom`, or
    /// `Start` / `End` beside it. `None` (the default) is the design's own
    /// ([`Look::tab_icon`](dodai_core::Look::tab_icon)). Secondary tabs always lay the two side
    /// by side.
    pub fn icon_placement(mut self, p: impl Into<Option<dodai_core::IconPlacement>>) -> Self {
        self.icon_placement = p.into();
        self
    }
    /// The tabs, in order. A plain string is a tab with just that label.
    pub fn items<I: Into<TabItem>>(mut self, items: impl IntoIterator<Item = I>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// Adds one tab at the end.
    pub fn item(mut self, item: impl Into<TabItem>) -> Self {
        self.items.push(item.into());
        self
    }
    /// Index of the active tab.
    pub fn selected(mut self, i: usize) -> Self {
        self.active = i;
        self
    }
    crate::callback!(
        /// Called with the clicked tab index.
        on_select,
        usize
    );
    crate::callback!(
        /// Called with the index of the tab whose close button was clicked. Setting it also
        /// makes every tab closable.
        on_close,
        usize
    );
}

impl Tabs {
    /// Tab `i`: styled for its active / hover state, with its icon, label and indicator.
    fn tab(
        &self,
        t: &dodai_core::Theme,
        i: usize,
        pan: Option<Rc<Cell<Pan>>>,
        measure: Option<&SelectionTrack>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let item = self.items.get(i);
        let label = item.and_then(|x| x.label.as_ref());
        let id: ElementId = (self.id.clone(), i.to_string()).into();
        let st = use_interact(&id, window, cx);
        let hovered = st.read(cx).hovered;
        let active = i == self.active;
        let p = crate::motion::smooth_with(
            window,
            cx,
            id.clone(),
            if active { 1.0 } else { 0.0 },
            self.motion_of(cx),
        );
        let off = item.is_some_and(|x| x.disabled);
        let (mut style, fg, indicator) = tab_style(t, active, hovered && !off);
        let (on_s, on_fg, _) = tab_style(t, true, hovered);
        let (off_s, off_fg, _) = tab_style(t, false, hovered);
        style.fill =
            if measure.is_some() && t.tab(dodai_core::ItemState::SELECTED).background.is_some() {
                // The active pill is one shared element that slides between tabs.
                if active {
                    None
                } else {
                    off_s.fill
                }
            } else {
                crate::motion::mix_opt(off_s.fill, on_s.fill, p)
            };
        let fg = if p > 0.0 && p < 1.0 {
            crate::motion::mix(off_fg, on_fg, p)
        } else {
            fg
        };
        let indicator = if measure.is_some() {
            None
        } else {
            indicator
                .or_else(|| tab_style(t, true, hovered).2.filter(|_| p > 0.01))
                .map(|c| c.opacity(p))
        };
        let fg = if off {
            hsla(t.palette.text_disabled)
        } else {
            fg
        };
        let fg = if self.secondary
            && active
            && !off
            && t.tab(dodai_core::ItemState::SELECTED).background.is_none()
        {
            hsla(t.palette.roles.on_surface)
        } else {
            fg
        };
        let place = self.icon_placement_of(t);
        let stacked =
            label.is_some() && item.is_some_and(|x| x.icon.is_some()) && place.is_stacked();
        let height = if stacked && !self.secondary {
            t.scale(dodai_core::Scale::Wide)
        } else if t.look().segmented_tabs {
            t.shape.control_height - 6.0
        } else {
            t.shape.control_height
        };
        let shape = if t.look().segmented_tabs {
            crate::paint::scaled_shape(&t.shape, t.shape.control_height)
        } else {
            t.shape.clone()
        };
        let mut tab = track(shaped_id(id, &shape, style), &st, cx)
            .min_h(px(height))
            .px(px(t.spacing.md))
            .flex()
            .items_center()
            .when(!off, |d| d.cursor_pointer())
            .font_family(first_family(t.typography.body))
            .text_size(px(t.typography.size_md))
            .text_color(fg);
        if t.look().tonal {
            tab = crate::text::typeset(tab, t, dodai_core::TypeRole::TitleSmall);
        }
        if stacked && !self.secondary {
            tab = tab.flex_col().justify_center().gap(px(t.spacing.half()));
        } else {
            tab = tab.gap(px(t.spacing.sm));
        }
        let glyph = item.and_then(|x| x.icon.as_ref()).map(|icon| {
            crate::icons::Icon::new(*icon)
                .size(t.sizes().icon_sm)
                .color(fg)
        });
        let text = label.map(|label| format_label(&t.typography, label));
        // Side by side, the row is not mirrored here: `Start` is before the label in reading
        // order, which is the right in a right-to-left layout.
        let glyph_first = place.icon_first() != (!place.is_stacked() && crate::is_rtl());
        if glyph_first {
            tab = tab.children(glyph).children(text);
        } else {
            tab = tab.children(text).children(glyph);
        }
        if let (true, Some(f)) = (
            self.closable || self.on_close.is_some(),
            self.on_close.clone(),
        ) {
            let fgc = fg;
            tab = tab.child(
                div()
                    .id((self.id.clone(), SharedString::from(format!("close{i}"))))
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(t.sizes().icon_sm))
                    .cursor_pointer()
                    .opacity(0.7)
                    .hover(|d| d.opacity(1.0))
                    .child(
                        crate::icons::Icon::new(crate::icons::IconName::Close)
                            .size(t.sizes().icon_sm * 0.75)
                            .color(fgc),
                    )
                    .on_click(move |_, w, cx| {
                        cx.stop_propagation();
                        f(i, w, cx)
                    }),
            );
        }
        if let Some(c) = indicator {
            tab = tab.child(edge_band_canvas(
                &t.shape,
                t.shape.border_width,
                c,
                self.position_of(t).indicator_edge(),
            ));
        }
        if let Some(m) = measure {
            // Report where this tab sits so the shared indicator can travel to it.
            tab = tab.relative().child(m.item(i));
        }
        if let (false, Some(f)) = (off, self.on_select.clone()) {
            tab = tab.on_click(move |_, w, cx| {
                // A drag that ends over a tab is a pan, not a click.
                if pan.as_ref().is_some_and(|p| p.get().moved) {
                    return;
                }
                f(i, w, cx)
            });
        }
        if self.scrollable {
            tab = tab.flex_none().whitespace_nowrap();
        }
        if self.animation_of(t) == SelectionMotion::Lift {
            // Nothing slides: the chosen tab rises off the page and the old one drops back.
            use dodai_core::TabPosition as P;
            let d = (t.shape.border_width * 2.0).max(2.0) * p;
            tab = tab.relative();
            tab = match self.position_of(t) {
                P::Top => tab.top(px(-d)),
                P::Bottom => tab.top(px(d)),
                P::Start => tab.left(px(d)),
                P::End => tab.left(px(-d)),
            };
        }
        tab
    }

    /// The scrolling strip around `row`: keeps the selected tab in view and pans with the wheel
    /// and the pointer.
    fn scroll_strip(
        &self,
        row: gpui::Div,
        state: &gpui::Entity<ScrollState>,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        // Keep the selected tab in view, but only when the selection changes so the user
        // can still scroll the strip freely. gpui only knows the strip's size after its
        // first layout, so the request is repeated for a few frames after a change.
        let (handle, pan) = {
            let s = state.read(cx);
            (s.handle.clone(), s.pan.clone())
        };
        let (seen, tries) = (state.read(cx).seen, state.read(cx).tries);
        if seen != self.active || tries < 3 {
            handle.scroll_to_item(self.active);
            let fresh = seen != self.active;
            state.update(cx, |s, _| {
                s.seen = self.active;
                s.tries = if fresh { 1 } else { s.tries + 1 };
            });
            crate::motion::next_frame(window);
        }
        // A mouse wheel only scrolls vertically; over an overflowing strip, turn it into a
        // sideways scroll (trackpads already send horizontal deltas, which gpui handles).
        let (wheel, down, drag, up) = (
            handle.clone(),
            (handle.clone(), pan.clone()),
            (handle.clone(), pan.clone()),
            pan,
        );
        let el = gpui::StatefulInteractiveElement::track_scroll(
            gpui::InteractiveElement::id(row.w_full(), (self.id.clone(), "scroll")),
            &handle,
        )
        .overflow_x_scroll();
        let el = gpui::InteractiveElement::on_scroll_wheel(el, move |ev, window, cx| {
            let d = ev.delta.pixel_delta(window.line_height());
            let max = wheel.max_offset().width;
            if max > gpui::Pixels::ZERO && d.y.abs() > d.x.abs() {
                let mut o = wheel.offset();
                o.x = (o.x - d.y).clamp(-max, gpui::Pixels::ZERO);
                wheel.set_offset(o);
                window.refresh();
                cx.stop_propagation();
            }
        });
        let el = gpui::InteractiveElement::on_mouse_down(
            el,
            gpui::MouseButton::Left,
            move |ev, _, _| {
                down.1.set(Pan {
                    from: Some((f32::from(ev.position.x), f32::from(down.0.offset().x))),
                    moved: false,
                });
            },
        );
        let el = gpui::InteractiveElement::on_mouse_move(el, move |ev, window, _| {
            let mut p = drag.1.get();
            let Some((x0, o0)) = p.from else {
                return;
            };
            if ev.pressed_button != Some(gpui::MouseButton::Left) {
                drag.1.set(Pan::default());
                return;
            }
            let dx = f32::from(ev.position.x) - x0;
            if dx.abs() > 4.0 {
                p.moved = true;
            }
            if p.moved {
                let max = f32::from(drag.0.max_offset().width);
                let mut o = drag.0.offset();
                o.x = px((o0 + dx).clamp(-max, 0.0));
                drag.0.set_offset(o);
                window.refresh();
            }
            drag.1.set(p);
        });
        gpui::InteractiveElement::on_mouse_up(el, gpui::MouseButton::Left, move |_, _, _| {
            let p = up.get();
            // Keep `moved` through the click that follows the release, clear it after.
            up.set(Pan {
                from: None,
                moved: p.moved,
            });
        })
        .into_any_element()
    }

    fn build(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own = crate::own::Own::new(window, cx, self.id.clone(), self.active);
        self.active = own.get();
        let (state, inner) = (own.setter(), self.on_select.take());
        let current = state.clone();
        self.on_select = Some(Rc::new(move |i, w, cx| {
            crate::own::choose(&state, cx, i);
            if let Some(f) = &inner {
                f(i, w, cx);
            }
        }));
        let t = theme_of(cx);
        let t = crate::apply_corners(t, self.corners);
        let strip = t.look().segmented_tabs;
        let position = self.position_of(&t);
        let vertical = position.is_vertical();
        // Arrow keys, Home and End move the selection once the strip has focus.
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let keys = {
            let (n, f) = (self.items.len(), self.on_select.clone());
            let disabled: Vec<usize> = (0..n).filter(|&i| self.items[i].disabled).collect();
            move |e: &gpui::KeyDownEvent, w: &mut Window, cx: &mut App| {
                // The live selection: several keys can land before the next render.
                let at = current.read(cx).1;
                let to = crate::roving::next(
                    e.keystroke.key.as_str(),
                    if vertical {
                        crate::roving::Axis::Vertical
                    } else {
                        crate::roving::Axis::Horizontal
                    },
                    at,
                    n,
                    |i| !disabled.contains(&i),
                );
                if let (Some(to), Some(f)) = (to, &f) {
                    f(to, w, cx);
                }
            }
        };
        let row = div().relative().flex().gap(px(t.spacing.xs));
        let row = if vertical { row.flex_col() } else { row };
        let mut row = gpui::InteractiveElement::on_key_down(
            gpui::InteractiveElement::track_focus(row, &focus),
            keys,
        );
        row = gpui::InteractiveElement::on_mouse_down(row, gpui::MouseButton::Left, {
            let focus = focus.clone();
            move |_, w, _| w.focus(&focus)
        });
        // One indicator slides between tabs when the design underlines the active tab.
        let tokens = t.tab(dodai_core::ItemState::SELECTED);
        let pill = tokens.background.is_some() && !tokens.outline;
        let kind = self.animation_of(&t);
        let travels = kind != SelectionMotion::Lift;
        let track = (travels && (pill || (!tokens.outline && tokens.indicator.is_some())))
            .then(|| SelectionTrack::new(self.id.clone(), window, cx).vertical(vertical));
        // Scrollable strips pan with the pointer too: a swipe or drag moves them sideways.
        let scroll = (self.scrollable && !vertical).then(|| {
            window.use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollState {
                handle: gpui::ScrollHandle::new(),
                seen: usize::MAX,
                tries: 0,
                pan: Rc::new(Cell::new(Pan::default())),
            })
        });
        let motion = self.motion_of(cx);
        if let Some(track) = &track {
            row = row.child(track.container());
        }
        if let (true, Some(track)) = (pill, &track) {
            // The filled tab travels to the active one, the design's way.
            let (style, _, _) = tab_style(&t, true, false);
            let shape = if strip {
                crate::paint::scaled_shape(&t.shape, t.shape.control_height)
            } else {
                t.shape.clone()
            };
            let marker = SelectionMarker::fill(shape, style);
            row = row.child(track.indicator(self.active, kind, motion, marker, window, cx));
        }
        let count = self.items.len();
        for i in 0..count {
            let pan = scroll.as_ref().map(|s| s.read(cx).pan.clone());
            row = row.child(self.tab(&t, i, pan, track.as_ref(), window, cx));
        }
        if let Some(f) = self.on_add.clone() {
            let fg = hsla(t.tab(dodai_core::ItemState::of(false, false)).foreground);
            row = row.child(
                div()
                    .id((self.id.clone(), "add"))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(t.shape.control_height))
                    .cursor_pointer()
                    .opacity(0.8)
                    .hover(|d| d.opacity(1.0))
                    .child(
                        crate::icons::Icon::new(crate::icons::IconName::Plus)
                            .size(t.sizes().icon_sm)
                            .color(fg),
                    )
                    .on_click(move |_, w, cx| f(w, cx)),
            );
        }
        if let (false, Some(track)) = (pill, &track) {
            let colour = tab_style(&t, true, false).2.unwrap_or_default();
            let marker = SelectionMarker::underline(colour).on_edge(position.indicator_edge());
            row = row.child(track.indicator(self.active, kind, motion, marker, window, cx));
        }
        let inner = match scroll {
            Some(state) => self.scroll_strip(row, &state, window, cx),
            None => row.into_any_element(),
        };
        if !strip {
            return inner;
        }
        // The same bordered capsule as a segmented control; a row parent keeps it as wide as its
        // tabs, and a scrolling strip pans inside it.
        let p = &t.palette;
        let style =
            ShapeStyle::from_tokens(&t, Some(p.background), Some(p.border_strong), false, false)
                .with_surface(&t, dodai_core::SurfaceClass::Bar);
        let capsule = crate::paint::shaped(&t.shape, style)
            .flex()
            .min_w_0()
            .max_w_full()
            .p(px(t.spacing.half()))
            .child(inner);
        div().flex().child(capsule).into_any_element()
    }
}

/// Pointer pan state of a scrollable strip.
#[derive(Clone, Copy, Default)]
struct Pan {
    /// Pointer x and scroll offset when the button went down.
    from: Option<(f32, f32)>,
    /// The pointer travelled far enough that this press is a drag, not a click.
    moved: bool,
}

struct ScrollState {
    handle: gpui::ScrollHandle,
    seen: usize,
    tries: u8,
    pan: Rc<Cell<Pan>>,
}

crate::entry_render!(Tabs);

impl Tabs {
    /// Where the strip sits, with `Start` / `End` made physical for the layout direction.
    fn position_of(&self, t: &Theme) -> dodai_core::TabPosition {
        self.position
            .unwrap_or(t.look().tab_position)
            .physical(crate::is_rtl())
    }
    fn icon_placement_of(&self, t: &Theme) -> dodai_core::IconPlacement {
        if self.secondary {
            return dodai_core::IconPlacement::Start;
        }
        self.icon_placement.unwrap_or(t.look().tab_icon)
    }
    fn animation_of(&self, t: &Theme) -> SelectionMotion {
        self.animation.unwrap_or(t.look().selection)
    }
    fn motion_of(&self, cx: &App) -> Motion {
        self.motion.unwrap_or_else(|| Motion::of(cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::light_rounded;

    #[test]
    fn active_tab_uses_indicator_tokens() {
        let t = light_rounded();
        let (s, fg, ind) = tab_style(&t, true, false);
        // M3 primary tab: no fill, `primary` label and indicator.
        assert!(s.fill.is_none());
        assert_eq!(fg, hsla(t.palette.primary));
        assert_eq!(ind, Some(hsla(t.palette.primary)));
        let (s, fg, ind) = tab_style(&t, false, false);
        assert!(s.fill.is_none() && ind.is_none());
        assert_eq!(fg, hsla(t.palette.roles.on_surface_variant));
        let (s, _, _) = tab_style(&t, false, true);
        assert_eq!(
            s.fill,
            Some(hsla(
                t.palette
                    .roles
                    .on_surface
                    .with_alpha(dodai_core::StateLayer::HOVER)
            ))
        );
    }
}
