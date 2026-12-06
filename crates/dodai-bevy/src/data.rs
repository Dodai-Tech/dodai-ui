//! Data display: lists, tables, timelines, scroll areas, carousels, markdown, images, panes and
//! live sample feeds.

#![allow(clippy::type_complexity)]

use std::sync::{Arc, Mutex};

use bevy::ecs::spawn::SpawnWith;
use bevy::prelude::*;
use dodai_core::stream::RingBuffer;
use dodai_core::{CardVariant, Tone};

use crate::interact::{UiSelectGroup, UiSelectable};
use crate::kit::{kit, kit_pressable, Kit};
use crate::parts::{caption, column, glyph, row, wide, Glyph};
use crate::widgets::{divider, text, ControlEvent, ControlKind, ControlPointer, TextRole, UiText};

type Spawner<'a> = ChildSpawner<'a>;

/// One row of a [`list`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ListRow {
    /// Title.
    pub title: String,
    /// Second line.
    pub detail: Option<String>,
    /// Small line above the title.
    pub overline: Option<String>,
    /// Text at the end of the row.
    pub trailing: Option<String>,
    /// Initials of a round avatar before the text.
    pub avatar: Option<String>,
    /// Starts selected.
    pub selected: bool,
}

impl ListRow {
    /// A row with a title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..default()
        }
    }

    /// With a second line.
    #[must_use]
    pub fn detail(mut self, d: impl Into<String>) -> Self {
        self.detail = Some(d.into());
        self
    }

    /// With a line above the title.
    #[must_use]
    pub fn overline(mut self, d: impl Into<String>) -> Self {
        self.overline = Some(d.into());
        self
    }

    /// With text at the end.
    #[must_use]
    pub fn trailing(mut self, d: impl Into<String>) -> Self {
        self.trailing = Some(d.into());
        self
    }

    /// With an avatar of these initials.
    #[must_use]
    pub fn avatar(mut self, d: impl Into<String>) -> Self {
        self.avatar = Some(d.into());
        self
    }

    /// Starts selected.
    #[must_use]
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
}

fn list_row(r: ListRow, i: usize) -> impl Bundle {
    (
        kit_pressable(Kit::Row {
            selected: r.selected,
        }),
        UiSelectable(i),
        wide(row(12.0)),
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            if let Some(a) = r.avatar {
                c.spawn(crate::components::avatar(a, 40.0));
            }
            c.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    ..default()
                },
                Children::spawn(SpawnWith(move |t: &mut Spawner| {
                    if let Some(o) = r.overline {
                        t.spawn(caption(o));
                    }
                    t.spawn(text(r.title, TextRole::Content));
                    if let Some(d) = r.detail {
                        t.spawn(text(d, TextRole::Muted));
                    }
                })),
            ));
            if let Some(t) = r.trailing {
                c.spawn(caption(t));
            }
        })),
    )
}

/// A list of rows separated by dividers; pressing a row selects it.
pub fn list(rows: Vec<ListRow>) -> impl Bundle {
    let start = rows.iter().position(|r| r.selected);
    (
        UiSelectGroup { selected: start },
        wide(column()),
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            for (i, r) in rows.into_iter().enumerate() {
                if i > 0 {
                    c.spawn(divider());
                }
                c.spawn(list_row(r, i));
            }
        })),
    )
}

/// A column of a [`table`] or [`data_table`].
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    /// Header text.
    pub title: String,
    /// Align the cells to the right (numbers).
    pub right: bool,
    /// Clicking the header sorts by it ([`data_table`]).
    pub sortable: bool,
    /// Relative width.
    pub weight: f32,
    /// A fixed width in px instead of a share of the row.
    pub px: Option<f32>,
}

impl Column {
    /// A column.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            right: false,
            sortable: false,
            weight: 1.0,
            px: None,
        }
    }

    /// Right-align the cells (numbers); the same as [`Column::right`].
    #[must_use]
    pub fn numeric(mut self, on: bool) -> Self {
        self.right = on;
        self
    }

    /// Initial width in px.
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.px = Some(px);
        self
    }

    /// Right-aligned.
    #[must_use]
    pub fn right(mut self) -> Self {
        self.right = true;
        self
    }

    /// Sortable by its header.
    #[must_use]
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    /// Relative width.
    #[must_use]
    pub fn weight(mut self, w: f32) -> Self {
        self.weight = w.max(0.1);
        self
    }
}

fn cell(s: String, col: &Column, role: TextRole) -> impl Bundle {
    (
        Node {
            flex_basis: Val::Px(col.px.unwrap_or(0.0)),
            flex_grow: if col.px.is_some() { 0.0 } else { col.weight },
            min_width: Val::Px(0.0),
            justify_content: if col.right {
                JustifyContent::FlexEnd
            } else {
                JustifyContent::FlexStart
            },
            overflow: Overflow::clip(),
            ..default()
        },
        children![text(s, role)],
    )
}

/// A static table: a header row and banded body rows.
pub fn table(columns: Vec<Column>, rows: Vec<Vec<String>>) -> impl Bundle {
    table_with(columns, rows, None, None)
}

/// [`table`] with a `selected` row and the `sorted` column (`(column, ascending)`, shown as an
/// arrow in its header).
pub fn table_with(
    columns: Vec<Column>,
    rows: Vec<Vec<String>>,
    selected: Option<usize>,
    sorted: Option<(usize, bool)>,
) -> impl Bundle {
    (
        wide(column()),
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            let cols = columns.clone();
            c.spawn((kit(Kit::TableHead), wide(row(8.0))))
                .with_children(|h| {
                    for (n, col) in cols.iter().enumerate() {
                        let arrow = match sorted {
                            Some((s, true)) if s == n => " \u{25B2}",
                            Some((s, false)) if s == n => " \u{25BC}",
                            _ => "",
                        };
                        h.spawn(cell(format!("{}{arrow}", col.title), col, TextRole::Label));
                    }
                });
            for (i, r) in rows.into_iter().enumerate() {
                let cols = columns.clone();
                let k = if selected == Some(i) {
                    Kit::Row { selected: true }
                } else {
                    Kit::TableRow(i % 2 == 1)
                };
                c.spawn((kit(k), wide(row(8.0)))).with_children(|rw| {
                    for (col, v) in cols.iter().zip(r) {
                        rw.spawn(cell(v, col, TextRole::Content));
                    }
                });
            }
        })),
    )
}

