//! Shared rules document used in the current game's Help and catalog preview.

use crate::art::{plate, rgb, text_width, words};
use crate::palette::palette;
use macroquad::prelude::{is_key_pressed, mouse_wheel, KeyCode, Rect};
use solgame_core::engine::registry::RuleText;

const SIZE: f32 = 18.;
const ROW: f32 = 24.;

#[derive(Default)]
pub struct RulesScroll {
    start: usize,
}

#[derive(Clone, Copy)]
enum ScrollBy {
    Lines(isize),
    Page(isize),
    Start,
    End,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    Heading,
    Body,
    Move,
}

struct Line {
    style: Style,
    text: String,
}

fn document(rule: RuleText, width: f32, measure: impl Fn(&str) -> f32) -> Vec<Line> {
    let sections = [
        (
            "Objective",
            std::slice::from_ref(&rule.objective),
            Style::Body,
        ),
        ("Layout", std::slice::from_ref(&rule.layout), Style::Body),
        ("Moves", rule.moves, Style::Move),
        ("Stock", std::slice::from_ref(&rule.stock), Style::Body),
        ("Tip", std::slice::from_ref(&rule.tip), Style::Body),
    ];
    let mut output = Vec::new();
    for (heading, paragraphs, style) in sections {
        output.push(Line {
            style: Style::Heading,
            text: heading.to_owned(),
        });
        let allowance = if style == Style::Move { 18. } else { 0. };
        for text in paragraphs {
            let mut line = String::new();
            for word in text.split_whitespace() {
                let candidate = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if !line.is_empty() && measure(&candidate) > width - allowance {
                    output.push(Line {
                        style,
                        text: std::mem::take(&mut line),
                    });
                    line.push_str(word);
                } else {
                    line = candidate;
                }
            }
            if !line.is_empty() {
                output.push(Line { style, text: line });
            }
        }
    }
    output
}

fn capacity(rect: Rect) -> usize {
    (rect.h / ROW).floor() as usize
}

impl RulesScroll {
    fn shift(&mut self, by: ScrollBy, total: usize, visible: usize) {
        let limit = total.saturating_sub(visible);
        self.start = match by {
            ScrollBy::Lines(n) => self.start.saturating_add_signed(n),
            ScrollBy::Page(n) => self
                .start
                .saturating_add_signed(n * visible.max(1) as isize),
            ScrollBy::Start => 0,
            ScrollBy::End => limit,
        }
        .min(limit);
    }

    pub fn input(&mut self, rule: RuleText, rect: Rect) {
        use KeyCode::*;
        let wheel = mouse_wheel().1;
        let action = if is_key_pressed(Home) {
            Some(ScrollBy::Start)
        } else if is_key_pressed(End) {
            Some(ScrollBy::End)
        } else if is_key_pressed(PageUp) {
            Some(ScrollBy::Page(-1))
        } else if is_key_pressed(PageDown) {
            Some(ScrollBy::Page(1))
        } else if is_key_pressed(Up) {
            Some(ScrollBy::Lines(-1))
        } else if is_key_pressed(Down) {
            Some(ScrollBy::Lines(1))
        } else if wheel != 0. {
            Some(ScrollBy::Lines(if wheel > 0. { -3 } else { 3 }))
        } else {
            None
        };
        if let Some(action) = action {
            self.shift(action, body(rule, rect).len(), capacity(rect));
        }
    }

    pub fn draw(&self, rule: RuleText, rect: Rect) {
        let rows = body(rule, rect);
        let visible = capacity(rect);
        let limit = rows.len().saturating_sub(visible);
        let start = self.start.min(limit);
        for (i, line) in rows.iter().skip(start).take(visible).enumerate() {
            let y = rect.y + SIZE + i as f32 * ROW;
            let (x, color) = match line.style {
                Style::Heading => (rect.x, rgb(palette().accent)),
                Style::Body => (rect.x, rgb(palette().ink)),
                Style::Move => (rect.x + 18., rgb(palette().ink)),
            };
            words(&line.text, x, y, SIZE, color);
        }
        if limit > 0 {
            let x = rect.right() - 7.;
            let track = rect.h;
            let thumb = (track * visible as f32 / rows.len() as f32).max(16.);
            let y = rect.y + (track - thumb) * start as f32 / limit as f32;
            plate(Rect::new(x, rect.y, 5., track), 2., rgb(palette().border));
            plate(Rect::new(x, y, 5., thumb), 2., rgb(palette().muted));
        }
    }
}

fn body(rule: RuleText, rect: Rect) -> Vec<Line> {
    document(rule, rect.w - 24., |text| text_width(text, SIZE))
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Rules,
    Shortcuts,
}

impl Tab {
    pub fn switch(&mut self, toggle: bool, requested: Option<Self>) {
        if let Some(tab) = requested {
            *self = tab;
        } else if toggle {
            *self = match *self {
                Self::Rules => Self::Shortcuts,
                Self::Shortcuts => Self::Rules,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::registry;

    #[test]
    fn rules_documents_wrap_and_scroll_to_every_last_tip_at_narrow_width() {
        let width = 228.;
        let measure = |s: &str| s.chars().count() as f32 * 8.;
        for entry in registry::entries() {
            let rule = entry.metadata().rules;
            let rows = document(rule, width, measure);
            assert!(rows.iter().all(|line| measure(&line.text)
                <= width - if line.style == Style::Move { 18. } else { 0. }));
            for heading in ["Objective", "Layout", "Moves", "Stock", "Tip"] {
                assert!(rows
                    .iter()
                    .any(|row| row.style == Style::Heading && row.text == heading));
            }
            let mut scroll = RulesScroll::default();
            scroll.shift(ScrollBy::Lines(-3), rows.len(), 7);
            assert_eq!(scroll.start, 0);
            scroll.shift(ScrollBy::Page(1), rows.len(), 7);
            assert_eq!(scroll.start, 7.min(rows.len() - 7));
            scroll.shift(ScrollBy::End, rows.len(), 7);
            assert_eq!(scroll.start + 7, rows.len());
            scroll.shift(ScrollBy::Start, rows.len(), 7);
            assert_eq!(scroll.start, 0);
        }
    }

    #[test]
    fn help_starts_in_rules_and_can_flip_between_pages() {
        let mut active = Tab::default();
        assert!(active == Tab::Rules);
        active.switch(true, None);
        assert!(active == Tab::Shortcuts);
        active.switch(true, None);
        assert!(active == Tab::Rules);
        active.switch(false, Some(Tab::Shortcuts));
        assert!(active == Tab::Shortcuts);
    }
}
