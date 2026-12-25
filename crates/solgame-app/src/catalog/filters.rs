//! The list of game groups beside the games, and the filters for decks and difficulty.
use super::gallery::{family_name, Focus};
use super::layout::Layout;
use super::{Catalog, FIRST_FAMILY};
use macroquad::prelude::{vec2, Rect, Vec2};
use solgame_app::spec_game::SpecGame;
use solgame_core::engine::registry::{is_for_beginners, Difficulty};

pub(super) const DIFFICULTIES: [Difficulty; 3] =
    [Difficulty::Easy, Difficulty::Moderate, Difficulty::Hard];

/// Every number of decks in the library, smallest first.
pub(super) fn deck_counts() -> Vec<u8> {
    let mut decks: Vec<_> = SpecGame::all().iter().map(|v| v.spec().decks).collect();
    decks.sort_unstable();
    decks.dedup();
    decks
}

/// The neighbour of `now` in "any" followed by `options`.
fn step<T: Copy + PartialEq>(options: &[T], now: Option<T>, forward: bool) -> Option<T> {
    let at = options
        .iter()
        .position(|&o| Some(o) == now)
        .map_or(0, |i| i + 1);
    let next = if forward {
        (at + 1).min(options.len())
    } else {
        at.saturating_sub(1)
    };
    next.checked_sub(1).map(|i| options[i])
}

/// As [`step`], but going back to "any" after the last option.
fn cycle<T: Copy + PartialEq>(options: &[T], now: Option<T>) -> Option<T> {
    if now.is_some() && now == options.last().copied() {
        None
    } else {
        step(options, now, true)
    }
}

impl Catalog {
    /// Whether the game passes the filters for decks and difficulty.
    pub(super) fn fits(&self, index: usize) -> bool {
        let game = self.games[index];
        self.decks.is_none_or(|decks| game.spec().decks == decks)
            && self
                .difficulty
                .is_none_or(|level| game.metadata().difficulty == level)
    }

    pub(super) fn cycle_decks(&mut self) {
        self.decks = cycle(&deck_counts(), self.decks);
        self.rebuild();
    }

    pub(super) fn cycle_difficulty(&mut self) {
        self.difficulty = cycle(&DIFFICULTIES, self.difficulty);
        self.rebuild();
    }

    /// Arrow keys on whichever of the two filters has the focus.
    pub(super) fn step_filter(&mut self, forward: bool) {
        match self.focus {
            Focus::Decks => self.decks = step(&deck_counts(), self.decks, forward),
            Focus::Difficulty => {
                self.difficulty = step(&DIFFICULTIES, self.difficulty, forward);
            }
            _ => return,
        }
        self.rebuild();
    }

    pub(super) fn decks_label(&self) -> String {
        self.decks
            .map_or_else(|| "Decks: any".into(), |n| format!("Decks: {n}"))
    }

    pub(super) fn difficulty_label(&self) -> String {
        self.difficulty.map_or_else(
            || "Difficulty: any".into(),
            |d| format!("Difficulty: {d:?}"),
        )
    }

    /// Name and number of games of one entry in the list of groups.
    pub(super) fn category(&self, entry: usize) -> (&'static str, usize) {
        let count = |keep: &dyn Fn(usize) -> bool| {
            (0..self.games.len()).filter(|&index| keep(index)).count()
        };
        match entry {
            0 => ("All games", self.games.len()),
            1 => ("Favorites", count(&|i| self.favorites[i])),
            2 => ("Recent", count(&|i| self.recent.contains(&self.games[i]))),
            3 => ("For beginners", count(&|i| self.for_beginners(i))),
            _ => {
                let family = self.families[entry - FIRST_FAMILY];
                (
                    family_name(family),
                    count(&|i| self.games[i].metadata().family == family),
                )
            }
        }
    }

    pub(super) fn for_beginners(&self, index: usize) -> bool {
        is_for_beginners(self.games[index].spec().id.as_str())
    }

    fn rail_shown(&self) -> usize {
        self.layout.rail_shown(self.filter_count())
    }

    /// The groups on screen and where they are.
    pub(super) fn rail_entries(&self) -> impl Iterator<Item = (usize, Rect)> + '_ {
        (self.rail_top..self.filter_count())
            .take(self.rail_shown())
            .enumerate()
            .map(|(slot, entry)| (entry, self.layout.rail(slot)))
    }

    /// The buttons for earlier and later groups, when there are more than fit.
    pub(super) fn rail_pager(&self) -> Option<[Rect; 2]> {
        (self.rail_shown() < self.filter_count()).then(|| self.layout.rail_pager())
    }

    fn rail_last_top(&self) -> usize {
        self.filter_count() - self.rail_shown()
    }

    /// Whether there are groups before and after the ones on screen.
    pub(super) fn rail_more(&self) -> [bool; 2] {
        [self.rail_top > 0, self.rail_top < self.rail_last_top()]
    }

    pub(super) fn follow_rail(&mut self) {
        let shown = self.rail_shown();
        self.rail_top = self
            .rail_top
            .clamp((self.rail_index + 1).saturating_sub(shown), self.rail_index)
            .min(self.rail_last_top());
    }

    fn move_rail(&mut self, by: usize, later: bool) {
        self.rail_top = if later {
            (self.rail_top + by).min(self.rail_last_top())
        } else {
            self.rail_top.saturating_sub(by)
        };
    }

    /// A click on one of the pager buttons.
    pub(super) fn page_rail(&mut self, mouse: Vec2) -> bool {
        let Some(pressed) = self
            .rail_pager()
            .and_then(|pager| pager.iter().position(|r| r.contains(mouse)))
        else {
            return false;
        };
        self.move_rail(self.rail_shown(), pressed == 1);
        true
    }

    pub(super) fn scroll_rail(&mut self, mouse: Vec2, wheel_y: f32) -> bool {
        if !wheel_y.is_finite() || wheel_y == 0. || !self.layout.rail_area().contains(mouse) {
            return false;
        }
        self.move_rail(self.layout.rail_columns(), wheel_y < 0.);
        true
    }
}

const RAIL_ROW: f32 = 34.;

impl Layout {
    pub(super) const fn rail_columns(self) -> usize {
        if self.compact {
            5
        } else {
            1
        }
    }

    fn rail_slots(self) -> usize {
        if self.compact {
            2 * self.rail_columns()
        } else {
            ((368. + self.extra.y) / RAIL_ROW) as usize
        }
    }

    /// How many of `entries` groups are on screen; the pager needs a place too.
    pub(super) fn rail_shown(self, entries: usize) -> usize {
        if entries <= self.rail_slots() {
            entries
        } else {
            self.rail_slots() - 1
        }
    }

    pub(super) fn rail(self, slot: usize) -> Rect {
        let rect = if self.compact {
            let pitch = (956. + self.extra.x) / 5.;
            Rect::new(
                25. + (slot % 5) as f32 * pitch,
                112. + (slot / 5) as f32 * 34.,
                pitch - 8.,
                30.,
            )
        } else {
            Rect::new(50., 181. + slot as f32 * RAIL_ROW, 153., 29.)
        };
        rect.offset(self.upper_left())
    }

    fn rail_pager(self) -> [Rect; 2] {
        let slot = self.rail(self.rail_slots() - 1);
        let half = Rect {
            w: slot.w / 2. - 3.,
            ..slot
        };
        [half, half.offset(vec2(slot.w / 2. + 3., 0.))]
    }

    fn rail_area(self) -> Rect {
        self.rail(0).combine_with(self.rail(self.rail_slots() - 1))
    }
}
