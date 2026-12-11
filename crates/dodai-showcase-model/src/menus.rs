//! Menus built from plain nodes, laid out like the gpui `Menu`: an icon slot, the label, a
//! shortcut and a sub-menu mark per row, separators between groups, danger and disabled rows.

use dodai_core::{ButtonVariant as V, Tone};
use dodai_icons::IconId;

use crate::b::*;
use crate::catalog::Ctx;
use crate::commands::flip;
use crate::node::{Axis, Bind, Font, Gap, Ink, Node, Stack, TextRole, TextStyle};

/// One row of a menu.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Item {
    /// The label.
    pub label: String,
    /// Leading icon.
    pub icon: Option<IconId>,
    /// Shortcut text at the end.
    pub shortcut: Option<String>,
    /// Opens a sub-menu (a mark at the end).
    pub sub: bool,
    /// The rows of the sub-menu, shown under the row while it is open.
    pub children: Vec<Item>,
    /// A destructive action (danger colour).
    pub danger: bool,
    /// Greyed out.
    pub disabled: bool,
    /// The chosen row: a check in the icon slot.
    pub checked: bool,
    /// A toggle: pressing flips its mark and leaves the menu open.
    pub keep_open: bool,
}

/// A menu row or a separator.
#[derive(Debug, Clone, PartialEq)]
pub enum Entry {
    /// A row.
    Item(Item),
    /// A line between groups.
    Separator,
}

/// A row labelled `label`.
pub fn item(label: &str) -> Item {
    Item {
        label: label.into(),
        ..Item::default()
    }
}

impl Item {
    /// Leading icon.
    pub fn icon(mut self, i: IconId) -> Self {
        self.icon = Some(i);
        self
    }
    /// Shortcut text.
    pub fn shortcut(mut self, s: &str) -> Self {
        self.shortcut = Some(s.into());
        self
    }
    /// Opens a sub-menu.
    pub fn sub(mut self) -> Self {
        self.sub = true;
        self
    }
    /// Opens a sub-menu of `rows` when pressed.
    pub fn submenu(mut self, rows: Vec<Item>) -> Self {
        self.sub = true;
        self.children = rows;
        self
    }
    /// Destructive.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
    /// Greyed out.
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    /// The chosen row.
    pub fn checked(mut self) -> Self {
        self.checked = true;
        self
    }
    /// A toggle that leaves the menu open.
    pub fn keep_open(mut self) -> Self {
        self.keep_open = true;
        self
    }
    /// As a menu entry.
    pub fn entry(self) -> Entry {
        Entry::Item(self)
    }
}

/// A floating menu `width` px wide holding `entries`.
pub fn menu(c: &Ctx, width: f32, entries: Vec<Entry>) -> Node {
    // A row spans the popup's content box, so its shortcut and sub-menu mark sit at the far end.
    let inner = width - 2.0 * c.theme.kit(dodai_core::Kit::Popup, false).padding.0;
    Node::Popup(Box::new(Node::Stack(Stack {
        axis: Axis::Column,
        wrap: false,
        gap: Gap::Xs,
        centre: false,
        width: Some(width),
        items: entries.into_iter().map(|e| row(c, e, inner)).collect(),
    })))
}

fn row(c: &Ctx, e: Entry, width: f32) -> Node {
    let it = match e {
        Entry::Separator => return Node::Divider,
        Entry::Item(it) => it,
    };
    if !it.children.is_empty() {
        let key = format!("menu:{}", it.label);
        let mut open = button(&it.label, V::Ghost)
            .plain()
            .size(dodai_core::ControlSize::XSmall)
            .counter(flip(&key, false));
        if let Some(i) = it.icon {
            open = open.icon(i);
        }
        let shown = c.values.flag(&Bind::new(&key, false));
        let mut rows = vec![open.node()];
        if shown {
            // The sub-menu opens under its row, indented, so it never covers the rows below.
            let indent = c.theme.sizes().icon_sm + c.theme.spacing.half();
            rows.extend(it.children.into_iter().map(|ch| {
                line(vec![
                    Node::Space(indent),
                    row(c, ch.entry(), width - indent),
                ])
            }));
        }
        return Node::Stack(Stack {
            axis: Axis::Column,
            wrap: false,
            gap: Gap::Xs,
            centre: false,
            width: None,
            items: rows,
        });
    }
    if it.keep_open {
        let key = format!("menu:{}", it.label);
        let on = c.values.flag(&Bind::new(&key, false));
        let mut b = button(&it.label, V::Ghost)
            .plain()
            .size(dodai_core::ControlSize::XSmall)
            .counter(flip(&key, false));
        if on || it.checked {
            b = b.icon(IconId::Check);
        }
        return b.node();
    }
    let ty = &c.theme.typography;
    let ink = if it.disabled {
        Ink::Disabled
    } else if it.danger {
        Ink::Tone(Tone::Danger)
    } else {
        Ink::Text
    };
    let slot = c.theme.sizes().icon_sm + c.theme.spacing.half();
    let mut items = vec![match it.icon.or(it.checked.then_some(IconId::Check)) {
        Some(i) => Node::Icon(i, c.theme.sizes().icon_sm),
        None => Node::Space(slot * 0.7),
    }];
    items.push(Node::Text(
        it.label,
        TextRole::Styled(TextStyle {
            size: ty.size_md,
            font: Font::Body,
            ink,
            caps: ty.uppercase_labels,
        }),
    ));
    items.push(Node::Grow);
    if let Some(s) = it.shortcut {
        items.push(muted(s));
    }
    if it.sub {
        items.push(Node::Icon(IconId::ChevronRight, c.theme.sizes().icon_sm));
    }
    Node::Stack(Stack {
        axis: Axis::Row,
        wrap: false,
        gap: Gap::Sm,
        centre: true,
        width: Some(width),
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_and_separators_keep_their_order() {
        let theme = dodai_core::themes::all()[0].clone();
        let values = crate::Values::default();
        let c = Ctx {
            theme: &theme,
            values: &values,
        };
        let m = menu(
            &c,
            240.0,
            vec![
                item("Edit").icon(IconId::Edit).shortcut("⌘E").entry(),
                Entry::Separator,
                item("Delete").danger().entry(),
            ],
        );
        let Node::Popup(body) = m else {
            panic!("a popup")
        };
        let Node::Stack(s) = *body else {
            panic!("a column")
        };
        assert_eq!(s.width, Some(240.0));
        assert_eq!(s.items.len(), 3);
        assert_eq!(s.items[1], Node::Divider);
    }

    #[test]
    fn a_checked_row_shows_a_check_and_a_toggle_is_a_button() {
        let theme = dodai_core::themes::all()[0].clone();
        let values = crate::Values::default();
        let c = Ctx {
            theme: &theme,
            values: &values,
        };
        let Node::Stack(s) = row(&c, item("Modified").checked().entry(), 200.0) else {
            panic!("a row")
        };
        assert!(s
            .items
            .iter()
            .any(|n| matches!(n, Node::Icon(IconId::Check, _))));
        assert!(!matches!(
            row(&c, item("Hidden").keep_open().entry(), 200.0),
            Node::Stack(_)
        ));
    }
}