/// The rows and sort of a [`data_table`].
#[derive(Component, Debug, Clone, PartialEq)]
pub struct UiDataTable {
    /// The unsorted rows.
    pub rows: Vec<Vec<String>>,
    /// `(column, ascending)`.
    pub sort: Option<(usize, bool)>,
    /// Show only rows with a cell containing this text (case-insensitive); empty shows all.
    pub filter: String,
    /// Source-row indices that are checked (the `selectable` column).
    pub selected: Vec<usize>,
}

impl UiDataTable {
    /// The row indices in display order: filtered, then sorted (numeric columns by value,
    /// others by text).
    pub fn order(&self) -> Vec<usize> {
        let needle = self.filter.to_lowercase();
        let mut idx: Vec<usize> = (0..self.rows.len())
            .filter(|i| {
                needle.is_empty()
                    || self.rows[*i]
                        .iter()
                        .any(|c| c.to_lowercase().contains(&needle))
            })
            .collect();
        if let Some((c, asc)) = self.sort {
            idx.sort_by(|a, b| {
                let (x, y) = (self.rows[*a].get(c), self.rows[*b].get(c));
                let ord = match (
                    x.and_then(|s| s.parse::<f64>().ok()),
                    y.and_then(|s| s.parse::<f64>().ok()),
                ) {
                    (Some(p), Some(q)) => p.total_cmp(&q),
                    _ => x.cmp(&y),
                };
                if asc {
                    ord
                } else {
                    ord.reverse()
                }
            });
        }
        idx
    }
}

/// The header of a column of a [`data_table`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DataHead {
    pub col: usize,
    pub sortable: bool,
}

/// The body cell at display row `row` of column `col`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DataCell {
    pub row: usize,
    pub col: usize,
}

/// The checkbox of display row `.0` in a selectable table.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DataCheck(pub usize);

/// The select-all checkbox in the header of a selectable table.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DataCheckAll;

/// A table whose sortable headers sort the rows (a second press reverses; the header shows the
/// arrow).
pub fn data_table(columns: Vec<Column>, rows: Vec<Vec<String>>) -> impl Bundle {
    data_table_with(columns, rows, "", None, false)
}

/// [`data_table`] showing only rows that contain `filter`, in a viewport of `height` px
/// (the rows scroll inside it) when given.
pub fn data_table_with(
    columns: Vec<Column>,
    rows: Vec<Vec<String>>,
    filter: &str,
    height: Option<f32>,
    selectable: bool,
) -> impl Bundle {
    let data = UiDataTable {
        rows: rows.clone(),
        sort: None,
        filter: filter.to_string(),
        selected: Vec::new(),
    };
    let mut node = wide(column());
    if let Some(h) = height {
        node.height = Val::Px(h);
        node.overflow = Overflow::scroll_y();
    }
    (
        data,
        node,
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            let cols = columns.clone();
            c.spawn((kit(Kit::TableHead), wide(row(8.0))))
                .with_children(|h| {
                    if selectable {
                        h.spawn((crate::widgets::checkbox(false), DataCheckAll));
                    }
                    for (i, col) in cols.iter().enumerate() {
                        let mut e = h.spawn((
                            cell(col.title.clone(), col, TextRole::Label),
                            ControlPointer::default(),
                        ));
                        if col.sortable {
                            e.insert(DataHead {
                                col: i,
                                sortable: true,
                            });
                        }
                    }
                });
            for (ri, r) in rows.into_iter().enumerate() {
                let cols = columns.clone();
                c.spawn((kit(Kit::TableRow(ri % 2 == 1)), wide(row(8.0))))
                    .with_children(|rw| {
                        if selectable {
                            rw.spawn((crate::widgets::checkbox(false), DataCheck(ri)));
                        }
                        for (ci, (col, v)) in cols.iter().zip(r).enumerate() {
                            rw.spawn((
                                cell(v, col, TextRole::Content),
                                DataCell { row: ri, col: ci },
                            ));
                        }
                    });
            }
        })),
    )
}

pub(crate) fn data_table_sort(
    heads: Query<(&DataHead, &ControlPointer, &ChildOf), Changed<ControlPointer>>,
    parents: Query<&ChildOf>,
    mut tables: Query<&mut UiDataTable>,
    mut out: MessageWriter<ControlEvent>,
) {
    for (h, p, parent) in &heads {
        if *p != ControlPointer::Pressed || !h.sortable {
            continue;
        }
        // head cell -> header row -> table
        let Ok(row) = parents.get(parent.parent()) else {
            continue;
        };
        let Ok(mut t) = tables.get_mut(row.parent()) else {
            continue;
        };
        t.sort = match t.sort {
            Some((c, true)) if c == h.col => Some((h.col, false)),
            _ => Some((h.col, true)),
        };
        out.write(ControlEvent {
            entity: row.parent(),
            kind: ControlKind::Sort,
        });
    }
}

/// Row checkboxes and the header checkbox edit `UiDataTable::selected` and send
/// [`ControlKind::Change`]; a changed selection updates every checkbox.
pub(crate) fn data_table_select(
    mut messages: ResMut<Messages<ControlEvent>>,
    mut cursor: Local<bevy::ecs::message::MessageCursor<ControlEvent>>,
    checks: Query<(&ChildOf, Option<&DataCheck>, Option<&DataCheckAll>)>,
    parents: Query<&ChildOf>,
    mut tables: Query<&mut UiDataTable>,
) {
    let toggles: Vec<(Entity, bool)> = cursor
        .read(&messages)
        .filter_map(|e| match e.kind {
            ControlKind::Toggle(on) => Some((e.entity, on)),
            _ => None,
        })
        .collect();
    for (e, on) in toggles {
        let Ok((row, one, all)) = checks.get(e) else {
            continue;
        };
        if one.is_none() && all.is_none() {
            continue;
        }
        let Ok(table) = parents.get(row.parent()) else {
            continue;
        };
        let Ok(mut t) = tables.get_mut(table.parent()) else {
            continue;
        };
        let order = t.order();
        if let Some(DataCheck(r)) = one {
            if let Some(src) = order.get(*r).copied() {
                t.selected.retain(|s| *s != src);
                if on {
                    t.selected.push(src);
                }
            }
        } else {
            t.selected = if on { order } else { Vec::new() };
        }
        t.selected.sort_unstable();
        messages.write(ControlEvent {
            entity: table.parent(),
            kind: ControlKind::Change(t.selected.len() as f32),
        });
    }
}

