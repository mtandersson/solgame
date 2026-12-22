//! Input translation only. Legality, dealing and undo belong to the rules engine.
use crate::announcer;
use crate::history::{Attempt, AttemptId, Deal, History, RecordedScore, Variant, Win};
pub use crate::klondike_game::KlondikeGame as Game;
use solgame_core::engine::{
    save::{SaveGame, MAX_ACTIONS},
    Action as SavedAction,
};
use solgame_core::scoring::{Mode as ScoringMode, Score};
use solgame_core::{Destination, DrawProfile, Move, Source, Suit};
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
    pub forty: Option<Box<crate::generic_table::GenericTable>>,
    attempt: Attempt,
    timeline: Vec<SavedAction>,
    next_scoring: ScoringMode,
    scoring: Option<Vec<Score>>,
    observed_win: bool,
    pub autoplay: bool,
    autoplay_enabled: bool,
    finish: VecDeque<Move>,
    pub focus: Spot,
    pub selected: Option<Spot>,
    pub message: &'static str,
    voice: crate::announcer::Voice,
}

impl Table {
    /// What a screen reader or the status bar says now: the last move while
    /// it is fresh, then where focus is (and what is held).
    pub fn announcement(&self) -> String {
        if let Some(forty) = &self.forty {
            return forty.announcement();
        }
        use crate::board::Zone;
        let rules = self.game.rules();
        let at = |spot: Spot| match spot {
            Spot::Stock => announcer::at(rules, Zone::Stock, None),
            Spot::Waste => announcer::at(rules, Zone::Waste, None),
            Spot::Base(suit) => announcer::at(rules, Zone::Foundation(suit), None),
            Spot::Column(column, index) => announcer::at(rules, Zone::Column(column), Some(index)),
        };
        self.voice
            .say(rules, at(self.focus), self.selected.and_then(at))
    }

    pub fn new(seed: u64) -> Self {
        Self::with_draw_profile(seed, DrawProfile::One)
    }

    pub fn with_draw_profile(seed: u64, profile: DrawProfile) -> Self {
        Self::from_game(Game::with_draw_profile(seed, profile))
    }

    /// Start a fresh classic deal with the current saved preference.
    pub fn classic(seed: u64, profile: DrawProfile, mode: ScoringMode) -> Self {
        let game = match mode {
            ScoringMode::Vegas => Game::vegas(seed, profile),
            _ => Game::with_draw_profile(seed, profile),
        };
        let mut table = Self::from_game(game);
        table.set_next_scoring(mode);
        table.scoring = Score::start(table.game.rules().spec(), mode).map(|score| vec![score]);
        table
    }

    pub const fn next_scoring(&self) -> ScoringMode {
        self.next_scoring
    }

    /// The current attempt keeps its original scoring mode.
    pub fn set_next_scoring(&mut self, mode: ScoringMode) {
        self.next_scoring = mode;
    }

    pub fn scoring_mode(&self) -> ScoringMode {
        self.score_snapshot().map_or(ScoringMode::None, Score::mode)
    }

    fn score_snapshot(&self) -> Option<Score> {
        self.scoring.as_ref()?.get(self.game.move_count()).copied()
    }

    fn recorded_score(score: Option<Score>, elapsed_ms: u64) -> Option<RecordedScore> {
        let score = score?;
        let points = score.points(std::time::Duration::from_millis(elapsed_ms));
        match score.mode() {
            ScoringMode::Standard => Some(RecordedScore::Standard(points)),
            ScoringMode::Vegas => Some(RecordedScore::Vegas(points)),
            ScoringMode::None => None,
        }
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
        let scoring = self.next_scoring();
        *self = match self.game.layout() {
            KlondikeLayout::Classic => Self::classic(seed, draw_profile, scoring),
            KlondikeLayout::Thoughtful => Self::thoughtful(seed),
            KlondikeLayout::Whitehead => Self::whitehead(seed),
            KlondikeLayout::Easthaven => Self::easthaven(seed),
            KlondikeLayout::Yukon => Self::yukon(seed),
            KlondikeLayout::Russian => Self::russian(seed),
        };
        self.set_next_scoring(scoring);
        self.inherit_autoplay(auto, true);
    }

