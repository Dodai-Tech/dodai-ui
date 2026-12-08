//! Every design's button variants, a panel and a progress bar. `T` switches the theme.

use dodai_core::{ButtonVariant, Theme};
use macroquad::prelude::*;

#[macroquad::main("dodai-macroquad")]
async fn main() {
    let themes = dodai_core::themes::all();
    let mut i = 0usize;
    loop {
        if is_key_pressed(KeyCode::T) {
            i = (i + 1) % themes.len();
        }
        let t: &Theme = &themes[i];
        clear_background(dodai_macroquad::color(t.palette.background));
        dodai_macroquad::label(t, vec2(40.0, 20.0), t.name(), 24.0);
        dodai_macroquad::panel(t, vec2(30.0, 60.0), vec2(520.0, 200.0));
        let mut x = 50.0;
        for v in [
            ButtonVariant::Primary,
            ButtonVariant::Secondary,
            ButtonVariant::Outline,
            ButtonVariant::Ghost,
        ] {
            dodai_macroquad::button(t, vec2(x, 90.0), &format!("{v:?}"), v, true);
            x += 125.0;
        }
        dodai_macroquad::button(
            t,
            vec2(50.0, 150.0),
            "Disabled",
            ButtonVariant::Primary,
            false,
        );
        dodai_macroquad::progress(t, vec2(50.0, 220.0), vec2(480.0, 14.0), 0.6);
        next_frame().await;
    }
}