pub(crate) fn data_table_checks(
    tables: Query<(Entity, &UiDataTable), Changed<UiDataTable>>,
    mut checks: Query<(
        &ChildOf,
        Option<&DataCheck>,
        Option<&DataCheckAll>,
        &mut crate::widgets::UiToggle,
    )>,
    parents: Query<&ChildOf>,
) {
    for (table, t) in &tables {
        let order = t.order();
        for (row, one, all, mut tg) in &mut checks {
            let Ok(tr) = parents.get(row.parent()) else {
                continue;
            };
            if tr.parent() != table {
                continue;
            }
            let on = match (one, all) {
                (Some(DataCheck(r)), _) => order.get(*r).is_some_and(|s| t.selected.contains(s)),
                (_, Some(_)) => !order.is_empty() && order.iter().all(|s| t.selected.contains(s)),
                _ => continue,
            };
            if tg.on != on {
                tg.on = on;
            }
        }
    }
}

pub(crate) fn data_table_cells(
    tables: Query<(Entity, &UiDataTable), Changed<UiDataTable>>,
    parents: Query<&ChildOf>,
    mut cells: Query<(Entity, &DataCell, &Children)>,
    mut texts: Query<&mut UiText>,
    mut nodes: Query<&mut Node>,
) {
    for (table, t) in &tables {
        let order = t.order();
        for (e, c, kids) in &mut cells {
            // cell -> row -> table
            let Ok(r) = parents.get(e) else { continue };
            let Ok(tt) = parents.get(r.parent()) else {
                continue;
            };
            if tt.parent() != table {
                continue;
            }
            let shown = order.get(c.row).is_some();
            if let Ok(mut n) = nodes.get_mut(r.parent()) {
                let want = if shown { Display::Flex } else { Display::None };
                if n.display != want {
                    n.display = want;
                }
            }
            let Some(src) = order.get(c.row) else {
                continue;
            };
            let Some(v) = t.rows[*src].get(c.col) else {
                continue;
            };
            for k in kids.iter() {
                if let Ok(mut ut) = texts.get_mut(k) {
                    if ut.raw != *v {
                        ut.raw = v.clone();
                    }
                }
            }
        }
    }
}

/// One event of a [`timeline`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimelineEvent {
    /// What happened.
    pub title: String,
    /// When.
    pub time: String,
    /// More text.
    pub detail: Option<String>,
    /// Marker colour.
    pub tone: Option<Tone>,
}

impl TimelineEvent {
    /// An event.
    pub fn new(title: impl Into<String>, time: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            time: time.into(),
            ..default()
        }
    }

    /// The time label.
    #[must_use]
    pub fn time(mut self, t: impl Into<String>) -> Self {
        self.time = t.into();
        self
    }

    /// With more text.
    #[must_use]
    pub fn detail(mut self, d: impl Into<String>) -> Self {
        self.detail = Some(d.into());
        self
    }

    /// With a marker tone.
    #[must_use]
    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = Some(t);
        self
    }
}

/// One event: a dot beside its text.
pub fn timeline_event(e: TimelineEvent) -> impl Bundle {
    (
        Node {
            column_gap: Val::Px(16.0),
            align_items: AlignItems::FlexStart,
            ..default()
        },
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            c.spawn((
                kit(Kit::Dot(e.tone)),
                Node {
                    width: Val::Px(12.0),
                    height: Val::Px(12.0),
                    margin: UiRect::top(Val::Px(4.0)),
                    ..default()
                },
            ));
            c.spawn((
                column(),
                Children::spawn(SpawnWith(move |t: &mut Spawner| {
                    t.spawn(text(e.title, TextRole::Content));
                    t.spawn(caption(e.time));
                    if let Some(d) = e.detail {
                        t.spawn(text(d, TextRole::Muted));
                    }
                })),
            ));
        })),
    )
}

/// Events one under the other.
pub fn timeline(events: Vec<TimelineEvent>) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(16.0),
            ..default()
        },
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            for e in events {
                c.spawn(timeline_event(e));
            }
        })),
    )
}

/// A scrolling box of fixed `height`; the mouse wheel scrolls it while the pointer is over it.
#[derive(Component, Debug, Clone, Copy, Default)]
#[require(ScrollPosition, bevy::ui::RelativeCursorPosition)]
pub struct UiScrollArea;

/// A box of `height` px that scrolls its content vertically.
pub fn scroll_area(height: f32) -> impl Bundle {
    (
        UiScrollArea,
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(height),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::scroll_y(),
            ..default()
        },
    )
}

/// A scroll area that scrolls sideways (the wheel moves it left and right).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct UiScrollX;

pub(crate) fn scroll_wheel(
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut areas: Query<
        (
            &bevy::ui::RelativeCursorPosition,
            &mut ScrollPosition,
            &ComputedNode,
            Has<UiScrollX>,
            &Node,
        ),
        With<UiScrollArea>,
    >,
) {
    use bevy::input::mouse::MouseScrollUnit;
    let (mut dx, mut dy) = (0.0f32, 0.0f32);
    for w in wheel.read() {
        let k = match w.unit {
            MouseScrollUnit::Line => 28.0,
            MouseScrollUnit::Pixel => 1.0,
        };
        dx -= w.x * k;
        dy -= w.y * k;
    }
    if dy == 0.0 && dx == 0.0 {
        return;
    }
    for (rel, mut pos, node, sideways, style) in &mut areas {
        if !rel.cursor_over() {
            continue;
        }
        if !sideways && style.overflow.x == OverflowAxis::Scroll && dx != 0.0 {
            let max =
                ((node.content_size().x - node.size().x) * node.inverse_scale_factor()).max(0.0);
            pos.x = (pos.x + dx).clamp(0.0, max);
        }
        if dy == 0.0 {
            continue;
        }
        if sideways {
            let max =
                ((node.content_size().x - node.size().x) * node.inverse_scale_factor()).max(0.0);
            pos.x = (pos.x + dy).clamp(0.0, max);
        } else {
            let max =
                ((node.content_size().y - node.size().y) * node.inverse_scale_factor()).max(0.0);
            pos.y = (pos.y + dy).clamp(0.0, max);
        }
    }
}

/// A scroll area that highlights the section the page is on: `sections` are the labels of a
/// navigation list that follows the scroll (see [`dodai_core::spy`]).
pub fn scroll_spy(sections: &[&str]) -> impl Bundle {
    let labels: Vec<String> = sections.iter().map(|s| (*s).to_string()).collect();
    (
        UiSelectGroup { selected: Some(0) },
        column(),
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            for (i, l) in labels.into_iter().enumerate() {
                c.spawn((
                    kit_pressable(Kit::Row { selected: i == 0 }),
                    UiSelectable(i),
                    children![text(l, TextRole::Control)],
                ));
            }
        })),
    )
}

