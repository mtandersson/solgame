//! Text drawn by the text engine and with the font of the system (#1034). It
//! draws a whole line into a picture, which is then drawn like a card.
use macroquad::prelude::*;
use std::{cell::RefCell, collections::HashMap, mem::ManuallyDrop};

#[cfg_attr(target_arch = "wasm32", path = "letters/browser.rs")]
#[cfg_attr(not(target_arch = "wasm32"), path = "letters/system.rs")]
mod engine;
use engine::{Engine, Layout, LAID_OUT};
use solgame_app::platform::Instant;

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

/// What an engine painted: white, and as opaque as the text covers.
struct Painted {
    size: (u16, u16),
    bytes: Vec<u8>,
    /// Where in it the text begins on its baseline.
    start: Vec2,
}

struct Line {
    /// `None` when it is left to the bundled font.
    layout: Option<Layout>,
    pictures: Vec<Picture>,
    used: f64,
}

struct Lines {
    engine: Engine,
    /// It could not paint, so the bundled font is used from then on.
    broken: bool,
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
    static LINES: RefCell<ManuallyDrop<Option<Lines>>> =
        RefCell::new(ManuallyDrop::new(Lines::start()));
}

fn with<R>(f: impl FnOnce(&mut Lines) -> Option<R>) -> Option<R> {
    LINES.with(|lines| {
        let mut lines = lines.borrow_mut();
        let lines = lines.as_mut()?;
        lines.now = lines.started.elapsed().as_secs_f64();
        lines.tidy();
        f(lines)
    })
}

/// How wide the text is, or `None` without a working engine.
pub fn width(text: &str, size: f32, bold: bool) -> Option<f32> {
    with(|lines| Some(lines.line(text, bold)?.0.width * size / LAID_OUT))
}

