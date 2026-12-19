//! Input translation only. Legality, dealing and undo belong to the rules engine.
use crate::history::{Attempt, AttemptId, Deal, History, Variant, Win};
use crate::resume::{Action as SavedAction, Checkpoint, Profile, MAX_ACTIONS};
use solgame_core::{Destination, DrawProfile, Game, Move, Source, Suit};
use std::collections::VecDeque;
use std::io;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spot {
    Stock,
    Waste,
    Base(Suit),
    Column(usize, usize),
}

impl Spot {
    pub fn same_pile(self, other: Self) -> bool {
        match (self, other) {
            (Self::Column(a, _), Self::Column(b, _)) => a == b,
            _ => self == other,
        }
    }

    fn source(self, game: &Game) -> Option<Source> {
        match self {
            Self::Waste if !game.waste().is_empty() => Some(Source::Waste),
            Self::Base(s) if !game.is_whitehead() && !game.foundation(s).is_empty() => {
                Some(Source::Foundation(s))
            }
            Self::Column(c, i)
                if if game.is_whitehead() {
                    game.is_movable_run(c, i)
                } else {
                    game.column(c).get(i).is_some_and(|t| t.face_up)
                } =>
            {
                Some(Source::Tableau {
                    column: c,
                    index: i,
                })
            }
            _ => None,
        }
    }

    fn destination(self) -> Option<Destination> {
        match self {
            Self::Base(s) => Some(Destination::Foundation(s)),
            Self::Column(c, _) => Some(Destination::Tableau(c)),
            _ => None,
        }
    }

    fn available(self, game: &Game) -> bool {
        match self {
            Self::Stock => game.has_stock(),
            Self::Waste => game.has_waste(),
            _ => true,
        }
    }

    fn ordinal(self) -> usize {
        match self {
            Self::Stock => 0,
            Self::Waste => 1,
            Self::Base(s) => 2 + Suit::ALL.iter().position(|v| *v == s).unwrap(),
            Self::Column(c, _) => 6 + c,
        }
    }

    fn numbered(n: usize, game: &Game) -> Self {
        match n {
            0 => Self::Stock,
            1 => Self::Waste,
            2..=5 => Self::Base(Suit::ALL[n - 2]),
            _ => Self::Column(n - 6, game.column(n - 6).len().saturating_sub(1)),
        }
    }
}

pub struct Table {
    pub game: Game,
    pub shared: Option<Box<crate::generic_table::GenericTable>>,
    attempt: Attempt,
    timeline: Vec<SavedAction>,
    observed_win: bool,
    pub autoplay: bool,
    autoplay_enabled: bool,
    finish: VecDeque<Move>,
    pub focus: Spot,
    pub selected: Option<Spot>,
    pub message: &'static str,
}

impl Table {
    pub fn new(seed: u64) -> Self {
        Self::with_draw_profile(seed, DrawProfile::One)
    }

    pub fn with_draw_profile(seed: u64, profile: DrawProfile) -> Self {
        Self::from_game(Game::with_draw_profile(seed, profile))
    }

    pub fn thoughtful(seed: u64) -> Self {
        Self::from_game(Game::thoughtful(seed))
    }

    pub fn whitehead(seed: u64) -> Self {
        Self::from_game(Game::whitehead(seed))
    }

    pub fn easthaven(seed: u64) -> Self {
        Self::from_game(Game::easthaven(seed))
    }

    pub fn yukon(seed: u64) -> Self {
        Self::from_game(Game::yukon(seed))
    }

    pub fn russian(seed: u64) -> Self {
        Self::from_game(Game::russian(seed))
    }

    /// Replace the board, preserving the explicit autoplay choice but not a
    /// transient Finish plan or undo timeline. Confirmation is caller policy.
    pub fn replace_deal(&mut self, seed: u64, draw_profile: DrawProfile) {
        use solgame_core::KlondikeLayout;
        let auto = self.autoplay_enabled();
        *self = match self.game.layout() {
            KlondikeLayout::Classic => Self::with_draw_profile(seed, draw_profile),
            KlondikeLayout::Thoughtful => Self::thoughtful(seed),
            KlondikeLayout::Whitehead => Self::whitehead(seed),
            KlondikeLayout::Easthaven => Self::easthaven(seed),
            KlondikeLayout::Yukon => Self::yukon(seed),
            KlondikeLayout::Russian => Self::russian(seed),
        };
        self.inherit_autoplay(auto, true);
    }

