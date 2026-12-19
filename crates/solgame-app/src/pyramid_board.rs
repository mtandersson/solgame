//! Pyramid desktop projection and input controller; the core owns legality.
use crate::history::AttemptId;
use crate::resume::{Action as SavedAction, Checkpoint, Profile as SavedProfile};
use macroquad::prelude::{Rect, Vec2};
use solgame_core::pyramid::{Action, Game, Outcome, Position, Profile, Source, View};
use solgame_core::{Card, Rank};
use std::{io, time::Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Stock,
    Card(Source),
}

const CARD_WIDTH: f32 = 53.;
const CARD_HEIGHT: f32 = 70.;
const COL_STEP: f32 = 64.;
const ROW_STEP: f32 = 73.;
const CENTRE: f32 = 500.;
const TOP: f32 = 100.;

pub const STOCK_RECT: Rect = Rect::new(30., 119., CARD_WIDTH, CARD_HEIGHT);
pub const WASTE_RECT: Rect = Rect::new(105., 119., CARD_WIDTH, CARD_HEIGHT);

pub fn pyramid_rects() -> impl Iterator<Item = (Position, Rect)> {
    (0..solgame_core::pyramid::ROWS).flat_map(|row| {
        (0..=row).map(move |col| {
            let position = Position::new(row, col).expect("position from valid row and column");
            let x = CENTRE + (col as f32 - row as f32 * 0.5) * COL_STEP - CARD_WIDTH / 2.;
            let y = TOP + row as f32 * ROW_STEP;
            (position, Rect::new(x, y, CARD_WIDTH, CARD_HEIGHT))
        })
    })
}

#[derive(Clone, Copy, Debug)]
pub struct CardTile {
    pub spot: Spot,
    pub rect: Rect,
    /// Covered cards are visible but deliberately have no interactive target.
    pub card: Option<Card>,
    pub interactive: bool,
}

pub fn tiles(view: &View) -> impl Iterator<Item = CardTile> + '_ {
    [
        CardTile {
            spot: Spot::Stock,
            rect: STOCK_RECT,
            card: None,
            interactive: view.stock_count > 0,
        },
        CardTile {
            spot: Spot::Card(Source::Waste),
            rect: WASTE_RECT,
            card: view.waste_top,
            interactive: view.waste_top.is_some(),
        },
    ]
    .into_iter()
    .chain(pyramid_rects().filter_map(|(position, rect)| {
        Some(CardTile {
            spot: Spot::Card(Source::Pyramid(position)),
            rect,
            card: Some(view.card(position)?),
            interactive: view.is_exposed(position),
        })
    }))
}

pub fn hit(view: &View, point: Vec2) -> Option<Spot> {
    tiles(view)
        .find(|tile| tile.interactive && tile.rect.contains(point))
        .map(|tile| tile.spot)
}

pub struct PyramidTable {
    game: Game,
    saved: Checkpoint,
    started: Instant,
    focus: Option<Spot>,
    selection: Option<Source>,
    message: &'static str,
}

impl PyramidTable {
    pub fn new(seed: u64) -> Self {
        Self {
            game: Game::new(seed, Profile::SinglePass),
            saved: Checkpoint {
                attempt: AttemptId::fresh(),
                profile: SavedProfile::PyramidSinglePass,
                shuffle_version: Game::SHUFFLE_VERSION,
                seed,
                elapsed_ms: 0,
                actions: Vec::new(),
            },
            started: Instant::now(),
            focus: Some(Spot::Stock),
            selection: None,
            message: "Match two cards that sum to 13. Remove kings alone.",
        }
    }

    pub fn checkpoint(&self) -> io::Result<Checkpoint> {
        if self.game.outcome() != Outcome::InProgress {
            return Err(io::Error::other(
                "Only in-progress Pyramid deals can be saved",
            ));
        }
        let mut saved = self.saved.clone();
        saved.elapsed_ms = saved
            .elapsed_ms
            .saturating_add(self.started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64);
        Ok(saved)
    }

    pub fn from_checkpoint(saved: Checkpoint, game: Game) -> io::Result<Self> {
        if saved.profile != SavedProfile::PyramidSinglePass
            || saved.seed != game.seed()
            || saved.shuffle_version != Game::SHUFFLE_VERSION
            || saved.actions.len() != game.move_count()
            || game.outcome() != Outcome::InProgress
        {
            return Err(io::Error::other(
                "Checkpoint does not match an in-progress Pyramid deal",
            ));
        }
        let mut active = Self {
            game,
            saved,
            started: Instant::now(),
            focus: Some(Spot::Stock),
            selection: None,
            message: "Saved deal resumed.",
        };
        active.keep_focus();
        Ok(active)
    }