/// Where the caret after the last character stands, from the start of the text.
pub fn end(text: &str, size: f32) -> Option<f32> {
    with(|lines| Some(lines.line(text, false)?.0.end * size / LAID_OUT))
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
    let drawn = with(|lines| {
        let picture = lines.picture(text, pixels, bold)?;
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

impl Lines {
    fn start() -> Option<Self> {
        let mut lines = Self {
            engine: Engine::start()?,
            broken: false,
            lines: Default::default(),
            started: Instant::now(),
            now: 0.,
            tidied: 0.,
        };
        // Some systems have no font at all.
        lines.line("Name", false)?;
        Some(lines)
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

    fn line(&mut self, text: &str, bold: bool) -> Option<(&Layout, &mut Vec<Picture>)> {
        if self.broken {
            return None;
        }
        let lines = &mut self.lines[usize::from(bold)];
        if !lines.contains_key(text) {
            let line = Line {
                layout: self.engine.lay_out(plain(text), bold),
                pictures: Vec::new(),
                used: self.now,
            };
            lines.insert(text.to_owned(), line);
        }
        let line = lines.get_mut(text)?;
        line.used = self.now;
        Some((line.layout.as_ref()?, &mut line.pictures))
    }

    fn picture(&mut self, text: &str, pixels: f32, bold: bool) -> Option<&Picture> {
        // Sizes this close look the same.
        let pixels = (pixels * 8.).round() / 8.;
        let now = self.now;
        let (layout, pictures) = self.line(text, bold)?;
        let found = pictures.iter().position(|p| p.pixels == pixels);
        let index = match found {
            Some(index) => index,
            None => {
                if layout.width * pixels / LAID_OUT > 8000. {
                    return None;
                }
                let layout = layout.clone();
                let painted = self.engine.paint(&layout, pixels);
                self.broken = painted.is_none();
                let painted = painted?;
                crate::render_gl::prepare_upload();
                let (width, height) = painted.size;
                let texture = Texture2D::from_rgba8(width, height, &painted.bytes);
                texture.set_filter(FilterMode::Linear);
                let pictures = self.line(text, bold)?.1;
                pictures.retain(|picture| now - picture.used < RESIZED);
                pictures.push(Picture {
                    pixels,
                    texture,
                    start: painted.start,
                    used: now,
                });
                pictures.len() - 1
            }
        };
        let picture = &mut self.line(text, bold)?.1[index];
        picture.used = now;
        Some(picture)
    }
}

/// The text without characters that would start a new line or cannot be seen, and
/// with signs that some systems would otherwise show as emoji kept as letters.
fn plain(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut letters = text.chars().peekable();
    while let Some(c) = letters.next() {
        match c {
            '\u{2028}' | '\u{2029}' => plain.push(' '),
            c if c.is_control() => plain.push(' '),
            '◀' | '▶' | '↔' | '↕' | '↖'..='↙' | '♠' | '♣' | '♥' | '♦' => {
                plain.push(c);
                // The player may have asked for the emoji.
                if letters.peek() != Some(&'\u{fe0f}') {
                    plain.push('\u{fe0e}');
                }
            }
            c => plain.push(c),
        }
    }
    plain
}

/// Make a picture of white text white all over, as opaque as the text covers.
fn whiten(premultiplied: &mut [u8]) {
    // The channels tell how much of a pixel the text covers. They differ where the
    // system smooths for the stripes of a flat screen, which only works on a known
    // background. Emoji have colours of their own and become shades of the text's
    // colour, at least half as strong.
    let (pixels, _) = premultiplied.as_chunks_mut::<4>();
    for pixel in pixels {
        let light = pixel[..3].iter().map(|&c| u16::from(c)).sum::<u16>() / 3;
        let covered = (light.max(u16::from(pixel[3])) + light) / 2;
        pixel.copy_from_slice(&[255, 255, 255, covered as u8]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only Linux is tested on, and there a computer without fonts must not pass
    /// for one where the text is right.
    fn lines() -> Option<Lines> {
        let lines = Lines::start();
        assert!(
            lines.is_some() || !cfg!(target_os = "linux"),
            "install a font to run these tests"
        );
        lines
    }

    #[test]
    fn a_line_is_drawn_as_wide_as_it_is_measured() {
        let Some(mut lines) = lines() else { return };
        for text in ["Klondike · Draw 1", "日本語", "العربية"] {
            let Some((layout, _)) = lines.line(text, false) else {
                continue; // No such letters here.
            };
            let layout = layout.clone();
            let width = layout.width;
            assert!(width > LAID_OUT);
            for pixels in [11., 16.5, 48.] {
                let Painted { size, bytes, start } = lines.engine.paint(&layout, pixels).unwrap();
                let inked = |x: usize| {
                    let mut column = bytes[x * 4 + 3..].iter().step_by(usize::from(size.0) * 4);
                    column.any(|&alpha| alpha > 40)
                };
                let columns: Vec<_> = (0..usize::from(size.0)).filter(|&x| inked(x)).collect();
                let left = columns[0] as f32;
                let right = *columns.last().unwrap() as f32 + 1.;
                let end = start.x + width * pixels / LAID_OUT;
                let slack = pixels * 0.3 + 1.;
                assert!((left - start.x).abs() < slack, "{text} at {pixels}");
                assert!((right - end).abs() < slack, "{text} at {pixels}");
            }
        }
    }

    #[test]
    fn the_caret_stands_where_the_text_ends() {
        let Some(mut lines) = lines() else { return };
        let (layout, _) = lines.line("Name ", false).unwrap();
        assert!((layout.end - layout.width).abs() < 1.);
        #[cfg(target_os = "linux")]
        if let Some((layout, _)) = lines.line("العربية", false) {
            assert!(layout.end.abs() < 1.);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_text_with_letters_that_no_font_has_is_left_to_the_bundled_font() {
        let Some(mut lines) = lines() else { return };
        assert!(lines.line("Name \u{10ffff}", false).is_none());
        assert!(lines.line("Name", false).is_some());
    }

    #[test]
    fn a_line_break_does_not_start_a_new_line() {
        let Some(mut lines) = lines() else { return };
        let (layout, _) = lines.line("a\nb\r\u{85}c\u{2028}d", false).unwrap();
        assert_eq!(layout.line_count(), 1);
    }

    #[test]
    fn arrows_and_suits_are_letters_and_not_emoji() {
        assert_eq!(plain("Next ▶"), "Next ▶\u{fe0e}");
        assert_eq!(plain("♥\u{fe0f}\n"), "♥\u{fe0f} ");
    }

    #[test]
    fn an_engine_that_cannot_paint_leaves_all_text_to_the_bundled_font() {
        if let Some(mut lines) = lines() {
            lines.broken = true;
            assert!(lines.line("Name", false).is_none());
        }
    }

    #[test]
    fn lines_not_used_lately_are_forgotten() {
        let Some(mut lines) = lines() else { return };
        lines.line("old", false).unwrap();
        lines.now = IDLE - 0.5;
        lines.line("new", false).unwrap();
        lines.tidy();
        assert!(lines.lines[0].contains_key("old"), "not yet");
        lines.now = IDLE + 0.6;
        lines.tidy();
        assert!(!lines.lines[0].contains_key("old"));
        assert!(lines.lines[0].contains_key("new"));
    }
}