/// Pages stacked on one another with one shown; the wheel (or the arrows) turns the page.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiSnapStack {
    /// The shown page.
    pub page: usize,
    /// Number of pages.
    pub len: usize,
}

/// A stack of `pages` children, one visible; add the pages as children.
pub fn snap_stack(len: usize) -> impl Bundle {
    (
        UiSnapStack { page: 0, len },
        wide(column()),
        bevy::ui::RelativeCursorPosition::default(),
    )
}

/// A part of a snap stack that is not a page: the dots or an arrow.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SnapChrome;

/// A page indicator of a snap stack.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SnapDot(pub usize);

/// An arrow of a snap stack that turns the page by `-1` or `1`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SnapArrow(pub i32);

/// A snap stack that turns a page by itself every `secs`, back and forth, until the user turns one.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiSnapAuto {
    /// Seconds between turns.
    pub secs: f32,
    pub(crate) waited: f32,
    pub(crate) dir: i32,
    pub(crate) seen: usize,
}

impl UiSnapAuto {
    /// Turn a page every `secs` seconds.
    pub fn every(secs: f32) -> Self {
        Self {
            secs,
            waited: 0.0,
            dir: 1,
            seen: 0,
        }
    }
}

/// A page easing into place after a turn, from `from` px below (or above) its rest.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct PageIn {
    from: f32,
    t: f32,
}

pub(crate) fn snap_auto(
    time: Res<Time>,
    mut stacks: Query<(Entity, &mut UiSnapStack, &mut UiSnapAuto)>,
    mut out: MessageWriter<ControlEvent>,
) {
    for (e, mut s, mut a) in &mut stacks {
        if s.len < 2 {
            continue;
        }
        if a.seen != s.page {
            // Someone turned it: wait a full period again.
            a.seen = s.page;
            a.waited = 0.0;
        }
        a.waited += time.delta_secs();
        if a.waited < a.secs {
            continue;
        }
        a.waited = 0.0;
        if s.page + 1 >= s.len {
            a.dir = -1;
        } else if s.page == 0 {
            a.dir = 1;
        }
        s.page = (s.page as i32 + a.dir).clamp(0, s.len as i32 - 1) as usize;
        a.seen = s.page;
        out.write(ControlEvent {
            entity: e,
            kind: ControlKind::Select,
        });
    }
}

pub(crate) fn snap_arrows(
    pressed: Query<(&SnapArrow, &ControlPointer, &ChildOf), Changed<ControlPointer>>,
    mut stacks: Query<&mut UiSnapStack>,
    mut out: MessageWriter<ControlEvent>,
) {
    for (a, p, parent) in &pressed {
        if *p != ControlPointer::Pressed {
            continue;
        }
        if let Ok(mut s) = stacks.get_mut(parent.parent()) {
            let next = (s.page as i32 + a.0).clamp(0, s.len as i32 - 1) as usize;
            if next != s.page {
                s.page = next;
                out.write(ControlEvent {
                    entity: parent.parent(),
                    kind: ControlKind::Select,
                });
            }
        }
    }
}

pub(crate) fn snap_stacks(
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut stacks: Query<(Entity, &mut UiSnapStack, &bevy::ui::RelativeCursorPosition)>,
    mut out: MessageWriter<ControlEvent>,
) {
    let dy: f32 = wheel.read().map(|w| w.y).sum();
    if dy == 0.0 {
        return;
    }
    for (e, mut s, rel) in &mut stacks {
        if !rel.cursor_over() || s.len == 0 {
            continue;
        }
        let next = dodai_core::paging::step_index(
            Some(s.page),
            s.len,
            if dy < 0.0 { 1 } else { -1 },
            false,
        )
        .unwrap_or(s.page);
        if next != s.page {
            s.page = next;
            out.write(ControlEvent {
                entity: e,
                kind: ControlKind::Select,
            });
        }
    }
}

pub(crate) fn snap_stack_pages(
    mut commands: Commands,
    stacks: Query<(Entity, &UiSnapStack, &Children, Option<&UiSnapHeight>), Changed<UiSnapStack>>,
    mut nodes: Query<&mut Node>,
    chrome: Query<(), With<SnapChrome>>,
    mut dots: Query<(&SnapDot, &mut crate::kit::UiKit)>,
    mut seen: Local<std::collections::HashMap<Entity, usize>>,
) {
    for (e, s, kids, height) in &stacks {
        let moved = match seen.insert(e, s.page) {
            Some(prev) if prev != s.page => s.page as i32 - prev as i32,
            _ => 0,
        };
        let mut index = 0;
        for k in kids.iter() {
            if chrome.contains(k) {
                if let Ok((d, mut ui)) = dots.get_mut(k) {
                    let want = Kit::Dot(if d.0 == s.page {
                        Some(Tone::Info)
                    } else {
                        None
                    });
                    if ui.0 != want {
                        ui.0 = want;
                    }
                }
                continue;
            }
            if let Ok(mut n) = nodes.get_mut(k) {
                let d = if index == s.page {
                    Display::Flex
                } else {
                    Display::None
                };
                if n.display != d {
                    n.display = d;
                }
                if let Some(h) = height {
                    n.height = Val::Px(h.0);
                }
            }
            if index == s.page && moved != 0 {
                let from =
                    if moved > 0 { 1.0 } else { -1.0 } * height.map_or(48.0, |h| h.0.min(96.0));
                commands.entity(k).insert(PageIn { from, t: 0.0 });
            }
            index += 1;
        }
    }
}

/// Eases a page that was just turned to into place.
pub(crate) fn page_in(
    time: Res<Time>,
    theme: Res<crate::theme::DodaiTheme>,
    chain: Query<(
        Option<&crate::pace::UiMotion>,
        Option<&crate::pace::UiAnimation>,
        Option<&ChildOf>,
    )>,
    mut pages: Query<(Entity, &mut PageIn, &mut UiTransform)>,
    mut commands: Commands,
) {
    for (e, mut p, mut tf) in &mut pages {
        let m = crate::pace::motion_of(e, &chain, theme.motion);
        let dur = m.duration.as_secs_f32();
        p.t = if dur <= 0.0 {
            1.0
        } else {
            (p.t + time.delta_secs() / dur).min(1.0)
        };
        let y = p.from * (1.0 - m.eased(p.t));
        tf.translation = Val2::px(0.0, y);
        if p.t >= 1.0 {
            tf.translation = Val2::ZERO;
            commands.entity(e).remove::<PageIn>();
        }
    }
}