    fn profile(game: &Game) -> Profile {
        use solgame_core::KlondikeLayout;
        match game.layout() {
            KlondikeLayout::Yukon => Profile::Yukon,
            KlondikeLayout::Russian => Profile::Russian,
            KlondikeLayout::Easthaven => Profile::Easthaven,
            KlondikeLayout::Whitehead => Profile::Whitehead,
            KlondikeLayout::Thoughtful => Profile::Thoughtful,
            KlondikeLayout::Classic => Profile::Klondike(game.draw_profile()),
        }
    }

    fn from_game(game: Game) -> Self {
        let deal = Deal {
            variant: match Self::profile(&game) {
                Profile::Klondike(DrawProfile::One) => Variant::KlondikeDrawOne,
                Profile::Klondike(DrawProfile::Three) => Variant::KlondikeDrawThree,
                Profile::Thoughtful => Variant::Thoughtful,
                Profile::Whitehead => Variant::Whitehead,
                Profile::Easthaven => Variant::Easthaven,
                Profile::Yukon => Variant::Yukon,
                Profile::Russian => Variant::Russian,
                _ => unreachable!("Klondike controller profile"),
            },
            shuffle_version: Game::SHUFFLE_VERSION,
            seed: game.seed(),
        };
        let focus = if game.has_stock() {
            Spot::Stock
        } else {
            Spot::Column(0, 0)
        };
        Self {
            shared: None,
            game,
            attempt: Attempt::start(deal),
            timeline: Vec::new(),
            observed_win: false,
            autoplay: false,
            autoplay_enabled: false,
            finish: VecDeque::new(),
            focus,
            selected: None,
            message: "Ready to play.",
        }
    }

    /// A completed position is terminal for board play. Undo can leave it
    /// even though the attempt still owns its original win record.
    pub fn accepts_moves(&self) -> bool {
        !self.game.is_won()
    }

    fn apply(&mut self, mv: Move) -> bool {
        if !self.accepts_moves() || self.game.apply(mv).is_err() {
            return false;
        }
        if self.game.move_count() == 1 {
            self.attempt.set_clock_paused(false);
        }
        self.timeline.truncate(self.game.move_count() - 1);
        if self.timeline.len() < MAX_ACTIONS {
            self.timeline.push(SavedAction::Klondike(mv));
        }
        true
    }

    pub fn checkpoint(&self) -> io::Result<Checkpoint> {
        if self.attempt.has_won() || self.game.is_won() {
            return Err(io::Error::other("Only unfinished attempts can be saved"));
        }
        if self.timeline.len() < self.game.move_count() {
            return Err(io::Error::other(
                "This deal exceeds the checkpoint move limit",
            ));
        }
        Ok(Checkpoint {
            attempt: self.attempt.id(),
            profile: Self::profile(&self.game),
            shuffle_version: Game::SHUFFLE_VERSION,
            seed: self.game.seed(),
            elapsed_ms: self.attempt.elapsed_ms(),
            actions: self.timeline[..self.game.move_count()].to_vec(),
        })
    }

    pub fn from_checkpoint(
        checkpoint: Checkpoint,
        game: Game,
        history: &History,
    ) -> io::Result<Self> {
        if game.is_won() || history.get(checkpoint.attempt)?.is_some() {
            return Err(io::Error::other(
                "This saved attempt already won; start a fresh deal",
            ));
        }
        if Self::profile(&game) != checkpoint.profile || game.seed() != checkpoint.seed {
            return Err(io::Error::other(
                "Checkpoint does not match the resumed game",
            ));
        }
        let mut table = Self::from_game(game);
        table.attempt = Attempt::resume_unwon(
            checkpoint.attempt,
            table.attempt.deal(),
            checkpoint.elapsed_ms,
        );
        table.timeline = checkpoint.actions;
        table.message = "Saved deal resumed.";
        Ok(table)
    }

