//! Shared rules document used in the current game's Help and catalog preview.

use crate::art::{plate, rgb, text_width, words};
use crate::palette::palette;
use crate::toolkit::{is_key_pressed, mouse_wheel, KeyCode, Rect};
use solgame_app::spec_game::SpecGame;
use solgame_core::engine::registry::RuleText;

const SIZE: f32 = 18.;
const ROW: f32 = 24.;

#[derive(Default)]
pub struct RulesScroll {
    pub(crate) wikipedia_failed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    start: usize,
    help: bool,
    map: Option<crate::help_map::Map>,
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

fn document(
    rule: RuleText,
    score: &'static str,
    width: f32,
    measure: impl Fn(&str) -> f32,
) -> Vec<Line> {
    let sections = [
        (
            "Objective",
            std::slice::from_ref(&rule.objective),
            Style::Body,
        ),
        ("Layout", std::slice::from_ref(&rule.layout), Style::Body),
        ("Moves", rule.moves, Style::Move),
        ("Stock", std::slice::from_ref(&rule.stock), Style::Body),
        ("Score", std::slice::from_ref(&score), Style::Body),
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
            output.extend(
                wrap(text, width - allowance, &measure)
                    .into_iter()
                    .map(|text| Line { style, text }),
            );
        }
    }
    output
}

pub fn wrap(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    wrap_rows(text, |_| width, measure)
}

fn wrap_rows(
    text: &str,
    width: impl Fn(usize) -> f32,
    measure: impl Fn(&str) -> f32,
) -> Vec<String> {
    let mut output = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && measure(&candidate) > width(output.len()) {
            output.push(std::mem::take(&mut line));
            line.push_str(word);
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        output.push(line);
    }
    output
}

enum Row {
    Title(&'static str),
    Goal(String),
    Text(String),
    Bullet(String, bool),
    Space,
}

struct Layout {
    rows: Vec<Row>,
    diagram: Option<Rect>,
}

fn layout(
    rule: RuleText,
    score: &'static str,
    rect: Rect,
    wide: bool,
    map_rows: usize,
    measure: impl Fn(&str) -> f32,
) -> Layout {
    let width = rect.w - 24.;
    let side = wide && map_rows > 0;
    let mut rows = vec![Row::Title("OBJECTIVE")];
    rows.extend(
        wrap(rule.objective, width - 24., &measure)
            .into_iter()
            .map(Row::Goal),
    );
    rows.push(Row::Space);
    let first = rows.len();
    let diagram = (map_rows > 0).then(|| {
        Rect::new(
            if side {
                rect.x + width - 388.
            } else {
                rect.x + (width - 490.).max(0.) / 2.
            },
            first as f32 * ROW,
            if side { 388. } else { width.min(490.) },
            map_rows as f32 * ROW - 4.,
        )
    });
    if !side {
        rows.resize_with(first + map_rows, || Row::Space);
    }
    let end = first + map_rows;
    let available = |row| {
        if side && row < end {
            width - 412.
        } else {
            width - 12.
        }
    };
    rows.push(Row::Title("Layout"));
    let start = rows.len();
    rows.extend(
        wrap_rows(rule.layout, |line| available(start + line), &measure)
            .into_iter()
            .map(Row::Text),
    );
    rows.push(Row::Title("Moves"));
    for text in rule.moves {
        let start = rows.len();
        rows.extend(
            wrap_rows(text, |line| available(start + line) - 22., &measure)
                .into_iter()
                .enumerate()
                .map(|(i, text)| Row::Bullet(text, i == 0)),
        );
    }
    for (title, text) in [("Stock", rule.stock), ("Score", score), ("Tip", rule.tip)] {
        rows.push(Row::Title(title));
        let start = rows.len();
        rows.extend(
            wrap_rows(text, |line| available(start + line), &measure)
                .into_iter()
                .map(Row::Text),
        );
    }
    // Keep the entire diagram scrollable even for unusually brief rules.
    if rows.len() < end {
        rows.resize_with(end, || Row::Space);
    }
    Layout { rows, diagram }
}

fn capacity(rect: Rect) -> usize {
    (rect.h / ROW).floor() as usize
}

pub const SHORTCUT_ROW: f32 = 22.;

pub fn shortcut_capacity(rect: Rect) -> usize {
    (rect.h / SHORTCUT_ROW).floor() as usize
}

fn scroll_input() -> Option<ScrollBy> {
    use KeyCode::*;
    let wheel = mouse_wheel().1;
    if is_key_pressed(Home) {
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
    }
}

impl RulesScroll {
    #[cfg(test)]
    pub fn start(&self) -> usize {
        self.start
    }