/// The height of one page of a snap stack, px.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiSnapHeight(pub f32);

/// A row of items with arrows to move through them: `visible` items show at a time.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiCarousel {
    /// Index of the first shown item.
    pub start: usize,
    /// Items shown at once.
    pub visible: usize,
    /// Number of items.
    pub len: usize,
}

/// How a carousel lays its items out; set by the builder.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiCarouselLayout {
    /// Item arrangement.
    pub layout: dodai_core::paging::CarouselLayout,
    /// Width of each item for the uncontained layout, px.
    pub item_width: Option<f32>,
    /// Total width of the row, px.
    pub width: Option<f32>,
    /// Items stretch to fill the row.
    pub fill: bool,
    /// Item height, px.
    pub item_height: Option<f32>,
}

/// The arrow of a [`UiCarousel`]: `-1` previous, `1` next.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CarouselArrow(pub i32);

/// The strip of items of a [`UiCarousel`].
#[derive(Component, Debug, Clone, Copy, Default)]
pub(crate) struct CarouselStrip;

/// A carousel of `labels` cards, `visible` at a time, with previous and next arrows.
pub fn carousel(labels: &[&str], visible: usize) -> impl Bundle {
    let labels: Vec<String> = labels.iter().map(|s| (*s).to_string()).collect();
    let len = labels.len();
    (
        UiCarousel {
            start: 0,
            visible: visible.max(1),
            len,
        },
        wide(row(8.0)),
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            c.spawn((
                kit_pressable(Kit::Chip { selected: false }),
                CarouselArrow(-1),
                children![glyph(Glyph::ChevronLeft, 18)],
            ));
            c.spawn((
                CarouselStrip,
                Node {
                    flex_grow: 1.0,
                    ..row(8.0)
                },
                Children::spawn(SpawnWith(move |s: &mut Spawner| {
                    for l in labels {
                        s.spawn((
                            kit(Kit::Card(CardVariant::Outlined)),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                justify_content: JustifyContent::Center,
                                min_height: Val::Px(72.0),
                                ..default()
                            },
                            children![text(l, TextRole::Content)],
                        ));
                    }
                })),
            ));
            c.spawn((
                kit_pressable(Kit::Chip { selected: false }),
                CarouselArrow(1),
                children![glyph(Glyph::ChevronRight, 18)],
            ));
        })),
    )
}

pub(crate) fn carousel_arrows(
    pressed: Query<(&CarouselArrow, &ControlPointer, &ChildOf), Changed<ControlPointer>>,
    mut carousels: Query<&mut UiCarousel>,
    mut out: MessageWriter<ControlEvent>,
) {
    for (a, p, parent) in &pressed {
        if *p != ControlPointer::Pressed {
            continue;
        }
        if let Ok(mut c) = carousels.get_mut(parent.parent()) {
            let max = c.len.saturating_sub(c.visible);
            let next = (c.start as i32 + a.0).clamp(0, max as i32) as usize;
            if next != c.start {
                c.start = next;
                out.write(ControlEvent {
                    entity: parent.parent(),
                    kind: ControlKind::Select,
                });
            }
        }
    }
}

/// Sizes the items of a carousel by its [`UiCarouselLayout`].
pub(crate) fn carousel_layout(
    mut carousels: Query<
        (&mut UiCarousel, &UiCarouselLayout, &Children),
        Or<(Changed<UiCarouselLayout>, Changed<UiCarousel>)>,
    >,
    strips: Query<&Children, With<CarouselStrip>>,
    mut nodes: Query<&mut Node>,
) {
    use dodai_core::paging::{layout_widths, CarouselLayout};
    for (mut c, l, kids) in &mut carousels {
        let widths = layout_widths(l.layout, l.width.unwrap_or(480.0), 8.0);
        if l.layout != CarouselLayout::Uncontained && c.visible != widths.len() {
            c.visible = widths.len();
        }
        for k in kids.iter() {
            let Ok(items) = strips.get(k) else { continue };
            for (i, item) in items.iter().enumerate() {
                let Ok(mut n) = nodes.get_mut(item) else {
                    continue;
                };
                if l.layout == CarouselLayout::Uncontained {
                    if let Some(w) = l.item_width.filter(|_| !l.fill) {
                        n.flex_basis = Val::Px(w);
                        n.flex_grow = 0.0;
                    } else {
                        n.flex_basis = Val::Px(0.0);
                        n.flex_grow = 1.0;
                    }
                } else {
                    // The contained layouts: each visible slot takes its share of the row.
                    let slot = i.saturating_sub(c.start);
                    n.flex_basis = Val::Px(widths.get(slot).copied().unwrap_or(0.0));
                    n.flex_grow = if l.fill {
                        widths.get(slot).copied().unwrap_or(0.0)
                    } else {
                        0.0
                    };
                }
                if let Some(h) = l.item_height {
                    n.min_height = Val::Px(h);
                }
            }
        }
    }
}

pub(crate) fn carousel_items(
    carousels: Query<(&UiCarousel, &Children), Changed<UiCarousel>>,
    strips: Query<&Children, With<CarouselStrip>>,
    mut nodes: Query<&mut Node>,
) {
    for (c, kids) in &carousels {
        for k in kids.iter() {
            let Ok(items) = strips.get(k) else { continue };
            for (i, item) in items.iter().enumerate() {
                if let Ok(mut n) = nodes.get_mut(item) {
                    let d = if i >= c.start && i < c.start + c.visible {
                        Display::Flex
                    } else {
                        Display::None
                    };
                    if n.display != d {
                        n.display = d;
                    }
                }
            }
        }
    }
}