    pub const fn game(&self) -> &Game {
        &self.game
    }
    pub const fn focus(&self) -> Option<Spot> {
        self.focus
    }
    pub const fn selection(&self) -> Option<Source> {
        self.selection
    }
    pub fn status(&self) -> &'static str {
        match self.game.outcome() {
            Outcome::Won => "You won! The pyramid is clear.",
            Outcome::Stuck => "No legal moves left. Undo, replay, or start a new deal.",
            Outcome::InProgress => self.message,
        }
    }

    pub fn step(&mut self, step: i32) {
        let view = self.game.view();
        let spots: Vec<_> = tiles(&view)
            .filter(|tile| tile.interactive)
            .map(|tile| tile.spot)
            .collect();
        if spots.is_empty() {
            self.focus = None;
            return;
        }
        let current = self
            .focus
            .and_then(|focus| spots.iter().position(|&spot| spot == focus));
        let next = match current {
            Some(index) => (index as i64 + i64::from(step)).rem_euclid(spots.len() as i64) as usize,
            None if step < 0 => spots.len() - 1,
            None => 0,
        };
        self.focus = Some(spots[next]);
    }

    fn keep_focus(&mut self) {
        if self.focus.is_none_or(|focus| {
            !tiles(&self.game.view()).any(|tile| tile.interactive && tile.spot == focus)
        }) {
            self.focus = None;
            self.step(1);
        }
    }
    pub fn activate(&mut self, spot: Spot) {
        let view = self.game.view();
        let Some(tile) = tiles(&view).find(|tile| tile.interactive && tile.spot == spot) else {
            return;
        };
        self.focus = Some(spot);
        let action = match spot {
            Spot::Stock => Action::Draw,
            Spot::Card(source) => {
                let Some(card) = tile.card else {
                    return;
                };
                if card.rank == Rank::King {
                    Action::RemoveKing(source)
                } else if let Some(selected) = self.selection {
                    if selected == source {
                        self.cancel();
                        return;
                    }
                    Action::RemovePair(selected, source)
                } else {
                    self.selection = Some(source);
                    self.message = "Choose a card that makes 13.";
                    return;
                }
            }
        };
        if self.game.apply(action).is_ok() {
            self.saved.actions.push(SavedAction::Pyramid(action));
            self.selection = None;
            self.message = match action {
                Action::Draw => "Drew a card to the waste.",
                Action::RemoveKing(_) => "Removed a king.",
                Action::RemovePair(_, _) => "Removed a pair.",
            };
            self.keep_focus();
        } else {
            self.message = "Those cards cannot be removed together.";
        }
    }

    pub fn cancel(&mut self) {
        self.selection = None;
        self.message = "Selection cleared.";
    }

    pub fn undo(&mut self) {
        self.selection = None;
        if self.game.undo() {
            self.saved.actions.pop();
            self.message = "Move undone.";
        }
        self.keep_focus();
    }

    pub fn replay(&mut self) {
        *self = Self::new(self.game.seed());
    }
    pub fn new_deal(&mut self) {
        *self = Self::new(self.game.seed().wrapping_add(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::vec2;

    #[test]
    fn stored_pyramid_draws_restore_and_undo_without_changing_attempt() -> io::Result<()> {
        use crate::resume::{Resumed, Store};
        let mut table = PyramidTable::new(42);
        table.activate(Spot::Stock);
        table.activate(Spot::Stock);
        table.undo();
        let checkpoint = table.checkpoint()?;
        assert_eq!(checkpoint.actions, vec![SavedAction::Pyramid(Action::Draw)]);
        let path = std::env::temp_dir()
            .join("solgame-pyramid-checkpoint")
            .join(format!("{}-{:?}", std::process::id(), checkpoint.attempt));
        let store = Store::new(path.clone());
        store.save(&checkpoint)?;
        let (stored, Resumed::Pyramid(game)) = store.load()?.unwrap() else {
            panic!("wrong engine")
        };
        let mut restored = PyramidTable::from_checkpoint(stored, game)?;
        assert_eq!(restored.game(), table.game());
        assert_eq!(restored.checkpoint()?.attempt, checkpoint.attempt);
        assert!(restored.checkpoint()?.elapsed_ms >= checkpoint.elapsed_ms);
        restored.undo();
        assert_eq!(restored.game().view().stock_count, 24);
        assert!(restored.checkpoint()?.actions.is_empty());
        restored.replay();
        assert_ne!(restored.checkpoint()?.attempt, checkpoint.attempt);
        std::fs::remove_file(path)
    }

    #[test]
    fn component_rects_fit_default_viewport_and_do_not_overlap() {
        let mut rects: Vec<_> = pyramid_rects().map(|(_, rect)| rect).collect();
        assert_eq!(rects.len(), 28);
        rects.extend([STOCK_RECT, WASTE_RECT]);
        for (i, rect) in rects.iter().enumerate() {
            assert!(rect.x >= 0. && rect.x + rect.w <= 1000.);
            assert!(rect.y >= 87. && rect.y + rect.h < 626.);
            assert!(rects.iter().skip(i + 1).all(|other| !rect.overlaps(other)));
        }
        let game = PyramidTable::new(42);
        let view = game.game().view();
        let (_, covered) = pyramid_rects().next().unwrap();
        assert_eq!(hit(&view, vec2(covered.x + 5., covered.y + 5.)), None);
        let (position, exposed) = pyramid_rects().last().unwrap();
        assert_eq!(
            hit(&view, vec2(exposed.x + 5., exposed.y + 5.)),
            Some(Spot::Card(Source::Pyramid(position)))
        );
    }

    #[test]
    fn controller_applies_pair_and_king_and_replays() {
        for king in [false, true] {
            let (mut table, action) = (0..100)
                .find_map(|seed| {
                    let table = PyramidTable::new(seed);
                    let found = table.game().legal_actions().into_iter().find(|act| {
                        if king {
                            matches!(act, Action::RemoveKing(_))
                        } else {
                            matches!(act, Action::RemovePair(_, _))
                        }
                    });
                    found.map(|action| (table, action))
                })
                .expect("fixture must have a matching legal action");
            let initial = table.game().view();
            match action {
                Action::RemovePair(a, b) => {
                    table.activate(Spot::Card(a));
                    assert_eq!(table.selection(), Some(a));
                    table.activate(Spot::Card(b));
                }
                Action::RemoveKing(a) => table.activate(Spot::Card(a)),
                Action::Draw => unreachable!(),
            }
            assert_eq!(table.game().view().removed_count, if king { 1 } else { 2 });
            table.undo();
            assert_eq!(table.game().view(), initial);
            assert!(table.selection().is_none());
            table.activate(Spot::Stock);
            assert!(table.game().view().waste_top.is_some());
            table.replay();
            assert_eq!(table.game().view(), initial);
        }
    }
}