    /// Restart the same seeded rules, regardless of the next-deal preference.
    pub fn restart_deal(&mut self) {
        let next = self.next_scoring();
        self.set_next_scoring(self.scoring_mode());
        self.replace_deal(self.game.seed(), self.game.draw_profile());
        self.set_next_scoring(next);
    }

    fn from_game(game: Game) -> Self {
        let deal = Deal {
            variant: Variant::from_game_id(game.game_id().as_str())
                .expect("Klondike family has a history identity"),
            shuffle_version: game.rules().spec().shuffle_revision,
            seed: game.seed(),
        };
        let focus = if game.has_stock() {
            Spot::Stock
        } else {
            Spot::Column(0, 0)
        };
        Self {
            forty: None,
            game,
            attempt: Attempt::start(deal),
            timeline: Vec::new(),
            next_scoring: ScoringMode::None,
            scoring: None,
            observed_win: false,
            autoplay: false,
            autoplay_enabled: false,
            finish: VecDeque::new(),
            focus,
            selected: None,
            message: "Ready to play.",
            voice: Default::default(),
        }
    }

    /// A completed position is terminal for board play. Undo can leave it
    /// even though the attempt still owns its original win record.
    pub fn accepts_moves(&self) -> bool {
        !self.game.is_won()
    }

    fn apply(&mut self, mv: Move) -> bool {
        let Some(action) = self.game.action_for(mv) else {
            return false;
        };
        self.apply_engine(action)
    }

    fn apply_engine(&mut self, action: SavedAction) -> bool {
        if !self.accepts_moves() {
            return false;
        }
        let Ok(events) = self.game.apply_action_with_events(action) else {
            return false;
        };
        crate::feedback::applied(self.game.rules(), &events);
        if let Some(scores) = &mut self.scoring {
            scores.truncate(self.game.move_count());
            let next = scores
                .last()
                .copied()
                .and_then(|score| score.after(self.game.rules().spec(), &events))
                .expect("a scored deal always has one snapshot per accepted action");
            scores.push(next);
        }
        if self.game.move_count() == 1 {
            self.attempt.set_clock_paused(false);
        }
        self.timeline.truncate(self.game.move_count() - 1);
        if self.timeline.len() < MAX_ACTIONS {
            self.timeline.push(action);
        }
        true
    }

    /// The unfinished attempt as a generic save.
    pub fn save(&self) -> io::Result<SaveGame> {
        if self.attempt.has_won() || self.game.is_won() {
            return Err(io::Error::other("Only unfinished attempts can be saved"));
        }
        if self.timeline.len() < self.game.move_count() {
            return Err(io::Error::other(
                "This deal exceeds the checkpoint move limit",
            ));
        }
        Ok(SaveGame {
            deal: self.game.rules().deal_id(),
            attempt: self.attempt.id().to_bytes(),
            elapsed_ms: self.attempt.elapsed_ms(),
            standard_score: self.scoring_mode() == ScoringMode::Standard,
            actions: self.timeline[..self.game.move_count()].to_vec(),
        })
    }