/// Markdown text drawn with the theme's text roles: headings, paragraphs, lists, quotes and
/// code (parsed by [`dodai_core::markdown`]).
pub fn markdown(src: &str) -> impl Bundle {
    use dodai_core::markdown::{parse_blocks, parse_inline, MdBlock};
    let blocks = parse_blocks(src);
    (
        wide(column()),
        Node {
            row_gap: Val::Px(8.0),
            ..wide(column())
        },
        Children::spawn(SpawnWith(move |c: &mut Spawner| {
            for b in blocks {
                match b {
                    MdBlock::Heading(_, t) => {
                        c.spawn(text(parse_inline(&t).0, TextRole::Heading));
                    }
                    MdBlock::Paragraph(t) => {
                        c.spawn(text(parse_inline(&t).0, TextRole::Body));
                    }
                    MdBlock::Code { text: t, .. } => {
                        c.spawn(crate::components::code_block(t));
                    }
                    MdBlock::Quote(t) => {
                        c.spawn((
                            kit(Kit::Card(CardVariant::Outlined)),
                            children![text(parse_inline(&t).0, TextRole::Muted)],
                        ));
                    }
                    MdBlock::List(items) => {
                        let markers = dodai_core::markdown::list_markers(&items);
                        for (m, it) in markers.into_iter().zip(items) {
                            c.spawn((
                                text(format!("{m} {}", parse_inline(&it.text).0), TextRole::Body),
                                Node {
                                    margin: UiRect::left(Val::Px(16.0 * f32::from(it.depth))),
                                    ..default()
                                },
                            ));
                        }
                    }
                    MdBlock::Rule => {
                        c.spawn(divider());
                    }
                    _ => {}
                }
            }
        })),
    )
}

/// A picture: the loaded image, or a placeholder box while `handle` is `None`.
pub fn image(handle: Option<Handle<Image>>, w: f32, h: f32) -> impl Bundle {
    let node = Node {
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    };
    match handle {
        Some(i) => (node, ImageNode::new(i), kit(Kit::Skeleton)),
        None => (node, ImageNode::default(), kit(Kit::Skeleton)),
    }
}

/// Two panes with a draggable divider between them; spawn the two panes as children.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiSplitPane {
    /// The first pane's share of the width, `0.1..=0.9`.
    pub fraction: f32,
}

/// The draggable divider of a [`UiSplitPane`].
#[derive(Component, Debug, Clone, Copy, Default)]
pub(crate) struct SplitHandle;

/// Two panes side by side with a handle between; the first child pane starts at `fraction`.
pub fn split_pane(fraction: f32) -> impl Bundle {
    (
        UiSplitPane {
            fraction: fraction.clamp(0.1, 0.9),
        },
        wide(Node::default()),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
    )
}

/// The handle to put between the two panes of a [`split_pane`].
pub fn split_handle() -> impl Bundle {
    (
        SplitHandle,
        kit(Kit::Dot(None)),
        ControlPointer::default(),
        Node {
            width: Val::Px(6.0),
            align_self: AlignSelf::Stretch,
            ..default()
        },
    )
}

pub(crate) fn split_panes(
    handles: Query<(&ControlPointer, &ChildOf), With<SplitHandle>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut panes: Query<(&mut UiSplitPane, &Children, &ComputedNode, &UiTransform)>,
    mut nodes: Query<&mut Node>,
) {
    let Ok(w) = windows.single() else { return };
    let Some(cursor) = w.cursor_position() else {
        return;
    };
    for (h, parent) in &handles {
        if *h != ControlPointer::Pressed {
            continue;
        }
        if let Ok((mut s, kids, node, _)) = panes.get_mut(parent.parent()) {
            let width = node.size().x * node.inverse_scale_factor();
            if width > 0.0 {
                let f = (cursor.x / width).clamp(0.1, 0.9);
                if (f - s.fraction).abs() > 0.001 {
                    s.fraction = f;
                }
            }
            let _ = kids;
        }
    }
    for (s, kids, _, _) in &panes {
        if let Some(first) = kids.first() {
            if let Ok(mut n) = nodes.get_mut(*first) {
                let wd = Val::Percent(s.fraction * 100.0);
                if n.width != wd {
                    n.width = wd;
                }
            }
        }
    }
}

/// Samples pushed from any thread; clones share the queue. Attach it to a [`Live`] window.
#[derive(Clone, Debug, Default)]
pub struct Feed {
    queue: Arc<Mutex<Vec<f32>>>,
}

impl Feed {
    /// A new empty feed.
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues a sample.
    pub fn push(&self, v: f32) {
        if let Ok(mut q) = self.queue.lock() {
            q.push(v);
        }
    }

    /// Queues several samples, oldest first.
    pub fn push_all(&self, values: impl IntoIterator<Item = f32>) {
        if let Ok(mut q) = self.queue.lock() {
            q.extend(values);
        }
    }

    /// Takes the queued samples.
    pub fn drain(&self) -> Vec<f32> {
        self.queue
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default()
    }
}

/// A fixed-size window of recent samples, filled from a [`Feed`] each frame.
#[derive(Component, Debug, Clone)]
pub struct Live {
    /// The window.
    pub window: RingBuffer,
    feed: Option<Feed>,
    /// When the last sample came in, seconds.
    last: f32,
    /// Smoothed seconds between samples.
    interval: f32,
    /// When the next sample of [`Live::advance`] is due (`0` = not started).
    next_due: f32,
    /// Samples pushed so far.
    pushed: u64,
}

impl Live {
    /// A window of `capacity` samples.
    pub fn new(capacity: usize) -> Self {
        Self {
            window: RingBuffer::new(capacity),
            feed: None,
            last: 0.0,
            interval: 1.0,
            next_due: 0.0,
            pushed: 0,
        }
    }

    /// Calls `sample(index)` and pushes the result once every `every` seconds of `now` (up to
    /// three catch-up samples after a stall). Call it every frame; returns how many it pushed.
    pub fn advance(&mut self, every: f32, now: f32, mut sample: impl FnMut(u64) -> f32) -> u64 {
        let every = every.max(0.01);
        let mut due = self.next_due;
        if due == 0.0 || now - due > 3.0 * every {
            due = now;
        }
        let mut n = 0;
        while now >= due && n < 3 {
            let v = sample(self.pushed);
            let dt = (now - self.last).clamp(0.02, 10.0);
            self.interval = 0.8 * self.interval + 0.2 * dt;
            self.last = now;
            self.push(v);
            due += every;
            n += 1;
        }
        self.next_due = due;
        n
    }

    /// How far through the current sample interval the window is at `now`, in 0..1: how much a
    /// chart slides left.
    pub fn scroll(&self, now: f32) -> f32 {
        ((now - self.last) / self.interval.max(0.02)).clamp(0.0, 1.0)
    }

    /// Reads from `feed` from now on.
    #[must_use]
    pub fn attach(mut self, feed: &Feed) -> Self {
        self.feed = Some(feed.clone());
        self
    }

    /// The samples, oldest first.
    pub fn samples(&self) -> Vec<f32> {
        self.window.to_vec()
    }

    /// The samples, oldest first (the same as [`Live::samples`]).
    pub fn values(&self) -> Vec<f32> {
        self.samples()
    }

