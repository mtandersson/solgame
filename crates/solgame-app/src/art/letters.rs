//! Text drawn by the text engine and with the font of the system (#1034). It
//! draws a whole line into a picture, which is then drawn like a card.
use macroquad::prelude::*;
use pangocairo::pango::{self, prelude::FontMapExt};
use piet_common::{
    Device, FontFamily, FontWeight, ImageFormat, PietText, PietTextLayout, RenderContext, Text,
    TextAttribute, TextLayout, TextLayoutBuilder,
};
use std::{cell::RefCell, collections::HashMap, mem::ManuallyDrop, time::Instant};

/// Text is laid out once at this size and scaled, so it is as wide as it was
/// measured at every size, whatever the engine rounds.
const LAID_OUT: f32 = 100.;
/// Seconds a line and its pictures are kept without being used.
const IDLE: f64 = 3.;
/// The same for a picture when its line is needed at another size, so that few
/// pile up while the window changes size.
const RESIZED: f64 = 0.25;

struct Picture {
    pixels: f32,
    texture: Texture2D,
    /// From its top left corner to where the text begins on its baseline.
    start: Vec2,
    used: f64,
}

struct Line {
    layout: PietTextLayout,
    width: f32,
    /// The fonts lack one of its letters, so it is left to the bundled font.
    lacking: bool,
    /// Where the caret after the last character stands.
    end: f32,
    pictures: Vec<Picture>,
    used: f64,
}

struct Engine {
    device: Device,
    text: PietText,
    /// Tells whether the fonts of the system have every letter in a text.
    probe: pango::Layout,
    /// Regular and bold.
    lines: [HashMap<String, Line>; 2],
    started: Instant,
    /// Seconds since then, at the current call. Never goes back.
    now: f64,
    /// When what is no longer used was last forgotten.
    tidied: f64,
}

thread_local! {
    // Never dropped, for the same reason as the fonts.
    static ENGINE: RefCell<ManuallyDrop<Option<Engine>>> =
        RefCell::new(ManuallyDrop::new(Engine::start()));
}

fn with<R>(f: impl FnOnce(&mut Engine) -> Option<R>) -> Option<R> {
    ENGINE.with(|engine| {
        let mut engine = engine.borrow_mut();
        let engine = engine.as_mut()?;
        engine.now = engine.started.elapsed().as_secs_f64();
        engine.tidy();
        f(engine)
    })
}

/// How wide the text is, or `None` without a working engine.
pub fn width(text: &str, size: f32, bold: bool) -> Option<f32> {
    with(|engine| Some(engine.line(text, bold)?.width * size / LAID_OUT))
}

/// Where the caret after the last character stands, from the start of the text.
pub fn end(text: &str, size: f32) -> Option<f32> {
    with(|engine| Some(engine.line(text, false)?.end * size / LAID_OUT))
}

/// Draw the text with its baseline at `at`. `false` when it could not be drawn.
pub fn draw(text: &str, at: Vec2, size: f32, color: Color, bold: bool) -> bool {
    let Some(view) = crate::render_gl::view() else {
        return false;
    };
    let pixels = size * view.scale;
    if text.trim().is_empty() || pixels < 1. {
        return true;
    }
    let drawn = with(|engine| {
        let picture = engine.picture(text, pixels, bold)?;
        let corner = view.on_a_pixel(at) - picture.start / view.scale;
        let params = DrawTextureParams {
            dest_size: Some(picture.texture.size() / view.scale),
            ..Default::default()
        };
        draw_texture_ex(&picture.texture, corner.x, corner.y, color, params);
        Some(())
    });
    drawn.is_some()
}

