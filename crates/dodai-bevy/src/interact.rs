//! Behaviour shared by the composite components: groups where one item is selected, sections that
//! open and close, steppers and ratings. One plugin system each; the constructors in the
//! component modules only mark the entities.

#![allow(clippy::type_complexity)]

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use dodai_core::roving::{self, Axis};

use crate::kit::{Kit, UiKit};
use crate::parts::{Glyph, GlyphSlot};
use crate::widgets::{ControlEvent, ControlKind, ControlPointer, UiText};

/// A parent whose [`UiSelectable`] children behave as one choice: pressing one selects it and
/// clears the others.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UiSelectGroup {
    /// The selected index.
    pub selected: Option<usize>,
}

/// One choice of a [`UiSelectGroup`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiSelectable(pub usize);

/// A header that opens and closes the [`DisclosureBody`] next to it (same parent).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiDisclosure {
    /// The body is shown.
    pub open: bool,
}

/// The part a [`UiDisclosure`] header shows or hides.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct DisclosureBody;

/// Number with minus and plus buttons.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiStepper {
    /// Current value.
    pub value: f32,
    /// Lowest value.
    pub min: f32,
    /// Highest value.
    pub max: f32,
    /// Change per press.
    pub step: f32,
}

impl UiStepper {
    /// `value` moved by `dir` steps, clamped.
    pub fn stepped(&self, dir: f32) -> f32 {
        (self.value + dir * self.step).clamp(self.min, self.max)
    }
}

/// A button of a [`UiStepper`]: `-1.0` or `1.0`.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct StepperButton(pub f32);

/// The readout of a [`UiStepper`].
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct StepperReadout;

/// Row of stars; pressing one sets the value.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiRating {
    /// Current value, `0..=max` (a multiple of 0.5 with `half`, else whole).
    pub value: f32,
    /// Number of stars.
    pub max: u8,
    /// Whether the left half of a star sets a half value.
    pub half: bool,
}

impl UiRating {
    /// `value` snapped to what this rating can show, clamped to `0..=max`.
    pub fn snapped(&self, value: f32) -> f32 {
        let v = value.clamp(0.0, f32::from(self.max));
        if self.half {
            (v * 2.0).round() / 2.0
        } else {
            v.round()
        }
    }

    /// Half stars lit for star `n` (1-based): 0, 1 or 2.
    pub(crate) fn fill_of(&self, n: u8) -> u8 {
        let lit = (self.value - f32::from(n - 1)).clamp(0.0, 1.0);
        (lit * 2.0).round() as u8
    }
}

/// Star `n` (1-based) of a [`UiRating`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RatingStar(pub u8);

/// The kit with its selected flag set (kinds without one are returned as they are).
pub fn with_selected(k: Kit, on: bool) -> Kit {
    match k {
        Kit::Row { .. } => Kit::Row { selected: on },
        Kit::Chip { .. } => Kit::Chip { selected: on },
        Kit::Page { .. } => Kit::Page { selected: on },
        Kit::Segment { .. } => Kit::Segment { selected: on },
        other => other,
    }
}

/// Lights item `at` of a group and clears the others.
fn light(kids: &Children, at: usize, items: &mut Query<(&UiSelectable, &mut UiKit)>) {
    for kid in kids.iter() {
        if let Ok((s, mut k)) = items.get_mut(kid) {
            let next = with_selected(k.0, s.0 == at);
            if k.0 != next {
                k.0 = next;
            }
        }
    }
}

/// The key a roving rule understands, from a bevy logical key.
fn nav_key(k: &Key) -> Option<&'static str> {
    Some(match k {
        Key::ArrowLeft => "left",
        Key::ArrowRight => "right",
        Key::ArrowUp => "up",
        Key::ArrowDown => "down",
        Key::Home => "home",
        Key::End => "end",
        Key::PageUp => "pageup",
        Key::PageDown => "pagedown",
        _ => return None,
    })
}