    /// Adds a sample now.
    pub fn push(&mut self, v: f32) {
        self.pushed += 1;
        self.window.push(v);
    }

    /// A window already full of `sample(0..capacity)`, so a chart does not start flat.
    #[must_use]
    pub fn prefilled(mut self, sample: impl Fn(usize) -> f32) -> Self {
        let n = self.window.capacity();
        for i in 0..n {
            self.window.push(sample(i));
        }
        self
    }
}

/// A [`Live`] window as a component: `live(64).attach(&feed)` on an entity.
pub fn live(capacity: usize) -> Live {
    Live::new(capacity)
}

pub(crate) fn drain_feeds(mut q: Query<&mut Live>) {
    for mut l in &mut q {
        let Some(f) = l.feed.clone() else { continue };
        for v in f.drain() {
            l.window.push(v);
        }
    }
}

/// The page grid of the design at a width: columns, gap and margin ([`dodai_core::GridSpec`]).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiPageGrid {
    /// The width to lay out for; `None` follows the window.
    pub width: Option<f32>,
}

/// A wrapping grid: children size themselves with [`UiGridSpan`] (columns of the design grid).
pub fn page_grid() -> impl Bundle {
    (
        UiPageGrid { width: None },
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
    )
}

/// A cell of a [`page_grid`] spanning `0` columns of the grid.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiGridSpan(pub u32);

pub(crate) fn page_grids(
    theme: Res<crate::theme::DodaiTheme>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut grids: Query<(&UiPageGrid, &Children, &mut Node), Without<UiGridSpan>>,
    mut cells: Query<(&UiGridSpan, &mut Node)>,
) {
    let win = windows.single().map(Window::width).unwrap_or(1280.0);
    for (g, kids, mut n) in &mut grids {
        let width = g.width.unwrap_or(win);
        let spec = theme.page_grid(width);
        let gap = Val::Px(spec.gap);
        if n.column_gap != gap {
            n.column_gap = gap;
            n.row_gap = gap;
        }
        let pad = UiRect::horizontal(Val::Px(spec.margin));
        if n.padding != pad {
            n.padding = pad;
        }
        if let Some(m) = spec.max_width {
            n.max_width = Val::Px(m);
        }
        let inner = (width - 2.0 * spec.margin).min(spec.max_width.unwrap_or(f32::MAX));
        let cols = spec.columns.max(1) as f32;
        let col_w = (inner - spec.gap * (cols - 1.0)) / cols;
        for k in kids.iter() {
            if let Ok((s, mut c)) = cells.get_mut(k) {
                let span = s.0.clamp(1, spec.columns.max(1)) as f32;
                let w = Val::Px(col_w * span + spec.gap * (span - 1.0));
                if c.width != w {
                    c.width = w;
                }
            }
        }
    }
}