    #[cfg(test)]
    pub fn scroll_to(&mut self, start: usize) {
        self.start = start;
    }

    pub fn for_help(variant: SpecGame) -> Self {
        Self {
            wikipedia_failed: Default::default(),
            start: 0,
            help: true,
            map: crate::help_map::Map::opening(variant),
        }
    }
    #[cfg(test)]
    pub(crate) fn has_board_guide(&self) -> bool {
        self.help && self.map.is_some()
    }

    fn help_layout(&self, rule: RuleText, score: &'static str, rect: Rect) -> Layout {
        let mut doc = layout(
            rule,
            score,
            rect,
            crate::toolkit::screen_width() >= 1050.,
            self.map.as_ref().map_or(0, |m| m.rows()),
            |s| text_width(s, SIZE),
        );
        if let Some(map) = &self.map {
            doc.rows.push(Row::Title("Board guide"));
            doc.rows.extend(
                wrap(&map.description(), rect.w - 36., |s| text_width(s, SIZE))
                    .into_iter()
                    .map(Row::Text),
            );
        }
        doc
    }
    fn draw_help(&self, doc: &Layout, rect: Rect, start: usize, visible: usize) {
        use crate::art::strong;
        let p = palette();
        if let (Some(map), Some(mut area)) = (&self.map, doc.diagram) {
            area.y += rect.y - start as f32 * ROW;
            map.draw(
                area,
                Rect::new(rect.x, rect.y, rect.w, visible as f32 * ROW),
            );
        }
        for (i, row) in doc.rows.iter().skip(start).take(visible).enumerate() {
            let y = rect.y + i as f32 * ROW;
            let x = rect.x;
            match row {
                Row::Title("OBJECTIVE") | Row::Goal(_) => {
                    plate(Rect::new(x, y, rect.w - 24., ROW + 0.5), 0., rgb(p.bar));
                    plate(Rect::new(x, y, 4., ROW + 0.5), 0., rgb(p.accent));
                    if let Row::Goal(text) = row {
                        words(text, x + 12., y + 17., SIZE, rgb(p.ink));
                    } else {
                        strong("OBJECTIVE", x + 12., y + 18., 15., rgb(p.accent));
                    }
                }
                Row::Title(text) => strong(text, x, y + 20., 20., rgb(p.accent)),
                Row::Text(text) => words(text, x, y + 18., SIZE, rgb(p.ink)),
                Row::Bullet(text, first) => {
                    if *first {
                        crate::toolkit::draw_circle(x + 7., y + 12., 3., rgb(p.accent));
                    }
                    words(text, x + 22., y + 18., SIZE, rgb(p.ink));
                }
                Row::Space => {}
            }
        }
    }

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

    pub fn input(&mut self, rule: RuleText, score: &'static str, rect: Rect) {
        if let Some(action) = scroll_input() {
            let total = if self.help {
                self.help_layout(rule, score, rect).rows.len()
            } else {
                body(rule, score, rect).len()
            };
            self.shift(action, total, capacity(rect));
        }
    }

    pub fn input_shortcuts(&mut self, total: usize, rect: Rect) {
        if let Some(action) = scroll_input() {
            self.shift(action, total, shortcut_capacity(rect));
        }
    }

    pub fn shortcut_start(&self, total: usize, rect: Rect) -> usize {
        self.start
            .min(total.saturating_sub(shortcut_capacity(rect)))
    }

