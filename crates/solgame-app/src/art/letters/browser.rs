//! The text engine of the browser.
use super::{whiten, Painted};
use macroquad::prelude::vec2;
use solgame_app::platform;

/// Text is laid out once at this size and scaled, so it is as wide as it was
/// measured at every size. Some fonts look different at large sizes, so this is
/// near those the game uses.
pub const LAID_OUT: f32 = 16.;

pub struct Engine;

/// A line of text at [`LAID_OUT`].
#[derive(Clone)]
pub struct Layout {
    pub width: f32,
    /// Where the caret after the last character stands.
    pub end: f32,
    text: String,
    bold: bool,
}

impl Engine {
    /// `None` when the browser hides what is painted, to keep the player private.
    pub fn start() -> Option<Self> {
        platform::paints_text().then_some(Self)
    }

    pub fn lay_out(&mut self, text: String, bold: bool) -> Option<Layout> {
        let (width, end) = platform::text_width(&text, bold, LAID_OUT);
        Some(Layout {
            width,
            end,
            text,
            bold,
        })
    }

    pub fn paint(&mut self, layout: &Layout, pixels: f32) -> Option<Painted> {
        // Letters can reach outside the width that they are measured by, and
        // those of some alphabets far above and below the line.
        let room = (pixels / 4.).ceil() + 1.;
        let baseline = (pixels * 1.4).ceil();
        let width = (layout.width * pixels / LAID_OUT + 2. * room).ceil();
        let height = (pixels * 2.1).ceil();
        if width > 8192. || height > 8192. {
            return None;
        }
        let size = (width as u16, height as u16);
        let start = vec2(room, baseline);
        let mut bytes = platform::paint_text(
            &layout.text,
            layout.bold,
            LAID_OUT,
            pixels / LAID_OUT,
            size,
            start,
        );
        for pixel in bytes.chunks_exact_mut(4) {
            let alpha = u16::from(pixel[3]);
            for channel in &mut pixel[..3] {
                *channel = (u16::from(*channel) * alpha / 255) as u8;
            }
        }
        whiten(&mut bytes);
        Some(Painted { size, bytes, start })
    }
}