    #[doc(hidden)]
    pub fn history_deal(&self) -> Deal {
        self.attempt.deal()
    }

    /// Poll after applying frame input and automatic moves. Undo resets only
    /// the transition detector, not the identity or original statistics.
    pub fn observe_win(&mut self) -> Option<Win> {
        let won = self.game.is_won();
        let was_won = std::mem::replace(&mut self.observed_win, won);
        (won && !was_won).then(|| self.attempt.won(self.game.move_count() as u64))
    }

    pub fn progress(&self) -> Win {
        self.attempt.progress(self.game.move_count() as u64)
    }
    pub fn set_clock_paused(&mut self, paused: bool) {
        self.attempt
            .set_clock_paused(paused || self.game.move_count() == 0 || self.game.is_won());
    }

    pub fn attempt_state(&self) -> (AttemptId, Option<Win>) {
        let moves = self.game.move_count();
        let open = !self.game.is_won() && !self.attempt.has_won() && moves > 0;
        (
            self.attempt.id(),
            open.then(|| self.attempt.progress(moves as u64)),
        )
    }

    pub fn is_finishing(&self) -> bool {
        self.finish_remaining() != 0
    }

    pub fn finish_remaining(&self) -> usize {
        self.finish.len()
    }

    pub fn stop_finish(&mut self) {
        if self.is_finishing() {
            self.finish.clear();
            self.message = "Finish stopped.";
        }
    }

    pub fn toggle_finish(&mut self) {
        if self.is_finishing() {
            self.stop_finish();
        } else if let Some(plan) = self.game.finish_plan() {
            self.finish = plan.into();
            self.autoplay = false;
            self.selected = None;
            self.message = "Finishing. Press Esc or click to stop.";
        } else {
            self.message = "No complete finish available.";
        }
    }

    pub fn tick_finish(&mut self) {
        if let Some(mv) = self.finish.pop_front() {
            if self.apply(mv) {
                self.focus = Spot::numbered(self.focus.ordinal(), &self.game);
            } else {
                self.finish.clear();
                self.message = "Finish stopped: the board has changed.";
            }
        }
    }

    pub fn change_pile(&mut self, step: i32) {
        let n = (self.focus.ordinal() as i32 + step).rem_euclid(13) as usize;
        let mut spot = Spot::numbered(n, &self.game);
        if step != 0 {
            while !spot.available(&self.game) {
                let next = (spot.ordinal() as i32 + step.signum()).rem_euclid(13) as usize;
                spot = Spot::numbered(next, &self.game);
            }
        }
        self.focus = spot;
    }

    pub fn change_depth(&mut self, step: i32) {
        if let Spot::Column(c, i) = self.focus {
            let cards = self.game.column(c);
            if let Some(first) = cards.iter().position(|t| t.face_up) {
                let last = cards.len() - 1;
                self.focus = Spot::Column(
                    c,
                    (i as i32 + step).clamp(first as i32, last as i32) as usize,
                );
            }
        }
    }

    pub fn autoplay_enabled(&self) -> bool {
        self.autoplay_enabled
    }

    pub fn inherit_autoplay(&mut self, enabled: bool, start: bool) {
        self.autoplay_enabled = enabled;
        self.autoplay = enabled && start && !self.game.is_won();
    }

    pub fn toggle_autoplay(&mut self) {
        self.stop_finish();
        self.inherit_autoplay(!self.autoplay_enabled, true);
        self.selected = None;
        self.message = if self.autoplay_enabled {
            "Safe autoplay on."
        } else {
            "Safe autoplay off."
        };
    }

    pub fn tick_autoplay(&mut self) {
        if self.is_finishing() || !self.autoplay || self.selected.is_some() {
            return;
        }
        if let Some(mv) = self.game.safe_foundation_move() {
            if self.apply(mv) {
                self.focus = Spot::numbered(self.focus.ordinal(), &self.game);
                self.message = "Safe card moved to foundation.";
            }
        }
    }

    pub fn quick_move(&mut self) {
        self.stop_finish();
        self.quick_move_at(self.selected.unwrap_or(self.focus));
    }

