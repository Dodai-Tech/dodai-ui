//! The Swiss Technical **design-system spec**: every surface is a flat field with a hairline
//! rule; the active thing is a solid block; nothing glows, nothing casts a shadow.

use crate::ItemState;
use crate::{
    AppBarKind, AppBarTokens, ButtonTokens, ButtonVariant, CardVariant, Color, ControlSize,
    ControlState, CornerStyle, DefaultShape, DesignSpec, InputTokens, ListItemTokens,
    NavigationTokens, ProgressTokens, ShapePreset, ShapeScale, ShapeSize, ShapeSystem, SizeMetrics,
    StepState, StepTokens, SurfaceTokens, TabTokens, Theme, ToggleTokens, Tone, TypeRole,
};
use crate::{Corners, IconSet, Look, Sizes};

/// The Swiss Technical spec (attach with [`crate::Theme::with_spec`]).
#[derive(Debug)]
pub struct Swiss;

/// Shared instance for `Theme::with_spec`.
pub static SPEC: Swiss = Swiss;

/// Corner sizes: square, with a hint of a radius for the largest.
pub const SHAPE_SCALE: ShapeScale = ShapeScale {
    xs: 0.0,
    sm: 0.0,
    md: 0.0,
    lg: 2.0,
    xl: 4.0,
};

/// The default shape language: square everywhere.
pub fn shape_system() -> ShapeSystem {
    ShapeSystem {
        pill: ShapeSystem::PILL_OF_CONTROL,
        name: "Swiss Technical",
        scale: SHAPE_SCALE,
        roles: std::borrow::Cow::Borrowed(&[]),
        default: DefaultShape {
            style: CornerStyle::Round,
            size: ShapeSize::None,
            sides: Corners::NONE,
        },
    }
}

/// Shape presets: square, and lightly softened.
pub fn shape_presets() -> Vec<ShapePreset> {
    let mut soft = shape_system();
    soft.name = "Soft";
    soft.default.size = ShapeSize::Large;
    vec![
        ShapePreset::new("square", "Square", shape_system()),
        ShapePreset::new("sharp", "Sharp", ShapeSystem::sharp()),
        ShapePreset::new("soft", "Soft", soft),
    ]
}

fn field(bg: Option<Color>, fg: Color, line: Color) -> SurfaceTokens {
    SurfaceTokens {
        background: bg,
        border: Some(line),
        foreground: fg,
        glow: false,
        shadow: false,
    }
}