    pub fn from_save(save: SaveGame, history: &History) -> io::Result<Self> {
        let attempt = AttemptId::from_bytes(&save.attempt)
            .ok_or_else(|| io::Error::other("Save has no attempt id"))?;
        use solgame_core::engine::klondike::{VEGAS_DRAW1, VEGAS_DRAW3};
        let mode = match save.deal.game.as_str() {
            VEGAS_DRAW1 | VEGAS_DRAW3 => ScoringMode::Vegas,
            _ if save.standard_score => ScoringMode::Standard,
            _ => ScoringMode::None,
        };
        let mut scoring = Vec::new();
        let rules = save
            .replay_observed(|game, events| {
                if mode != ScoringMode::None {
                    let spec = game.spec();
                    if scoring.is_empty() {
                        scoring.push(Score::start(spec, mode).expect("validated scoring profile"));
                    }
                    let score = scoring.last().copied().unwrap();
                    scoring.push(
                        score
                            .after(spec, events)
                            .expect("same scoring profile throughout replay"),
                    );
                }
            })
            .map_err(|e| io::Error::other(e.to_string()))?;
        if mode != ScoringMode::None && scoring.is_empty() {
            scoring.push(Score::start(rules.spec(), mode).expect("validated scoring profile"));
        }
        let game = Game::from_rules(rules)
            .ok_or_else(|| io::Error::other("Save is not a Klondike-family game"))?;
        if game.is_won() || history.get(attempt)?.is_some() {
            return Err(io::Error::other(
                "This saved attempt already won; start a fresh deal",
            ));
        }
        let mut table = Self::from_game(game);
        table.attempt = Attempt::resume_unwon(attempt, table.attempt.deal(), save.elapsed_ms);
        table.timeline = save.actions;
        table.scoring = (mode != ScoringMode::None).then_some(scoring);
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
        (won && !was_won).then(|| {
            let score = self.score_snapshot();
            self.attempt
                .won_with_score(self.game.move_count() as u64, |elapsed_ms| {
                    Self::recorded_score(score, elapsed_ms)
                })
        })
    }

    pub fn progress(&self) -> Win {
        let mut record = self.attempt.progress(self.game.move_count() as u64);
        record.score = Self::recorded_score(self.score_snapshot(), record.elapsed_ms);
        record
    }
    pub fn set_clock_paused(&mut self, paused: bool) {
        self.attempt
            .set_clock_paused(paused || self.game.move_count() == 0 || self.game.is_won());
    }