    /// The pointer supplies an exact source; never fall back to focus or selection.
    pub fn quick_move_at(&mut self, spot: Spot) -> bool {
        let Some(mv) = spot
            .source(&self.game)
            .and_then(|src| self.game.foundation_move(src))
        else {
            return false;
        };
        if !self.apply(mv) {
            return false;
        }
        self.stop_finish();
        self.selected = None;
        self.focus = Spot::numbered(self.focus.ordinal(), &self.game);
        self.message = "Card moved to foundation.";
        true
    }

    pub fn cancel(&mut self) {
        self.stop_finish();
        self.selected = None;
        self.message = "Selection cleared.";
    }

    pub fn draw(&mut self) {
        if !self.try_draw() {
            self.report_draw_rejection();
        }
    }

    pub(crate) fn try_draw(&mut self) -> bool {
        if !self.game.has_stock() || !self.apply(Move::Draw) {
            return false;
        }
        self.stop_finish();
        self.selected = None;
        self.message = if self.game.is_easthaven() {
            "Stock row dealt."
        } else {
            "Stock played."
        };
        true
    }

    /// Keep a failed graphical draw's feedback separate from the typed action.
    pub fn report_draw_rejection(&mut self) {
        if self.game.has_stock() {
            self.stop_finish();
            self.selected = None;
            self.message = "No cards to draw.";
        }
    }

    pub(crate) fn try_transfer(&mut self, from: Source, to: Destination) -> bool {
        if !self.apply(Move::Transfer { from, to }) {
            return false;
        }
        self.stop_finish();
        self.selected = None;
        let target = match to {
            Destination::Foundation(suit) => Spot::Base(suit),
            Destination::Tableau(column) => Spot::Column(column, 0),
        };
        self.focus = Spot::numbered(target.ordinal(), &self.game);
        self.message = "Card moved.";
        true
    }

    pub fn undo(&mut self) {
        self.stop_finish();
        self.autoplay = false;
        self.selected = None;
        self.message = if self.game.undo() {
            "Move undone."
        } else {
            "Nothing to undo."
        };
        self.focus = Spot::numbered(self.focus.ordinal(), &self.game);
    }
    pub fn redo(&mut self) {
        self.stop_finish();
        self.autoplay = false;
        self.selected = None;
        self.message = if self.game.redo() {
            "Move redone."
        } else {
            "Nothing to redo."
        };
        self.focus = Spot::numbered(self.focus.ordinal(), &self.game);
    }
    pub fn can_redo(&self) -> bool {
        self.game.can_redo()
    }

