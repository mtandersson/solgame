use macroquad::prelude::Rect;
use solgame_app::auto_pacing::AutoPacing;
use solgame_app::history::{AttemptId, Win};
use solgame_app::resume::{Action as SavedAction, Checkpoint, Profile, Timeline};
use solgame_app::{
    board::{BoardLayout, Zone},
    spider_game::{SpiderGame as Game, SpiderProfile},
};
use solgame_core::engine::{assist, Game as _};
use solgame_core::spider::{Action, TableauCard, COLUMN_COUNT};
use solgame_core::Card;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot(pub Zone, pub usize);

impl SpiderTable {
    /// What a screen reader or the status bar says now: the last move while
    /// it is fresh, then where focus is (and what is held).
    pub fn announcement(&self) -> String {
        let rules = self.game.rules();
        let at = |spot: Spot| {
            let index = matches!(spot.0, Zone::Column(_)).then_some(spot.1);
            solgame_app::announcer::at(rules, spot.0, index)
        };
        self.voice
            .say(rules, at(self.focus), self.selected.and_then(at))
    }
}

pub struct SpiderTable {
    pub game: Game,
    timeline: Timeline,
    auto: AutoPacing,
    autoplay: bool,
    pub focus: Spot,
    pub selected: Option<Spot>,
    pub message: &'static str,
    voice: solgame_app::announcer::Voice,
}

#[derive(Clone, Copy)]
struct StockShape {
    stock: usize,
    completed: u8,
    heights: [usize; COLUMN_COUNT],
    columns: usize,
}

impl StockShape {
    fn capture(game: &Game) -> Self {
        Self {
            stock: game.stock_len(),
            completed: game.completed_runs(),
            heights: std::array::from_fn(|i| game.columns().get(i).map_or(0, Vec::len)),
            columns: game.columns().len(),
        }
    }

    /// The landed game must contain exactly one surviving new card per
    /// column. A completed run can consume a newly dealt card: do not infer
    /// a face or a target in that case.
    fn ordinary_row_to(self, next: Self) -> bool {
        self.columns == next.columns
            && self.stock.checked_sub(self.columns) == Some(next.stock)
            && self.completed == next.completed
            && self
                .heights
                .into_iter()
                .zip(next.heights)
                .take(self.columns)
                .all(|(before, after)| before > 0 && before.checked_add(1) == Some(after))
    }
}

impl SpiderTable {
    pub fn new(seed: u64) -> Self {
        Self::with_profile(seed, SpiderProfile::OneSuit)
    }
    pub fn with_profile(seed: u64, profile: SpiderProfile) -> Self {
        Self {
            game: Game::with_profile(seed, profile),
            timeline: Timeline::new_spider(profile, seed),
            auto: AutoPacing::default(),
            autoplay: false,
            focus: Spot(Zone::Stock, 0),
            selected: None,
            message: "Move descending runs. Fill every column before dealing a stock row.",
            voice: Default::default(),
        }
    }
    pub fn progress(&self) -> solgame_app::history::Win {
        self.timeline.progress()
    }
    pub fn set_clock_paused(&mut self, paused: bool) {
        self.timeline.set_clock_paused(paused || self.game.is_won());
    }

    pub fn attempt_state(&self) -> (AttemptId, Option<Win>) {
        self.timeline.attempt_state(self.game.is_won())
    }

    pub fn observe_win(&mut self) -> Option<Win> {
        self.timeline.observe_win(self.game.is_won())
    }

    pub fn checkpoint(&self) -> io::Result<Checkpoint> {
        self.timeline.checkpoint(self.game.is_won())
    }

    pub fn from_checkpoint(checkpoint: Checkpoint, game: Game) -> io::Result<Self> {
        if checkpoint.profile != Profile::from_spider(game.profile())
            || checkpoint.seed != game.seed()
        {
            return Err(io::Error::other(
                "Checkpoint does not match the resumed game",
            ));
        }
        if game.is_won() {
            return Err(io::Error::other("Only unfinished attempts can be resumed"));
        }
        let timeline = Timeline::from_spider_checkpoint(game.profile(), checkpoint)?;
        Ok(Self {
            game,
            timeline,
            auto: AutoPacing::default(),
            autoplay: false,
            focus: Spot(Zone::Stock, 0),
            selected: None,
            message: "Saved deal resumed.",
            voice: Default::default(),
        })
    }

    pub fn layout(&self) -> BoardLayout {
        if self.game.profile() == SpiderProfile::Spiderette {
            BoardLayout::SPIDERETTE
        } else {
            BoardLayout::SPIDER
        }
    }

