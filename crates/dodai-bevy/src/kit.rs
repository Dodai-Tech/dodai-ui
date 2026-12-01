//! Boxes that are only a token-styled surface: cards, alerts, chips, avatars, code, tooltips,
//! rows, steps, skeletons. One component ([`UiKit`]) and one system restyle all of them from
//! the active theme, so they re-skin like every other widget.

use bevy::prelude::*;

use crate::nav::NavLayout;
use crate::surface::Surface;
use crate::theme::DodaiTheme;
use crate::widgets::{ControlEvent, ControlKind, ControlPointer, Foreground};

pub use dodai_core::{Kit, KitStyle};

/// A token-styled box. Add [`UiPress`] to make it clickable.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Surface, Foreground, ControlPointer)]
pub struct UiKit(pub Kit);

/// Reports [`ControlKind::Click`] when the pointer goes down on the entity.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UiPress;

#[allow(clippy::type_complexity)]
pub(crate) fn style_kits(
    theme: Res<DodaiTheme>,
    mut q: Query<(
        &UiKit,
        &ControlPointer,
        &mut Surface,
        &mut Node,
        &mut Foreground,
        Option<&NavLayout>,
    )>,
) {
    for (k, pointer, mut s, mut n, mut fg, nav) in &mut q {
        let st = theme.kit(k.0, *pointer != ControlPointer::None);
        let surface = Surface {
            fill: st.fill,
            border: st.border,
            glow: st.glow,
            pill: st.pill,
            role: None,
        };
        if *s != surface {
            *s = surface;
        }
        if fg.0 != st.fg {
            fg.0 = st.fg;
        }
        let mut pad = UiRect::axes(Val::Px(st.padding.0), Val::Px(st.padding.1));
        if let Some(l) = nav {
            l.pad(&theme, &mut pad);
        }
        if n.padding != pad {
            n.padding = pad;
        }
        let align = if matches!(k.0, Kit::Card(_)) {
            AlignItems::Stretch
        } else {
            AlignItems::Center
        };
        if n.align_items != align {
            n.align_items = align;
        }
        let gap = Val::Px(nav.map_or(theme.spacing.sm, |l| l.gap(&theme)));
        if n.column_gap != gap {
            n.column_gap = gap;
        }
    }
}

/// Colours a kit box (avatar, chip) by status tone instead of its own fill.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiTint {
    /// Status tone; `None` leaves the kit's own colours.
    pub tone: Option<dodai_core::Tone>,
    /// Solid fill vs outlined.
    pub solid: bool,
}

pub(crate) fn style_tints(
    theme: Res<DodaiTheme>,
    mut q: Query<(&UiTint, &mut Surface, &mut Foreground)>,
) {
    for (t, mut s, mut fg) in &mut q {
        let Some(tone) = t.tone else { continue };
        let c = theme.tag(tone, t.solid);
        if s.fill != c.background {
            s.fill = c.background;
        }
        if s.border != c.border {
            s.border = c.border;
        }
        if fg.0 != c.foreground {
            fg.0 = c.foreground;
        }
    }
}

/// Rounds a kit box fully (a circle on a square box), whatever the design's radius.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UiRound(pub bool);

/// A filled primary-container disc behind a loading indicator.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UiContainerFill;

pub(crate) fn style_round(
    theme: Res<DodaiTheme>,
    mut q: Query<(&mut Surface, Option<&UiRound>, Has<UiContainerFill>)>,
) {
    for (mut s, round, container) in &mut q {
        if round.is_some_and(|r| r.0) && !s.pill {
            s.pill = true;
        }
        if container {
            let want = Some(theme.palette.roles.primary_container);
            if s.fill != want {
                s.fill = want;
            }
            s.pill = true;
        }
    }
}

type PointerChanged = (Changed<ControlPointer>, With<UiPress>);

pub(crate) fn press_input(
    q: Query<(Entity, &ControlPointer), PointerChanged>,
    mut out: MessageWriter<ControlEvent>,
) {
    for (entity, p) in &q {
        if *p == ControlPointer::Pressed {
            out.write(ControlEvent {
                entity,
                kind: ControlKind::Click,
            });
        }
    }
}

/// A box of `kit`. Give it its own [`Node`] for size and direction; alignment (centred, cards
/// stretch) and the gap between children come from the theme.
pub fn kit(kit: Kit) -> impl Bundle {
    (UiKit(kit), glass_of(kit))
}

/// A clickable box of `kit`.
pub fn kit_pressable(k: Kit) -> impl Bundle {
    (UiKit(k), UiPress, glass_of(k))
}

/// The surface kind of a `kit` box for the glass.
fn glass_of(kit: Kit) -> crate::glass::UiGlass {
    crate::glass::UiGlass {
        class: kit.surface_class(),
        over: dodai_core::Surface::INHERIT,
        floating: kit.floats(),
    }
}