/// Roving focus for the choice group, rating and stepper under the pointer (bevy has no focus
/// ring to move): the arrows, Home and End act like a click on the next item, by the shared rule
/// of `dodai-core`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn roving_keys(
    mut keys: MessageReader<KeyboardInput>,
    pointers: Query<&ControlPointer>,
    mut groups: Query<(Entity, &mut UiSelectGroup, &Children, &Node)>,
    mut items: Query<(&UiSelectable, &mut UiKit)>,
    disabled: Query<&crate::disabled::UiDisabled>,
    mut ratings: Query<(Entity, &mut UiRating, &Children)>,
    mut steppers: Query<(Entity, &mut UiStepper, &Children)>,
    mut readouts: Query<&mut UiText, With<StepperReadout>>,
    mut out: MessageWriter<ControlEvent>,
) {
    let over = |kids: &Children| {
        kids.iter()
            .any(|c| pointers.get(c).is_ok_and(|p| *p != ControlPointer::None))
    };
    for k in keys.read() {
        if !k.state.is_pressed() {
            continue;
        }
        let Some(name) = nav_key(&k.logical_key) else {
            continue;
        };
        for (_, mut g, kids, node) in &mut groups {
            if !over(kids) {
                continue;
            }
            let Some(at) = g.selected else {
                continue;
            };
            let axis = match node.flex_direction {
                FlexDirection::Column | FlexDirection::ColumnReverse => Axis::Vertical,
                _ => Axis::Horizontal,
            };
            let order: Vec<(Entity, usize)> = kids
                .iter()
                .filter_map(|c| items.get(c).ok().map(|(s, _)| (c, s.0)))
                .collect();
            let Some(pos) = order.iter().position(|(_, i)| *i == at) else {
                continue;
            };
            if let Some(to) = roving::next(name, axis, pos, order.len(), |i| {
                !disabled.get(order[i].0).is_ok_and(|d| d.0)
            }) {
                g.selected = Some(order[to].1);
                light(kids, order[to].1, &mut items);
                out.write(ControlEvent {
                    entity: order[to].0,
                    kind: ControlKind::Select,
                });
            }
        }
        for (entity, mut r, kids) in &mut ratings {
            if !over(kids) {
                continue;
            }
            let step = if r.half { 0.5 } else { 1.0 };
            let next = match name {
                "left" | "down" => r.snapped(r.value - step),
                "right" | "up" => r.snapped(r.value + step),
                "home" => 0.0,
                "end" => f32::from(r.max),
                _ => continue,
            };
            if next != r.value {
                r.value = next;
                out.write(ControlEvent {
                    entity,
                    kind: ControlKind::Change(next),
                });
            }
        }
        for (entity, mut s, kids) in &mut steppers {
            if !over(kids) {
                continue;
            }
            let next = match name {
                "left" | "down" => s.stepped(-1.0),
                "right" | "up" => s.stepped(1.0),
                "home" => s.min,
                "end" => s.max,
                _ => continue,
            };
            if next != s.value {
                s.value = next;
                let shown = format_value(next, s.step);
                for c in kids.iter() {
                    if let Ok(mut t) = readouts.get_mut(c) {
                        t.raw = shown.clone();
                    }
                }
                out.write(ControlEvent {
                    entity,
                    kind: ControlKind::Change(next),
                });
            }
        }
    }
}

/// Arrows, Page Up/Down, Home and End move the slider under the pointer by the shared rule of
/// `dodai_core::slider_math::key_value`; the arrows page the carousel under it.
pub(crate) fn slider_carousel_keys(
    mut keys: MessageReader<KeyboardInput>,
    mut sliders: Query<(Entity, &ControlPointer, &mut crate::widgets::UiSlider)>,
    mut carousels: Query<(&mut crate::data::UiCarousel, &Children)>,
    pointers: Query<&ControlPointer>,
    mut out: MessageWriter<ControlEvent>,
) {
    for k in keys.read() {
        if !k.state.is_pressed() {
            continue;
        }
        let Some(name) = nav_key(&k.logical_key) else {
            continue;
        };
        for (entity, p, mut s) in &mut sliders {
            if *p == ControlPointer::None {
                continue;
            }
            // a range slider moves its high thumb
            if let Some(to) = dodai_core::slider_math::key_value(name, s.value, s.min, s.max, None)
            {
                s.value = s.lo.map_or(to, |lo| to.max(lo));
                out.write(ControlEvent {
                    entity,
                    kind: ControlKind::Change(s.value),
                });
            }
        }
        for (mut c, kids) in &mut carousels {
            if !kids
                .iter()
                .any(|e| pointers.get(e).is_ok_and(|p| *p != ControlPointer::None))
            {
                continue;
            }
            let to = roving::next(name, Axis::Horizontal, c.start, c.len, |_| true)
                .map(|t| t.min(c.len.saturating_sub(c.visible)));
            if let Some(t) = to.filter(|t| *t != c.start) {
                c.start = t;
            }
        }
    }
}