    pub fn activate(&mut self, spot: Spot) {
        if !self.accepts_moves() || !spot.available(&self.game) {
            return;
        }
        self.stop_finish();
        self.focus = spot;
        if spot == Spot::Stock {
            self.draw();
            return;
        }
        let Some(picked) = self.selected else {
            if spot.source(&self.game).is_some() {
                self.selected = Some(spot);
                self.message = "Choose a destination.";
            } else {
                self.message = "No face-up card here.";
            }
            return;
        };
        if picked.same_pile(spot) {
            self.cancel();
            return;
        }
        if let (Some(from), Some(to)) = (picked.source(&self.game), spot.destination()) {
            if self.try_transfer(from, to) {
                return;
            }
        }
        self.message = "Not a legal move. Choose another pile or press Esc.";
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resume::{Resumed, Store};
    #[test]
    fn opt_in_undo_and_quick_move() {
        let mut t = Table::new(5);
        t.tick_autoplay();
        t.quick_move(); // Stock focus is never a foundation transfer.
        assert_eq!(t.game.move_count(), 0);
        t.toggle_autoplay();
        t.tick_autoplay();
        assert_eq!(t.game.move_count(), 1);
        t.undo();
        t.tick_autoplay();
        assert_eq!(t.game.move_count(), 0);
        t.activate(Spot::Column(2, 2)); // seed 5: exposed heart ace
        t.change_pile(1);
        t.quick_move();
        assert_eq!(t.game.foundation(Suit::Hearts).len(), 1);
        assert!(t.selected.is_none());
    }
    #[test]
    fn traverses_all_piles_both_ways() {
        let mut t = Table::new(10);
        let mut seen = [false; 13];
        for _ in 0..13 {
            seen[t.focus.ordinal()] = true;
            t.change_pile(1);
        }
        assert!(seen.into_iter().all(|v| v));
        assert_eq!(t.focus, Spot::Stock);
        t.change_pile(-1);
        assert!(matches!(t.focus, Spot::Column(6, _)));
    }
    #[test]
    fn keyboard_stock_undo_and_cancel() {
        let mut t = Table::new(10);
        t.activate(t.focus);
        assert_eq!(t.game.waste().len(), 1);
        t.change_pile(1);
        t.activate(t.focus);
        assert_eq!(t.selected, Some(Spot::Waste));
        t.undo();
        assert_eq!(t.selected, None);
        assert!(t.game.waste().is_empty());
    }
    #[test]
    fn transfer_uses_engine_then_undo_restores_board() {
        for seed in 0..100 {
            let mut t = Table::new(seed);
            for src in 0..7 {
                let i = t.game.column(src).len() - 1;
                for dst in 0..7 {
                    if !t.game.can_apply(Move::Transfer {
                        from: Source::Tableau {
                            column: src,
                            index: i,
                        },
                        to: Destination::Tableau(dst),
                    }) {
                        continue;
                    }
                    let card = t.game.column(src)[i].card;
                    t.activate(Spot::Column(src, i));
                    t.activate(Spot::Column(dst, 0));
                    assert_eq!(t.selected, None);
                    assert_eq!(t.game.column(dst).last().unwrap().card, card);
                    t.undo();
                    assert_eq!(t.game.column(src)[i].card, card);
                    return;
                }
            }
        }
        panic!("no move on any test deal");
    }

    fn replay_known_deal(stop_when_finishable: bool) -> Table {
        let mut table = Table::new(5);
        // Replay the shared winning deal using only actions exposed in the keyboard UI.
        for token in
            include_str!("../../solgame-core/tests/fixtures/seed-5.replay").split_whitespace()
        {
            if stop_when_finishable && table.game.finish_plan().is_some_and(|p| p.len() >= 2) {
                return table;
            }
            if token == "D" {
                table.draw();
                continue;
            }
            let (src, dst) = token.split_once('>').unwrap();
            let position = |name: &str| -> usize {
                match name {
                    "W" => 1,
                    "C" => 2,
                    "D" => 3,
                    "H" => 4,
                    "S" => 5,
                    column => 5 + column.parse::<usize>().unwrap(),
                }
            };
            let (pile, index) = src.split_once('.').map_or((src, None), |(p, i)| {
                (p, Some(i.parse::<usize>().unwrap() - 1))
            });
            while table.focus.ordinal() != position(pile) {
                table.change_pile(1);
            }
            if let Spot::Column(c, _) = table.focus {
                let top = table.game.column(c).len() - 1;
                // Down and up on an active column are the only way to choose the substack.
                for _ in 0..top {
                    table.change_depth(1);
                }
                for _ in index.unwrap_or(top)..top {
                    table.change_depth(-1);
                }
            }
            table.activate(table.focus);
            assert!(table.selected.is_some(), "unselectable source at {token}");
            while table.focus.ordinal() != position(dst) {
                table.change_pile(1);
            }
            table.activate(table.focus);
            assert_eq!(table.selected, None, "transfer rejected at {token}");
        }
        assert!(!stop_when_finishable, "no finishable position found");
        table
    }

    #[test]
    fn draw_three_save_resume_keeps_board_undo_time_and_attempt_id() -> io::Result<()> {
        let mut table = Table::with_draw_profile(42, DrawProfile::Three);
        table.draw();
        table.draw();
        table.undo();
        let checkpoint = table.checkpoint()?;
        assert_eq!(checkpoint.actions, vec![SavedAction::Klondike(Move::Draw)]);
        let dir = std::env::temp_dir().join(format!(
            "solgame-checkpoint-table-{}-{:?}",
            std::process::id(),
            checkpoint.attempt
        ));
        let path = dir.join("checkpoint");
        let store = Store::new(path.clone());
        let history = History::new(dir.join("history"));
        store.save(&checkpoint)?;
        let (checkpoint_disk, Resumed::Klondike(game)) = store.load()?.unwrap() else {
            panic!("wrong engine")
        };
        let mut resumed = Table::from_checkpoint(checkpoint_disk, game, &history)?;
        assert_eq!(resumed.game, table.game);
        assert!(!resumed.can_redo());
        assert!(table.can_redo());
        table.redo();
        assert_eq!(table.checkpoint()?.actions.len(), 2);
        table.undo();
        assert_eq!(resumed.checkpoint()?.attempt, checkpoint.attempt);
        assert!(resumed.checkpoint()?.elapsed_ms >= checkpoint.elapsed_ms);
        resumed.undo();
        assert_eq!(
            resumed.game,
            Game::with_draw_profile(42, DrawProfile::Three)
        );
        assert!(resumed.checkpoint()?.actions.is_empty());
        assert_ne!(
            Table::with_draw_profile(42, DrawProfile::Three)
                .checkpoint()?
                .attempt,
            checkpoint.attempt
        );
        std::fs::remove_file(path)?;
        std::fs::remove_dir(dir)
    }

    #[test]
    fn completed_deal_rejects_foundation_returns_until_undo() {
        let mut table = replay_known_deal(false);
        let before = table.game.clone();
        let from = Source::Foundation(Suit::Clubs);
        let to = Destination::Tableau(0);
        table.activate(Spot::Base(Suit::Clubs));
        assert!(table.selected.is_none());
        assert!(!table.try_transfer(from, to));
        assert_eq!(table.game, before);
        table.undo();
        assert!(table.accepts_moves());
        table.redo();
        assert_eq!(table.game, before);
        assert!(!table.try_transfer(from, to));
        table.undo();
        // One of the other three kings can still move to an empty column.
        assert!(Suit::ALL.into_iter().any(|suit| (0..Game::COLUMN_COUNT)
            .any(|i| table.try_transfer(Source::Foundation(suit), Destination::Tableau(i)))));
    }

    #[test]
    fn complete_known_deal_via_keyboard_controls() {
        let mut table = replay_known_deal(false);
        assert!(table.game.is_won());
        let win = table.observe_win().unwrap();
        assert_eq!(win.deal.seed, 5);
        assert_eq!(win.deal.variant, Variant::KlondikeDrawOne);
        assert_eq!(win.moves, table.game.move_count() as u64);
        assert_eq!(table.observe_win(), None);
        assert!(table.checkpoint().is_err());
        table.undo();
        assert!(table.checkpoint().is_err());
        assert_eq!(table.observe_win(), None);
        table.toggle_finish();
        table.tick_finish();
        assert_eq!(table.observe_win(), Some(win));
        let mut replay = replay_known_deal(false);
        assert_ne!(replay.observe_win().unwrap().attempt, win.attempt);
    }

    #[test]
    fn new_deal_discards_an_actual_finish_plan_but_keeps_explicit_auto_choice() {
        let mut table = replay_known_deal(true);
        table.toggle_autoplay();
        table.toggle_finish();
        assert!(table.is_finishing() && table.autoplay_enabled() && !table.autoplay);
        table.replace_deal(6, DrawProfile::One);
        assert_eq!(table.game.seed(), 6);
        assert!(table.autoplay_enabled() && table.autoplay);
        assert_eq!(table.finish_remaining(), 0);
        table.tick_finish();
        assert_eq!(table.game.move_count(), 0);
    }

    #[test]
    fn finish_is_explicit_steps_once_and_stays_stopped_after_manual_input() {
        let mut table = replay_known_deal(true);
        let before = table.game.clone();
        let moves = before.move_count();
        table.tick_finish();
        assert_eq!(table.game, before);
        table.toggle_autoplay();
        table.toggle_finish();
        assert!(!table.autoplay);
        assert!(table.is_finishing());
        assert_eq!(table.game, before);
        table.tick_finish();
        assert_eq!(table.game.move_count(), moves + 1);
        table.cancel();
        table.tick_finish();
        assert_eq!(table.game.move_count(), moves + 1);
        table.toggle_finish();
        table.undo();
        table.tick_finish();
        assert!(!table.is_finishing());
        assert_eq!(table.game, before);
        table.toggle_finish();
        while table.is_finishing() {
            table.tick_finish();
        }
        assert!(table.game.is_won());
    }
}