    pub fn cancel(&mut self) {
        self.auto.interrupt(&mut self.autoplay);
        self.selected = None;
    }
    pub fn undo(&mut self) {
        self.auto.clear_stall();
        self.auto.pause(&mut self.autoplay);
        crate::run_clear::clear();
        self.message = if self.game.undo() {
            self.timeline.undone();
            "Move undone."
        } else {
            "Nothing to undo."
        };
        self.cancel();
        self.focus = Spot(Zone::Stock, 0);
    }
    /// Return whether the restored move should animate a full stock row.
    pub fn redo(&mut self) -> bool {
        self.auto.clear_stall();
        self.auto.pause(&mut self.autoplay);
        let before = StockShape::capture(&self.game);
        self.message = if self.game.redo() {
            self.timeline.redone();
            "Move redone."
        } else {
            "Nothing to redo."
        };
        self.cancel();
        self.focus = Spot(Zone::Stock, 0);
        before.ordinary_row_to(StockShape::capture(&self.game))
    }
    pub fn can_redo(&self) -> bool {
        self.game.can_redo()
    }
    fn top(&self, col: usize) -> usize {
        self.game.columns()[col].len().saturating_sub(1)
    }
    pub fn step(&mut self, step: i32) {
        let n = match self.focus.0 {
            Zone::Column(col) => col + 1,
            _ => 0,
        };
        let next = (n as i32 + step).rem_euclid((self.game.columns().len() + 1) as i32) as usize;
        self.focus = if next == 0 {
            Spot(Zone::Stock, 0)
        } else {
            Spot(Zone::Column(next - 1), self.top(next - 1))
        };
    }
    pub fn depth(&mut self, direction: i32) {
        if let Zone::Column(col) = self.focus.0 {
            let cards = &self.game.columns()[col];
            let first = cards.iter().position(|v| v.face_up).unwrap_or(0);
            self.focus.1 = (self.focus.1 as i32 + direction)
                .clamp(first as i32, self.top(col) as i32) as usize;
        }
    }
    pub fn autoplay_enabled(&self) -> bool {
        self.auto.enabled()
    }

    pub fn autoplay_running(&self) -> bool {
        self.autoplay
    }

    pub fn inherit_autoplay(&mut self, choice: bool, new_deal: bool) {
        self.auto.inherit(&mut self.autoplay, choice, new_deal);
    }

    pub fn toggle_autoplay(&mut self) {
        self.inherit_autoplay(!self.auto.enabled(), true);
        self.message = if self.auto.enabled() {
            "Safe autoplay on."
        } else {
            "Safe autoplay off."
        };
    }

    pub fn advance_autoplay(&mut self, now: f64, blocked: bool) {
        if !self.auto.ready(
            &mut self.autoplay,
            now,
            blocked || self.selected.is_some(),
            self.game.is_won(),
        ) || self.auto.stalled(self.game.rules().move_count())
        {
            return;
        }

        let action = assist::collection_finish_plan(self.game.rules())
            .and_then(|plan| plan.first().copied())
            .and_then(|action| self.game.legacy_for(action));
        let applied = match action {
            Some(action @ Action::Move { to, .. }) => {
                self.apply_at(action, Spot(Zone::Column(to), 0), Some(now))
            }
            _ => false,
        };
        if self.game.is_won() {
            self.auto.pause(&mut self.autoplay);
        } else if !applied {
            self.auto.stall(self.game.rules().move_count());
            self.message = "No proven safe automatic move.";
        }
    }

    fn apply(&mut self, action: Action, target: Spot) {
        self.apply_at(action, target, None);
    }

    fn apply_at(&mut self, action: Action, target: Spot, now: Option<f64>) -> bool {
        self.apply_saved(SavedAction::Spider(action), target, now)
    }