    pub fn attempt_state(&self) -> (AttemptId, Option<Win>) {
        let moves = self.game.move_count();
        let open = !self.game.is_won() && !self.attempt.has_won() && moves > 0;
        (self.attempt.id(), open.then(|| self.progress()))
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
    pub fn quick_at(&mut self, spot: Spot, foundation: bool, tableau: bool) -> bool {
        (foundation && self.quick_move_at(spot)) || (tableau && self.quick_tableau_at(spot))
    }
    fn quick_tableau_at(&mut self, spot: Spot) -> bool {
        let Some(from) = spot.source(&self.game) else {
            return false;
        };
        (0..Game::COLUMN_COUNT).any(|i| self.try_transfer(from, Destination::Tableau(i)))
    }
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
    pub fn vegas_stock_exhausted(&self) -> bool {
        self.scoring_mode() == ScoringMode::Vegas
            && self.game.stock_len() == 0
            && !self.game.can_apply(Move::Draw)
    }

    pub fn report_draw_rejection(&mut self) {
        if self.game.has_stock() {
            self.stop_finish();
            self.selected = None;
            crate::feedback::rejected();
            self.message = if self.vegas_stock_exhausted() {
                "All Vegas stock passes used."
            } else {
                "No cards to draw."
            };
        }
    }

    pub(crate) fn try_transfer(&mut self, from: Source, to: Destination) -> bool {
        if !self.apply(Move::Transfer { from, to }) {
            return false;
        }
        self.complete_transfer(to);
        true
    }

    fn complete_transfer(&mut self, to: Destination) {
        self.stop_finish();
        self.selected = None;
        let target = match to {
            Destination::Foundation(suit) => Spot::Base(suit),
            Destination::Tableau(column) => Spot::Column(column, 0),
        };
        self.focus = Spot::numbered(target.ordinal(), &self.game);
        self.message = "Card moved.";
    }

    fn try_explicit_transfer(&mut self, from: Source, to: Destination) -> bool {
        if self.try_transfer(from, to) {
            return true;
        }
        if !self
            .game
            .whitehead_compound(from, to)
            .is_some_and(|action| self.apply_engine(action))
        {
            return false;
        }
        self.complete_transfer(to);
        true
    }

    pub fn drag_transfer(&mut self, from: Spot, to: Spot) {
        self.selected = None;
        self.activate(from);
        if self.selected == Some(from) {
            self.activate(to);
        }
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

    fn explicit_source(&self, spot: Spot) -> Option<Source> {
        if let Spot::Column(column, index) = spot {
            if self.game.is_whitehead() && self.game.can_pick_up_whitehead(column, index) {
                return Some(Source::Tableau { column, index });
            }
        }
        spot.source(&self.game)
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
            if self.explicit_source(spot).is_some() {
                self.selected = Some(spot);
                self.message = "Choose a destination.";
            } else {
                crate::feedback::rejected();
                self.message = "No face-up card here.";
            }
            return;
        };
        if picked.same_pile(spot) {
            self.cancel();
            return;
        }
        if let (Some(from), Some(to)) = (self.explicit_source(picked), spot.destination()) {
            if self.try_explicit_transfer(from, to) {
                return;
            }
        }
        crate::feedback::rejected();
        self.message = "Not a legal move. Choose another pile or press Esc.";
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resume::{Saved, Store};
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

    #[test]
    fn score_follows_legal_moves_redo_and_branch_replacement() {
        let mut table = Table::classic(5, DrawProfile::One, ScoringMode::Standard);
        let move_ace = Move::Transfer {
            from: Source::Tableau {
                column: 2,
                index: 2,
            },
            to: Destination::Foundation(Suit::Hearts),
        };
        assert_eq!(table.progress().score.map(RecordedScore::points), Some(0));
        assert!(table.apply(move_ace));
        assert_eq!(table.progress().score.map(RecordedScore::points), Some(15));
        table.set_next_scoring(ScoringMode::None);
        table.undo();
        assert_eq!(table.progress().score.map(RecordedScore::points), Some(0));
        assert!(!table.apply(Move::Transfer {
            from: Source::Tableau {
                column: 2,
                index: 2
            },
            to: Destination::Tableau(2),
        }));
        assert!(table.can_redo());
        table.redo();
        assert_eq!(table.progress().score.map(RecordedScore::points), Some(15));
        table.undo();
        table.draw();
        assert!(!table.can_redo());
        assert_eq!(table.progress().score.map(RecordedScore::points), Some(0));
        table.replace_deal(5, DrawProfile::Three);
        assert_eq!(table.progress().score.map(RecordedScore::points), None);
        table.set_next_scoring(ScoringMode::Standard);
        assert_eq!(table.progress().score.map(RecordedScore::points), None);
        table.replace_deal(5, DrawProfile::Three);
        assert_eq!(table.progress().score.map(RecordedScore::points), Some(0));
    }

    #[test]
    fn scored_checkpoint_replays_time_and_history_not_current_preference() -> std::io::Result<()> {
        let mut table = Table::classic(5, DrawProfile::One, ScoringMode::Standard);
        assert!(table.apply(Move::Transfer {
            from: Source::Tableau {
                column: 2,
                index: 2
            },
            to: Destination::Foundation(Suit::Hearts),
        }));
        let mut save = table.save()?;
        save.elapsed_ms = 25_000;
        let history = History::new(
            std::env::temp_dir().join(format!("solgame-standard-score-{}", std::process::id())),
        );
        let decoded = SaveGame::decode(&save.encode().map_err(std::io::Error::other)?)
            .map_err(std::io::Error::other)?;
        let resuming = std::time::Instant::now();
        let mut loaded = Table::from_save(decoded, &history)?;
        assert_eq!(loaded.progress().score.map(RecordedScore::points), Some(11));
        assert_eq!(loaded.next_scoring(), ScoringMode::None);
        loaded.undo();
        assert_eq!(loaded.progress().score.map(RecordedScore::points), Some(0));
        loaded.redo();
        assert_eq!(loaded.progress().score.map(RecordedScore::points), Some(11));
        // The resumed clock is running: allow exactly the real time since then.
        let elapsed = loaded.save()?.elapsed_ms;
        let latest = 25_000 + resuming.elapsed().as_millis() as u64;
        assert!((25_000..=latest).contains(&elapsed), "{elapsed} ms");
        save.standard_score = false;
        let mut original = Table::from_save(save, &history)?;
        original.set_next_scoring(ScoringMode::Standard);
        assert_eq!(original.progress().score.map(RecordedScore::points), None);
        original.replace_deal(5, DrawProfile::Three);
        assert_eq!(
            original.progress().score.map(RecordedScore::points),
            Some(0)
        );
        Ok(())
    }

    #[test]
    fn auto_and_finish_use_the_same_scoring_events_as_manual_moves() {
        let mut auto = Table::classic(5, DrawProfile::One, ScoringMode::Standard);
        auto.inherit_autoplay(true, true);
        auto.tick_autoplay();
        assert!(auto.game.move_count() > 0);
        assert!(auto.progress().score.map(RecordedScore::points).unwrap() > 0);

        let mut finish = replay_into(
            Table::classic(5, DrawProfile::One, ScoringMode::Standard),
            true,
        );
        let prior = finish.progress().score.map(RecordedScore::points).unwrap();
        finish.toggle_finish();
        assert!(finish.is_finishing());
        while finish.is_finishing() {
            finish.tick_finish();
        }
        assert!(finish.game.is_won());
        assert!(finish.progress().score.map(RecordedScore::points).unwrap() > prior);
    }

    #[test]
    fn scored_win_records_frozen_points_once_and_replay_starts_a_new_attempt() -> io::Result<()> {
        let mut table = Table::classic(5, DrawProfile::One, ScoringMode::Standard);
        let id = table.attempt.id();
        table.attempt = Attempt::resume_unwon(id, table.history_deal(), 25_000);
        table.attempt.set_clock_paused(true);
        let mut table = replay_into(table, false);
        assert!(table.game.is_won());
        let win = table.observe_win().unwrap();
        assert_eq!(win.score, Some(RecordedScore::Standard(486)));
        let dir = std::env::temp_dir().join(format!("solgame-scored-win-{}", id.key()));
        let history = History::new(dir.clone());
        assert!(history.record(win)?);
        table.undo();
        assert_eq!(table.observe_win(), None);
        assert!(table.attempt_state().1.is_none());
        table.redo();
        assert_eq!(table.observe_win(), Some(win));
        assert!(!history.record(win)?);
        assert_eq!(history.all_wins()?, vec![win]);

        table.replace_deal(5, DrawProfile::One);
        let mut replayed = replay_into(table, false);
        let replayed_win = replayed.observe_win().unwrap();
        assert_ne!(replayed_win.attempt, id);
        assert_eq!(replayed_win.score, Some(RecordedScore::Standard(490)));
        assert!(history.record(replayed_win)?);
        assert_eq!(
            history
                .summary()?
                .for_variant(Variant::KlondikeDrawOne)
                .best_score,
            Some(RecordedScore::Standard(490))
        );
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn vegas_restarts_its_exact_deal_and_resumes_without_an_active_time_charge() -> io::Result<()> {
        for (profile, action_count) in [(DrawProfile::One, 24), (DrawProfile::Three, 26)] {
            let history = History::new(std::env::temp_dir().join(format!(
                "solgame-checkpoint-vegas-{}",
                AttemptId::new().key()
            )));
            let mut table = Table::classic(5, profile, ScoringMode::Vegas);
            assert_eq!(table.progress().score, Some(RecordedScore::Vegas(-52)));
            for _ in 0..action_count {
                assert!(table.try_draw());
            }
            assert!(table.vegas_stock_exhausted());
            table.draw();
            assert_eq!(table.message, "All Vegas stock passes used.");
            assert_eq!(table.progress().moves, action_count);
            table.undo();
            assert!(!table.vegas_stock_exhausted());
            table.redo();
            assert!(table.vegas_stock_exhausted());

            let mut save = table.save()?;
            assert!(!save.standard_score);
            save.elapsed_ms = 500_000;
            let mut resumed = Table::from_save(save.clone(), &history)?;
            assert_eq!(resumed.save()?.deal, save.deal);
            assert_eq!(resumed.progress().score, Some(RecordedScore::Vegas(-52)));
            assert!(resumed.vegas_stock_exhausted());
            resumed.set_next_scoring(ScoringMode::Standard);
            resumed.restart_deal();
            assert_eq!(resumed.save()?.deal, save.deal);
            assert_ne!(resumed.save()?.attempt, save.attempt);
            assert_eq!(resumed.next_scoring(), ScoringMode::Standard);
            assert!(!resumed.vegas_stock_exhausted());
            resumed.replace_deal(5, profile);
            assert_eq!(resumed.progress().score, Some(RecordedScore::Standard(0)));
            assert_ne!(resumed.save()?.deal.game, save.deal.game);
        }
        Ok(())
    }

    fn replay_known_deal(stop_when_finishable: bool) -> Table {
        replay_into(Table::new(5), stop_when_finishable)
    }

    fn replay_into(mut table: Table, stop_when_finishable: bool) -> Table {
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
        let checkpoint = table.save()?;
        assert_eq!(checkpoint.actions, vec![SavedAction::Draw]);
        let dir = std::env::temp_dir().join(format!(
            "solgame-checkpoint-table-{}-{:?}",
            std::process::id(),
            checkpoint.attempt
        ));
        let path = dir.join("checkpoint");
        let store = Store::new(path.clone());
        let history = History::new(dir.join("history"));
        store.save_generic(&checkpoint)?;
        let Some(Saved::Generic(on_disk)) = store.load_any()? else {
            panic!("wrong save kind")
        };
        let mut resumed = Table::from_save(on_disk, &history)?;
        assert_eq!(resumed.game, table.game);
        assert!(!resumed.can_redo());
        assert!(table.can_redo());
        table.redo();
        assert_eq!(table.save()?.actions.len(), 2);
        table.undo();
        assert_eq!(resumed.save()?.attempt, checkpoint.attempt);
        assert!(resumed.save()?.elapsed_ms >= checkpoint.elapsed_ms);
        resumed.undo();
        assert_eq!(
            resumed.game,
            Game::with_draw_profile(42, DrawProfile::Three)
        );
        assert!(resumed.save()?.actions.is_empty());
        assert_ne!(
            Table::with_draw_profile(42, DrawProfile::Three)
                .save()?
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
        assert!(table.save().is_err());
        table.undo();
        assert!(table.save().is_err());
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

    #[test]
    fn klondike_announces_focus_then_the_move_and_never_names_face_down_cards() {
        let mut table = Table::new(5);
        assert_eq!(table.announcement(), "Stock, 24 cards");
        table.draw();
        assert_eq!(table.announcement(), "Drew Eight of clubs. Stock, 23 cards");
        // The same text on a redraw, and gone once focus moves on.
        assert_eq!(table.announcement(), "Drew Eight of clubs. Stock, 23 cards");
        table.focus = Spot::Column(1, 0);
        assert_eq!(table.announcement(), "Face-down card, column 2");
        table.focus = Spot::Column(1, 1);
        assert_eq!(table.announcement(), "Three of diamonds, column 2, face up");
        table.focus = Spot::Base(Suit::Hearts);
        assert_eq!(
            table.announcement(),
            "Hearts foundation, empty, takes the ace of hearts"
        );
        table.focus = Spot::Waste;
        assert_eq!(table.announcement(), "Eight of clubs, waste, face up");
        // Undoing the draw does not announce the undone move again.
        table.undo();
        assert!(!table.announcement().contains("Drew"));
    }

    #[test]
    fn undoing_the_second_move_does_not_announce_the_first_again() {
        let mut table = Table::new(5);
        table.draw();
        assert!(table.announcement().starts_with("Drew "));
        table.draw();
        let second = table.announcement();
        assert!(second.starts_with("Drew "), "{second}");
        table.undo();
        let after = table.announcement();
        assert!(!after.contains("Drew"), "{after}");
        // Redo replays a move without the engine's events, so it stays quiet
        // rather than repeating a stale sentence.
        table.redo();
        assert!(!table.announcement().contains("Drew"));
    }

    #[test]
    fn klondike_names_what_is_held_when_focus_is_elsewhere() {
        let mut table = Table::new(5);
        table.draw();
        // The status bar reads it every frame, which pins the move to this focus.
        assert!(table.announcement().starts_with("Drew "));
        table.activate(Spot::Waste);
        assert!(table.selected.is_some());
        assert_eq!(
            table.announcement(),
            "Eight of clubs, waste, face up, selected"
        );
        table.focus = Spot::Column(1, 1);
        assert_eq!(
            table.announcement(),
            "Three of diamonds, column 2, face up, holding Eight of clubs"
        );
    }
}
