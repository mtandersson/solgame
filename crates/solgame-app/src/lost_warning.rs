//! Says so when the deal on the table can no longer be won (#1041).
//!
//! The check itself is `solgame_core::engine::dead_end`; here it gets a little time
//! in every frame. An attempt played with the warning on is noted in the history.
use solgame_app::history::{AttemptId, History, Win};
use solgame_core::engine::dead_end::{DeadEndSearch, Verdict};
use solgame_core::engine::{Game as _, RuleGame, ZoneId};
use std::cell::Cell;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};

pub const TEXT: &str = "This deal can't be won from here.";
/// Seconds of every frame that the check may take.
const SHARE: f64 = 0.003;

thread_local! {
    static SHOWING: Cell<bool> = const { Cell::new(false) };
}

/// Whether the board shows the warning this frame.
pub fn showing() -> bool {
    SHOWING.get()
}

#[derive(Default)]
pub struct Watch {
    attempt: Option<AttemptId>,
    /// The board that was looked at last, and its number of moves.
    board: u64,
    moves: usize,
    search: Option<DeadEndSearch>,
    /// The number of moves after which the deal was lost. Only undo gets it back.
    lost_at: Option<usize>,
    /// What the board said when the warning came.
    said: Option<String>,
    noted: Option<AttemptId>,
    /// The attempt and move at which that last failed.
    not_noted: Option<(AttemptId, usize)>,
}

impl Watch {
    /// Look at the table once a frame. `busy` while the player does something else.
    /// `said` is what the board would say without the warning.
    pub fn frame(
        &mut self,
        on: bool,
        busy: bool,
        game: &RuleGame,
        deal: Win,
        history: &Store,
        said: impl FnOnce() -> String,
    ) {
        let moves = game.move_count();
        if !on || moves == 0 || game.is_won() {
            *self = Self {
                noted: self.noted,
                ..Self::default()
            };
        } else if !busy {
            self.note(deal, moves, history);
            self.follow(deal.attempt, game);
            let start = macroquad::time::get_time();
            while macroquad::time::get_time() - start < SHARE && self.think(moves) {}
        }
        // Whoever plays on, or only picks another card, has read it and wants to
        // hear about that instead.
        let fresh = self.lost_at == Some(moves);
        if !fresh {
            self.said = None;
        }
        SHOWING.set(
            fresh && {
                let now = said();
                *self.said.get_or_insert_with(|| now.clone()) == now
            },
        );
    }

    /// Start again when the board is another one, unless the deal was lost before.
    fn follow(&mut self, attempt: AttemptId, game: &RuleGame) {
        let board = fingerprint(game);
        if (self.attempt, self.board) == (Some(attempt), board) {
            return;
        }
        let moves = game.move_count();
        // A checkpoint can bring back quite another line of the same deal.
        let played_on =
            self.attempt.replace(attempt) == Some(attempt) && moves.abs_diff(self.moves) == 1;
        (self.board, self.moves) = (board, moves);
        self.lost_at = self.lost_at.filter(|&lost| played_on && moves > lost);
        self.search = self.lost_at.is_none().then(|| DeadEndSearch::new(game));
    }

    /// Search a little; `false` when there is nothing more to find out.
    fn think(&mut self, moves: usize) -> bool {
        let Some(search) = &mut self.search else {
            return false;
        };
        let Some(verdict) = search.step() else {
            return true;
        };
        self.lost_at = (verdict == Verdict::Dead).then_some(moves);
        self.search = None;
        false
    }

    /// Note in the history that this deal is played with the warning on.
    fn note(&mut self, deal: Win, moves: usize, history: &Store) {
        let now = Some((deal.attempt, moves));
        if self.noted != Some(deal.attempt) && self.not_noted != now {
            let noted = match history {
                Ok(store) => store.record_warned(deal).map_err(|e| e.to_string()),
                Err(error) => Err(error.to_string()),
            };
            match noted {
                Ok(_) => self.noted = Some(deal.attempt),
                Err(error) => {
                    self.not_noted = now;
                    eprintln!("Could not note that the warning is on: {error}");
                }
            }
        }
    }
}

type Store = std::io::Result<History>;

/// Tells boards of one deal apart, also after an undo and another move.
fn fingerprint(game: &RuleGame) -> u64 {
    let mut hasher = DefaultHasher::new();
    (game.move_count(), game.redeals_used()).hash(&mut hasher);
    for index in 0..game.spec().zones.len() {
        let cards = game.zone(ZoneId(index as u16));
        cards.len().hash(&mut hasher);
        for card in cards {
            (card.instance, card.face_up).hash(&mut hasher);
        }
    }
    hasher.finish()
}
