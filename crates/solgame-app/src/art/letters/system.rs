//! The text engine of the desktop.
use super::{whiten, Painted};
use macroquad::prelude::vec2;
use pangocairo::pango::{self, prelude::FontMapExt};
use piet_common::{
    Color, Device, FontFamily, FontWeight, ImageFormat, PietText, PietTextLayout, RenderContext,
    Text, TextAttribute, TextLayout, TextLayoutBuilder,
};

/// Text is laid out once at this size and scaled, so it is as wide as it was
/// measured at every size. It is large because Pango rounds.
pub const LAID_OUT: f32 = 100.;

pub struct Engine {
    device: Device,
    text: PietText,
    /// Tells whether the fonts of the system have every letter in a text.
    probe: pango::Layout,
}

/// A line of text at [`LAID_OUT`].
#[derive(Clone)]
pub struct Layout {
    pub width: f32,
    /// Where the caret after the last character stands.
    pub end: f32,
    text: PietTextLayout,
}

impl Engine {
    pub fn start() -> Option<Self> {
        let mut device = Device::new().ok()?;
        let mut target = device.bitmap_target(1, 1, 1.).ok()?;
        let mut context = target.render_context();
        let text = context.text().clone();
        context.finish().ok()?;
        drop(context);
        drop(target);
        let fonts = pangocairo::FontMap::default();
        Some(Self {
            device,
            text,
            probe: pango::Layout::new(&fonts.create_context()),
        })
    }

    /// `None` when the fonts lack one of the letters.
    pub fn lay_out(&mut self, text: String, bold: bool) -> Option<Layout> {
        self.probe.set_text(&text);
        if self.probe.unknown_glyphs_count() > 0 {
            return None;
        }
        let weight = if bold {
            FontWeight::BOLD
        } else {
            FontWeight::REGULAR
        };
        let last = text.len();
        let layout = self
            .text
            .new_text_layout(text)
            .font(FontFamily::SYSTEM_UI, f64::from(LAID_OUT))
            .default_attribute(TextAttribute::Weight(weight))
            .text_color(Color::WHITE)
            .build()
            .ok()?;
        Some(Layout {
            width: layout.trailing_whitespace_width() as f32,
            end: layout.hit_test_text_position(last).point.x as f32,
            text: layout,
        })
    }

    pub fn paint(&mut self, layout: &Layout, pixels: f32) -> Option<Painted> {
        let layout = &layout.text;
        let scale = f64::from(pixels / LAID_OUT);
        // Letters can reach outside the box that they are measured by.
        let room = (f64::from(pixels) / 4.).ceil() + 1.;
        let line = layout.line_metric(0)?.baseline;
        let baseline = (line * scale).round();
        let width = (layout.trailing_whitespace_width() * scale + 2. * room).ceil();
        let height = (layout.size().height * scale + 2. * room).ceil();
        if width > 8192. || height > 8192. {
            return None;
        }
        let [w, h] = [width, height].map(|side| side as usize);
        let mut target = self.device.bitmap_target(w, h, scale).ok()?;
        let mut context = target.render_context();
        let top = (room + baseline) / scale - line;
        context.draw_text(layout, (room / scale, top));
        context.finish().ok()?;
        drop(context);
        let mut bytes = vec![0; w * h * 4];
        target
            .copy_raw_pixels(ImageFormat::RgbaPremul, &mut bytes)
            .ok()?;
        whiten(&mut bytes);
        Some(Painted {
            size: (w as u16, h as u16),
            bytes,
            start: vec2(room as f32, (room + baseline) as f32),
        })
    }
}

#[cfg(test)]
impl Layout {
    pub fn line_count(&self) -> usize {
        self.text.line_count()
    }
}