    pub fn draw(&self, rule: RuleText, score: &'static str, rect: Rect) {
        let help = self.help.then(|| self.help_layout(rule, score, rect));
        let rows = if self.help {
            Vec::new()
        } else {
            body(rule, score, rect)
        };
        let total = help.as_ref().map_or(rows.len(), |d| d.rows.len());
        let visible = capacity(rect);
        let limit = total.saturating_sub(visible);
        let start = self.start.min(limit);
        if let Some(doc) = help {
            self.draw_help(&doc, rect, start, visible);
        }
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
            let thumb = (track * visible as f32 / total as f32).max(16.);
            let y = rect.y + (track - thumb) * start as f32 / limit as f32;
            plate(Rect::new(x, rect.y, 5., track), 2., rgb(palette().border));
            plate(Rect::new(x, y, 5., thumb), 2., rgb(palette().muted));
        }
    }
}

fn body(rule: RuleText, score: &'static str, rect: Rect) -> Vec<Line> {
    document(rule, score, rect.w - 24., |text| text_width(text, SIZE))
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

    const SCORE: &str = "Each card on a foundation earns 5 points.";

    #[test]
    fn lines_break_at_spaces() {
        let measure = |text: &str| text.len() as f32;
        assert_eq!(wrap("one two three", 8., measure), ["one two", "three"]);
        assert_eq!(wrap("unbroken", 3., measure), ["unbroken"]);
    }

    #[test]
    fn compact_help_scrolls_emperor_rules_and_shortcuts_independently() {
        let variant = SpecGame::all()
            .iter()
            .copied()
            .find(|v| v.title() == "Emperor")
            .unwrap();
        let body = crate::HelpFrame::new(crate::toolkit::vec2(640., 360.)).body();
        let map_rows = crate::help_map::Map::opening(variant).unwrap().rows();
        let doc = layout(
            variant.metadata().rules,
            SCORE,
            body,
            false,
            map_rows,
            |s| s.chars().count() as f32 * 9.,
        );
        let mut rules = RulesScroll::for_help(variant);
        assert!(doc.rows.len() > capacity(body));
        rules.shift(ScrollBy::End, doc.rows.len(), capacity(body));
        assert_eq!(rules.start, doc.rows.len() - capacity(body));

        let mut shortcuts = RulesScroll::default();
        let shortcut_count = crate::shortcut_help::common(variant).len()
            + crate::shortcut_help::specific(variant).len();
        let lines = shortcut_capacity(body);
        assert_eq!(shortcuts.shortcut_start(shortcut_count, body), 0);
        shortcuts.shift(ScrollBy::End, shortcut_count, lines);
        assert_eq!(
            shortcuts.shortcut_start(shortcut_count, body),
            shortcut_count.saturating_sub(lines)
        );
        assert_ne!(rules.start, 0);
    }

    #[test]
    fn rules_documents_wrap_and_scroll_to_every_last_tip_at_narrow_width() {
        let width = 228.;
        let measure = |s: &str| s.chars().count() as f32 * 8.;
        for entry in registry::entries() {
            let rule = entry.metadata().rules;
            let rows = document(rule, SCORE, width, measure);
            assert!(rows.iter().all(|line| measure(&line.text)
                <= width - if line.style == Style::Move { 18. } else { 0. }));
            for heading in ["Objective", "Layout", "Moves", "Stock", "Score", "Tip"] {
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
    fn layout_wraps_bullets_and_places_diagram_above_or_beside_layout() {
        let rect = crate::ui::help_dialog::HELP_BODY;
        for &v in SpecGame::all().iter() {
            let rule = v.metadata().rules;
            for wide in [false, true] {
                let doc = layout(rule, SCORE, rect, wide, 6, |s| {
                    s.chars().count() as f32 * 10.
                });
                let area = doc.diagram.unwrap();
                assert!(area.x >= rect.x && area.right() <= rect.right() - 24.);
                let heading = doc
                    .rows
                    .iter()
                    .position(|row| matches!(row, Row::Title("Layout")))
                    .unwrap() as f32
                    * ROW;
                if wide {
                    assert_eq!(area.y, heading);
                } else {
                    assert!(area.bottom() <= heading);
                }
                assert_eq!(
                    doc.rows
                        .iter()
                        .filter(|r| matches!(r, Row::Bullet(_, true)))
                        .count(),
                    rule.moves.len()
                );
                for (i, row) in doc.rows.iter().enumerate() {
                    if let Row::Text(text) | Row::Bullet(text, _) | Row::Goal(text) = row {
                        let w = if wide
                            && (i as f32 * ROW) >= area.y
                            && (i as f32 * ROW) < area.bottom()
                        {
                            area.x - rect.x
                        } else {
                            rect.w - 24.
                        };
                        assert!(
                            text.chars().count() as f32 * 10.
                                + if matches!(row, Row::Bullet(..)) {
                                    22.
                                } else {
                                    0.
                                }
                                <= w,
                            "{v:?} {text}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn evening_star_moves_begin_next_to_the_real_diagram_without_blank_rows() {
        let variant = SpecGame::all()
            .iter()
            .copied()
            .find(|v| v.title() == "Evening Star")
            .unwrap();
        let map = crate::help_map::Map::opening(variant).unwrap();
        let rect = crate::ui::help_dialog::HELP_BODY;
        let measure = |s: &str| s.chars().count() as f32 * 9.;
        let rule = variant.metadata().rules;
        for wide in [false, true] {
            let doc = layout(rule, SCORE, rect, wide, map.rows(), measure);
            let area = doc.diagram.unwrap();
            let title = |label| {
                doc.rows
                    .iter()
                    .position(|row| matches!(row, Row::Title(name) if *name == label))
                    .unwrap()
            };
            let layout_at = title("Layout");
            let moves_at = title("Moves");
            let stock_at = title("Stock");
            assert!(doc.rows[layout_at + 1..moves_at]
                .iter()
                .all(|row| matches!(row, Row::Text(_))));
            assert_eq!(
                moves_at - layout_at - 1,
                wrap(
                    rule.layout,
                    if wide {
                        rect.w - 24. - 412.
                    } else {
                        rect.w - 36.
                    },
                    measure
                )
                .len()
            );
            assert!(
                matches!(&doc.rows[moves_at + 1], Row::Bullet(text, true) if text == rule.moves[0])
            );
            if wide {
                assert!(((moves_at + 1) as f32 * ROW) < area.bottom());
                assert!((stock_at as f32 * ROW) >= area.bottom());
            } else {
                assert!(area.bottom() <= layout_at as f32 * ROW);
            }
            // Scroll across Layout → Moves → Stock; line indices remain continuous.
            let mut scroll = RulesScroll {
                start: layout_at,
                ..RulesScroll::default()
            };
            for expected in layout_at + 1..=stock_at {
                scroll.shift(ScrollBy::Lines(1), doc.rows.len(), 3);
                assert_eq!(scroll.start, expected);
            }
            scroll.shift(ScrollBy::End, doc.rows.len(), 3);
            assert!(matches!(doc.rows.last(), Some(Row::Text(_))));
            assert_eq!(scroll.start + 3, doc.rows.len());
        }
    }

    #[test]
    fn one_bullet_uses_more_width_after_its_first_line_clears_the_diagram() {
        let rule = RuleText {
            summary: "",
            objective: "Win.",
            layout: "Layout.",
            moves: &["one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty"],
            stock: "Stock.",
            tip: "Tip.",
        };
        let rect = crate::ui::help_dialog::HELP_BODY;
        let doc = layout(rule, SCORE, rect, true, 5, |s| {
            s.chars().count() as f32 * 10.
        });
        let first = doc
            .rows
            .iter()
            .position(|row| matches!(row, Row::Bullet(_, true)))
            .unwrap();
        let area = doc.diagram.unwrap();
        assert!((first as f32) * ROW < area.bottom());
        let next = doc
            .rows
            .iter()
            .enumerate()
            .skip(first + 1)
            .find(|(i, _)| (*i as f32) * ROW >= area.bottom())
            .unwrap()
            .1;
        assert!(
            matches!(next, Row::Bullet(text, false) if text.chars().count() as f32 * 10. > area.x - rect.x)
        );
        let words = doc
            .rows
            .iter()
            .filter_map(|row| {
                if let Row::Bullet(text, _) = row {
                    Some(text.as_str())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(words, rule.moves[0]);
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