    fn apply_saved(&mut self, action: SavedAction, target: Spot, now: Option<f64>) -> bool {
        let old_runs = self.game.completed_runs();
        let result = match action {
            SavedAction::Spider(action) => self.game.apply(action),
            SavedAction::SpiderCompound { from, index, to } => {
                self.game.apply_compound(from, index, to)
            }
            _ => unreachable!("Spider actions only"),
        };
        if result.is_err() {
            solgame_app::feedback::rejected();
        }
        let applied = result.is_ok();
        match result {
            Ok(()) => {
                self.start_clear_animation(now);
                self.timeline.applied(action);
                self.selected = None;
                self.focus = match target.0 {
                    Zone::Column(col) => Spot(target.0, self.top(col)),
                    _ => target,
                };
                self.message = if self.game.completed_runs() > old_runs {
                    "Run completed!"
                } else if action == SavedAction::Spider(Action::DealRow) {
                    "Stock row dealt."
                } else {
                    "Run moved."
                };
            }
            Err(solgame_core::spider::MoveError::EmptyColumn) => {
                self.message = "Fill every column before dealing a stock row."
            }
            Err(solgame_core::spider::MoveError::EmptyStock) => {
                self.message = "The stock is empty."
            }
            Err(_) => self.message = "That move is not legal.",
        }
        applied
    }
    /// Hand any run the last action swept away to the clear animation, using
    /// the rects its cards had on the column just before the sweep.
    fn start_clear_animation(&mut self, now: Option<f64>) {
        for run in self.game.take_cleared() {
            let faces: Vec<bool> = run
                .below
                .iter()
                .copied()
                .chain(std::iter::repeat_n(true, run.cards.len()))
                .collect();
            let skip = run.below.len();
            let before = BeforeSweep {
                column: run.column,
                faces,
            };
            let rects = self.layout().column(&before, run.column);
            let cards = run
                .cards
                .iter()
                .zip(rects.into_iter().skip(skip))
                .map(|(&card, rect)| (card_face(card), rect))
                .collect();
            crate::run_clear::queue(
                cards,
                completed_runs_dest(),
                now.unwrap_or_else(macroquad::time::get_time),
            );
        }
    }

    pub fn transfer(&mut self, source: Spot, target: Spot) {
        if let (Zone::Column(from), Zone::Column(to)) = (source.0, target.0) {
            self.auto.interrupt(&mut self.autoplay);
            let index = source.1;
            if self.game.can_lift_compound(from, index)
                && self.game.can_compound_transfer(from, index, to)
            {
                self.apply_saved(
                    SavedAction::SpiderCompound { from, index, to },
                    target,
                    None,
                );
            } else {
                self.apply(Action::Move { from, index, to }, target);
            }
        }
    }
    /// Apply the same controller action as usual and report only a legal
    /// full stock row whose dealt cards all survive on the tableau.
    pub fn activate_for_dealing(&mut self, spot: Spot) -> bool {
        let before = (spot.0 == Zone::Stock).then(|| StockShape::capture(&self.game));
        self.activate(spot);
        before.is_some_and(|prior| prior.ordinary_row_to(StockShape::capture(&self.game)))
    }

    pub fn activate(&mut self, spot: Spot) {
        if self.game.is_won() {
            return;
        }
        self.auto.interrupt(&mut self.autoplay);
        if spot.0 == Zone::Stock {
            self.apply(Action::DealRow, spot);
        } else if let Some(source) = self.selected.filter(|source| source.0 != spot.0) {
            self.transfer(source, spot);
        } else if self.selected == Some(spot) {
            self.cancel();
        } else if let Zone::Column(col) = spot.0 {
            if self
                .game
                .columns()
                .get(col)
                .and_then(|column| column.get(spot.1))
                .is_some_and(|card| card.face_up)
            {
                self.focus = spot;
                self.selected = Some(spot);
                self.message = "Choose a destination.";
            }
        }
    }
}

/// Top-left of the "COMPLETED RUNS" counter text (24 px), shared with its drawing.
pub const COMPLETED_LABEL: (f32, f32) = (215., 170.);

/// Where swept runs glide to: just after the counter text, mid-height.
pub fn completed_runs_dest() -> Rect {
    let width = crate::art::text_width("COMPLETED RUNS: 0 / 8", 24.);
    Rect::new(
        COMPLETED_LABEL.0 + width + 16.,
        COMPLETED_LABEL.1 - 40.,
        52.,
        70.,
    )
}

/// One column as it stood before a sweep, for the layout's fan spacing.
struct BeforeSweep {
    column: usize,
    faces: Vec<bool>,
}

impl solgame_app::board::TableauView for BeforeSweep {
    fn column_count(&self) -> usize {
        self.column + 1
    }
    fn face_up(&self, column: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
        let faces: &[bool] = if column == self.column {
            &self.faces
        } else {
            &[]
        };
        faces.iter().copied()
    }
}

