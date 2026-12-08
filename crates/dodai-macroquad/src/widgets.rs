//! Themed widgets, drawn and hit-tested in one call per frame.

use crate::paint::{color, fill_outline, outline_points, stroke_outline};
use dodai_core::{ButtonVariant, ControlSize, ControlState, Kit, Theme};
use macroquad::prelude::{
    draw_text, is_mouse_button_down, is_mouse_button_pressed, measure_text, mouse_position, vec2,
    MouseButton, Vec2,
};

/// Width of `text` at `size` px, with the default font.
pub fn text_width(text: &str, size: f32) -> f32 {
    measure_text(text, None, size as u16, 1.0).width
}

/// Text at `at` (its top left), `size` px, in the theme's text colour.
pub fn label(theme: &Theme, at: Vec2, text: &str, size: f32) {
    draw_text(
        text,
        at.x,
        at.y + size * 0.8,
        size,
        color(theme.palette.text),
    );
}

/// A box of the card kind at `at`, `size` px; draws fill, border and shape from the tokens.
pub fn panel(theme: &Theme, at: Vec2, size: Vec2) {
    let style = theme.kit(Kit::Card(dodai_core::CardVariant::Outlined), false);
    let pts = outline_points(&theme.shape, at, size.x, size.y);
    if let Some(f) = style.fill {
        fill_outline(&pts, color(f));
    }
    if let Some(b) = style.border {
        stroke_outline(&pts, theme.shape.border_width, color(b));
    }
}

/// A button at `at` (its top left); true on the frame it is pressed. A disabled button draws
/// dimmed and never reports a press.
pub fn button(theme: &Theme, at: Vec2, text: &str, variant: ButtonVariant, enabled: bool) -> bool {
    let m = theme.control_metrics(ControlSize::Medium);
    let size = vec2(text_width(text, m.text_size) + 2.0 * m.padding, m.height);
    let (mx, my) = mouse_position();
    let over = mx >= at.x && mx <= at.x + size.x && my >= at.y && my <= at.y + size.y;
    let state = control_state(
        enabled,
        over,
        over && is_mouse_button_down(MouseButton::Left),
    );
    let tok = theme.button(variant, state);
    let pts = outline_points(&theme.shape, at, size.x, size.y);
    if let Some(bg) = tok.background {
        fill_outline(&pts, color(bg));
    }
    if let Some(b) = tok.border {
        stroke_outline(&pts, theme.shape.border_width, color(b));
    }
    draw_text(
        text,
        at.x + m.padding,
        at.y + m.height / 2.0 + m.text_size * 0.3,
        m.text_size,
        color(tok.foreground),
    );
    enabled && over && is_mouse_button_pressed(MouseButton::Left)
}

/// A progress bar of `size` px with `value` (0..=1) filled.
pub fn progress(theme: &Theme, at: Vec2, size: Vec2, value: f32) {
    let track = outline_points(&theme.shape, at, size.x, size.y);
    fill_outline(&track, color(theme.palette.surface_raised));
    let w = size.x * value.clamp(0.0, 1.0);
    if w > 1.0 {
        fill_outline(
            &outline_points(&theme.shape, at, w, size.y),
            color(theme.palette.primary),
        );
    }
    stroke_outline(
        &track,
        theme.shape.border_width,
        color(theme.palette.border),
    );
}

/// The control state of a pointer position: disabled wins, then pressed, then hovered.
fn control_state(enabled: bool, over: bool, down: bool) -> ControlState {
    match (enabled, over, down) {
        (false, _, _) => ControlState::Disabled,
        (_, true, true) => ControlState::Pressed,
        (_, true, false) => ControlState::Hovered,
        _ => ControlState::Idle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_wins_over_pointer_state_and_pressed_over_hovered() {
        assert_eq!(control_state(false, true, true), ControlState::Disabled);
        assert_eq!(control_state(true, true, true), ControlState::Pressed);
        assert_eq!(control_state(true, true, false), ControlState::Hovered);
        assert_eq!(control_state(true, false, true), ControlState::Idle);
    }
}
