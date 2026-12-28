//! The library's search field: its text, caret, editing keys and look.

use super::gallery::text_size;
use super::*;
use crate::art::text_width;
use crate::screen_reader::scene;
use crate::{plate, words};

/// Seconds a key is held before it repeats, and between repeats.
const REPEAT_DELAY: f64 = 0.45;
const REPEAT_EVERY: f64 = 0.04;
/// Space between the edge of the field and its text.
const PAD: f32 = 10.;

/// Where the caret stands and when it last moved.
#[derive(Default)]
pub(super) struct Caret {
    at: usize,
    moved: f64,
    held: Option<(KeyCode, f64)>,
}

impl Caret {
    /// Whether an editing key was pressed, or has been held long enough to repeat.
    fn typed(&mut self, key: KeyCode, now: f64) -> bool {
        self.repeats(key, is_key_pressed(key), is_key_down(key), now)
    }

    fn repeats(&mut self, key: KeyCode, pressed: bool, down: bool, now: f64) -> bool {
        if pressed {
            self.held = Some((key, now + REPEAT_DELAY));
            return true;
        }
        match self.held {
            Some((held, next)) if held == key => {
                if !down {
                    self.held = None;
                } else if now >= next {
                    self.held = Some((key, now + REPEAT_EVERY));
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    /// Lit just after it moved, then blinking.
    fn lit(&self, now: f64) -> bool {
        (((now - self.moved).max(0.) * 2.) as u64).is_multiple_of(2)
    }
}

/// The part of `text` a field `width` wide shows: it starts late enough for the
/// caret to be inside, and ends at the last character that fits.
fn visible(text: &str, caret: usize, width: f32, measure: impl Fn(&str) -> f32) -> (usize, usize) {
    let cuts = || text.char_indices().map(|(i, _)| i).chain([text.len()]);
    let start = cuts()
        .find(|&i| i >= caret || measure(&text[i..caret]) <= width)
        .unwrap_or(0);
    let end = cuts()
        .filter(|&i| i >= caret && measure(&text[start..i]) <= width)
        .last()
        .unwrap_or(caret);
    (start, end)
}

impl Catalog {
    /// The caret as a position in the text, whatever last changed the text.
    fn caret(&self) -> usize {
        let mut at = self.caret.at.min(self.query.len());
        while !self.query.is_char_boundary(at) {
            at -= 1;
        }
        at
    }

    pub(super) fn focus_search(&mut self, now: f64) {
        self.focus = Focus::Search;
        self.caret.moved = now;
        self.armed = false;
        self.surprise = None;
    }

    /// Put the caret at the character boundary nearest to a click at `x`.
    pub(super) fn place_caret(&mut self, field: Rect, x: f32) {
        let size = text_size(self.layout);
        self.place_caret_by(field, x, |t| text_width(t, size));
    }

    fn place_caret_by(&mut self, field: Rect, x: f32, measure: impl Fn(&str) -> f32) {
        let (start, end) = visible(&self.query, self.caret(), field.w - 2. * PAD, &measure);
        let shown = &self.query[start..end];
        let distance = |i: usize| (field.x + PAD + measure(&shown[..i]) - x).abs();
        self.caret.at = start
            + shown
                .char_indices()
                .map(|(i, _)| i)
                .chain([shown.len()])
                .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
                .unwrap_or(0);
    }

    /// One frame of typing in the field. Returns whether it used the keys.
    pub(super) fn search_input(&mut self, typed: &[u8]) -> bool {
        if self.focus != Focus::Search {
            return false;
        }
        use KeyCode::*;
        let now = crate::ui_time::seconds();
        let mut used = false;
        for key in [Backspace, Delete, Left, Right, Home, End] {
            if self.caret.typed(key, now) {
                used |= self.edit_key(key);
            }
        }
        used |= self.edit_search(typed);
        if used {
            self.caret.moved = now;
        }
        used
    }

    /// Apply an editing key. A key with nothing to do is left to the gallery, so
    /// Right after the last character still steps to the next game.
    fn edit_key(&mut self, key: KeyCode) -> bool {
        let at = self.caret();
        let before = self.query[..at].char_indices().next_back().map(|(i, _)| i);
        let after = self.query[at..].chars().next().map(|c| at + c.len_utf8());
        let target = match key {
            KeyCode::Backspace | KeyCode::Left => before,
            KeyCode::Delete => after.map(|_| at),
            KeyCode::Right => after,
            KeyCode::Home => (at > 0).then_some(0),
            KeyCode::End => (at < self.query.len()).then_some(self.query.len()),
            _ => None,
        };
        let Some(target) = target else {
            return false;
        };
        self.caret.at = target;
        if matches!(key, KeyCode::Backspace | KeyCode::Delete) {
            self.query.remove(target);
            self.rebuild();
        }
        true
    }

    /// Insert typed characters at the caret.
    fn edit_search(&mut self, typed: &[u8]) -> bool {
        if self.focus != Focus::Search {
            return false;
        }
        let limit = MAX_QUERY.saturating_sub(self.query.len()).min(typed.len());
        if limit == 0 {
            return false;
        }
        let at = self.caret();
        let text: String = typed[..limit].iter().copied().map(char::from).collect();
        self.query.insert_str(at, &text);
        self.caret.at = at + limit;
        self.rebuild();
        true
    }

    /// The field: a framed box with a hint while empty and a caret while focused.
    pub(super) fn draw_search(&self, field: Rect, hint: &str) {
        let p = palette();
        let focused = self.focus == Focus::Search;
        let size = text_size(self.layout);
        scene::named(field, focused, || format!("Search: {}", self.query));
        plate(field, 5., rgb(p.bar));
        let (line, ink) = if focused {
            (2., p.accent)
        } else {
            (1., p.border)
        };
        draw_rectangle_lines(field.x, field.y, field.w, field.h, line, rgb(ink));
        let (x, y) = (field.x + PAD, field.center().y + size / 3.);
        let caret = self.caret();
        let (start, end) = visible(&self.query, caret, field.w - 2. * PAD, |t| {
            text_width(t, size)
        });
        if self.query.is_empty() {
            // Leave room for the caret in front of the hint.
            words(hint, x + 4., y, size, rgb(p.muted));
        } else {
            words(&self.query[start..end], x, y, size, rgb(p.ink));
        }
        if focused && self.caret.lit(crate::ui_time::seconds()) {
            let x = x + text_width(&self.query[start..caret], size);
            draw_line(x, y - size, x, y + size / 4., 2., rgb(p.ink));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(text: &str) -> Catalog {
        let mut catalog = Catalog::new(SpecGame::DRAW_ONE);
        assert!(catalog.edit_search(text.as_bytes()));
        catalog
    }

    fn width(text: &str) -> f32 {
        text.len() as f32 * 10.
    }

    #[test]
    fn question_mark_is_literal_search_text_in_both_pickers() {
        for mut catalog in [
            Catalog::new(SpecGame::DRAW_ONE),
            Catalog::opening(SpecGame::DRAW_ONE),
        ] {
            let typed: Vec<_> = "spider?".chars().filter_map(search_byte).collect();
            catalog.focus = Focus::Gallery;
            assert!(!catalog.edit_search(&typed));
            assert!(catalog.query.is_empty());
            catalog.focus = Focus::Search;
            assert!(catalog.edit_search(&typed));
            assert_eq!(catalog.query, "spider?");
            assert!(catalog.matches.is_empty());
            assert!(catalog.edit_key(KeyCode::Backspace));
            assert_eq!(catalog.query, "spider");
            assert!(!catalog.matches.is_empty());
            assert_eq!(search_byte('/'), None);
        }
    }

    #[test]
    fn keys_edit_the_text_at_the_caret() {
        let mut catalog = typed("spder");
        for _ in 0..3 {
            assert!(catalog.edit_key(KeyCode::Left));
        }
        assert!(catalog.edit_search(b"i"));
        assert_eq!((catalog.query.as_str(), catalog.caret()), ("spider", 3));
        assert!(catalog.edit_key(KeyCode::Delete));
        assert_eq!((catalog.query.as_str(), catalog.caret()), ("spier", 3));
        assert!(catalog.edit_key(KeyCode::Home));
        assert!(!catalog.edit_key(KeyCode::Backspace));
        assert!(!catalog.edit_key(KeyCode::Left));
        assert!(catalog.edit_key(KeyCode::End));
        assert!(!catalog.edit_key(KeyCode::Right), "left to the gallery");
        assert!(!catalog.edit_key(KeyCode::Delete));
        assert_eq!(catalog.query, "spier");
    }

    #[test]
    fn typing_stops_at_the_longest_query() {
        let mut catalog = typed(&"a".repeat(MAX_QUERY + 5));
        assert_eq!(catalog.query.len(), MAX_QUERY);
        assert!(!catalog.edit_search(b"b"));
    }

    #[test]
    fn a_click_puts_the_caret_between_the_nearest_characters() {
        let mut catalog = typed("spider");
        let field = Rect::new(100., 0., 200., 30.);
        for (x, at) in [(90., 0), (114., 0), (116., 1), (141., 3), (290., 6)] {
            catalog.place_caret_by(field, x, width);
            assert_eq!(catalog.caret(), at, "click at {x}");
        }
    }

    #[test]
    fn a_long_text_scrolls_to_keep_the_caret_in_view() {
        let text = "abcdefghij";
        assert_eq!(visible(text, 10, 50., width), (5, 10));
        assert_eq!(visible(text, 0, 50., width), (0, 5));
        assert_eq!(visible(text, 7, 50., width), (2, 7));
        assert_eq!(visible("", 0, 50., width), (0, 0));
    }

    #[test]
    fn a_held_key_repeats_after_a_pause_until_released() {
        let mut caret = Caret::default();
        let key = KeyCode::Backspace;
        assert!(caret.repeats(key, true, true, 1.));
        assert!(!caret.repeats(key, false, true, 1.2));
        assert!(caret.repeats(key, false, true, 1.5));
        assert!(!caret.repeats(key, false, true, 1.51));
        assert!(!caret.repeats(KeyCode::Left, false, true, 9.));
        assert!(!caret.repeats(key, false, false, 9.));
        assert!(!caret.repeats(key, false, true, 9.));
    }

    #[test]
    fn the_caret_is_lit_after_moving_and_then_blinks() {
        let caret = Caret {
            moved: 10.,
            ..Caret::default()
        };
        assert!(caret.lit(10.1));
        assert!(!caret.lit(10.6));
        assert!(caret.lit(11.1));
    }
}
