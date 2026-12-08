//! # dodai-macroquad
//!
//! Draws the Dodai design systems with [macroquad](https://docs.rs/macroquad). Macroquad is an
//! immediate-mode game library with no widgets, so this crate is a small set of themed drawing
//! functions: pick a [`dodai_core::Theme`], call [`button`], [`panel`] or [`label`] every frame.
//! Nothing here looks at a theme id: shape (square, rounded, chamfered), borders and colours
//! all come from tokens, so a new theme works without a change here.
//!
//! Status: scaffolding. [`button`], [`panel`], [`label`], [`progress`] and the colour and
//! outline helpers exist; the rest of the component list (see `docs/PARITY.md`) is not yet
//! drawn.
//!
//! ```no_run
//! use dodai_core::{ButtonVariant, Theme};
//! use macroquad::prelude::*;
//!
//! #[macroquad::main("dodai")]
//! async fn main() {
//!     let theme = Theme::default();
//!     loop {
//!         clear_background(dodai_macroquad::color(theme.palette.background));
//!         if dodai_macroquad::button(&theme, vec2(40.0, 40.0), "Continue", ButtonVariant::Primary, true) {
//!             println!("pressed");
//!         }
//!         next_frame().await;
//!     }
//! }
//! ```

mod paint;
mod widgets;

pub use paint::{color, fill_outline, outline_points, stroke_outline};
pub use widgets::{button, label, panel, progress, text_width};
