//! A read-only list of every pile of the patience with its name and card
//! count (#494). It reads counts only: it never names a face-down or stock
//! card, never invents a rule and never changes the board.
use crate::toolkit::*;
use crate::{
    art::{fitted, rgb, words},
    dialog_style,
    palette::palette,
};
use solgame_core::engine::{RuleGame, ZoneId, ZoneRole};

const ORIGIN: Vec2 = vec2(100., 100.);
const PANEL: Rect = Rect::new(100., 100., 800., 480.);
const CLOSE: Rect = Rect::new(780., 530., 100., 34.);
const LIST: Rect = Rect::new(120., 170., 760., 340.);
const ROW: f32 = 22.;
const ROWS: usize = 14;
/// Few games have more piles than fit in four columns.
const COLUMNS: usize = 4;
const MOST_COLUMNS: usize = 5;

fn frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::for_window(PANEL.size(), PANEL.h, ORIGIN)
}

/// One line per pile: what it is called, what it is for and how many cards
/// it holds (face-up cards only, for tableau piles).
pub fn lines(game: &RuleGame) -> Vec<String> {
    if in_rows(game) {
        return rows(game);
    }
    game.spec()
        .zones
        .iter()
        .enumerate()
        .map(|(index, zone)| {
            let cards = game.zone(ZoneId(index as u16));
            let total = cards.len();
            let word = if total == 1 { "card" } else { "cards" };
            let up = cards.iter().filter(|card| card.face_up).count();
            // Face-down cards are only counted, never named.
            if zone.role == ZoneRole::Tableau && up < total {
                format!("{} · {total} {word}, {up} up", pretty(&zone.name))
            } else {
                format!("{} · {total} {word}", pretty(&zone.name))
            }
        })
        .collect()
}

/// Memory games and grids with gaps have a pile for every card, so their rows are
/// counted instead.
fn in_rows(game: &RuleGame) -> bool {
    game.spec().is_memory() || game.spec().gap_grid().is_some()
}

fn rows(game: &RuleGame) -> Vec<String> {
    let zones = || game.spec().zones.iter().enumerate();
    let grid = || zones().filter(|(_, zone)| zone.role == ZoneRole::Tableau);
    let last = grid().map(|(_, zone)| zone.grid.1).max().unwrap_or(0);
    let mut lines: Vec<_> = (0..=last)
        .map(|row| {
            let left = grid()
                .filter(|(index, zone)| {
                    zone.grid.1 == row && !game.zone(ZoneId(*index as u16)).is_empty()
                })
                .count();
            let word = if game.spec().is_memory() {
                "left"
            } else {
                "cards"
            };
            format!("Row {} · {left} {word}", row + 1)
        })
        .collect();
    let done = if game.spec().is_memory() {
        "Found"
    } else {
        "In order"
    };
    lines.push(format!("{done} · {} cards", game.cards_home()));
    lines
}

/// "tableau5" reads as "Tableau 5".
fn pretty(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if i == 0 {
            out.extend(c.to_uppercase());
        } else {
            if c.is_ascii_digit() && out.chars().last().is_some_and(|p| p.is_alphabetic()) {
                out.push(' ');
            }
            out.push(if c == '_' || c == '-' { ' ' } else { c });
        }
    }
    out
}

pub struct Piles {
    title: String,
    lines: Vec<String>,
}

pub enum Outcome {
    Open,
    Close,
}

impl Piles {
    pub fn open(title: &str, game: &RuleGame) -> Self {
        Self {
            title: title.to_owned(),
            lines: lines(game),
        }
    }

    pub fn input(&mut self, clicked: bool) -> Outcome {
        let mouse = frame().cursor();
        if is_key_pressed(KeyCode::Escape)
            || keys::confirm()
            || (clicked && (CLOSE.contains(mouse) || !PANEL.contains(mouse)))
        {
            Outcome::Close
        } else {
            Outcome::Open
        }
    }

    pub fn draw(&self) {
        frame().show(|mouse| {
            let p = palette();
            dialog_style::panel(PANEL);
            words(
                &format!("Piles · {}", self.title),
                120.,
                142.,
                24.,
                rgb(p.ink),
            );
            words(
                "Counts only; hidden cards stay hidden.",
                120.,
                164.,
                15.,
                rgb(p.muted),
            );
            let columns = self.lines.len().div_ceil(ROWS);
            let columns = columns.clamp(COLUMNS, MOST_COLUMNS);
            let column_w = LIST.w / columns as f32;
            let shown = ROWS * columns;
            for (i, line) in self.lines.iter().take(shown).enumerate() {
                let (column, row) = (i / ROWS, i % ROWS);
                let x = LIST.x + column as f32 * column_w;
                let y = LIST.y + 20. + row as f32 * ROW;
                let size = fitted(line, 16., column_w - 12.);
                words(line, x, y, size, rgb(p.ink));
            }
            if self.lines.len() > shown {
                words(
                    &format!("… and {} more piles", self.lines.len() - shown),
                    LIST.x,
                    LIST.bottom() + 8.,
                    15.,
                    rgb(p.muted),
                );
            }
            dialog_style::button(CLOSE, "Close (Esc)", 16., true, false, mouse);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_game_lists_each_pile_and_they_all_fit_the_panel() {
        let mut most = 0;
        for entry in solgame_core::engine::registry::entries() {
            let game = entry.start(11).expect("registry deals every game");
            let before = game.clone();
            let lines = lines(&game);
            if !in_rows(&game) {
                assert_eq!(lines.len(), game.spec().zones.len());
            }
            assert!(lines.iter().all(|line| line.contains(" · ")));
            assert_eq!(game, before);
            most = most.max(lines.len());
        }
        assert!(
            most <= ROWS * MOST_COLUMNS,
            "{most} piles do not fit the panel"
        );
    }

    #[test]
    fn zone_names_read_as_words() {
        assert_eq!(pretty("tableau5"), "Tableau 5");
        assert_eq!(pretty("free_cell-2"), "Free cell 2");
        assert_eq!(pretty("stock"), "Stock");
    }

    #[test]
    fn panel_and_list_fit_every_window_shape() {
        let parts = [LIST, CLOSE];
        for part in parts {
            assert!(PANEL.contains(part.point()) && PANEL.contains(part.point() + part.size()));
        }
        assert!(LIST.y + 20. + ROWS as f32 * ROW <= LIST.bottom() + ROW);
        crate::viewport::assert_modal_fits(
            |client| crate::viewport::ModalFrame::at(client, PANEL.size(), PANEL.h, ORIGIN),
            &[&[PANEL][..], &parts[..]].concat(),
        );
    }
}
