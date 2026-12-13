//! The strips of a desktop window: [`MenuBar`] (titles with a dropdown each, the ones that do
//! not fit folding into one overflow menu), [`StatusBar`] (a docked footer of status text) and
//! [`PropertyGrid`] (labelled values with inline editors).

use crate::menu::{Menu, MenuItem};
use crate::popover::Popover;
use crate::{hsla, theme_of};
use dodai_core::{Kit, Theme};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    div, px, AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window,
};
use std::rc::Rc;

type PickFn = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

/// A bar of menu titles, a dropdown under each. When the bar is too narrow the last titles
/// fold into one `⋯` menu that lists them under their names (the rule is
/// [`dodai_core::menubar::fit`]). `on_select` gets the menu and the item index, also for items
/// reached through the overflow menu.
#[derive(IntoElement)]
pub struct MenuBar {
    id: ElementId,
    menus: Vec<(SharedString, Vec<MenuItem>)>,
    width: Option<f32>,
    on_select: Option<PickFn>,
}

impl MenuBar {
    /// A new, empty bar.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            menus: Vec::new(),
            width: None,
            on_select: None,
        }
    }
    /// Add a menu: its title and its items.
    pub fn menu(
        mut self,
        title: impl Into<SharedString>,
        items: impl IntoIterator<Item = MenuItem>,
    ) -> Self {
        self.menus.push((title.into(), items.into_iter().collect()));
        self
    }
    /// How wide the bar may be, in px; by default the window's width.
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// Called with the menu index and the item index when an item is chosen.
    pub fn on_select(mut self, f: impl Fn(usize, usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

fn menu_for(
    id: (ElementId, String),
    items: Vec<MenuItem>,
    pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Menu {
    Menu::new(id).items(items).width(220.0).on_select(pick)
}

impl RenderOnce for MenuBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = theme_of(cx);
        let text_size = t.typography.size_sm;
        let gap = t.spacing.xs;
        let titles: Vec<f32> = self
            .menus
            .iter()
            .map(|(l, _)| dodai_core::menubar::title_width(l, text_size, t.spacing.lg))
            .collect();
        let available = self
            .width
            .unwrap_or_else(|| f32::from(window.viewport_size().width));
        let overflow_w = dodai_core::menubar::title_width("⋯", text_size, t.spacing.lg);
        let shown = dodai_core::menubar::fit(&titles, gap, available, overflow_w);
        let mut bar = div()
            .id(self.id.clone())
            .flex()
            .items_center()
            .gap(px(gap))
            .text_size(px(text_size))
            .text_color(hsla(t.palette.text));
        for (m, (title, items)) in self.menus.iter().enumerate().take(shown) {
            let pick = self.on_select.clone();
            let id = (self.id.clone(), format!("m{m}"));
            bar = bar.child(
                Popover::new((self.id.clone(), format!("p{m}")))
                    .trigger(
                        crate::Button::new((self.id.clone(), format!("b{m}")), title.clone())
                            .variant(dodai_core::ButtonVariant::Ghost),
                    )
                    .content(menu_for(id, items.clone(), move |i, w, cx| {
                        if let Some(f) = &pick {
                            f(m, i, w, cx);
                        }
                    }))
                    .bare(true)
                    .close_on_click(true),
            );
        }
        if shown < self.menus.len() {
            let rows: Vec<(String, Vec<dodai_core::menu::MenuRow>)> = self
                .menus
                .iter()
                .map(|(l, items)| (l.to_string(), items.iter().map(MenuItem::row).collect()))
                .collect();
            let (rows, map) = dodai_core::menubar::overflow_rows(&rows, shown);
            let items: Vec<MenuItem> = rows
                .iter()
                .zip(&map)
                .map(|(r, at)| match at {
                    Some((m, i)) => self.menus[*m].1[*i].clone(),
                    None if r.separator => MenuItem::separator(),
                    None => MenuItem::new(r.label.clone()).disabled(true),
                })
                .collect();
            let pick = self.on_select.clone();
            let id = (self.id.clone(), "overflow".to_string());
            bar = bar.child(
                Popover::new((self.id.clone(), "overflow-pop"))
                    .trigger(
                        crate::Button::new((self.id.clone(), "overflow-btn"), "⋯")
                            .variant(dodai_core::ButtonVariant::Ghost),
                    )
                    .content(menu_for(id, items, move |r, w, cx| {
                        if let (Some(f), Some(Some((m, i)))) = (&pick, map.get(r)) {
                            f(*m, *i, w, cx);
                        }
                    }))
                    .bare(true)
                    .close_on_click(true),
            );
        }
        bar
    }
}

fn kit_colours(t: &Theme, kit: Kit) -> (Option<gpui::Hsla>, Option<gpui::Hsla>, gpui::Hsla) {
    let k = t.kit(kit, false);
    (k.fill.map(hsla), k.border.map(hsla), hsla(k.fg))
}

/// A docked footer strip: status text at the start and at the end, small and muted, a rule
/// above it, square corners. Children go at the start; [`trailing`](Self::trailing) ones at the
/// end. What the text says is the app's business.
#[derive(IntoElement)]
pub struct StatusBar {
    id: ElementId,
    leading: Vec<AnyElement>,
    trailing: Vec<AnyElement>,
    separators: bool,
}

impl StatusBar {
    /// A new, empty bar.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            leading: Vec::new(),
            trailing: Vec::new(),
            separators: true,
        }
    }
    /// An item at the end.
    pub fn trailing(mut self, e: impl IntoElement) -> Self {
        self.trailing.push(e.into_any_element());
        self
    }
    /// Thin rules between the items (on by default).
    pub fn separators(mut self, on: bool) -> Self {
        self.separators = on;
        self
    }
}

