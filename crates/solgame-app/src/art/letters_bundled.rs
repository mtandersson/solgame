//! Stands in for `letters` in a build without `system-text`: every text is left to
//! the bundled font.
use macroquad::prelude::{Color, Vec2};

pub fn width(_: &str, _: f32, _: bool) -> Option<f32> {
    None
}

pub fn end(_: &str, _: f32) -> Option<f32> {
    None
}

pub fn draw(_: &str, _: Vec2, _: f32, _: Color, _: bool) -> bool {
    false
}