pub fn card_face(card: TableauCard) -> Card {
    Card {
        rank: card.rank,
        suit: card.suit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stock_animation_falls_back_when_collection_removes_a_new_tail() {
        let before = StockShape {
            stock: 20,
            completed: 0,
            heights: [12; COLUMN_COUNT],
            columns: COLUMN_COUNT,
        };
        let mut next = StockShape {
            stock: 10,
            completed: 1,
            heights: [13; COLUMN_COUNT],
            columns: COLUMN_COUNT,
        };
        next.heights[0] = 0; // the new ace completed a thirteen-card run
        assert!(!before.ordinary_row_to(next));
        next.heights = [13; COLUMN_COUNT];
        assert!(!before.ordinary_row_to(next));
        next.completed = 0;
        assert!(before.ordinary_row_to(next));
    }

    #[test]
    fn two_suit_input_preserves_real_card_faces_and_has_no_one_suit_timeline() {
        use solgame_core::Suit;
        let mut table = SpiderTable::with_profile(42, SpiderProfile::TwoSuit);
        let faces: Vec<_> = table
            .game
            .columns()
            .iter()
            .flatten()
            .copied()
            .filter(|card| card.face_up)
            .map(card_face)
            .collect();
        assert!(faces.iter().any(|card| card.suit == Suit::Hearts));
        assert!(faces.iter().any(|card| card.suit == Suit::Spades));
        let before = table.game.clone();
        table.activate(Spot(Zone::Stock, 0));
        assert_eq!(table.game.stock_len(), 40);
        assert_eq!(
            table.attempt_state().1.unwrap().deal.variant,
            solgame_app::history::Variant::SpiderTwo
        );
        assert!(table.observe_win().is_none());
        assert_eq!(table.checkpoint().unwrap().profile, Profile::SpiderTwo);
        let checkpoint = SpiderTable::new(42).checkpoint().unwrap();
        assert!(SpiderTable::from_checkpoint(checkpoint, before.clone()).is_err());
        table.undo();
        assert_eq!(table.game.columns(), before.columns());
        assert_eq!(table.game.stock_len(), before.stock_len());
        assert_eq!(table.game.profile(), SpiderProfile::TwoSuit);
    }

    #[test]
    fn checkpoint_restores_applied_moves_and_undo() -> io::Result<()> {
        use solgame_app::resume::{Resumed, Store};

        let mut table = SpiderTable::new(42);
        table.activate(Spot(Zone::Stock, 0));
        table.activate(Spot(Zone::Stock, 0));
        table.undo();
        table.transfer(Spot(Zone::Column(0), 99), Spot(Zone::Column(1), 0)); // invalid
        let checkpoint = table.checkpoint()?;
        assert_eq!(checkpoint.profile, Profile::SpiderOne);
        assert_eq!(checkpoint.actions.len(), 1);
        let path = std::env::temp_dir().join(format!(
            "solgame-checkpoint-spider-{}-{:?}",
            std::process::id(),
            checkpoint.attempt
        ));
        let store = Store::new(path.clone());
        store.save(&checkpoint)?;
        let (stored, Resumed::Spider(game)) = store.load()?.unwrap() else {
            panic!("wrong engine")
        };
        let mut restored = SpiderTable::from_checkpoint(stored, game)?;
        assert_eq!(restored.checkpoint()?.attempt, checkpoint.attempt);
        assert!(restored.checkpoint()?.elapsed_ms >= checkpoint.elapsed_ms);
        assert_eq!(restored.game.columns(), table.game.columns());
        assert_eq!(restored.game.stock_len(), 40);
        restored.undo();
        assert_eq!(restored.game.columns(), Game::new(42).columns());
        assert_eq!(restored.game.stock_len(), 50);
        assert!(restored.checkpoint()?.actions.is_empty());
        std::fs::remove_file(path)
    }

    #[test]
    fn stock_keyboard_focus_deal_and_undo() {
        let mut table = SpiderTable::new(8);
        table.step(-1);
        assert!(table.focus.0 == Zone::Column(9));
        table.step(1);
        assert!(table.focus.0 == Zone::Stock);
        table.activate(table.focus);
        assert_eq!(table.game.stock_len(), 40);
        table.undo();
        assert_eq!(table.game.stock_len(), 50);
        assert!(table.redo());
        assert_eq!(table.game.stock_len(), 40);
        assert!(!table.can_redo());
    }

    #[test]
    fn spider_announces_the_stock_and_a_face_up_column_card() {
        let mut table = SpiderTable::new(5);
        assert!(table.announcement().starts_with("Stock, "));
        table.focus = Spot(Zone::Column(0), 5);
        let said = table.announcement();
        assert!(said.ends_with("column 1, face up"), "{said}");
    }
}