pub(crate) fn select_groups(
    pressed: Query<
        (
            Entity,
            &UiSelectable,
            &ChildOf,
            &ControlPointer,
            Option<&crate::disabled::UiDisabled>,
        ),
        Changed<ControlPointer>,
    >,
    mut groups: Query<(&mut UiSelectGroup, &Children)>,
    mut items: Query<(&UiSelectable, &mut UiKit)>,
    mut out: MessageWriter<ControlEvent>,
) {
    for (entity, sel, parent, pointer, disabled) in &pressed {
        if *pointer != ControlPointer::Pressed || disabled.is_some_and(|d| d.0) {
            continue;
        }
        let Ok((mut group, kids)) = groups.get_mut(parent.parent()) else {
            continue;
        };
        group.selected = Some(sel.0);
        light(kids, sel.0, &mut items);
        out.write(ControlEvent {
            entity,
            kind: ControlKind::Select,
        });
    }
}

pub(crate) fn disclosures(
    mut headers: Query<
        (Entity, &mut UiDisclosure, &ControlPointer, &ChildOf),
        Changed<ControlPointer>,
    >,
    kids: Query<&Children>,
    mut bodies: Query<&mut Node, With<DisclosureBody>>,
    mut out: MessageWriter<ControlEvent>,
) {
    for (entity, mut d, pointer, parent) in &mut headers {
        if *pointer != ControlPointer::Pressed {
            continue;
        }
        d.open = !d.open;
        if let Ok(siblings) = kids.get(parent.parent()) {
            for s in siblings.iter() {
                if let Ok(mut n) = bodies.get_mut(s) {
                    n.display = if d.open { Display::Flex } else { Display::None };
                }
            }
        }
        out.write(ControlEvent {
            entity,
            kind: ControlKind::Toggle(d.open),
        });
    }
}

/// Marks the header of a dropdown (select, theme list): its chevron points down or up, not
/// right or down like a section's.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct UiDropdownHeader;

/// Chevrons follow the open state of the section they sit in.
pub(crate) fn disclosure_chevrons(
    headers: Query<(&UiDisclosure, &Children, Has<UiDropdownHeader>), Changed<UiDisclosure>>,
    mut slots: Query<&mut GlyphSlot>,
) {
    for (d, kids, dropdown) in &headers {
        for k in kids.iter() {
            if let Ok(mut s) = slots.get_mut(k) {
                let want = match (dropdown, d.open) {
                    // A dropdown points down to open and up to close; a section turns from
                    // right to down.
                    (true, true) => Glyph::ChevronUp,
                    (true, false) | (false, true) => Glyph::ChevronDown,
                    (false, false) => Glyph::ChevronRight,
                };
                if s.0 != want {
                    s.0 = want;
                }
            }
        }
    }
}

pub(crate) fn steppers(
    pressed: Query<(&StepperButton, &ControlPointer, &ChildOf), Changed<ControlPointer>>,
    mut steppers: Query<(Entity, &mut UiStepper, &Children)>,
    mut readouts: Query<&mut UiText, With<StepperReadout>>,
    mut out: MessageWriter<ControlEvent>,
) {
    for (button, pointer, parent) in &pressed {
        if *pointer != ControlPointer::Pressed {
            continue;
        }
        let Ok((entity, mut s, kids)) = steppers.get_mut(parent.parent()) else {
            continue;
        };
        let next = s.stepped(button.0);
        if next == s.value {
            continue;
        }
        s.value = next;
        let shown = format_value(next, s.step);
        for k in kids.iter() {
            if let Ok(mut t) = readouts.get_mut(k) {
                t.raw = shown.clone();
            }
        }
        out.write(ControlEvent {
            entity,
            kind: ControlKind::Change(next),
        });
    }
}

/// `v` without a fraction when `step` is whole.
pub fn format_value(v: f32, step: f32) -> String {
    if step.fract() == 0.0 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.2}")
    }
}