impl Engine {
    fn start() -> Option<Self> {
        let mut device = Device::new().ok()?;
        let mut target = device.bitmap_target(1, 1, 1.).ok()?;
        let mut context = target.render_context();
        let text = context.text().clone();
        context.finish().ok()?;
        drop(context);
        drop(target);
        let lines = Default::default();
        let fonts = pangocairo::FontMap::default();
        let mut engine = Self {
            device,
            text,
            probe: pango::Layout::new(&fonts.create_context()),
            lines,
            started: Instant::now(),
            now: 0.,
            tidied: 0.,
        };
        // Some systems have no font at all.
        engine.line("Name", false)?;
        Some(engine)
    }

    /// Only between calls, so that nothing found in a call goes away in it.
    fn tidy(&mut self) {
        let now = self.now;
        if now - self.tidied < 1. {
            return;
        }
        self.tidied = now;
        for lines in &mut self.lines {
            lines.retain(|_, line| now - line.used < IDLE);
            for line in lines.values_mut() {
                line.pictures.retain(|picture| now - picture.used < IDLE);
            }
        }
    }

    fn line(&mut self, text: &str, bold: bool) -> Option<&mut Line> {
        let now = self.now;
        let lines = &mut self.lines[usize::from(bold)];
        if !lines.contains_key(text) {
            let weight = if bold {
                FontWeight::BOLD
            } else {
                FontWeight::REGULAR
            };
            let shown = text.replace(unseen, " ");
            self.probe.set_text(&shown);
            let layout = self
                .text
                .new_text_layout(shown)
                .font(FontFamily::SYSTEM_UI, f64::from(LAID_OUT))
                .default_attribute(TextAttribute::Weight(weight))
                .text_color(piet_common::Color::WHITE)
                .build()
                .ok()?;
            let width = layout.trailing_whitespace_width() as f32;
            let last = layout.text().len();
            let line = Line {
                width,
                lacking: self.probe.unknown_glyphs_count() > 0,
                end: layout.hit_test_text_position(last).point.x as f32,
                layout,
                pictures: Vec::new(),
                used: now,
            };
            lines.insert(text.to_owned(), line);
        }
        let line = lines.get_mut(text)?;
        line.used = now;
        (!line.lacking).then_some(line)
    }

    fn picture(&mut self, text: &str, pixels: f32, bold: bool) -> Option<&Picture> {
        // Sizes this close look the same.
        let pixels = (pixels * 8.).round() / 8.;
        let line = self.line(text, bold)?;
        let now = line.used;
        let found = line.pictures.iter().position(|p| p.pixels == pixels);
        let index = match found {
            Some(index) => index,
            None => {
                let layout = line.layout.clone();
                let (size, bytes, start) = paint(&mut self.device, &layout, pixels)?;
                crate::render_gl::prepare_upload();
                let texture = Texture2D::from_rgba8(size.0, size.1, &bytes);
                texture.set_filter(FilterMode::Linear);
                let line = self.line(text, bold)?;
                line.pictures.retain(|picture| now - picture.used < RESIZED);
                line.pictures.push(Picture {
                    pixels,
                    texture,
                    start,
                    used: now,
                });
                line.pictures.len() - 1
            }
        };
        let picture = &mut self.line(text, bold)?.pictures[index];
        picture.used = now;
        Some(picture)
    }
}

/// Characters without a picture, some of which would start a new line.
fn unseen(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')
}

