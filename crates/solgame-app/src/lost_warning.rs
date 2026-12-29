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
        let start = solgame_app::platform::Instant::now();
        let in_time = || start.elapsed().as_secs_f64() < SHARE;
        self.update(on, busy, game, deal, history, said, in_time);
    }

    #[allow(clippy::too_many_arguments)]
    fn update(
        &mut self,
        on: bool,
        busy: bool,
        game: &RuleGame,
        deal: Win,
        history: &Store,
        said: impl FnOnce() -> String,
        in_time: impl Fn() -> bool,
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
            while in_time() && self.think(moves) {}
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

    /// Whether it still looks for a way to win. It does so a little in each frame.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn searching(&self) -> bool {
        self.search.is_some()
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

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_app::generic_table::GenericTable;

    fn is_lost(table: &GenericTable) -> bool {
        DeadEndSearch::judge(&table.game) == Verdict::Dead
    }

    /// Golf's first legal moves, up to the one that loses the deal.
    fn lost_deal() -> GenericTable {
        let mut table = GenericTable::new("golf-non-wrapping", 0).unwrap();
        while !is_lost(&table) {
            let action = table.game.legal_actions()[0];
            table.execute(action).unwrap();
        }
        table
    }

    fn look(watch: &mut Watch, table: &GenericTable, history: &Store, said: &str) -> bool {
        let deal = table.progress();
        watch.update(
            true,
            false,
            &table.game,
            deal,
            history,
            || said.into(),
            || true,
        );
        showing()
    }

    #[test]
    fn the_warning_comes_when_the_deal_is_lost_and_goes_with_undo() {
        let dir = std::env::temp_dir().join(format!("solgame-lost-warning-{}", std::process::id()));
        let history = Ok(History::new(dir.clone()));
        let mut table = lost_deal();
        let mut watch = Watch::default();
        // Nothing is looked for while a dialog is open.
        let deal = table.progress();
        watch.update(true, true, &table.game, deal, &history, String::new, || {
            true
        });
        assert!(!showing());
        assert!(look(&mut watch, &table, &history, ""));
        assert!(look(&mut watch, &table, &history, ""), "it stays");
        assert!(!look(&mut watch, &table, &history, "Four of clubs"));
        assert!(look(&mut watch, &table, &history, ""));
        // One move back it may still be lost, now that the next card is known.
        let lost = table.game.move_count();
        while is_lost(&table) {
            table.undo();
            assert_eq!(look(&mut watch, &table, &history, ""), is_lost(&table));
        }
        assert!(table.game.move_count() > 0);
        while table.game.move_count() < lost {
            table.redo();
        }
        assert!(look(&mut watch, &table, &history, ""));
        // Said once: whoever plays on has read it.
        let action = table.game.legal_actions()[0];
        table.execute(action).unwrap();
        assert!(!look(&mut watch, &table, &history, ""));
        watch.update(
            false,
            false,
            &table.game,
            deal,
            &history,
            String::new,
            || true,
        );
        assert!(!showing());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_deal_played_with_the_warning_on_is_noted_after_the_first_move() {
        let dir = std::env::temp_dir().join(format!("solgame-warned-{}", std::process::id()));
        let history = Ok(History::new(dir.clone()));
        let warned = |table: &GenericTable| {
            let deal = table.progress();
            history.as_ref().unwrap().is_warned(deal.attempt)
        };
        let mut table = GenericTable::new("freecell", 5).unwrap();
        let mut watch = Watch::default();
        look(&mut watch, &table, &history, "");
        assert!(!warned(&table));
        let action = table.game.legal_actions()[0];
        table.execute(action).unwrap();
        let deal = table.progress();
        watch.update(
            false,
            false,
            &table.game,
            deal,
            &history,
            String::new,
            || false,
        );
        assert!(!warned(&table), "the warning is off");
        look(&mut watch, &table, &history, "");
        assert!(warned(&table));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