pub(crate) fn ratings(
    pressed: Query<
        (
            &RatingStar,
            &ControlPointer,
            &ChildOf,
            Option<&bevy::ui::RelativeCursorPosition>,
        ),
        Changed<ControlPointer>,
    >,
    mut ratings: Query<(Entity, &mut UiRating)>,
    mut out: MessageWriter<ControlEvent>,
) {
    for (star, pointer, parent, rel) in &pressed {
        if *pointer != ControlPointer::Pressed {
            continue;
        }
        let Ok((entity, mut r)) = ratings.get_mut(parent.parent()) else {
            continue;
        };
        let whole = f32::from(star.0);
        // With half stars the left half of a star is `n - 0.5`.
        let left = rel.and_then(|c| c.normalized).is_some_and(|p| p.x < 0.0);
        let to = if r.half && left { whole - 0.5 } else { whole };
        // Pressing the current value clears one step, like the other toolkits.
        let step = if r.half { 0.5 } else { 1.0 };
        let next = r.snapped(if (r.value - to).abs() < 0.01 {
            to - step
        } else {
            to
        });
        r.value = next;
        out.write(ControlEvent {
            entity,
            kind: ControlKind::Change(next),
        });
    }
}

pub(crate) fn sync_stars(
    ratings: Query<(&UiRating, &Children), Changed<UiRating>>,
    mut stars: Query<(&RatingStar, &mut crate::parts::StarFill)>,
) {
    for (r, kids) in &ratings {
        for k in kids.iter() {
            if let Ok((s, mut f)) = stars.get_mut(k) {
                let on = r.fill_of(s.0);
                if f.0 != on {
                    f.0 = on;
                }
            }
        }
    }
}

#[cfg(feature = "icons")]
pub(crate) fn draw_stars(
    mut q: Query<
        (&crate::parts::StarFill, &mut crate::widgets::UiIcon),
        Changed<crate::parts::StarFill>,
    >,
) {
    for (f, mut i) in &mut q {
        let (icon, filled) = match f.0 {
            0 => (dodai_icons::IconId::Star, false),
            1 => (dodai_icons::IconId::StarHalf, true),
            _ => (dodai_icons::IconId::Star, true),
        };
        if i.filled != filled || i.icon != icon {
            i.filled = filled;
            i.icon = icon;
        }
    }
}

#[cfg(not(feature = "icons"))]
pub(crate) fn draw_stars(
    mut q: Query<(&crate::parts::StarFill, &mut UiText), Changed<crate::parts::StarFill>>,
) {
    for (f, mut t) in &mut q {
        let want = match f.0 {
            0 => "-",
            1 => "+",
            _ => "*",
        };
        if t.raw != want {
            t.raw = want.to_string();
        }
    }
}

#[cfg(feature = "icons")]
pub(crate) fn sync_glyphs(
    mut q: Query<(&GlyphSlot, &mut crate::widgets::UiIcon), Changed<GlyphSlot>>,
) {
    for (g, mut i) in &mut q {
        if i.icon != g.0.id() {
            i.icon = g.0.id();
        }
    }
}

#[cfg(not(feature = "icons"))]
pub(crate) fn sync_glyphs(_q: Query<&GlyphSlot, Changed<GlyphSlot>>) {}

/// Registers the systems above.
pub(crate) fn add(app: &mut App) {
    app.add_systems(
        Update,
        (
            select_groups,
            crate::builders_chart::pie_select,
            roving_keys,
            slider_carousel_keys,
            disclosures,
            disclosure_chevrons,
            steppers,
            ratings,
            sync_stars,
            draw_stars,
            sync_glyphs,
        )
            .chain()
            .after(crate::kit::press_input),
    );
}

#[cfg(test)]
mod chevron_tests {
    use super::*;

    fn chevron_after(dropdown: bool, open: bool) -> Glyph {
        let mut app = App::new();
        app.add_systems(Update, disclosure_chevrons);
        let slot = app.world_mut().spawn(GlyphSlot(Glyph::ChevronRight)).id();
        let mut header = app.world_mut().spawn(UiDisclosure { open });
        if dropdown {
            header.insert(UiDropdownHeader);
        }
        header.add_children(&[slot]);
        app.update();
        app.world().get::<GlyphSlot>(slot).unwrap().0
    }

    #[test]
    fn a_dropdown_points_down_closed_and_up_open() {
        assert_eq!(chevron_after(true, false), Glyph::ChevronDown);
        assert_eq!(chevron_after(true, true), Glyph::ChevronUp);
    }

    #[test]
    fn a_section_points_right_closed_and_down_open() {
        assert_eq!(chevron_after(false, false), Glyph::ChevronRight);
        assert_eq!(chevron_after(false, true), Glyph::ChevronDown);
    }
}