/// Registers the systems above.
pub(crate) fn add(app: &mut App) {
    app.add_message::<bevy::input::mouse::MouseWheel>()
        .add_systems(
            Update,
            (
                data_table_sort,
                data_table_select,
                data_table_checks,
                data_table_cells,
                scroll_wheel,
                snap_stacks,
                snap_arrows,
                snap_auto,
                snap_stack_pages,
                page_in,
                carousel_layout,
                carousel_arrows,
                carousel_items,
                split_panes,
                drain_feeds,
                page_grids,
            )
                .chain()
                .after(crate::kit::press_input),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        crate::testing::component_app()
    }

    #[test]
    fn keys_move_a_hovered_slider_and_carousel() {
        use crate::widgets::UiSlider;
        use bevy::input::keyboard::{Key, KeyboardInput};
        let mut app = app();
        let sl = app
            .world_mut()
            .spawn(crate::widgets::slider(0.0, 0.0, 10.0))
            .id();
        let ca = app
            .world_mut()
            .spawn(carousel(&["a", "b", "c", "d"], 2))
            .id();
        app.update();
        *app.world_mut().get_mut::<ControlPointer>(sl).unwrap() = ControlPointer::Hovered;
        let arrow = app.world().get::<Children>(ca).unwrap()[0];
        *app.world_mut().get_mut::<ControlPointer>(arrow).unwrap() = ControlPointer::Hovered;
        for k in [Key::End, Key::ArrowLeft] {
            app.world_mut().write_message(KeyboardInput {
                key_code: KeyCode::Unidentified(bevy::input::keyboard::NativeKeyCode::Unidentified),
                logical_key: k,
                state: bevy::input::ButtonState::Pressed,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        }
        assert_eq!(
            app.world().get::<UiSlider>(sl).unwrap().value,
            9.5,
            "End, then a step back"
        );
        assert_eq!(
            app.world().get::<UiCarousel>(ca).unwrap().start,
            1,
            "End stops at the last page, Left steps back"
        );
    }

    #[test]
    fn data_table_order_sorts_numbers_by_value_and_text_by_text() {
        let mut t = UiDataTable {
            rows: vec![
                vec!["b".into(), "10".into()],
                vec!["a".into(), "9".into()],
                vec!["c".into(), "100".into()],
            ],
            sort: Some((1, true)),
            filter: String::new(),
            selected: Vec::new(),
        };
        assert_eq!(t.order(), vec![1, 0, 2]);
        t.sort = Some((1, false));
        assert_eq!(t.order(), vec![2, 0, 1]);
        t.sort = Some((0, true));
        assert_eq!(t.order(), vec![1, 0, 2]);
        t.sort = None;
        assert_eq!(t.order(), vec![0, 1, 2]);
    }

    #[test]
    fn pressing_a_sortable_header_reorders_the_cells() {
        let mut app = app();
        let cols = vec![
            Column::new("Name").sortable(),
            Column::new("N").right().sortable(),
        ];
        let rows = vec![
            vec!["b".to_string(), "2".to_string()],
            vec!["a".to_string(), "1".to_string()],
        ];
        let t = app.world_mut().spawn(data_table(cols, rows)).id();
        app.update();
        let head_row = app.world().get::<Children>(t).unwrap()[0];
        let first_head = app.world().get::<Children>(head_row).unwrap()[0];
        *app.world_mut()
            .get_mut::<ControlPointer>(first_head)
            .unwrap() = ControlPointer::Pressed;
        app.update();
        assert_eq!(
            app.world().get::<UiDataTable>(t).unwrap().sort,
            Some((0, true))
        );
        let first_cell_text = {
            let mut q = app.world_mut().query::<(&DataCell, &Children)>();
            let (_, kids) = q
                .iter(app.world())
                .find(|(c, _)| c.row == 0 && c.col == 0)
                .unwrap();
            app.world().get::<UiText>(kids[0]).unwrap().raw.clone()
        };
        assert_eq!(first_cell_text, "a");
    }

    #[test]
    fn carousel_arrows_move_the_window_and_stop_at_the_ends() {
        let mut app = app();
        let c = app
            .world_mut()
            .spawn(carousel(&["1", "2", "3", "4"], 2))
            .id();
        app.update();
        let kids: Vec<Entity> = app.world().get::<Children>(c).unwrap().iter().collect();
        let (prev, next) = (kids[0], kids[2]);
        *app.world_mut().get_mut::<ControlPointer>(prev).unwrap() = ControlPointer::Pressed;
        app.update();
        assert_eq!(app.world().get::<UiCarousel>(c).unwrap().start, 0);
        for want in [1, 2, 2] {
            *app.world_mut().get_mut::<ControlPointer>(next).unwrap() = ControlPointer::Hovered;
            *app.world_mut().get_mut::<ControlPointer>(next).unwrap() = ControlPointer::Pressed;
            app.update();
            assert_eq!(app.world().get::<UiCarousel>(c).unwrap().start, want);
        }
        let strip = kids[1];
        let items: Vec<Entity> = app.world().get::<Children>(strip).unwrap().iter().collect();
        let shown: Vec<bool> = items
            .iter()
            .map(|i| app.world().get::<Node>(*i).unwrap().display == Display::Flex)
            .collect();
        assert_eq!(shown, vec![false, false, true, true]);
    }

    #[test]
    fn a_feed_fills_a_live_window_from_any_thread() {
        let mut app = app();
        let feed = Feed::new();
        let e = app.world_mut().spawn(live(3).attach(&feed)).id();
        let f2 = feed.clone();
        std::thread::spawn(move || {
            for i in 0..5 {
                f2.push(i as f32);
            }
        })
        .join()
        .unwrap();
        app.update();
        assert_eq!(
            app.world().get::<Live>(e).unwrap().samples(),
            vec![2.0, 3.0, 4.0]
        );
    }

    #[test]
    fn page_grid_cells_span_the_design_columns() {
        let mut app = app();
        let g = app.world_mut().spawn(page_grid()).id();
        let a = app.world_mut().spawn((UiGridSpan(1), Node::default())).id();
        let b = app.world_mut().spawn((UiGridSpan(2), Node::default())).id();
        app.world_mut().entity_mut(g).add_children(&[a, b]);
        app.world_mut().get_mut::<UiPageGrid>(g).unwrap().width = Some(1200.0);
        app.update();
        let w = |e: Entity| match app.world().get::<Node>(e).unwrap().width {
            Val::Px(p) => p,
            _ => panic!("px"),
        };
        assert!(w(b) > w(a), "{} > {}", w(b), w(a));
    }

    #[test]
    fn list_and_table_build_their_rows() {
        let mut app = app();
        let l = app
            .world_mut()
            .spawn(list(vec![
                ListRow::new("a").selected(true),
                ListRow::new("b").detail("d"),
            ]))
            .id();
        let t = app
            .world_mut()
            .spawn(table(
                vec![Column::new("X")],
                vec![vec!["1".into()], vec!["2".into()]],
            ))
            .id();
        app.update();
        // rows + one divider
        assert_eq!(app.world().get::<Children>(l).unwrap().len(), 3);
        assert_eq!(
            app.world().get::<UiSelectGroup>(l).unwrap().selected,
            Some(0)
        );
        // head + 2 rows
        assert_eq!(app.world().get::<Children>(t).unwrap().len(), 3);
    }

    #[test]
    fn timeline_lists_every_event() {
        let mut app = app();
        let t = app
            .world_mut()
            .spawn(timeline(vec![
                TimelineEvent::new("a", "1").tone(Tone::Success),
                TimelineEvent::new("b", "2"),
            ]))
            .id();
        app.update();
        assert_eq!(app.world().get::<Children>(t).unwrap().len(), 2);
    }
}

#[cfg(test)]
mod filter_tests {
    use super::*;

    #[test]
    fn filter_keeps_matching_rows_then_sorts() {
        let t = UiDataTable {
            rows: vec![
                vec!["b".into(), "2".into()],
                vec!["a".into(), "10".into()],
                vec!["c".into(), "1".into()],
            ],
            sort: Some((1, true)),
            filter: "".into(),
            selected: Vec::new(),
        };
        assert_eq!(t.order(), vec![2, 0, 1]);
        let t = UiDataTable {
            filter: "A".into(),
            ..t
        };
        assert_eq!(t.order(), vec![1]);
    }
}

#[cfg(test)]
mod select_tests {
    use super::*;
    use crate::widgets::ToggleKind;

    #[test]
    fn row_and_header_checkboxes_edit_the_selection() {
        let mut app = App::new();
        app.add_message::<ControlEvent>()
            .add_systems(Update, (data_table_select, data_table_checks).chain());
        let table = app
            .world_mut()
            .spawn(UiDataTable {
                rows: vec![vec!["a".into()], vec!["b".into()]],
                sort: None,
                filter: String::new(),
                selected: Vec::new(),
            })
            .id();
        let head = app.world_mut().spawn_empty().id();
        app.world_mut().entity_mut(table).add_child(head);
        fn mk(app: &mut App, head: Entity, c: impl Bundle) -> Entity {
            let e = app
                .world_mut()
                .spawn((
                    c,
                    crate::widgets::UiToggle {
                        kind: ToggleKind::Checkbox,
                        on: false,
                        disabled: false,
                    },
                ))
                .id();
            app.world_mut().entity_mut(head).add_child(e);
            e
        }
        let one = mk(&mut app, head, DataCheck(1));
        let all = mk(&mut app, head, DataCheckAll);
        app.world_mut().write_message(ControlEvent {
            entity: one,
            kind: ControlKind::Toggle(true),
        });
        app.update();
        assert_eq!(
            app.world().get::<UiDataTable>(table).unwrap().selected,
            vec![1]
        );
        app.world_mut().write_message(ControlEvent {
            entity: all,
            kind: ControlKind::Toggle(true),
        });
        app.update();
        assert_eq!(
            app.world().get::<UiDataTable>(table).unwrap().selected,
            vec![0, 1]
        );
        assert!(app.world().get::<crate::widgets::UiToggle>(all).unwrap().on);
    }
}