/// The size, the pixels, and where in them the text starts on its baseline.
fn paint(
    device: &mut Device,
    layout: &PietTextLayout,
    pixels: f32,
) -> Option<((u16, u16), Vec<u8>, Vec2)> {
    let scale = f64::from(pixels / LAID_OUT);
    // Letters can reach outside the box that they are measured by.
    let room = (f64::from(pixels) / 4.).ceil() + 1.;
    let baseline = (layout.line_metric(0)?.baseline * scale).round();
    let width = (layout.trailing_whitespace_width() * scale + 2. * room).ceil();
    let height = (layout.size().height * scale + 2. * room).ceil();
    if width > 8192. || height > 8192. {
        return None;
    }
    let (width, height) = (width as u16, height as u16);
    let [w, h] = [width, height].map(usize::from);
    let mut target = device.bitmap_target(w, h, scale).ok()?;
    let mut context = target.render_context();
    let top = (room + baseline) / scale - layout.line_metric(0)?.baseline;
    context.draw_text(layout, (room / scale, top));
    context.finish().ok()?;
    drop(context);
    let mut bytes = vec![0; w * h * 4];
    target
        .copy_raw_pixels(ImageFormat::RgbaPremul, &mut bytes)
        .ok()?;
    // The text is white, so its channels tell how much of a pixel it covers. They
    // differ where the system smooths for the stripes of a flat screen, which
    // only works on a known background. Emoji have colours of their own and
    // become shades of the text's colour, at least half as strong.
    for pixel in bytes.chunks_exact_mut(4) {
        let light = pixel[..3].iter().map(|&c| u16::from(c)).sum::<u16>() / 3;
        let covered = (light.max(u16::from(pixel[3])) + light) / 2;
        pixel.copy_from_slice(&[255, 255, 255, covered as u8]);
    }
    let start = vec2(room as f32, (room + baseline) as f32);
    Some(((width, height), bytes, start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_drawn_as_wide_as_it_is_measured() {
        let Some(mut engine) = Engine::start() else {
            return; // No fonts here.
        };
        for text in ["Klondike · Draw 1", "日本語", "العربية"] {
            let Some(line) = engine.line(text, false) else {
                continue; // No such letters here.
            };
            let (width, layout) = (line.width, line.layout.clone());
            assert!(width > LAID_OUT);
            for pixels in [11., 16.5, 48.] {
                let (size, bytes, start) = paint(&mut engine.device, &layout, pixels).unwrap();
                let inked = |x: usize| {
                    let mut column = bytes[x * 4 + 3..].iter().step_by(usize::from(size.0) * 4);
                    column.any(|&alpha| alpha > 40)
                };
                let columns: Vec<_> = (0..usize::from(size.0)).filter(|&x| inked(x)).collect();
                let left = columns[0] as f32;
                let right = *columns.last().unwrap() as f32 + 1.;
                let end = start.x + width * pixels / LAID_OUT;
                let slack = pixels * 0.2 + 1.;
                assert!((left - start.x).abs() < slack, "{text} at {pixels}");
                assert!((right - end).abs() < slack, "{text} at {pixels}");
            }
        }
    }

    #[test]
    fn the_caret_stands_where_the_text_ends() {
        let Some(mut engine) = Engine::start() else {
            return; // No fonts here.
        };
        let line = engine.line("Name ", false).unwrap();
        assert!((line.end - line.width).abs() < 1.);
        if let Some(line) = engine.line("العربية", false) {
            assert!(line.end.abs() < 1.);
        }
    }

    #[test]
    fn a_text_with_letters_that_no_font_has_is_left_to_the_bundled_font() {
        let Some(mut engine) = Engine::start() else {
            return; // No fonts here.
        };
        assert!(engine.line("Name \u{10ffff}", false).is_none());
        assert!(engine.line("Name", false).is_some());
    }

    #[test]
    fn a_line_break_does_not_start_a_new_line() {
        let Some(mut engine) = Engine::start() else {
            return; // No fonts here.
        };
        let line = engine.line("a\nb\r\u{85}c\u{2028}d", false).unwrap();
        assert_eq!(line.layout.line_count(), 1);
    }

    #[test]
    fn lines_not_used_lately_are_forgotten() {
        let Some(mut engine) = Engine::start() else {
            return; // No fonts here.
        };
        engine.line("old", false).unwrap();
        engine.now = IDLE - 0.5;
        engine.line("new", false).unwrap();
        engine.tidy();
        assert!(engine.lines[0].contains_key("old"), "not yet");
        engine.now = IDLE + 0.6;
        engine.tidy();
        assert!(!engine.lines[0].contains_key("old"));
        assert!(engine.lines[0].contains_key("new"));
    }
}
