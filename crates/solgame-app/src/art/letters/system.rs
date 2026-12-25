//! The text engine of the desktop: Pango and Cairo on Linux, DirectWrite and
//! Direct2D on Windows, Core Text and Core Graphics on macOS.
use super::{whiten, Painted};
use macroquad::prelude::vec2;
use piet_common::{
    Color, Device, FontFamily, FontWeight, ImageFormat, PietText, PietTextLayout, RenderContext,
    Text, TextAttribute, TextLayout, TextLayoutBuilder,
};

/// Text is laid out once at this size and scaled, so it is as wide as it was
/// measured at every size. Some fonts look different at large sizes, so this is
/// near those the game uses, except on Linux since Pango rounds.
pub const LAID_OUT: f32 = if cfg!(target_os = "linux") { 100. } else { 16. };

pub struct Engine {
    device: Device,
    text: PietText,
    /// Tells whether the fonts of the system have every letter in a text.
    #[cfg(target_os = "linux")]
    probe: pangocairo::pango::Layout,
}

/// `None` also when it panics, as the Windows part of the library does without a
/// working Direct3D or when the graphics driver starts again.
fn attempt<R>(f: impl FnOnce() -> Option<R>) -> Option<R> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()?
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
        let mut device = attempt(|| Device::new().ok())?;
        let text = attempt(|| {
            let mut target = device.bitmap_target(1, 1, 1.).ok()?;
            let mut context = target.render_context();
            let text = context.text().clone();
            context.finish().ok()?;
            Some(text)
        })?;
        #[cfg(target_os = "linux")]
        let probe = {
            use pangocairo::pango::{prelude::FontMapExt, Layout};
            Layout::new(&pangocairo::FontMap::default().create_context())
        };
        Some(Self {
            device,
            text,
            #[cfg(target_os = "linux")]
            probe,
        })
    }

    /// `None` when the fonts lack one of the letters. Only Linux can tell; the
    /// others come with fonts for nearly all of them.
    pub fn lay_out(&mut self, text: String, bold: bool) -> Option<Layout> {
        attempt(|| self.lay_out_once(text, bold))
    }

    fn lay_out_once(&mut self, text: String, bold: bool) -> Option<Layout> {
        #[cfg(target_os = "linux")]
        {
            self.probe.set_text(&text);
            if self.probe.unknown_glyphs_count() > 0 {
                return None;
            }
        }
        let weight = if bold {
            FontWeight::BOLD
        } else {
            FontWeight::REGULAR
        };
        let last = text.len();
        let mut build = |most: f64| {
            let layout = self
                .text
                .new_text_layout(text.clone())
                .max_width(most)
                .font(FontFamily::SYSTEM_UI, f64::from(LAID_OUT))
                .default_attribute(TextAttribute::Weight(weight))
                .text_color(Color::WHITE)
                .build()
                .ok()?;
            // Without a font there may be no line, and asking about it would panic.
            layout.line_metric(0)?;
            let end = layout.hit_test_text_position(last).point.x;
            Some((layout, end))
        };
        let (mut layout, mut end) = build(f64::INFINITY)?;
        // Windows puts text that runs from right to left at the far right end.
        let width = layout.trailing_whitespace_width().ceil() + 1.;
        if layout.image_bounds().x0 > width {
            (layout, end) = build(width)?;
        }
        Some(Layout {
            width: layout.trailing_whitespace_width() as f32,
            end: end as f32,
            text: layout,
        })
    }

    pub fn paint(&mut self, layout: &Layout, pixels: f32) -> Option<Painted> {
        attempt(|| self.paint_once(layout, pixels))
    }

    fn paint_once(&mut self, layout: &Layout, pixels: f32) -> Option<Painted> {
        let layout = &layout.text;
        let scale = f64::from(pixels / LAID_OUT);
        // Letters can reach outside the box that they are measured by.
        let room = (f64::from(pixels) / 4.).ceil() + 1.;
        let line = layout.line_metric(0)?.baseline;
        let baseline = (line * scale).round();
        let width = (layout.trailing_whitespace_width() * scale + 2. * room).ceil();
        let height = (layout.size().height * scale + 2. * room).ceil();
        let [w, h] = [width, height].map(|side| side as usize);
        let mut target = self.device.bitmap_target(w, h, scale).ok()?;
        let mut context = target.render_context();
        let top = (room + baseline) / scale - line;
        // Windows may hand out memory with something left in it.
        context.clear(None, Color::TRANSPARENT);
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