impl ParentElement for StatusBar {
    fn extend(&mut self, e: impl IntoIterator<Item = AnyElement>) {
        self.leading.extend(e);
    }
}

fn with_rules(
    items: Vec<AnyElement>,
    rule: gpui::Hsla,
    on: bool,
    (w, h): (f32, f32),
) -> Vec<AnyElement> {
    let mut out = Vec::new();
    for (i, e) in items.into_iter().enumerate() {
        if on && i > 0 {
            out.push(div().w(px(w)).h(px(h)).bg(rule).into_any_element());
        }
        out.push(e);
    }
    out
}

impl RenderOnce for StatusBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = theme_of(cx);
        let (fill, border, fg) = kit_colours(&t, Kit::StatusBar);
        let k = t.kit(Kit::StatusBar, false);
        let rule = border.unwrap_or(fg);
        let rule_size = (t.shape.border_width, t.typography.size_sm);
        div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .px(px(k.padding.0))
            .py(px(k.padding.1))
            .gap(px(t.spacing.md))
            .when_some(fill, |d, f| d.bg(f))
            .text_color(fg)
            .text_size(px(t.typography.size_sm))
            .border_t(px(t.shape.border_width))
            .border_color(rule)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(t.spacing.md))
                    .children(with_rules(self.leading, rule, self.separators, rule_size)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(t.spacing.md))
                    .children(with_rules(self.trailing, rule, self.separators, rule_size)),
            )
    }
}

/// Labelled values: a muted label column beside a value column, a hairline between rows. A
/// value is any element, so a row can hold an inline editor (a [`crate::TextInput`], a toggle).
#[derive(IntoElement)]
pub struct PropertyGrid {
    id: ElementId,
    rows: Vec<(SharedString, AnyElement)>,
    label_width: f32,
}

impl PropertyGrid {
    /// A new, empty grid.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            rows: Vec::new(),
            label_width: 0.4,
        }
    }
    /// A row: its label and its value (text or an editor).
    pub fn row(mut self, label: impl Into<SharedString>, value: impl IntoElement) -> Self {
        self.rows.push((label.into(), value.into_any_element()));
        self
    }
    /// The share of the width the label column takes, 0.1 to 0.9 (0.4 by default).
    pub fn label_width(mut self, share: f32) -> Self {
        self.label_width = share.clamp(0.1, 0.9);
        self
    }
}

impl RenderOnce for PropertyGrid {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = theme_of(cx);
        let (_, border, fg) = kit_colours(&t, Kit::PropertyGrid);
        let k = t.kit(Kit::PropertyGrid, false);
        let rule = border.unwrap_or(fg);
        let n = self.rows.len();
        let mut grid = div()
            .id(self.id)
            .flex()
            .flex_col()
            .w_full()
            .text_size(px(t.typography.size_sm))
            .text_color(fg);
        for (i, (label, value)) in self.rows.into_iter().enumerate() {
            let mut row = div()
                .flex()
                .items_center()
                .gap(px(t.spacing.md))
                .px(px(k.padding.0))
                .py(px(k.padding.1))
                .child(
                    div()
                        .w(gpui::relative(self.label_width))
                        .flex_none()
                        .text_color(hsla(t.palette.text_muted))
                        .child(label),
                )
                .child(div().flex_1().child(value));
            if i + 1 < n {
                row = row.border_b(px(t.shape.border_width)).border_color(rule);
            }
            grid = grid.child(row);
        }
        grid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::hsla;

    fn items(n: usize) -> Vec<AnyElement> {
        (0..n).map(|_| div().into_any_element()).collect()
    }

    #[test]
    fn a_rule_goes_between_items_never_before_the_first_or_after_the_last() {
        let rule = hsla(0.0, 0.0, 0.5, 1.0);
        assert_eq!(with_rules(items(3), rule, true, (1.0, 8.0)).len(), 5);
        assert_eq!(with_rules(items(1), rule, true, (1.0, 8.0)).len(), 1);
        assert_eq!(with_rules(items(0), rule, true, (1.0, 8.0)).len(), 0);
    }

    #[test]
    fn no_rules_when_separators_are_off() {
        let rule = hsla(0.0, 0.0, 0.5, 1.0);
        assert_eq!(with_rules(items(3), rule, false, (1.0, 8.0)).len(), 3);
    }
}