impl DesignSpec for Swiss {
    fn name(&self) -> &'static str {
        "Swiss Technical"
    }

    /// Thin rules, no outline on marks, a faint grid.
    fn chart_style(&self, t: &Theme) -> Option<crate::ChartStyle> {
        Some(crate::ChartStyle {
            line_width: 1.5,
            grid_color: t.palette.border.with_alpha(0.8),
            area_alpha: 0.12,
            dial: crate::DialLook::Analog,
            scope: crate::ScopeLook::Ink,
            vehicle: crate::vehicle_look::Look::Segment,
            ..crate::ChartStyle::from_theme(t)
        })
    }

    /// A drawing-board grid: twelve columns, wide margins, a fixed measure.
    fn page_grid(&self, _t: &Theme, viewport: f32) -> Option<crate::GridSpec> {
        Some(crate::GridSpec {
            columns: if viewport >= 760.0 { 12 } else { 4 },
            gap: 0.0,
            margin: 24.0,
            max_width: Some(1200.0),
        })
    }

    fn look(&self) -> Look {
        Look {
            icons: IconSet::Stroked,
            spinner: crate::SpinnerStyle::Scanner,
            spinners: &[
                crate::SpinnerStyle::Scanner,
                crate::SpinnerStyle::Steps,
                crate::SpinnerStyle::Bars,
            ],
            selection: crate::motion::SelectionMotion::Slide,
            ..Look::default()
        }
    }

    fn card(&self, t: &Theme, v: CardVariant) -> Option<SurfaceTokens> {
        let p = &t.palette;
        Some(match v {
            CardVariant::Elevated => field(Some(p.surface), p.text, p.border),
            CardVariant::Filled => field(Some(p.surface_raised), p.text, p.border),
            CardVariant::Outlined => field(None, p.text, p.border),
        })
    }

    /// Chips are ruled boxes; selected ones are solid.
    fn chip(&self, t: &Theme, ItemState { selected, hovered }: ItemState) -> Option<SurfaceTokens> {
        let p = &t.palette;
        Some(if selected {
            field(Some(p.primary), p.on_primary, p.primary)
        } else {
            field(
                Some(if hovered { p.surface_raised } else { p.surface }),
                p.text,
                if hovered { p.border_strong } else { p.border },
            )
        })
    }

    fn dialog(&self, t: &Theme) -> Option<SurfaceTokens> {
        Some(field(
            Some(t.palette.surface),
            t.palette.text,
            t.palette.border_strong,
        ))
    }

    fn sheet(&self, t: &Theme) -> Option<SurfaceTokens> {
        self.dialog(t)
    }

    fn popup(&self, t: &Theme) -> Option<SurfaceTokens> {
        self.dialog(t)
    }

    fn scrim(&self, t: &Theme) -> Option<Color> {
        Some(t.palette.background.with_alpha(0.8))
    }

    fn step(&self, t: &Theme, state: StepState) -> Option<StepTokens> {
        let p = &t.palette;
        Some(match state {
            StepState::Done => StepTokens {
                fill: Some(p.primary),
                stroke: p.primary,
                mark: p.on_primary,
                text: p.text,
                glow: false,
            },
            StepState::Current => StepTokens {
                fill: None,
                stroke: p.text,
                mark: p.text,
                text: p.text,
                glow: false,
            },
            StepState::Todo => StepTokens {
                fill: None,
                stroke: p.border,
                mark: p.text_muted,
                text: p.text_muted,
                glow: false,
            },
        })
    }

    /// The active tab is a rule under the label; hover darkens the label.
    fn tab(
        &self,
        t: &Theme,
        ItemState {
            selected: active,
            hovered,
        }: ItemState,
    ) -> Option<TabTokens> {
        let p = &t.palette;
        Some(if active {
            TabTokens {
                background: None,
                foreground: p.text,
                indicator: Some(p.text),
                outline: false,
            }
        } else {
            TabTokens {
                background: None,
                foreground: if hovered { p.text } else { p.text_muted },
                indicator: None,
                outline: false,
            }
        })
    }

    /// Light weights for display, medium for labels; capitals and tracking come from the type
    /// tokens.
    fn type_style(&self, t: &Theme, role: crate::TypeRole) -> Option<crate::TypeStyle> {
        let mut s = t.baseline_type_style(role);
        s.weight = if role.is_heading() {
            600
        } else if s.weight >= 500 {
            500
        } else {
            s.weight
        };
        Some(s)
    }

    fn sizes(&self, _: &Theme) -> Option<Sizes> {
        Some(Sizes {
            selection_box: 18.0,
            slider_thumb: 14.0,
            switch_track: (44.0, 22.0),
            switch_handle: (14.0, 14.0),
            ..Sizes::default()
        })
    }

    fn navigation(&self, t: &Theme) -> Option<NavigationTokens> {
        Some(NavigationTokens {
            item_height: t.list_row_height(false),
            nested_height: 30.0,
            headline_height: 32.0,
            item_padding: 16.0,
            container_padding: 0.0,
            item_content_gap: 12.0,
            item_gap: 0.0,
            indent: 16.0,
            icon_size: t.sizes().icon_sm,
            drawer_max_width: 320.0,
            rail_width: 72.0,
            indicator: (72.0, 40.0),
            rail_label_gap: 6.0,
            bar_height: 64.0,
            bar_indicator_width: 72.0,
            pill: false,
            container: None,
            roles: (
                TypeRole::LabelLarge,
                TypeRole::LabelMedium,
                TypeRole::LabelMedium,
                TypeRole::TitleSmall,
            ),
        })
    }

    fn navigation_item(&self, t: &Theme, s: ItemState) -> Option<ListItemTokens> {
        self.list_item(t, s)
    }

    fn divider(&self, t: &Theme) -> Option<Color> {
        Some(t.palette.border)
    }

    fn fab(&self, t: &Theme, v: ButtonVariant, s: ControlState) -> Option<ButtonTokens> {
        self.button(t, v, s)
    }

    fn control_metrics(&self, t: &Theme, size: ControlSize) -> Option<SizeMetrics> {
        let i = size as usize;
        let ty = &t.typography;
        Some(SizeMetrics {
            height: [28.0, 36.0, 44.0, 56.0, 72.0][i],
            padding: [10.0, 16.0, 20.0, 28.0, 36.0][i],
            text_size: [ty.size_xs, ty.size_sm, ty.size_md, ty.size_lg, ty.size_xl][i],
            icon_size: [16.0, 18.0, 20.0, 22.0, 26.0][i],
            square_radius: [0.0; 5][i],
        })
    }

    /// Rows are ruled lines; the selected row is a solid block, hover a raised field.
    fn list_item(
        &self,
        t: &Theme,
        ItemState { selected, hovered }: ItemState,
    ) -> Option<ListItemTokens> {
        let p = &t.palette;
        Some(if selected {
            ListItemTokens {
                background: Some(p.primary),
                foreground: p.on_primary,
                marker: None,
                outline: false,
            }
        } else if hovered {
            ListItemTokens {
                background: Some(p.surface_raised),
                foreground: p.text,
                marker: None,
                outline: false,
            }
        } else {
            ListItemTokens {
                background: None,
                foreground: p.text_muted,
                marker: None,
                outline: false,
            }
        })
    }

    /// A plain plate with one hairline under it, the same on scroll.
    fn app_bar(&self, t: &Theme, kind: AppBarKind, _scrolled: bool) -> Option<AppBarTokens> {
        let p = &t.palette;
        let (row, height, title) = match kind {
            AppBarKind::CenterAligned | AppBarKind::Small => (44.0, 44.0, 15.0),
            AppBarKind::Medium => (44.0, 96.0, 24.0),
            AppBarKind::Large => (44.0, 136.0, 34.0),
            AppBarKind::Bottom => (56.0, 56.0, 13.0),
        };
        Some(AppBarTokens {
            row_height: row,
            height,
            background: Some(p.background),
            border: Some(p.border),
            title: p.text,
            leading: p.text,
            trailing: p.text,
            title_size: title,
            collapsed_title_size: 15.0,
            glow: false,
        })
    }

    /// Badges are small ruled labels; filled only for a status tone.
    fn badge(&self, t: &Theme, tone: Tone) -> Option<SurfaceTokens> {
        let c = t.palette.tone(tone);
        Some(field(Some(c), t.on(c), c))
    }

    /// A ruled track; on = solid track with a paper thumb.
    fn toggle(&self, t: &Theme, on: bool, state: ControlState) -> Option<ToggleTokens> {
        let p = &t.palette;
        if state == ControlState::Disabled {
            return None;
        }
        Some(if on {
            ToggleTokens {
                track: p.primary,
                thumb: p.on_primary,
                border: p.primary,
            }
        } else {
            ToggleTokens {
                track: p.surface,
                thumb: p.text_muted,
                border: p.border_strong,
            }
        })
    }

    /// A hairline track with a solid fill.
    fn progress(&self, t: &Theme, tone: Option<Tone>) -> Option<ProgressTokens> {
        let p = &t.palette;
        Some(ProgressTokens {
            track: p.surface_raised,
            fill: tone.map_or(p.primary, |x| p.tone(x)),
            border: p.border,
            segments: 0,
        })
    }

    fn focus_ring(&self, t: &Theme) -> Option<(Color, f32)> {
        Some((t.palette.text, 1.0))
    }

    /// Inverted plate: paper on ink.
    fn tooltip(&self, t: &Theme, _rich: bool) -> Option<(Color, Color)> {
        Some((t.palette.text, t.palette.background))
    }

    fn snackbar(&self, t: &Theme) -> Option<(SurfaceTokens, Color)> {
        let p = &t.palette;
        Some((field(Some(p.text), p.background, p.text), p.background))
    }

    /// Alerts are ruled fields with the tone as rule.
    fn alert(&self, t: &Theme, tone: Tone, _banner: bool) -> Option<SurfaceTokens> {
        let c = t.palette.tone(tone);
        Some(field(Some(t.palette.surface), t.palette.text, c))
    }

    /// Primary is the solid block; every other variant is a ruled box.
    fn button(
        &self,
        t: &Theme,
        variant: ButtonVariant,
        state: ControlState,
    ) -> Option<ButtonTokens> {
        use ButtonVariant::*;
        let p = &t.palette;
        if state == ControlState::Disabled {
            return Some(ButtonTokens {
                background: None,
                foreground: p.text_disabled,
                border: Some(p.border),
            });
        }
        let hot = state == ControlState::Hovered || state == ControlState::Pressed;
        Some(match variant {
            Primary => ButtonTokens {
                background: Some(p.primary),
                foreground: p.on_primary,
                border: Some(p.primary),
            },
            Secondary => ButtonTokens {
                background: Some(p.surface_raised),
                foreground: p.text,
                border: Some(p.border_strong),
            },
            Danger => ButtonTokens {
                background: Some(p.danger),
                foreground: t.on(p.danger),
                border: Some(p.danger),
            },
            Outline | OutlineSecondary | Scrim => ButtonTokens {
                background: hot.then_some(p.surface_raised),
                foreground: p.text,
                border: Some(p.border_strong),
            },
            Ghost => ButtonTokens {
                background: hot.then_some(p.surface_raised),
                foreground: p.text,
                border: None,
            },
        })
    }

    fn input(&self, t: &Theme, focused: bool) -> Option<InputTokens> {
        let p = &t.palette;
        Some(InputTokens {
            background: p.background,
            border: if focused { p.text } else { p.border_strong },
            text: p.text,
            placeholder: p.text_disabled,
            selection: p.text.with_alpha(0.25),
        })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_variant_attaches_the_spec() {
        for t in crate::swiss::variants() {
            assert_eq!(t.spec.name(), "Swiss Technical", "{}", t.id());
            assert_eq!(t.meta.family, "swiss");
            assert!(t.effects.hard_shadow == 0.0 && !t.effects.glow_enabled());
        }
    }

    #[test]
    fn six_unique_themes() {
        let v = crate::swiss::variants();
        assert_eq!(v.len(), 6);
        let ids: std::collections::HashSet<_> = v.iter().map(|t| t.id()).collect();
        assert_eq!(ids.len(), 6);
        assert_eq!(v[0].id(), "swiss");
    }

    #[test]
    fn text_on_blocks_is_legible() {
        for t in crate::swiss::variants() {
            let p = &t.palette;
            for (bg, fg) in [
                (p.primary, p.on_primary),
                (p.background, p.text),
                (p.surface, p.text),
            ] {
                assert!(fg.contrast(bg) >= 4.5, "{} {:?} on {:?}", t.id(), fg, bg);
            }
        }
    }

    #[test]
    fn square_ruled_and_flat() {
        for t in crate::swiss::variants() {
            assert_eq!(t.shape.radius, 0.0, "{}", t.id());
            assert_eq!(t.shape.border_width, 1.0, "{}", t.id());
            let l = t.look();
            assert!(!l.sink && !l.tonal && !l.cut_corners, "{}", t.id());
            assert_eq!(t.divider(), t.palette.border, "{}", t.id());
            assert!(t.typography.uppercase_labels);
        }
    }
}
